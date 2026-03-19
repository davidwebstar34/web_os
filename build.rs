use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/boot.s");
    println!("cargo:rerun-if-changed=linker.ld");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let boot_object = out_dir.join("boot.o");
    let clang = find_clang();

    let status = Command::new(clang)
        .args([
            "-target",
            "aarch64-none-elf",
            "-ffreestanding",
            "-c",
            "src/boot.s",
            "-o",
        ])
        .arg(&boot_object)
        .status()
        .expect("failed to invoke clang; install Xcode Command Line Tools or LLVM clang");

    if !status.success() {
        panic!("clang failed to assemble src/boot.s");
    }

    println!("cargo:rustc-link-arg={}", boot_object.display());
}

fn find_clang() -> String {
    let xcrun = Command::new("xcrun").args(["--find", "clang"]).output();

    match xcrun {
        Ok(output) if output.status.success() => {
            let path = String::from_utf8(output.stdout).expect("xcrun returned non-utf8 output");
            path.trim().to_owned()
        }
        _ => String::from("clang"),
    }
}
