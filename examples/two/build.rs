use std::path::PathBuf;
use std::process::Command;

fn main() {
    let c_lib_dir = PathBuf::from("c_lib");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let build_dir = out_dir.join("c_lib_build");

    std::fs::create_dir_all(&build_dir).unwrap();

    // Configure
    let status = Command::new("cmake")
        .arg(std::fs::canonicalize(&c_lib_dir).unwrap())
        .arg(format!("-DCMAKE_INSTALL_PREFIX={}", out_dir.display()))
        .current_dir(&build_dir)
        .status()
        .expect("cmake not found");
    assert!(status.success(), "cmake configure failed");

    // Build and install
    let status = Command::new("cmake")
        .args(["--build", ".", "--target", "install"])
        .current_dir(&build_dir)
        .status()
        .expect("cmake build failed");
    assert!(status.success(), "cmake build failed");

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=adder");
    println!("cargo:rerun-if-changed=c_lib/adder.c");
    println!("cargo:rerun-if-changed=c_lib/adder.h");

    // Generate bindings from the installed header
    let bindings = bindgen::Builder::default()
        .header(out_dir.join("adder.h").to_str().unwrap())
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed to generate bindings");

    bindings
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("failed to write bindings");
}
