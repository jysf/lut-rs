#!/bin/sh
# Shows every CI gate red (DEC-009, DEC-012).
#
# For each case: copy the repository (without .git, target/ or .claude/) to a
# temporary directory, run the gate on the untouched copy (the control, which must
# pass), apply one deliberate violation, and run the gate again (which must fail,
# and for the stated reason). A case whose tool or target is missing prints
# "SKIP <case>" unless REQUIRE_ALL=1, in which case it counts as a failure.
#
# POSIX sh: no bashisms, and command output is captured to files before it is
# inspected rather than piped.

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
REQUIRE_ALL=${REQUIRE_ALL:-}
WORK=$(mktemp -d "${TMPDIR:-/tmp}/lut-rs-selftest.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
trap 'exit 1' INT TERM HUP

VIOLATION_ENV=
# Set to a non-empty value to skip the per-case control, when a control case has already
# shown the gate green on the unmodified copy (the fuzz cases, which are slow).
SKIP_CONTROL=
casen=0
passed=0
failed=0
skipped=0

# Print the reason a gate cannot run here, or nothing when it can.
missing_prereq() {
    case $1 in
        msrv)
            if command -v rustup >/dev/null 2>&1 &&
                rustup which --toolchain "${MSRV_TOOLCHAIN:-1.90.0}" rustc >/dev/null 2>&1; then
                return 0
            fi
            echo "toolchain ${MSRV_TOOLCHAIN:-1.90.0} not installed"
            ;;
        nostd) need_target thumbv7m-none-eabi ;;
        wasm-build) need_target wasm32-unknown-unknown ;;
        wasm-test)
            need_target wasm32-wasip1
            command -v wasmtime >/dev/null 2>&1 || echo "wasmtime not installed"
            ;;
        deny) cargo deny --version >/dev/null 2>&1 || echo "cargo-deny not installed" ;;
        fuzz)
            if ! command -v rustup >/dev/null 2>&1 ||
                ! rustup which --toolchain "${FUZZ_TOOLCHAIN:-nightly-2026-07-11}" rustc >/dev/null 2>&1; then
                echo "toolchain ${FUZZ_TOOLCHAIN:-nightly-2026-07-11} not installed"
            elif ! cargo "+${FUZZ_TOOLCHAIN:-nightly-2026-07-11}" fuzz --version >/dev/null 2>&1; then
                echo "cargo-fuzz not installed"
            fi
            ;;
        *) return 0 ;;
    esac
}

need_target() {
    libdir=$(cd "$ROOT" && rustc --print target-libdir --target "$1" 2>/dev/null) || libdir=
    if [ -z "$libdir" ] || [ ! -d "$libdir" ]; then
        echo "target $1 not installed"
    fi
}

fresh_copy() {
    mkdir "$WORK/$1"
    # Two steps through a file, so a failing first tar fails the case under set -e
    # (in a pipeline only the last command's status counts).
    (cd "$ROOT" && tar -cf "$WORK/$1.tar" --exclude=.git --exclude=target --exclude=.claude .)
    (cd "$WORK/$1" && tar -xf "$WORK/$1.tar")
}

# run_case <id> <gate> <expected-failure-pattern> <setup-function>
run_case() {
    id=$1
    gate=$2
    pattern=$3
    setup=$4

    reason=$(missing_prereq "$gate")
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $id: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $id ($reason)"
            skipped=$((skipped + 1))
        fi
        return 0
    fi

    # A neutral directory name: the case id (and so the gate name) must not appear
    # in any path an error message echoes, or a pattern could match the path.
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen

    if [ -z "$SKIP_CONTROL" ] && ! (cd "$dir" && sh ci/gates.sh "$gate") >"$dir.control.log" 2>&1; then
        echo "FAIL $id: control did not pass on the unmodified copy"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi

    if ! (cd "$dir" && "$setup"); then
        echo "FAIL $id: could not apply the violation"
        failed=$((failed + 1))
        return 0
    fi

    # shellcheck disable=SC2086 # VIOLATION_ENV is NAME=value words, or empty
    if (cd "$dir" && env $VIOLATION_ENV sh ci/gates.sh "$gate") >"$dir.violation.log" 2>&1; then
        echo "FAIL $id: gate '$gate' passed on the violation"
        failed=$((failed + 1))
        return 0
    fi
    if ! grep -Eqi "$pattern" "$dir.violation.log"; then
        echo "FAIL $id: gate '$gate' failed, but not for the expected reason ($pattern)"
        sed -n '1,40p' "$dir.violation.log"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

# run_control <id> <gate> [<pattern>]: the gate passes on an unmodified copy, and its log
# matches the extended regular expression <pattern> (the flags a run must have used).
run_control() {
    id=$1
    gate=$2
    pattern=${3:-}

    reason=$(missing_prereq "$gate")
    if [ -n "$reason" ]; then
        if [ -n "$REQUIRE_ALL" ]; then
            echo "FAIL $id: $reason (REQUIRE_ALL=1)"
            failed=$((failed + 1))
        else
            echo "SKIP $id ($reason)"
            skipped=$((skipped + 1))
        fi
        return 0
    fi

    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    if (cd "$dir" && sh ci/gates.sh "$gate") >"$dir.control.log" 2>&1; then
        if [ -n "$pattern" ] && ! grep -Eq -- "$pattern" "$dir.control.log"; then
            echo "FAIL $id: the log does not match ($pattern)"
            failed=$((failed + 1))
            return 0
        fi
        echo "PASS $id"
        passed=$((passed + 1))
    else
        echo "FAIL $id: gate '$gate' did not pass on the unmodified copy"
        sed -n '1,40p' "$dir.control.log"
        failed=$((failed + 1))
    fi
}

append_lib() {
    printf '\n%s\n' "$1" >>src/lib.rs
}

# Replace the whole line of Cargo.toml that starts with $1 by $2.
set_manifest_line() {
    sed "s/^$1.*/$2/" Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
}

v_lint_unsafe() { append_lib 'pub fn f() { unsafe { core::hint::unreachable_unchecked() } }'; }
v_lint_unwrap() { append_lib 'pub fn f(x: Option<u32>) -> u32 { x.unwrap() }'; }
v_lint_expect() { append_lib 'pub fn f(x: Option<u32>) -> u32 { x.expect("e") }'; }
v_lint_indexing() { append_lib 'pub fn f(x: &[u32]) -> u32 { x[0] }'; }
v_lint_panic() { append_lib 'pub fn f() { panic!("p") }'; }
v_lint_cast() { append_lib 'pub fn f(x: u32) -> u8 { x as u8 }'; }
v_lint_arithmetic() { append_lib 'pub fn f(a: u32, b: u32) -> u32 { a + b }'; }
v_format() { append_lib 'pub fn  f( )   ->u32{let x=1;x}'; }

# A tiny path crate inside the copy, then a lockfile refresh so the gate fails on the
# dependency itself and not on a stale lock (the gates pass --locked).
add_tiny_crate() {
    mkdir tiny
    printf '[package]\nname = "tiny"\nversion = "0.0.0"\nedition = "2024"\n' >tiny/Cargo.toml
    mkdir tiny/src
    : >tiny/src/lib.rs
}

refresh_lock() {
    cargo generate-lockfile --offline >/dev/null 2>&1
}

v_zero_deps() {
    add_tiny_crate
    awk '{ print } /^\[dependencies\]$/ { print "tiny = { path = \"tiny\" }" }' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    refresh_lock
}

# Only reachable behind a feature: `cargo tree` needs --all-features to see it.
v_zero_deps_optional() {
    add_tiny_crate
    awk '{ print } /^\[dependencies\]$/ { print "tiny = { path = \"tiny\", optional = true }" }' Cargo.toml >Cargo.toml.new
    mv Cargo.toml.new Cargo.toml
    refresh_lock
}

# Only reachable on one target: `cargo tree` needs --target all to see it.
v_zero_deps_target() {
    add_tiny_crate
    printf '\n[target.%s.dependencies]\ntiny = { path = "tiny" }\n' "'cfg(target_arch = \"wasm32\")'" >>Cargo.toml
    refresh_lock
}

v_licence() { set_manifest_line 'license = ' 'license = "GPL-3.0-only"'; }
v_msrv() { set_manifest_line 'rust-version = ' 'rust-version = "1.99"'; }
# Accepted on the host, rejected on a bare-metal target (E0463): only the
# --target flag lets the gate tell the difference.
v_nostd() { append_lib 'extern crate std;'; }
# Pinned to the browser target: wasm32-wasip1 has target_os = "wasi" and must not fail it.
v_wasm_build() { append_lib '#[cfg(all(target_arch = "wasm32", target_os = "unknown"))] compile_error!("x");'; }

# A failing test: only a gate that really runs the tests can fail on it.
v_failing_test() {
    printf '#[test]\nfn deliberately_failing() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure.rs
}

# The same, but only compiled with the std feature, so only the gate's
# `--features std` run can fail on it.
v_failing_test_std() {
    printf '#[cfg(feature = "std")]\n#[test]\nfn deliberately_failing_with_std() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure_std.rs
}

# The mirror image: compiled only without the std feature, so only the gate's default
# and `--no-default-features` runs can fail on it.
v_failing_test_nostd() {
    printf '#[cfg(not(feature = "std"))]\n#[test]\nfn deliberately_failing_without_std() {\n    assert_eq!(1, 2);\n}\n' >tests/deliberate_failure_nostd.rs
}

# The pinned hardware digest of the exhaustive binary16 test (SPEC-022) is wrong by one bit. The
# debug runs skip that test, so only the release library run of the `test` gate can fail on it.
v_f16_digest() {
    sed 's/0xE063_384D_A55E_2325/0xE063_384D_A55E_2326/' src/gpu.rs >src/gpu.rs.new
    mv src/gpu.rs.new src/gpu.rs
    grep -q '0xE063_384D_A55E_2326' src/gpu.rs
}

# An arithmetic lint (denied; a helper fn, because #[test] fns themselves are exempt)
# that lives only in an integration-test target: it is linted only under `clippy --all-targets`.
v_lint_tests_target() {
    printf 'fn sum(a: u32, b: u32) -> u32 {\n    a + b\n}\n\n#[test]\nfn uses_sum() {\n    assert_eq!(sum(1, 1), 2);\n}\n' >tests/deliberate_lint.rs
}

v_wasm_test() {
    sed 's/0x3E99_999A/0x3E99_9999/' tests/platform_canary.rs >tests/platform_canary.rs.new
    mv tests/platform_canary.rs.new tests/platform_canary.rs
}

# A new dependency edge in the fuzz crate: cargo rewrites fuzz/Cargo.lock during the run, and
# only a checksum taken before the run sees it.
v_fuzz_lock() {
    awk '{ print } /^lut-rs = / { print "cfg-if = \"=1.0.5\"" }' fuzz/Cargo.toml >fuzz/Cargo.toml.new
    mv fuzz/Cargo.toml.new fuzz/Cargo.toml
}

# The corpus directories in the wrong order: libFuzzer would write new inputs into the
# read-only seed corpus.
v_fuzz_corpus_order() {
    sed 's|"fuzz/corpus/$target" tests/corpus/tier1 --|tests/corpus/tier1 "fuzz/corpus/$target" --|' ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
}

# The gate stops handing memory_bound its ceiling: memory_bound has no default of its own, so it
# must refuse to run (exit 2) rather than measure against a number the gate does not control.
v_fuzz_no_ceiling() {
    sed 's|run env "LUT_RS_SINGLE_ALLOC_LIMIT=$single_alloc_limit" cargo|run env -u LUT_RS_SINGLE_ALLOC_LIMIT cargo|' ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
    grep -q 'env -u LUT_RS_SINGLE_ALLOC_LIMIT cargo' ci/gates.sh
}

# A second, hard-coded -malloc_limit_mb in the fuzz command (SPEC-014): the gate must fail on the
# line, whatever number the bypass uses. $1 is the number.
add_second_limit() {
    sed "s/ -rss_limit_mb=2048 \\\\$/ -malloc_limit_mb=$1 -rss_limit_mb=2048 \\\\/" ci/gates.sh >ci/gates.sh.new
    mv ci/gates.sh.new ci/gates.sh
    grep -q -- "-malloc_limit_mb=$1 -rss_limit_mb=2048" ci/gates.sh
}
v_fuzz_limit_literal() { add_second_limit 2; }
v_fuzz_limit_literal_other() { add_second_limit 64; }

# No source change: the violation is the environment (see VIOLATION_ENV below).
v_none() { :; }

run_case lint-unsafe clippy 'unsafe.code' v_lint_unsafe
run_case lint-unwrap clippy 'unwrap.used' v_lint_unwrap
run_case lint-expect clippy 'expect.used' v_lint_expect
run_case lint-indexing clippy 'indexing.slicing' v_lint_indexing
run_case lint-panic clippy 'clippy::panic' v_lint_panic
run_case lint-arithmetic clippy 'arithmetic.side.effects' v_lint_arithmetic
# A warn-level lint only fails because of -D warnings.
run_case lint-cast clippy 'cast.possible.truncation' v_lint_cast
run_case lint-tests-target clippy 'arithmetic.side.effects' v_lint_tests_target
run_case format fmt 'Diff in' v_format
run_case test-fails test 'deliberately_failing' v_failing_test
run_case test-fails-std test 'deliberately_failing_with_std' v_failing_test_std
run_case test-fails-nostd test 'deliberately_failing_without_std' v_failing_test_nostd
# The `... FAILED` suffix matters: the debug runs print `f16_exhaustive ... ignored`.
run_case test-f16-exhaustive test 'f16_exhaustive \.\.\. FAILED' v_f16_digest
run_case zero-deps zero-deps 'expected exactly one line' v_zero_deps
run_case zero-deps-optional zero-deps 'expected exactly one line' v_zero_deps_optional
run_case zero-deps-target zero-deps 'expected exactly one line' v_zero_deps_target
run_case licence deny 'GPL-3.0' v_licence
run_case msrv msrv '1\.99' v_msrv
run_case nostd nostd 'E0463' v_nostd
run_case wasm-build wasm-build 'error: x' v_wasm_build
run_case wasm-test wasm-test 'failed to run main module' v_wasm_test

# The gate pins its own compiler and asserts it is exactly 1.90.0; pointing it at
# another toolchain must fail it. The control runs without the override.
VIOLATION_ENV='MSRV_TOOLCHAIN=stable'
run_case msrv-wrong-compiler msrv 'expected rustc 1\.90\.0' v_none
VIOLATION_ENV=

# The fuzz gate (DEC-014): a control, then three red cases, each run for 10 seconds per
# target. The control runs once; the red cases skip their own. The gate runs the fuzz
# targets under libFuzzer, so each red case fails for libFuzzer's own reason: a panic is a
# `deadly signal`, a 4 MiB allocation under -malloc_limit_mb=2 is an `out-of-memory`, and a
# memory ratio of 1 is a breach reported by the memory_bound bin.
FUZZ_SECONDS=10
export FUZZ_SECONDS
# The control also shows the flags the gate ran with: the time per target, and DEC-014's limits.
run_control fuzz-control fuzz \
    'fuzz run parse fuzz/corpus/parse tests/corpus/tier1 -- -max_total_time=10 -max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048'
SKIP_CONTROL=1
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=panic'
run_case fuzz-panic fuzz 'deadly signal' v_none
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=alloc'
run_case fuzz-alloc fuzz 'out-of-memory \(malloc\(4194304\)' v_none
# The writer's target (SPEC-011): the hook changes one byte of the written text before it is
# read back, so W1 must fire. The other two targets ignore this value and run clean first.
VIOLATION_ENV='LUT_RS_FUZZ_FAULT=write'
run_case fuzz-write fuzz 'write property failed: W1' v_none
# The apply target (SPEC-020), run alone: the same two hooks as every target, and `apply`, which
# flips one bit of a `u16` output, so the target's own property (equal to apply_f32 then quantise)
# must fire. fuzz-control above runs the target clean.
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=panic'
run_case fuzz-apply-panic fuzz 'deadly signal' v_none
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=alloc'
run_case fuzz-apply-alloc fuzz 'out-of-memory \(malloc\(4194304\)' v_none
VIOLATION_ENV='FUZZ_TARGETS=apply LUT_RS_FUZZ_FAULT=apply'
run_case fuzz-apply-property fuzz 'apply property failed' v_none
VIOLATION_ENV='LUT_RS_MEMORY_RATIO=1'
run_case fuzz-memory fuzz 'memory_bound: BREACH' v_none
# A single-allocation ceiling below the 1.5 MiB the max_len worst case needs.
VIOLATION_ENV='LUT_RS_SINGLE_ALLOC_LIMIT=1000000'
run_case fuzz-single-alloc fuzz 'single allocation of [0-9]+ bytes reaches the ceiling' v_none
VIOLATION_ENV=
# More reds for the gate's own guards (not DEC-014's three): a lock file that changes
# during the run, a seed corpus that is written to, and a ceiling the gate does not pass.
run_case fuzz-lock fuzz 'fuzz/Cargo.lock changed during the gate' v_fuzz_lock
run_case fuzz-corpus-order fuzz 'tests/corpus/tier1 changed during the gate' v_fuzz_corpus_order
# SPEC-013: the ceiling comes from the gate's one number; memory_bound has no default (exit 2).
run_case fuzz-ceiling-unset fuzz 'LUT_RS_SINGLE_ALLOC_LIMIT is not set' v_fuzz_no_ceiling
# SPEC-014: a second hard-coded -malloc_limit_mb fails the gate, naming its line; the control is
# the unmodified script (fuzz-control above). The second number is not `2`, so a check that only
# looks for `=2` is red too.
run_case fuzz-limit-literal fuzz 'ci/gates.sh hard-codes -malloc_limit_mb= on line [0-9]+ instead of' v_fuzz_limit_literal
run_case fuzz-limit-literal-other fuzz 'ci/gates.sh hard-codes -malloc_limit_mb= on line [0-9]+ instead of' v_fuzz_limit_literal_other
SKIP_CONTROL=

# The bench gate (SPEC-023, DEC-010) compares the checkout with a base commit, so these cases run in
# a git repository: the copy is committed untouched as commit A, the violation is committed as B on
# top of A, and the gate runs on B with BENCH_BASE=A. The control commits nothing as B (an empty
# commit) and must pass. The violation is its own commit so a gate that builds the base from the head
# tree, or from HEAD instead of BENCH_BASE, sees no difference and passes: the case shows that red.
# Neither case needs the network or the container: they run on the host and in CI.

# Every apply path is slower in the report and parse_65, which the violation does not touch, is not.
check_bench_slowdown() {
    for path in tetrahedral_u16_rgb tetrahedral_u8_rgb tetrahedral_f32_rgb \
        trilinear_u16_rgb trilinear_u8_rgb trilinear_f32_rgb; do
        if ! grep -Eq "^$path .*FAIL slower" "$1"; then
            echo "no 'FAIL slower' row for $path"
            return 1
        fi
    done
    if grep -Eq '^parse_65 .*FAIL' "$1"; then
        echo 'parse_65 failed, and the violation does not touch it'
        return 1
    fi
    grep -Fq 'bench: FAIL (6 paths)' "$1"
}

# Output changed for the two u16 apply paths and for no other path.
check_bench_bit_moved() {
    for path in tetrahedral_u16_rgb trilinear_u16_rgb; do
        if ! grep -Eq "^$path .*FAIL output changed" "$1"; then
            echo "no 'FAIL output changed' row for $path"
            return 1
        fi
    done
    grep -Fq 'bench: FAIL (2 paths)' "$1"
}

# The bench crate's own pinned tests fail while the comparison passes: both sides run the head's
# bench sources, so a wrong workload moves the same bits on both and only the unit tests see it.
# The gate must still fail, after the comparison, and say why (SPEC-023 verify, punch-list item 1).
check_bench_check_fails() {
    if ! grep -Fq 'test workload::tests::workload_outputs_pinned ... FAILED' "$1"; then
        echo 'the pinned-output unit test did not fail'
        return 1
    fi
    if ! grep -Fq 'bench: PASS' "$1"; then
        echo 'the comparison did not pass, so the check-failure path was not reached'
        return 1
    fi
    grep -Fq "bench: the comparison passed, but the bench crate's own checks failed" "$1"
}

# Each pixel goes through apply_pixel twice, the first time on a copy whose result is passed
# through black_box and discarded: the work doubles and no output bit moves.
v_bench_slowdown() {
    awk '
        /self\.apply_pixel\(chunk, bgr, / {
            twice = $0
            sub(/chunk,/, "first.as_mut_slice(),", twice)
            print "                    let mut first = [chunk[0], chunk[1], chunk[2]];"
            print twice
            print "                    core::hint::black_box(&first);"
        }
        { print }' src/apply.rs >src/apply.rs.new
    mv src/apply.rs.new src/apply.rs
    test "$(grep -c 'first.as_mut_slice()' src/apply.rs)" -eq 2
}

# Every u16 result code below 65535 is one higher: the speed is the same and the u16 output moves.
v_bench_bit_moved() {
    awk '
        /^        u16::try_from\(quantise\(y, 65535\.0\)\)\.unwrap_or\(u16::MAX\)$/ {
            print "        let code = u16::try_from(quantise(y, 65535.0)).unwrap_or(u16::MAX);"
            print "        if code < u16::MAX { code + 1 } else { code }"
            next
        }
        { print }' src/apply.rs >src/apply.rs.new
    mv src/apply.rs.new src/apply.rs
    grep -q 'if code < u16::MAX' src/apply.rs
}

# The workload applies with Layout::Rgba in place of Layout::Rgb: a wrong workload that the pinned
# output digests catch and the A/B comparison cannot (both sides run it).
v_bench_check_fails() {
    sed 's/^            Layout::Rgb,$/            Layout::Rgba,/' bench/src/workload.rs >bench/src/workload.rs.new
    mv bench/src/workload.rs.new bench/src/workload.rs
    grep -q '^            Layout::Rgba,$' bench/src/workload.rs
}

# run_bench_case <id> <setup-function> <check-function>
run_bench_case() {
    id=$1
    setup=$2
    check=$3
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    commit="git -c user.name=selftest -c user.email=selftest@invalid commit -q"

    if ! (cd "$dir" && git init -q && git add -A && $commit -m a) >"$dir.git.log" 2>&1; then
        echo "FAIL $id: could not commit the copy"
        sed -n '1,40p' "$dir.git.log"
        failed=$((failed + 1))
        return 0
    fi
    base=$(git -C "$dir" rev-parse HEAD)

    # The control: commit B is empty, so the two sides are the same code.
    if ! (cd "$dir" && $commit --allow-empty -m b && BENCH_BASE=$base sh ci/gates.sh bench) >"$dir.control.log" 2>&1; then
        echo "FAIL $id: control did not pass with an empty commit B"
        sed -n '1,60p' "$dir.control.log"
        failed=$((failed + 1))
        return 0
    fi

    # The control's ratios, so a CI log shows how steady the runner was (SPEC-023, STOP rule).
    echo "  $id control report:"
    grep -E '^(path|[a-z0-9_]+) +(unit|MP/s|MB/s) ' "$dir.control.log" | sed 's/^/    /'

    # The violation, as its own commit B on top of A.
    if ! (cd "$dir" && git reset -q --hard "$base" && "$setup" && git add -A && $commit -m b) >"$dir.git.log" 2>&1; then
        echo "FAIL $id: could not commit the violation"
        sed -n '1,40p' "$dir.git.log"
        failed=$((failed + 1))
        return 0
    fi
    if (cd "$dir" && BENCH_BASE=$base sh ci/gates.sh bench) >"$dir.violation.log" 2>&1; then
        echo "FAIL $id: gate 'bench' passed on the violation"
        failed=$((failed + 1))
        return 0
    fi
    if ! reason=$($check "$dir.violation.log"); then
        echo "FAIL $id: gate 'bench' failed, but not for the expected reason: $reason"
        sed -n '1,60p' "$dir.violation.log"
        failed=$((failed + 1))
        return 0
    fi
    echo "  $id violation report:"
    grep -E '^(path|[a-z0-9_]+) +(unit|MP/s|MB/s) |^bench: ' "$dir.violation.log" | sed 's/^/    /'
    echo "PASS $id"
    passed=$((passed + 1))
}

run_bench_case bench-slowdown v_bench_slowdown check_bench_slowdown
run_bench_case bench-bit-moved v_bench_bit_moved check_bench_bit_moved
run_bench_case bench-check-fails v_bench_check_fails check_bench_check_fails

# PATCH-001: the parse path lives in a binary of its own, so a change to evaluation code cannot move
# it. Both cases build the bench crate in a copy and read the binaries with `nm`; they run no gate.

# The binary that runs parse_65: the parse binary, or (before the split) the one binary.
parse_binary() {
    if [ -x "$1/bench/target/release/lut-rs-bench-parse" ]; then
        echo "$1/bench/target/release/lut-rs-bench-parse"
    else
        echo "$1/bench/target/release/lut-rs-bench"
    fi
}

# The symbols of the library's parser in <binary>, as `<address> <name>` lines in name order.
# The hashes in a mangled name (a crate hash, or the per-function hash of legacy mangling) are cut, so a
# name is the same in two builds of changed code.
parse_symbols() {
    nm "$1" | grep -E 'lut_rs5parse' | sed -E 's/^([0-9a-f]+) . /\1 /; s/17h[0-9a-f]{16}E$/E/; s/Cs[0-9A-Za-z]+_//g' | sort -k2
}

# Grows the evaluation code of the copy in the current directory: a long function that the
# interpolation calls first, with no effect on any result.
v_grow_eval() {
    awk '
        /^        let n = u32::from\(self.size\);$/ && !done {
            print "        let rgb = grow_eval(rgb);"
            done = 1
        }
        { print }
        END {
            print ""
            print "#[inline(never)]"
            print "fn grow_eval(rgb: [f32; 3]) -> [f32; 3] {"
            print "    let mut x = core::hint::black_box(rgb);"
            for (i = 0; i < 400; i++) {
                print "    x = [core::hint::black_box(x[0] * 1.0" i " + 0.5), x[1] - 0.25, x[2] + 0.125];"
            }
            print "    core::hint::black_box(x);"
            print "    rgb"
            print "}"
        }' src/model/lut3d.rs >src/model/lut3d.rs.new
    mv src/model/lut3d.rs.new src/model/lut3d.rs
    grep -q 'let rgb = grow_eval(rgb);' src/model/lut3d.rs
}

# Returns 1 (after a SKIP, or a FAIL under REQUIRE_ALL) when `nm` is missing.
bench_nm_prereq() {
    if command -v nm >/dev/null 2>&1; then
        return 0
    fi
    if [ -n "$REQUIRE_ALL" ]; then
        echo "FAIL $1: nm not installed (REQUIRE_ALL=1)"
        failed=$((failed + 1))
    else
        echo "SKIP $1 (nm not installed)"
        skipped=$((skipped + 1))
    fi
    return 1
}

# The parse binary holds no symbol of the library's evaluation or apply code.
case_bench_parse_isolated() {
    id=bench-parse-isolated
    bench_nm_prereq "$id" || return 0
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    if ! (cd "$dir" && cargo build --locked --release --manifest-path bench/Cargo.toml) >"$dir.build.log" 2>&1; then
        echo "FAIL $id: the bench crate does not build"
        sed -n '1,40p' "$dir.build.log"
        failed=$((failed + 1))
        return 0
    fi
    bin=$(parse_binary "$dir")
    # The control: the parser's own symbols are there, so an empty answer below is not a bad filter.
    parse_symbols "$bin" >"$dir.parse.syms"
    if [ ! -s "$dir.parse.syms" ]; then
        echo "FAIL $id: no parser symbol in $(basename "$bin"), so the filter proves nothing"
        failed=$((failed + 1))
        return 0
    fi
    nm "$bin" | grep -E 'lut_rs(5apply|4eval)|(5Lut1d|5Lut3d|4Cube)[0-9]+(eval|apply)' >"$dir.eval.syms" || true
    if [ -s "$dir.eval.syms" ]; then
        echo "FAIL $id: $(basename "$bin") holds $(wc -l <"$dir.eval.syms" | tr -d ' ') evaluation or apply symbols, for example:"
        sed -n '1,6p' "$dir.eval.syms"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

# The parse functions sit at the same addresses with the evaluation code grown.
case_bench_parse_placement() {
    id=bench-parse-placement
    bench_nm_prereq "$id" || return 0
    casen=$((casen + 1))
    fresh_copy "case-$casen"
    dir=$WORK/case-$casen
    # Both builds in this one directory, so no path differs between them.
    if ! (cd "$dir" && cargo build --locked --release --manifest-path bench/Cargo.toml) >"$dir.build.log" 2>&1; then
        echo "FAIL $id: the bench crate does not build"
        sed -n '1,40p' "$dir.build.log"
        failed=$((failed + 1))
        return 0
    fi
    parse_symbols "$(parse_binary "$dir")" >"$dir.before.syms"
    if [ ! -s "$dir.before.syms" ]; then
        echo "FAIL $id: no parser symbol, so the filter proves nothing"
        failed=$((failed + 1))
        return 0
    fi
    if ! (cd "$dir" && v_grow_eval && cargo build --locked --release --manifest-path bench/Cargo.toml) >"$dir.build2.log" 2>&1; then
        echo "FAIL $id: the grown copy does not build"
        sed -n '1,40p' "$dir.build2.log"
        failed=$((failed + 1))
        return 0
    fi
    parse_symbols "$(parse_binary "$dir")" >"$dir.after.syms"
    if ! diff "$dir.before.syms" "$dir.after.syms" >"$dir.syms.diff"; then
        echo "FAIL $id: growing the evaluation code moved $(grep -c '^<' "$dir.syms.diff" | tr -d ' ') of $(wc -l <"$dir.before.syms" | tr -d ' ') parser symbols, for example:"
        sed -n '1,8p' "$dir.syms.diff"
        failed=$((failed + 1))
        return 0
    fi
    echo "PASS $id"
    passed=$((passed + 1))
}

case_bench_parse_isolated
case_bench_parse_placement

echo "gates-selftest: $passed passed, $failed failed, $skipped skipped"
[ "$failed" -eq 0 ]
