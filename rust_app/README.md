# rust_app

A Rust program that calls both the C library (`c_add`) and the Rust library (`rust_add`).

This example demonstrates two integration styles side by side:

| Call | How |
|------|-----|
| `c_add` from `c_lib` | FFI — `extern "C"` block + CMake build driven by `build.rs` |
| `rust_add` from `rust_lib` | Native Cargo path dependency — called like any Rust function |

## Build

```bash
cargo build
```

`build.rs` runs `cmake` on `../c_lib` automatically, so no manual setup is needed.

## Run

```bash
cargo run
```

Expected output:

```
c_add(5, 6) = 11
rust_add(5, 6) = 11
```
