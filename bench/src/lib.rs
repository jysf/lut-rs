//! The workload of the benchmark harness, shared by its two binaries (PATCH-001).
//!
//! `lut-rs-bench` runs the six apply paths and decides the comparison; `lut-rs-bench-parse` runs
//! `parse_65` only. They are two binaries so that the linker's dead-code removal leaves all
//! evaluation code out of the parse binary: a change to evaluation code then cannot move the
//! parser, or the standard library's `f32` parsing it calls, to another address.

pub mod workload;
