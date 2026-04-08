pub fn add(a: i32, b: i32) -> i32 {
    extern "C" {
        fn add(a: i32, b: i32) -> i32;
    }
    unsafe { add(a, b) }
}
