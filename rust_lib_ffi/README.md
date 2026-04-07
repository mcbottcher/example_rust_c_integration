# rust_lib_ffi

An FFI wrapper crate that exposes `rust_lib` through a C-compatible interface for use by Rust consumers.

`rust_lib` contains a pure idiomatic Rust function `add(a, b)` with no C-specific attributes. This crate acts as the FFI boundary — it depends on `rust_lib` and re-exposes its functionality using `#[no_mangle]` and `extern "C"`.

```
rust_lib           (pure Rust, no FFI concerns)
    └── rust_lib_ffi   (FFI wrapper: extern "C", #[no_mangle])
            └── rust_app_ffi
```

## Build

```bash
cargo build
```

## Why a separate wrapper crate?

Keeping FFI glue in its own crate means `rust_lib` stays clean — no `extern "C"`, no `#[no_mangle]`. The core library remains usable by other Rust crates without any FFI concerns, while this crate owns the C ABI design independently.
