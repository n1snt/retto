use super::*;

struct Fixture(Installer);

impl Fixture {
    fn new(name: &str) -> Self {
        let home = env::temp_dir().join(format!("retto-links-{}-{name}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let home = home.canonicalize().unwrap();
        fs::create_dir_all(home.join(".config/retto")).unwrap();
        let binary = home.join("Installed").join(BINARY);
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(&binary, b"app").unwrap();
        Self(Installer { binary, home })
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0.home).unwrap();
    }
}

#[test]
fn declining_creates_no_link_and_menu_can_retry() {
    let f = Fixture::new("decline");
    let app = &f.0;
    let link = app.home.join(".local/bin/retto");
    assert_eq!(app.offer(&link, true, |_| false).unwrap(), None);
    assert!(!link.exists());
    assert_eq!(
        app.offer(&link, true, |_| panic!("prompted twice"))
            .unwrap(),
        None
    );
    let message = app.offer(&link, false, |_| true).unwrap().unwrap();
    assert!(message.contains("export PATH="));
    assert_eq!(fs::read_link(&link).unwrap(), app.binary);
    assert!(!app.home.join(".zshrc").exists());
}

#[test]
fn first_launch_links_only_after_consent_and_detects_homebrew() {
    let f = Fixture::new("consent");
    let app = &f.0;
    let link = app.home.join("retto");
    app.offer(&link, true, |text| {
        assert!(text.contains(link.to_str().unwrap()));
        assert!(!link.exists());
        true
    })
    .unwrap();
    assert_eq!(app.state(&link).unwrap(), State::Linked);
    fs::remove_file(app.home.join(".config/retto/cli-prompted")).unwrap();
    app.offer(&link, true, |_| panic!("already linked"))
        .unwrap();
    assert!(app.install(&link).is_ok());
}

#[test]
fn repair_only_dangling_known_app_links() {
    let f = Fixture::new("repair");
    let app = &f.0;
    let link = app.home.join("retto");
    let old = app.home.join("Applications").join(BINARY);
    symlink(&old, &link).unwrap();
    app.install(&link).unwrap();
    assert_eq!(fs::read_link(&link).unwrap(), app.binary);
    fs::remove_file(&link).unwrap();
    let foreign = app.home.join("other");
    symlink(&foreign, &link).unwrap();
    assert!(app.install(&link).is_err());
    assert_eq!(fs::read_link(&link).unwrap(), foreign);
    fs::write(&foreign, "keep").unwrap();
    assert!(app.install(&link).is_err());
    assert_eq!(fs::read_to_string(&foreign).unwrap(), "keep");
}

#[test]
fn prefer_system_bin_but_respect_an_existing_command() {
    let f = Fixture::new("selection");
    let app = &f.0;
    let brew = app.home.join("brew");
    let local = app.home.join("local");
    let dirs = [brew.as_path(), local.as_path()];
    assert_eq!(preferred_dir(&dirs, &app.home), app.home);
    fs::create_dir(&local).unwrap();
    assert_eq!(preferred_dir(&dirs, &app.home), local);
    fs::create_dir(&brew).unwrap();
    assert_eq!(preferred_dir(&dirs, &app.home), brew);
    fs::write(local.join("retto"), "foreign").unwrap();
    assert_eq!(preferred_dir(&dirs, &app.home), local);
    assert!(
        app.offer(&local.join("retto"), true, |_| panic!("conflict"))
            .is_err()
    );
    assert_eq!(fs::read_to_string(local.join("retto")).unwrap(), "foreign");
}
