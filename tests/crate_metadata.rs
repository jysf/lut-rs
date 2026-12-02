//! Guards the package metadata that DEC-001 and DEC-002 promise.

#[test]
fn license_is_dual() {
    assert_eq!(env!("CARGO_PKG_LICENSE"), "MIT OR Apache-2.0");
}

#[test]
fn msrv_is_1_90() {
    assert_eq!(env!("CARGO_PKG_RUST_VERSION"), "1.90");
}
