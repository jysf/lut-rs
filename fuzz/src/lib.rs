//! Shared code of the `lut-rs` fuzz targets (SPEC-010, DEC-014): the property check and the
//! structure-aware generator. The same two files are compiled into the main crate's tests by
//! path (`tests/properties.rs`), so what the fuzzer asserts is what `cargo test` runs.

pub mod check;
pub mod generate;
