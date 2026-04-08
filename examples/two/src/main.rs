include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

fn main() {
    let result = unsafe { add(5, 6) };
    println!("5 + 6 = {}", result);
}
