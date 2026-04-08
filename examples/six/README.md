# Example Six

A C app that calls a statically-linked Rust FFI wrapper crate, which delegates to a pure Rust library.

## How it differs from example four and five

Examples four and five expose the Rust library directly to C — the `#[no_mangle]` and `extern "C"` annotations live in the same crate as the logic. Here, the core library (`adder-rust`) is pure idiomatic Rust with no FFI concerns. A separate `adder-ffi` crate depends on it and owns the entire C boundary.

```
main.c  →  adder-ffi (staticlib, extern "C")  →  adder-rust (rlib, pure Rust)
```

## Why separate the FFI boundary?

The core library stays clean — it can be tested, documented, and used from other Rust code without any FFI noise. The wrapper crate is the only place that needs to care about C ABI, type compatibility, and `#[no_mangle]`. This mirrors the pattern in example three, but in the opposite direction: there a Rust app used a wrapper to call a C lib; here a C app uses a wrapper to call a Rust lib.

## Running

```bash
cmake -S . -B build
cmake --build build
./build/example_six
```
