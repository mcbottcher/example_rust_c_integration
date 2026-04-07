# c_lib

A C library exposing a `c_add` function for use in FFI examples.

## Function

```c
int32_t c_add(int32_t a, int32_t b);
```

Adds two 32-bit signed integers and returns the result.

## Build

```bash
cmake -B build
cmake --build build
```

Produces two artifacts in `build/`:
- `libc_add.a` — static library
- `libc_add.so` — shared library

## Verify exported symbol

```bash
nm build/libc_add.so | grep c_add
```
