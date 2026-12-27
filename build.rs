use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/quickkeys.ico");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let file = out.join(if msvc { "app.res" } else { "app.o" });
    let status = if msvc {
        Command::new("rc.exe")
            .arg("/fo")
            .arg(&file)
            .arg("assets/app.rc")
            .status()
    } else {
        let mut cmd = Command::new(if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        });
        if let Ok(cpp) = env::var("WINDRES_CPP") {
            cmd.arg(format!("--preprocessor={cpp}"));
        }
        cmd.args(["-i", "assets/app.rc", "-O", "coff", "-o"])
            .arg(&file)
            .status()
    };
    assert!(status.expect("Windows resource compiler required").success());
    println!("cargo:rustc-link-arg={}", file.display());
}
