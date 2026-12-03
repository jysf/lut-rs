//! A small, pure-Rust library for `.cube` colour lookup tables.
//!
//! Status: the validated table types ([`Domain`], [`Lut1d`], [`Lut3d`]) and their
//! construction errors exist. Reading, writing, evaluating and applying 1D and 3D LUTs
//! arrive in later changes.
//!
//! Design constraints that already hold:
//!
//! - **Zero dependencies.** `[dependencies]` is empty and stays that way.
//! - **`no_std + alloc`.** The crate uses `core` and `alloc`; the optional `std`
//!   feature only adds `extern crate std` for I/O helpers.
//! - **No `unsafe`, no panics.** `unsafe` is forbidden crate-wide and the panicking
//!   constructs (`unwrap`, `expect`, indexing, `panic!`, unchecked arithmetic) are
//!   denied by lint in library code.
//! - **Numeric contract pending.** The exact numeric behaviour (bit-identical results
//!   across platforms) is documented and tested as the evaluation code lands.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

mod error;
mod model;

pub use error::{DomainError, SizeError, TableError};
pub use model::{Domain, Lut1d, Lut3d};
