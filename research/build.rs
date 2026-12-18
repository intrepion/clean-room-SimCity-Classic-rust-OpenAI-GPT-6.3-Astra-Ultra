use std::{env, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let compiler = Command::new(env::var_os("RUSTC").unwrap())
        .arg("-V")
        .output()
        .expect("read compiler version");
    assert!(compiler.status.success());
    println!(
        "cargo::rustc-env=COMPILER={}",
        String::from_utf8_lossy(&compiler.stdout).trim()
    );
    for key in ["TARGET", "PROFILE", "OPT_LEVEL", "CARGO_ENCODED_RUSTFLAGS"] {
        let value = env::var(key).unwrap().replace('\x1f', " ");
        println!("cargo::rustc-env=BUILD_{key}={value}");
    }
}
