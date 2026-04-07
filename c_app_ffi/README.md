# c_app_ffi

A C application that calls `rust_lib` via the `c_lib_ffi` FFI wrapper.

`c_lib_ffi` is included as a CMake dependency via `add_subdirectory`. It builds the Rust static library and generates the C header, both of which are consumed transparently by the CMake target.

The full call chain is:

```
c_app_ffi
  └── c_lib_ffi::ffi_add   (extern "C" Rust wrapper, staticlib)
        └── rust_lib::add  (pure Rust)
```

## Build & Run

```bash
mkdir build && cd build
cmake ..
cmake --build .
./c_app_ffi
```

Expected output:

```
ffi_add(5, 6) = 11
```
