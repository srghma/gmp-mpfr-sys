# GMP Compatibility Aliases

This library provides a set of aliases in the `gmp` module to facilitate compatibility with codebases that expect the standard GMP C-style naming conventions (such as those using the `__gmpz_` prefix or `MpzT` type).

## Implementation Details

The aliases are primarily implemented using Rust's `pub use` syntax or `pub type` for types. They are located at the end of `src/gmp.rs`.

### Type Aliases

- **`MpzT`**: A type alias for `mpz_t`.
  ```rust
  pub type MpzT = mpz_t;
  ```

### Function Aliases

Most function aliases map the `__gmpz_` prefix to the corresponding `mpz_` function implemented in this crate.

#### Example: `__gmpz_size`
In standard GMP, `mpz_size` is often a macro that accesses the internal fields of the `mpz_t` struct. In `gmp-mpfr-sys`, it is implemented as a Rust function:

```rust
pub const unsafe extern "C" fn mpz_size(op: mpz_srcptr) -> usize {
    unsafe { (*op).size }.unsigned_abs() as usize
}
```

The compatibility alias is then provided as:
```rust
pub use mpz_size as __gmpz_size;
```

This allows users to call `gmp::__gmpz_size(ptr)` exactly as they would in a C/C++ environment.

#### Other Aliases
- **`mpz_sgn_impl`**: An alias for `mpz_sgn`.
- **`__gmpz_init`**, **`__gmpz_add`**, etc.: Aliases for their respective `mpz_*` functions.

## Usage

To use these aliases in your project, you can import them from the `gmp` module:

```rust
use gmp_mpfr_sys::gmp::{self, MpzT, __gmpz_add, __gmpz_size};

unsafe {
    // ... initialize variables ...
    __gmpz_add(&mut res, &a, &b);
    let size = __gmpz_size(&res);
}
```
