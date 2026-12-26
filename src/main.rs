mod animation;
mod cli_install;
mod config;
mod ipc;
mod keys;
mod layout;
mod mac;
mod runtime;
#[cfg(test)]
mod tests;
mod windows;

use config::Config;
use layout::{Action, Frame, Tile};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};
use strum::VariantNames;
const HELP: &str =
    "retto [--no-prompt|install-cli [BIN_DIR]|init|check|config|schema|list-actions|list-bindings|list-displays|doctor|
       run ACTION|preview ACTION|status|reload|pause|resume|stop|restart|--version]
No arguments: start the background app. preview: use a virtual 1440x900 screen.";

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("retto: {e}");
            ExitCode::FAILURE
        }
    }
}
fn run(args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is missing")?);
    let dir = home.join(".config/retto");
    let path = dir.join("config.toml");
    let state = dir.join("run");
    match args {
        ["--version"] => println!("retto {}", env!("CARGO_PKG_VERSION")),
        ["--help" | "-h"] => println!("{HELP}"),
        ["schema"] => println!("{}", schema()?),
        ["install-cli"] | ["install-cli", _] => {
            println!("{}", cli_install::install(args.get(1).map(Path::new))?);
        }
        ["init"] => {
            fs::create_dir_all(&dir)?;
            fs::File::create_new(&path)?.write_all(config::DEFAULTS.as_bytes())?;
            println!("{}", path.display());
        }
        ["status" | "pause" | "resume" | "reload" | "stop" | "list-displays"] | ["run", _] => {
            println!("{}", ipc::send(&state, &args.join(" "))?)
        }
        [] | ["restart" | "--no-prompt"] => {
            let config = Config::load(&path)?;
            if args == ["restart"] {
                ipc::send(&state, "stop")?;
                let lock = fs::File::open(state.join("instance.lock"))?;
                lock.lock()?;
            }
            let _lock = ipc::listen(&state)?;
            runtime::start(path, config, args != ["--no-prompt"])?;
        }
        _ => offline(args, &path, &state)?,
    }
    Ok(())
}
fn schema() -> Result<String, serde_json::Error> {
    let mut value = serde_json::to_value(schemars::schema_for!(Config))?;
    if let Some(defs) = value["$defs"].as_object_mut() {
        for s in defs.values_mut() {
            if let Some(o) = s.as_object_mut() {
                o.remove("required");
            }
        }
        for name in ["Display", "Layout"] {
            let fields = defs[name]["properties"]
                .as_object()
                .map(|o| o.keys().cloned().collect::<Vec<_>>());
            defs[name]["required"] = serde_json::json!(fields);
        }
    }
    if let Some(o) = value.as_object_mut() {
        o.remove("required");
    }
    value["properties"]["keybindings"]["additionalProperties"] = serde_json::json!({
        "anyOf":[{"enum":Tile::VARIANTS},{"type":"string","pattern":"^layout:[a-zA-Z0-9_-]+$"}]
    });
    serde_json::to_string_pretty(&value)
}
fn offline(args: &[&str], path: &Path, state: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let c = Config::load(path)?;
    match args {
        ["check"] => println!(
            "valid: {}{}",
            path.display(),
            if path.exists() { "" } else { " (defaults)" }
        ),
        ["config"] => print!("{}", toml::to_string_pretty(&c)?),
        ["list-actions"] => {
            println!("{}", Tile::VARIANTS.join("\n"));
            for name in c.layouts.keys() {
                println!("layout:{name}");
            }
        }
        ["list-bindings"] => {
            for (k, v) in c.keybindings {
                println!("{k} = {v}");
            }
        }
        ["doctor"] => {
            println!("configuration valid: {}", path.display());
            let status = ipc::send(state, "status")?;
            println!("{status}");
            if !status.ends_with("accessibility=true; ready") {
                return Err("check Accessibility, hotkey conflicts and config".into());
            }
        }
        ["preview", name] => {
            let area = Frame {
                x: 0.,
                y: 0.,
                w: 1440.,
                h: 900.,
            };
            let frame = Action::parse(name, &c)?.frame(&c, "Preview", area, area, 0)?;
            println!("{}", serde_json::to_string(&frame)?);
        }
        _ => return Err(HELP.into()),
    }
    Ok(())
}
