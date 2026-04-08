# Example Three

A Rust app that calls a statically-linked C library (built with CMake) to add two integers, with all FFI code isolated in a separate `adder-ffi` crate.

## Why a separate FFI crate?

`unsafe` on a Rust function means the *caller* must uphold invariants the compiler can't check. If the FFI crate correctly handles all those invariants — right types, lifetimes, null checks, ownership — it can expose a safe public API and callers never need to think about it.

The practical benefit: `unsafe` is concentrated in one place to audit and fix, rather than scattered across every call site.

## Running

```bash
cargo run
```
