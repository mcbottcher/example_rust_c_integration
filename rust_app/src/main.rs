use std::os::raw::c_int;

extern "C" {
    fn c_add(a: c_int, b: c_int) -> c_int;
}

fn main() {
    let a: i32 = 5;
    let b: i32 = 6;

    let c_result = unsafe { c_add(a, b) };
    let rust_result = rust_lib::rust_add(a, b);

    println!("c_add({a}, {b}) = {c_result}");
    println!("rust_add({a}, {b}) = {rust_result}");
}
