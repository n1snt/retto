use std::{env, path::PathBuf, process::Command};
fn main() {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return;
    }
    println!("cargo:rerun-if-changed=native");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    for module in ["host", "window", "clock"] {
        let obj = out.join(format!("{module}.o"));
        let status = Command::new("xcrun")
            .args([
                "--sdk",
                "macosx",
                "clang",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fobjc-arc",
                "-O2",
                "-mmacosx-version-min=14.0",
                "-c",
            ])
            .arg(format!("native/{module}.m"))
            .arg("-o")
            .arg(&obj)
            .status()
            .expect("install Xcode Command Line Tools");
        assert!(status.success(), "native build failed");
    }
    let status = Command::new("xcrun")
        .current_dir(&out)
        .args(["ar", "rcs", "libhost.a", "host.o", "window.o", "clock.o"])
        .status()
        .expect("ar");
    assert!(status.success(), "native archive failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=host");
    for framework in [
        "AppKit",
        "QuartzCore",
        "Carbon",
        "ApplicationServices",
        "ServiceManagement",
    ] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
