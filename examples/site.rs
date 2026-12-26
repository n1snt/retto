//! Run the same offline commands as Retto without linking the macOS host.
use std::{env, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let path = PathBuf::from(env::var_os("HOME").expect("HOME is missing"))
        .join(".config/retto/config.toml");
    let command = env::args().nth(1).unwrap_or_default();
    match retto::config_command(&command, &path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("retto: {error}");
            ExitCode::FAILURE
        }
    }
}
