use crate::mac;
use std::{
    env, fs, io,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

const BINARY: &str = "Retto.app/Contents/MacOS/retto";

#[derive(Debug, PartialEq)]
enum State {
    Missing,
    Linked,
    Stale(PathBuf),
}

struct Installer {
    binary: PathBuf,
    home: PathBuf,
}

impl Installer {
    fn current() -> Result<Self, String> {
        let binary = env::current_exe()
            .and_then(fs::canonicalize)
            .map_err(|e| e.to_string())?;
        let home = env::var_os("HOME").ok_or("HOME is missing")?;
        let installer = Self {
            binary,
            home: fs::canonicalize(home).map_err(|e| e.to_string())?,
        };
        if !installer.app_paths().contains(&installer.binary) {
            return Err(
                "Move Retto.app to /Applications or ~/Applications, then reopen it there.".into(),
            );
        }
        Ok(installer)
    }

    fn app_paths(&self) -> [PathBuf; 2] {
        [
            Path::new("/Applications").join(BINARY),
            self.home.join("Applications").join(BINARY),
        ]
    }

    fn destination(&self, explicit: Option<&Path>) -> Result<PathBuf, String> {
        if let Some(dir) = explicit {
            if !dir.is_absolute() || !dir.is_dir() {
                return Err("Specify an existing, absolute bin directory.".into());
            }
            return Ok(dir.join("retto"));
        }
        // Finder doesn't inherit a login shell's PATH. Never pick an arbitrary
        // PATH entry or assume that ~/.local/bin is visible to zsh.
        let local = self.home.join(".local/bin");
        Ok(preferred_dir(
            &[Path::new("/opt/homebrew/bin"), Path::new("/usr/local/bin")],
            &local,
        )
        .join("retto"))
    }

    fn state(&self, path: &Path) -> Result<State, String> {
        match path.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(State::Missing),
            Err(e) => return Err(format!("{}: {e}", path.display())),
            Ok(_) => {}
        }
        if fs::canonicalize(path).is_ok_and(|p| p == self.binary) {
            return Ok(State::Linked);
        }
        if let Ok(old) = fs::read_link(path)
            && self.app_paths().contains(&old)
            && matches!(old.try_exists(), Ok(false))
        {
            return Ok(State::Stale(old));
        }
        Err(format!(
            "{} already exists and is not this Retto installation. Nothing was changed. Check it or choose another directory with install-cli.",
            path.display()
        ))
    }

    fn install(&self, path: &Path) -> Result<String, String> {
        match self.state(path)? {
            State::Linked => return Ok(self.instructions(path)),
            State::Missing => {
                if let Some(parent) = path.parent()
                    && parent == self.home.join(".local/bin")
                {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            State::Stale(old) => {
                if fs::read_link(path).as_ref().ok() != Some(&old) {
                    return Err("Link changed during installation. Retry.".into());
                }
                fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
        symlink(&self.binary, path).map_err(|e| {
            format!(
                "Cannot link {}: {e}. Try install-cli with a writable bin directory.",
                path.display()
            )
        })?;
        Ok(self.instructions(path))
    }

    fn instructions(&self, path: &Path) -> String {
        let mut message = format!(
            "Linked {}. Open a new terminal and run retto status.",
            path.display()
        );
        if path == self.home.join(".local/bin/retto") {
            message.push_str("\n\nIf the command is not found, add this line to ~/.zshrc and reopen Terminal:\nexport PATH=\"$HOME/.local/bin:$PATH\"");
        } else {
            message.push_str("\n\nMake sure the containing directory is on your shell’s PATH.");
        }
        message
    }

    fn offer(
        &self,
        path: &Path,
        first_launch: bool,
        confirm: impl FnOnce(&str) -> bool,
    ) -> Result<Option<String>, String> {
        let marker = self.home.join(".config/retto/cli-prompted");
        if first_launch && marker.exists() {
            return Ok(None);
        }
        let state = self.state(path);
        if first_launch && matches!(state, Ok(State::Linked)) {
            return Ok(None);
        }
        let question = format!(
            "Create a link at {} so you can run retto status in Terminal? Retto won’t edit your shell profile. You can revisit this from the Retto menu.",
            path.display()
        );
        let result = match state {
            Ok(State::Linked) => Ok(Some(self.instructions(path))),
            Ok(_) if confirm(&question) => self.install(path).map(Some),
            Ok(_) => Ok(None),
            Err(e) => Err(e),
        };
        if first_launch && let Err(e) = fs::File::create_new(&marker) {
            eprintln!("Cannot save CLI prompt decision: {e}");
        }
        result
    }
}

fn preferred_dir<'a>(system: &[&'a Path], fallback: &'a Path) -> &'a Path {
    // Prefer an existing installation (or report a conflict) over a second link.
    system
        .iter()
        .copied()
        .find(|dir| dir.join("retto").symlink_metadata().is_ok())
        .or_else(|| {
            system
                .iter()
                .copied()
                .find(|dir| dir.is_dir() && mac::writable(dir))
        })
        .unwrap_or(fallback)
}

pub fn install(dir: Option<&Path>) -> Result<String, String> {
    let installer = Installer::current()?;
    installer.install(&installer.destination(dir)?)
}

pub fn offer(first_launch: bool) {
    let result = match Installer::current() {
        Ok(installer) => installer.destination(None).and_then(|path| {
            installer.offer(&path, first_launch, |question| {
                mac::cli_alert(c"Install or repair the Retto CLI?", question, true)
            })
        }),
        Err(_) if first_launch => return,
        Err(e) => Err(e),
    };
    match result {
        Ok(Some(message)) => {
            mac::cli_alert(c"Retto CLI linked", &message, false);
        }
        Err(e) => {
            mac::cli_alert(c"Retto CLI not installed", &e, false);
        }
        Ok(None) => {}
    }
}

#[cfg(test)]
mod tests;
