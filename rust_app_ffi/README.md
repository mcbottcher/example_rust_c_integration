# rust_app_ffi

A Rust application that calls `rust_lib` via the `rust_lib_ffi` FFI wrapper.

`rust_lib_ffi` exposes `rust_lib::add` through a C ABI (`extern "C"`), but since it also builds as an `rlib`, it can be used as a normal Cargo dependency. No `unsafe` is needed from the Rust caller's side — `pub extern "C" fn` is still a safe Rust function.

The full call chain is:

```
rust_app_ffi
  └── rust_lib_ffi::ffi_add   (extern "C" wrapper)
        └── rust_lib::add     (pure Rust)
```

## Build & Run

```bash
cargo run
```

Expected output:

```
ffi_add(5, 6) = 11
```
