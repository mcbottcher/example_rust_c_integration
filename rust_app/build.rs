use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let c_lib_src = manifest_dir.join("../c_lib");
    let c_lib_build = manifest_dir.join("../c_lib/build");

    // Configure
    let status = Command::new("cmake")
        .args(["-B", c_lib_build.to_str().unwrap(), c_lib_src.to_str().unwrap()])
        .status()
        .expect("cmake configure failed — is cmake installed?");
    assert!(status.success(), "cmake configure step failed");

    // Build
    let status = Command::new("cmake")
        .args(["--build", c_lib_build.to_str().unwrap()])
        .status()
        .expect("cmake build failed");
    assert!(status.success(), "cmake build step failed");

    println!("cargo:rustc-link-search=native={}", c_lib_build.to_str().unwrap());
    println!("cargo:rustc-link-lib=static=c_add");

    // Rebuild if C sources change
    println!("cargo:rerun-if-changed=../c_lib/add.c");
    println!("cargo:rerun-if-changed=../c_lib/add.h");
}
