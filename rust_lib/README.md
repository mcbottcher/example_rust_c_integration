# rust_lib

A Rust library exposing a C-compatible `rust_add` function for use in FFI examples.

## Function

```rust
pub extern "C" fn rust_add(a: i32, b: i32) -> i32
```

Adds two 32-bit signed integers and returns the result.

## Build

```bash
cargo build
```

Produces two artifacts in `target/debug/`:
- `librust_lib.a` — static library
- `librust_lib.so` — shared library

For a release build:

```bash
cargo build --release
```

## Verify exported symbol

```bash
nm -D target/debug/librust_lib.so | grep rust_add
```
