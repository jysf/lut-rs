//! Link-order pinning for the bench binaries (PATCH-001).
//!
//! The parse binary holds no evaluation code, but the library's functions still reach the linker
//! in an order that depends on how the compiler split the library into object files, and that
//! split changes when evaluation code changes. On Linux the binaries are linked with GNU ld and
//! `--sort-section=name`, so the surviving functions are placed in name order: identical functions
//! land at identical addresses whatever changed elsewhere in the library. Other hosts link as
//! before; the gate runs on Linux.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        // The last `-fuse-ld` wins, so this replaces the default linker for these binaries only.
        println!("cargo:rustc-link-arg-bins=-fuse-ld=bfd");
        println!("cargo:rustc-link-arg-bins=-Wl,--sort-section=name");
    }
}
