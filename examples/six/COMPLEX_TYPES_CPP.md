# Handling Complex Rust Types Across the FFI Boundary — C++ Differences

This document covers how the approach described in [COMPLEX_TYPES.md](COMPLEX_TYPES.md) changes when the consumer is C++ rather than C.

The core pattern — opaque pointer, `_new`, `_free`, explicit ownership — stays the same. C++ just gives you better tools to enforce it.

---

## The header is still C-compatible

The Rust side does not change at all. You still export a plain C ABI:

```rust
#[no_mangle]
pub extern "C" fn adder_new(initial: i32) -> *mut Adder { ... }

#[no_mangle]
pub extern "C" fn adder_free(ptr: *mut Adder) { ... }
```

The C++ header wraps the same symbols, but the file is compiled as C++:

```cpp
// adder.hpp
#pragma once

extern "C" {
    struct Adder;
    Adder *adder_new(int initial);
    void   adder_free(Adder *adder);
    int    adder_add(Adder *adder, int value);
    int    adder_get(const Adder *adder);
}
```

The `extern "C"` block tells the C++ compiler not to mangle these names, so they link against the Rust symbols correctly. Without it, the linker will not find them.

---

## RAII replaces the manual free contract

In C, the caller must remember to call `adder_free`. In C++, you can wrap the raw pointer in a class that calls it automatically in the destructor:

```cpp
// adder.hpp (continued)

class AdderHandle {
public:
    explicit AdderHandle(int initial)
        : ptr_(adder_new(initial)) {}

    ~AdderHandle() {
        adder_free(ptr_);
    }

    // Prevent accidental copies — ownership is unique
    AdderHandle(const AdderHandle &) = delete;
    AdderHandle &operator=(const AdderHandle &) = delete;

    // Allow moves
    AdderHandle(AdderHandle &&other) noexcept
        : ptr_(other.ptr_) { other.ptr_ = nullptr; }
    AdderHandle &operator=(AdderHandle &&other) noexcept {
        if (this != &other) {
            adder_free(ptr_);
            ptr_ = other.ptr_;
            other.ptr_ = nullptr;
        }
        return *this;
    }

    int add(int value) { return adder_add(ptr_, value); }
    int get() const    { return adder_get(ptr_); }

private:
    Adder *ptr_;
};
```

Now the contract "call `adder_free` exactly once" is enforced mechanically by the destructor. The user of `AdderHandle` cannot forget — and cannot double-free, because moves null out the source pointer.

This mirrors exactly what `Box<T>` does on the Rust side: ownership is tracked, the destructor runs once, and moves transfer ownership.

---

## `std::unique_ptr` as a lighter alternative

If you do not need to add methods, `std::unique_ptr` with a custom deleter is a one-liner:

```cpp
struct AdderDeleter {
    void operator()(Adder *p) const { adder_free(p); }
};

using UniqueAdder = std::unique_ptr<Adder, AdderDeleter>;

// Usage:
UniqueAdder adder(adder_new(0));
adder_add(adder.get(), 5);
```

This is the idiomatic C++ approach when you do not need a wrapper class. Move semantics are already handled correctly by `unique_ptr`.

---

## `const` correctness works the same way

C++'s `const` system maps to the same `*const T` / `*mut T` distinction described in COMPLEX_TYPES.md. A `const AdderHandle &` or a `const Adder *` signals read-only access. No change is needed on the Rust side — the mapping is the same.

---

## Exceptions do not cross the FFI boundary

C++ exceptions must not be allowed to propagate across the `extern "C"` boundary. If any C++ code called from a Rust FFI function throws, the behavior is undefined.

In practice this means:

- The thin `extern "C"` wrapper functions should not throw
- If your C++ wrapper class methods can throw, that is fine — those never cross the boundary
- If you are writing C++ that calls Rust FFI functions, wrap the call in a try/catch if you need error handling, and convert any error codes to exceptions there

---

## Summary of differences

| Concern | C approach | C++ improvement |
|---|---|---|
| Ownership enforcement | Documentation only | RAII wrapper or `unique_ptr` |
| Forgetting to free | Possible — caller's responsibility | Impossible — destructor handles it |
| Double-free | Possible | Prevented by move semantics (null on move) |
| Name mangling | N/A | `extern "C"` block required in header |
| Error codes | Return int, document meaning | Can be converted to exceptions in the wrapper |
| Mutability | `const Foo *` vs `Foo *` | Same — C++ `const` maps directly |

The Rust library exports the same symbols either way. The difference is entirely in how thoroughly the C++ consumer can encode the ownership contract in the type system.
