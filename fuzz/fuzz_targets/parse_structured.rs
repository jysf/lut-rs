//! Fuzz target: `parse` on structure-aware generated files, under every property of `check`
//! (SPEC-010). The input bytes are the generator's choices, not the file.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs_fuzz::check::check;
use lut_rs_fuzz::generate::generate;
use std::sync::OnceLock;

/// The gate's test-only hook (`ci/gates-selftest.sh`), read once from
/// `LUT_RS_FUZZ_FAULT`: `panic` panics, `alloc` allocates and keeps 2 MiB, anything else
/// does nothing. It exists only in the targets; `check` and `generate` never read the
/// environment.
fn fault() {
    static FAULT: OnceLock<String> = OnceLock::new();
    match FAULT
        .get_or_init(|| std::env::var("LUT_RS_FUZZ_FAULT").unwrap_or_default())
        .as_str()
    {
        "panic" => panic!("LUT_RS_FUZZ_FAULT=panic"),
        "alloc" => {
            // Kept (leaked), so the allocation is not optimised away.
            let kept: &'static mut [u8] = Vec::<u8>::with_capacity(2 * 1024 * 1024).leak();
            std::hint::black_box(kept);
        }
        _ => {}
    }
}

fuzz_target!(|data: &[u8]| {
    fault();
    check(&generate(data));
});
