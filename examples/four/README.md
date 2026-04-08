# Example Four

A C app that calls a statically-linked Rust library to add two integers.

## Why `crate-type = ["staticlib"]`?

By default Cargo produces an `.rlib` — a Rust-only format that a C linker can't use. `staticlib` produces a `.a` archive instead: it bundles the crate and all its Rust dependencies into one file with a C-compatible symbol table, so a C linker can link against it directly.

## Running

```bash
cmake -S . -B build
cmake --build build
./build/example_four
```
