use crate::{config::Config, keys::Shortcut, layout::Action, mac, windows::Windows};
use std::{
    cell::RefCell,
    ffi::{CStr, c_char},
    path::PathBuf,
};

struct Runtime {
    path: PathBuf,
    config: Config,
    windows: Windows,
    front: String,
    paused: bool,
    started: bool,
    prompt: bool,
    issue: Option<String>,
}
thread_local! {
    static APP: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}
fn with_app<T>(f: impl FnOnce(&mut Runtime) -> T) -> T {
    APP.with_borrow_mut(|app| f(app.as_mut().expect("Retto initialized before AppKit")))
}
pub fn start(path: PathBuf, config: Config, prompt: bool) -> Result<(), String> {
    APP.set(Some(Runtime {
        path: path.clone(),
        config,
        windows: Windows::default(),
        front: String::new(),
        paused: false,
        started: false,
        prompt,
        issue: None,
    }));
    mac::run(&path)
}
fn ignored(c: &Config, front: &str) -> bool {
    c.ignore.apps.iter().any(|s| s == front)
}
fn bind(c: &Config, front: &str, paused: bool) -> Result<(), String> {
    let keys = if paused || ignored(c, front) {
        vec![]
    } else {
        c.keybindings
            .keys()
            .map(|s| Shortcut::parse(s))
            .collect::<Result<Vec<_>, _>>()?
    };
    let failed = mac::bind(&keys);
    if failed == 0 {
        return Ok(());
    }
    let name = c
        .keybindings
        .keys()
        .nth(failed - 1)
        .map_or("unknown", String::as_str);
    Err(format!(
        "shortcut {name} unavailable; quit Rectangle or change binding"
    ))
}
impl Runtime {
    fn menu(&self) {
        let g = &self.config.general;
        mac::menu(g.menu_bar_icon, self.paused, g.live_reload);
    }
    fn report(&mut self, result: Result<(), String>) {
        if let Err(e) = &result {
            eprintln!("Retto: {e}");
        }
        self.issue = result.err();
    }
    fn activate(&mut self, front: String) {
        let prev = ignored(&self.config, &self.front);
        self.front = front;
        if !self.started {
            self.started = true;
            self.menu();
            if !mac::access(self.prompt) {
                eprintln!("Grant Accessibility access to Retto");
            }
            if self.config.general.launch_at_login
                && let Err(e) = mac::login(true)
            {
                eprintln!("{e}");
            }
        } else if prev == ignored(&self.config, &self.front) {
            return;
        }
        self.report(bind(&self.config, &self.front, self.paused));
    }
    fn reload(&mut self) -> Result<(), String> {
        let next = Config::load(&self.path)?;
        bind(&next, &self.front, self.paused)?;
        let login = next.general.launch_at_login;
        if login != self.config.general.launch_at_login
            && let Err(e) = mac::login(login)
        {
            bind(&self.config, &self.front, self.paused)?;
            return Err(e);
        }
        self.config = next;
        self.menu();
        Ok(())
    }
    fn perform(&mut self, name: &str) -> Result<(), String> {
        if ignored(&self.config, &self.front) {
            return Err("focused app is excluded".into());
        }
        self.windows
            .run(Action::parse(name, &self.config)?, &self.config)
    }
    fn event(&mut self, event: i32) -> Result<(), String> {
        match event {
            0 | 1 => return self.reload(),
            2 => {
                bind(&self.config, &self.front, !self.paused)?;
                self.paused = !self.paused;
            }
            3 => {
                let enabled = !self.config.general.launch_at_login;
                mac::login(enabled)?;
                self.config.general.launch_at_login = enabled;
            }
            4 => {
                if !self.path.exists() {
                    use std::io::Write;
                    std::fs::File::create_new(&self.path)
                        .and_then(|mut file| file.write_all(crate::config::DEFAULTS.as_bytes()))
                        .map_err(|e| e.to_string())?;
                }
            }
            _ => return Err("unknown menu command".into()),
        }
        self.menu();
        Ok(())
    }
}
pub fn command(cmd: &str) -> Result<String, String> {
    with_app(|app| match cmd {
        "stop" => Ok("stopping".into()),
        "status" => Ok(format!(
            "running; paused={}; accessibility={}; {}",
            app.paused,
            mac::access(false),
            app.issue.as_deref().unwrap_or("ready")
        )),
        "reload" => {
            let result = app.reload();
            app.report(result.clone());
            result.map(|_| "reloaded".into())
        }
        "pause" | "resume" => {
            if app.paused != (cmd == "pause") {
                app.event(2)?;
            }
            Ok(cmd.into())
        }
        "list-displays" => Ok(mac::screens()
            .iter()
            .map(|s| format!("{}: {} ({} × {})", s.id, s.name, s.area.w, s.area.h))
            .collect::<Vec<_>>()
            .join("\n")),
        _ => {
            app.perform(cmd.strip_prefix("run ").ok_or("unknown command")?)?;
            Ok("accepted".into())
        }
    })
}
#[unsafe(no_mangle)]
extern "C" fn retto_cli(first_launch: bool) {
    // A modal alert pumps AppKit events. Don't hold a Runtime borrow across it.
    if !first_launch || with_app(|app| app.prompt) {
        crate::cli_install::offer(first_launch);
    }
}

#[unsafe(no_mangle)]
extern "C" fn retto_key(index: usize) {
    with_app(|app| {
        if !app.paused
            && let Some(name) = app.config.keybindings.values().nth(index).cloned()
            && let Err(err) = app.perform(&name)
        {
            eprintln!("{err}");
        }
    });
}
#[unsafe(no_mangle)]
extern "C" fn retto_tick() -> bool {
    with_app(|app| app.windows.tick())
}
#[unsafe(no_mangle)]
extern "C" fn retto_event(event: i32) {
    with_app(|app| {
        let result = app.event(event);
        app.report(result);
    });
}
#[unsafe(no_mangle)]
extern "C" fn retto_activate(bundle: *const c_char) {
    let front = if bundle.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(bundle) }
            .to_string_lossy()
            .into_owned()
    };
    with_app(|app| app.activate(front));
}
