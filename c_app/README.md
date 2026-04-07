# c_app

A C program that adds 5 and 6 using both the C library (`c_add`) and the Rust library (`rust_add`).

## Build

```bash
cmake -B build -S .
cmake --build build
```

CMake will automatically build `c_lib` and invoke `cargo build` for `rust_lib` as part of the build.

## Run

```bash
./build/c_app
```

Expected output:

```
c_add(5, 6) = 11
rust_add(5, 6) = 11
```
