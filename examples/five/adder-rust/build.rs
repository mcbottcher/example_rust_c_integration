fn main() {
    let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let output_path = std::path::PathBuf::from(&crate_dir).join("adder.h");

    cbindgen::Builder::new()
        .with_crate(&crate_dir)
        .with_language(cbindgen::Language::C)
        .generate()
        .expect("cbindgen failed to generate bindings")
        .write_to_file(output_path);

    println!("cargo:rerun-if-changed=src/lib.rs");
}
