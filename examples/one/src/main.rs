extern "C" {
    fn add(a: i32, b: i32) -> i32;
}

fn main() {
    let result = unsafe { add(5, 6) };
    println!("5 + 6 = {}", result);
}
