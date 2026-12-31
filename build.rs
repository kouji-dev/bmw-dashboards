//! Picks the car that is built in, and builds the part that runs inside iDrive (plugin/plugin.rs), so that the car needs only one file.
//! It is a library without a standard library, linked by Rust's own linker: no old C++ compiler is needed, and the only
//! names it takes from the car are those in its `extern` block.

use std::env::var;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=plugin");
    println!("cargo::rerun-if-changed=assets/car");
    // the real model where its pictures are, the hand-made shape everywhere else
    let car = if Path::new("assets/car/x1/layout.txt").exists() { "x1" } else { "standin" };
    println!("cargo::rustc-env=BUILT_IN_CAR={car}");
    if var("CARGO_CFG_TARGET_ARCH").unwrap() != "arm" {
        return;
    }
    let status = Command::new(var("RUSTC").unwrap())
        .args(["plugin/plugin.rs", "--crate-name=menu", "--crate-type=cdylib", "--edition=2024", "--target", &var("TARGET").unwrap()])
        .args(["-Cpanic=abort", "-Copt-level=s", "-Clto", "-Cstrip=symbols", "-Clinker=rust-lld", "-Ctarget-feature=-crt-static", "-Clink-self-contained=no", "-Dwarnings"])
        .args(["-o", &format!("{}/plugin.so", var("OUT_DIR").unwrap())])
        .status();
    assert!(status.expect("rustc must run").success(), "the part for iDrive was not built");
}
