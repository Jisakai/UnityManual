fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    if std::env::var("TARGET").is_ok_and(|t| t.ends_with("windows-gnullvm")) {
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("app.res.o");
        let ok = std::process::Command::new("windres")
            .args(["-i", "assets/app.rc", "-O", "coff", "-o"])
            .arg(&out)
            .status();
        if ok.is_ok_and(|s| s.success()) {
            println!("cargo:rustc-link-arg={}", out.display());
        } else {
            println!("cargo:warning=Could not embed Windows icon; the window still uses icon.png");
        }
    }
}
