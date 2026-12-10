use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/aether.ico");
    println!("cargo:rerun-if-changed=assets/aether.rc");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_obj = out_dir.join("aether_icon.o");
    let rc_path = PathBuf::from("assets/aether.rc");

    if rc_path.exists() {
        let status = Command::new("windres")
            .args([
                rc_path.to_str().unwrap(),
                "-I",
                "assets",
                "-O",
                "coff",
                "-o",
                res_obj.to_str().unwrap(),
            ])
            .status();

        if let Ok(st) = status {
            if st.success() {
                println!("cargo:rustc-link-arg={}", res_obj.display());
            }
        }
    }
}
