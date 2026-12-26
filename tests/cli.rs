use std::{fs, process::Command};
#[test]
fn first_run_and_invalid_file_recovery() {
    let home = std::env::temp_dir().join(format!("retto-cli-{}", std::process::id()));
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_retto"))
            .args(args)
            .env("HOME", &home)
            .output()
            .unwrap()
    };
    assert!(run(&["init"]).status.success());
    assert!(!run(&["init"]).status.success());
    let config = home.join(".config/retto/config.toml");
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        include_str!("../config.toml")
    );
    assert!(run(&["check"]).status.success());
    let schema: serde_json::Value = serde_json::from_slice(&run(&["schema"]).stdout).unwrap();
    assert!(schema["$defs"]["Layout"]["required"].is_array());
    fs::write(&config, "[gaps]\ninner=32").unwrap();
    let r = run(&["preview", "right-half"]);
    assert_eq!(
        String::from_utf8(r.stdout).unwrap().trim(),
        r#"{"x":736.0,"y":8.0,"w":696.0,"h":884.0}"#
    );
    fs::write(&config, "[unknown]").unwrap();
    assert!(!run(&["check"]).status.success());
    fs::remove_file(&config).unwrap();
    assert!(run(&["check"]).status.success());
    assert!(!run(&["status"]).status.success());
    fs::remove_dir_all(&home).unwrap();
}
