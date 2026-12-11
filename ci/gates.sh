#!/bin/sh
# One definition per CI gate (DEC-012). The workflow jobs, the `just` recipes and
# ci/gates-selftest.sh all call this script, so a gate cannot drift from its proof.
#
#   ci/gates.sh <gate>      gates: fmt clippy test msrv nostd wasm-build wasm-test
#                                  deny zero-deps, or `all`; and `fuzz`, which is not
#                                  part of `all` because it takes 40 minutes
#
# Environment:
#   MSRV_TOOLCHAIN   toolchain the `msrv` gate runs on (default 1.90.0); the gate
#                    still insists the compiler reports exactly rustc 1.90.0.
#   FUZZ_TOOLCHAIN   toolchain the `fuzz` gate runs on (default nightly-2026-07-11, DEC-014).
#   FUZZ_SECONDS     seconds each fuzz target runs (default 600, DEC-010).
#   FUZZ_TARGETS     the fuzz targets to run (default: parse parse_structured parse_write_parse eval
#                    apply); the gate self-test narrows it to show one target red.
#   LUT_RS_SINGLE_ALLOC_LIMIT  bytes for memory_bound's single-allocation ceiling; unset, the
#                    gate derives it from FUZZ_MALLOC_LIMIT_MB (the gate self-test sets it lower).
#
# The other gates use the `cargo` found on PATH (rust-toolchain.toml selects stable
# when that is the rustup proxy). Each gate prints what it runs and exits non-zero
# on failure. POSIX sh; command output is captured before it is inspected.

set -eu

cd "$(dirname "$0")/.."

GATES="fmt clippy test msrv nostd wasm-build wasm-test deny zero-deps"

# libFuzzer's -malloc_limit_mb for every fuzz target (DEC-014), and, in bytes, memory_bound's
# single-allocation ceiling: one number, so the two cannot drift apart (SPEC-013).
FUZZ_MALLOC_LIMIT_MB=2

run() {
    printf '+ %s\n' "$*"
    "$@"
}

gate_msrv() {
    toolchain=${MSRV_TOOLCHAIN:-1.90.0}
    # Put the toolchain's own bin first. Where Homebrew's rustc precedes the rustup
    # proxies, `cargo +<toolchain>` and `rustup run` pick the wrong compiler.
    if command -v rustup >/dev/null 2>&1; then
        rustc_path=$(rustup which --toolchain "$toolchain" rustc)
        # PATH is already exported by the caller's environment, so this assignment
        # reaches cargo and the rustc it spawns (shown by the msrv red cases).
        PATH=$(dirname "$rustc_path"):$PATH
    fi
    version=$(rustc --version)
    printf 'rustc: %s\n' "$version"
    case $version in
        "rustc 1.90.0 "*) ;;
        *)
            printf 'msrv: expected rustc 1.90.0, got: %s\n' "$version" >&2
            return 1
            ;;
    esac
    run cargo build --locked
    run cargo test --locked
}

gate_zero_deps() {
    # All features and all targets, so an optional or target-specific dependency
    # cannot hide from the check.
    printf '+ cargo tree --locked --all-features --target all -e normal --prefix none\n'
    tree=$(cargo tree --locked --all-features --target all -e normal --prefix none)
    printf '%s\n' "$tree"
    lines=$(printf '%s\n' "$tree" | wc -l)
    case $tree in
        "lut-rs "*) ;;
        *)
            printf 'zero-deps: first line is not the lut-rs package\n' >&2
            return 1
            ;;
    esac
    if [ "$lines" -ne 1 ]; then
        printf 'zero-deps: expected exactly one line (lut-rs), got %s\n' "$lines" >&2
        return 1
    fi
}

gate_wasm_test() {
    CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
    export CARGO_TARGET_WASM32_WASIP1_RUNNER
    printf 'runner: wasmtime %s\n' "$(wasmtime --version)"
    run cargo test --locked --target wasm32-wasip1
    # The apply digests also cover optimised wasm code (SPEC-019, SPEC-020).
    run cargo test --locked --release --target wasm32-wasip1 --test apply_f32 --test apply_int
}

# The fuzz targets (DEC-010, DEC-014): `parse`, `parse_structured`, `parse_write_parse` (SPEC-011),
# `eval` (SPEC-016) and `apply` (SPEC-020). Each runs for FUZZ_SECONDS under the limits
# DEC-014 records, seeded from the tier-1 corpus, then the memory bound is measured, and last
# fuzz/Cargo.lock must be byte-identical to what it was before the gate ran.
# The names and bytes of the read-only seed corpus, as one checksum line.
tier1_checksum() {
    (cd tests/corpus/tier1 && ls && cat ./*) | cksum
}

# Fails when this script gives libFuzzer's malloc limit any value but $FUZZ_MALLOC_LIMIT_MB, so a
# second hard-coded limit cannot bypass the one number (SPEC-014). Every occurrence of the flag
# on a non-comment line must be followed by that variable, whatever digits a bypass would use.
# The flag name is spelled in two pieces here so this function does not match itself.
check_one_malloc_limit() {
    flag='-malloc_limit''_mb='
    bad=$(awk -v flag="$flag" '
        /^[ \t]*#/ { next }
        {
            rest = $0
            while ((at = index(rest, flag)) > 0) {
                rest = substr(rest, at + length(flag))
                if (index(rest, "$FUZZ_MALLOC_LIMIT_MB") != 1 && index(rest, "${FUZZ_MALLOC_LIMIT_MB}") != 1) {
                    print NR
                    break
                }
            }
        }' ci/gates.sh)
    if [ -n "$bad" ]; then
        for n in $bad; do
            printf 'fuzz: ci/gates.sh hard-codes %s on line %s instead of $FUZZ_MALLOC_LIMIT_MB\n' "$flag" "$n" >&2
        done
        return 1
    fi
}

gate_fuzz() {
    check_one_malloc_limit
    toolchain=${FUZZ_TOOLCHAIN:-nightly-2026-07-11}
    seconds=${FUZZ_SECONDS:-600}
    # Taken first: a checksum taken after the run could only ever equal itself.
    lock_before=$(cksum <fuzz/Cargo.lock)
    corpus_before=$(tier1_checksum)
    version=$(cargo "+$toolchain" fuzz --version)
    printf 'cargo-fuzz: %s\n' "$version"
    case $version in
        "cargo-fuzz 0.13.2") ;;
        *)
            printf 'fuzz: expected cargo-fuzz 0.13.2, got: %s\n' "$version" >&2
            return 1
            ;;
    esac
    # FUZZ_TARGETS narrows the list (the gate self-test uses it to reach one target).
    for target in ${FUZZ_TARGETS:-parse parse_structured parse_write_parse eval apply}; do
        # The first corpus directory is where libFuzzer writes new inputs; the tier-1
        # corpus after it is read-only seed material.
        mkdir -p "fuzz/corpus/$target"
        run cargo "+$toolchain" fuzz run "$target" "fuzz/corpus/$target" tests/corpus/tier1 -- \
            "-max_total_time=$seconds" -max_len=65536 "-malloc_limit_mb=$FUZZ_MALLOC_LIMIT_MB" -rss_limit_mb=2048 \
            -print_final_stats=1
    done
    # The ceiling in bytes, unless the caller set one (the gate self-test's `fuzz-single-alloc`).
    single_alloc_limit=${LUT_RS_SINGLE_ALLOC_LIMIT:-$((FUZZ_MALLOC_LIMIT_MB * 1048576))}
    run env "LUT_RS_SINGLE_ALLOC_LIMIT=$single_alloc_limit" cargo "+$toolchain" run --manifest-path fuzz/Cargo.toml --release --bin memory_bound
    lock_after=$(cksum <fuzz/Cargo.lock)
    if [ "$lock_before" != "$lock_after" ]; then
        printf 'fuzz: fuzz/Cargo.lock changed during the gate\n' >&2
        return 1
    fi
    # libFuzzer writes new inputs to the first corpus directory only; if the seed corpus
    # changed, the directories were given in the wrong order.
    if [ "$corpus_before" != "$(tier1_checksum)" ]; then
        printf 'fuzz: tests/corpus/tier1 changed during the gate\n' >&2
        return 1
    fi
}

run_gate() {
    case $1 in
        fmt) run cargo fmt --check ;;
        clippy) run cargo clippy --locked --all-targets -- -D warnings ;;
        test)
            run cargo test --locked
            run cargo test --locked --no-default-features
            run cargo test --locked --features std
            # The evaluation and apply digests also cover optimised code (SPEC-016, SPEC-018, SPEC-019, SPEC-020).
            # The exhaustive binary16 test (SPEC-022) is ignored in debug, so it runs here, on every runner.
            run cargo test --locked --release --lib
            run cargo test --locked --release --test eval_1d --test eval_3d --test eval_tetra --test apply_f32 --test apply_int
            ;;
        msrv) gate_msrv ;;
        nostd) run cargo check --locked --no-default-features --target thumbv7m-none-eabi ;;
        wasm-build) run cargo build --locked --target wasm32-unknown-unknown --release ;;
        wasm-test) gate_wasm_test ;;
        deny) run cargo deny check licenses bans sources ;;
        zero-deps) gate_zero_deps ;;
        fuzz) gate_fuzz ;;
        *)
            printf 'usage: ci/gates.sh <%s|all|fuzz>\n' "$(printf '%s' "$GATES" | tr ' ' '|')" >&2
            return 2
            ;;
    esac
}

if [ $# -ne 1 ]; then
    run_gate usage
    exit 2
fi

if [ "$1" = all ]; then
    for gate in $GATES; do
        printf '== %s ==\n' "$gate"
        # A subshell, so the msrv gate's PATH change does not leak into later gates.
        (run_gate "$gate")
    done
else
    run_gate "$1"
fi
