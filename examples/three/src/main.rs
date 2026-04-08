fn main() {
    let result = adder_ffi::add(5, 6);
    println!("5 + 6 = {}", result);
}
