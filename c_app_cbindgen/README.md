# c_app_cbindgen

A C program that adds 5 and 6 using both the C library (`c_add`) and the Rust library (`rust_add`).

Unlike `c_app`, this version does not manually declare `rust_add` with `extern`. Instead, the Rust library uses [`cbindgen`](https://github.com/mozilla/cbindgen) to automatically generate a C header (`rust_lib/include/rust_lib.h`) at build time via `build.rs`.

## Build

```bash
cmake -B build -S .
cmake --build build
```

CMake will automatically build `c_lib` and invoke `cargo build` for `rust_lib`. The `cargo build` step runs `build.rs`, which uses cbindgen to generate `rust_lib/include/rust_lib.h` before compilation.

## Run

```bash
./build/c_app_cbindgen
```

Expected output:

```
c_add(5, 6) = 11
rust_add(5, 6) = 11
```
