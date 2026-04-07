# c_lib_ffi

A Rust crate that exposes `rust_lib` through a C-compatible interface for use by C consumers.

`rust_lib` contains a pure idiomatic Rust function `add(a, b)` with no C-specific attributes. This crate acts as the FFI boundary — it depends on `rust_lib` and re-exposes its functionality using `#[no_mangle]` and `extern "C"`.

It builds as a `staticlib` so C consumers can link against it, and uses `cbindgen` in `build.rs` to generate a C header at `include/c_lib_ffi.h`.

```
rust_lib           (pure Rust, no FFI concerns)
    └── c_lib_ffi  (FFI wrapper: extern "C", #[no_mangle], staticlib + cbindgen)
            └── c_app_ffi
```

## Build

```bash
cargo build
```

This also generates `include/c_lib_ffi.h` via cbindgen.

## Using from CMake

`c_lib_ffi` ships a `CMakeLists.txt` that exposes a CMake `IMPORTED` target. Consumers add it with `add_subdirectory`:

```cmake
add_subdirectory(../c_lib_ffi ${CMAKE_CURRENT_BINARY_DIR}/c_lib_ffi)

target_link_libraries(my_target PRIVATE c_lib_ffi)
```

The include directory (`include/`) is propagated automatically via `INTERFACE_INCLUDE_DIRECTORIES`, so no `target_include_directories` is needed in the consumer.

## Why a separate wrapper crate?

Keeping FFI glue in its own crate means `rust_lib` stays clean — no `extern "C"`, no `#[no_mangle]`. The core library remains usable by other Rust crates without any FFI concerns, while this crate owns the C ABI design and header generation independently.
