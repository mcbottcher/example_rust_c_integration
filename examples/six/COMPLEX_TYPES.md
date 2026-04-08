# Handling Complex Rust Types Across the FFI Boundary

Example six uses a simple `add(a, b)` function — no ownership, no state, no heap allocation. But real libraries usually have types that carry state and need to be created, used, then destroyed.

This document walks through how to handle that safely.

---

## The problem

Rust manages memory through ownership and lifetimes. C does not. When you cross the FFI boundary:

- C has no way to know when a Rust value should be dropped
- C has no concept of `&T` vs `&mut T` (shared vs exclusive access)
- C has no concept of how long a pointer stays valid

So you need to design your API so that these concerns are **explicit and visible** in the C interface itself.

---

## Step 1: Make the Rust type opaque to C

C should never be able to look inside your Rust struct. You do this with a forward declaration in the header — no fields, just a name:

```c
// adder.h
typedef struct Adder Adder;
```

C can now hold an `Adder *` (a pointer to one), but it cannot read or write any fields. It is just a handle. All operations go through functions you provide.

---

## Step 2: Give C a constructor and a destructor

C needs a way to create the Rust value and, critically, a way to destroy it. Rust's allocator must free Rust-allocated memory — you cannot use `free()` on it from C.

```c
// adder.h
Adder *adder_new(int initial);
void   adder_free(Adder *adder);
```

In the Rust wrapper:

```rust
#[no_mangle]
pub extern "C" fn adder_new(initial: i32) -> *mut Adder {
    Box::into_raw(Box::new(Adder::new(initial)))
}

#[no_mangle]
pub extern "C" fn adder_free(ptr: *mut Adder) {
    if ptr.is_null() { return; }
    unsafe { drop(Box::from_raw(ptr)); }
}
```

What is happening here:

- `Box::new(...)` allocates the value on Rust's heap and gives Rust ownership of it
- `Box::into_raw(...)` converts that to a raw pointer and **gives up ownership** — Rust will no longer drop it automatically
- C now holds the only reference to this value
- When C calls `adder_free`, `Box::from_raw(...)` **takes ownership back**, and `drop` runs the destructor and frees the memory

C is now responsible for calling `adder_free` exactly once. This is the same contract as `malloc`/`free`, just with Rust's allocator instead.

---

## Step 3: Express mutability through pointer types

In Rust, `&T` means read-only access and `&mut T` means exclusive mutable access. You express the same distinction in C using `const`:

```c
// Takes &mut Adder — modifies the value
int adder_add(Adder *adder, int value);

// Takes &T — read-only
int adder_get(const Adder *adder);
```

In the Rust wrapper:

```rust
#[no_mangle]
pub extern "C" fn adder_add(ptr: *mut Adder, value: i32) -> i32 {
    let adder = unsafe { &mut *ptr };
    adder.add(value)
}

#[no_mangle]
pub extern "C" fn adder_get(ptr: *const Adder) -> i32 {
    let adder = unsafe { &*ptr };
    adder.get()
}
```

`*mut T` in Rust maps to a non-`const` pointer in C. `*const T` maps to a `const` pointer. This does not enforce safety the way Rust's borrow checker does, but it signals intent clearly to anyone reading the header.

---

## Step 4: Document what the design cannot enforce

Some things cannot be expressed in a C header at all. These must be documented as comments:

```c
// adder.h

// Creates a new Adder with the given initial value.
// The caller must call adder_free() exactly once when done.
// Returns NULL on allocation failure.
Adder *adder_new(int initial);

// Frees an Adder created by adder_new().
// Passing NULL is safe and does nothing.
// Do not call this more than once on the same pointer.
void adder_free(Adder *adder);

// Adds value to the adder's running total and returns the new total.
// adder must not be NULL.
int adder_add(Adder *adder, int value);

// Returns the current total without modifying it.
// adder must not be NULL.
int adder_get(const Adder *adder);
```

Things worth documenting:

- **Who is responsible for freeing** — always make this explicit
- **Whether NULL is a valid input** — and what happens if it is passed
- **Thread safety** — Rust structs are `Send`/`Sync` or not; C has no equivalent concept
- **How long a returned pointer is valid** — only relevant if you return a pointer that borrows from the struct rather than an owned value (see below)

---

## A note on borrowed pointers

Sometimes a function returns a pointer into the internals of a struct rather than a fresh allocation. This is the trickiest case because the returned pointer's validity depends on the owning struct still being alive:

```c
// Returns a pointer into adder's internal buffer.
// Valid only until adder_free() is called, or until any function
// that takes a non-const Adder* is called.
const int *adder_data(const Adder *adder);
```

If possible, avoid this — return a copy instead. If performance requires it, document the lifetime constraint clearly. There is no way to enforce it in C; the header comment is the only contract.

---

## Summary

| Concern | How to handle it |
|---|---|
| Ownership of heap data | `_new` returns a raw pointer; `_free` calls `Box::from_raw` and drops |
| Mutability | `const Foo *` for read-only, `Foo *` for mutable |
| Lifetimes of owned values | Covered by the `_free` contract |
| Lifetimes of borrowed pointers | Document in the header comment |
| Null safety | Document whether NULL is accepted; check in the Rust wrapper |
| Error handling | Return an error code or use an out-pointer; document in the header |

The opaque pointer + explicit free pattern is used everywhere real Rust libraries expose a C API. The design makes ownership visible in the function signatures themselves. The header comments handle the rest.

---

## Further reading

- [COMPLEX_TYPES_CPP.md](COMPLEX_TYPES_CPP.md) — how this pattern changes when the consumer is C++ (RAII wrappers, `unique_ptr`, `extern "C"`, exception boundaries)
