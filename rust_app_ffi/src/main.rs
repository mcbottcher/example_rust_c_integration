fn main() {
    let a: i32 = 5;
    let b: i32 = 6;

    let result = rust_lib_ffi::ffi_add(a, b);

    println!("ffi_add({a}, {b}) = {result}");
}
