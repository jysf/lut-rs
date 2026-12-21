#!/bin/sh
# The OpenColorIO check of `compose` (SPEC-032, DEC-009).
#
#   oracle/compose.sh             compose every pair of oracle/compose_pairs.tsv at sizes 2, 9, 33 and 65 and compare
#   oracle/compose.sh --selftest  show the comparison red against its faults, each next to a control
#
# (Unfinished: the driver is a stub while the self-test cases are written first.)

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/compose.sh

usage_error() {
    echo "compose.sh: reason=$1 $2" >&2
    exit 2
}

run_driver() {
    usage_error harness "the driver is not written yet"
}

# ---------------------------------------------------------------- --selftest

run_selftest() {
    T=$(mktemp -d)
    trap 'rm -rf "$T"' EXIT INT TERM

    fail() {
        printf 'FAIL %s\n' "$*" >&2
        exit 1
    }

    # case_run NAME WANT_RC WANT_REASON [VAR=value ...] -- [ARGS...]
    #   Run the driver with the given environment and arguments, then assert the exit code and that
    #   the output carries `reason=WANT_REASON` (on the ORACLE line or the driver's own message).
    #   The output is left in $T/out for further checks. A value holds no space (COMPOSE_ONLY and
    #   COMPOSE_SIZES separate their items by commas here).
    case_run() {
        name=$1 want_rc=$2 want_reason=$3
        shift 3
        envs=
        while [ "$1" != -- ]; do
            envs="$envs $1"
            shift
        done
        shift
        rc=0
        # envs is a list of NAME=value words without spaces, so it is split on purpose.
        # shellcheck disable=SC2086
        env $envs sh "$self" "$@" >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq "$want_rc" ] || fail "$name: exit $rc, wanted $want_rc: $(tail -n 3 "$T/out")"
        grep -q "reason=$want_reason" "$T/out" || fail "$name: no reason=$want_reason: $(tail -n 3 "$T/out")"
        printf 'ok   %s\n' "$name"
    }

    # The control: rows 1 (D3 then D3, ACEScg to sRGB then a gamma) and 4 (D3 then D1), every size,
    # within the bound.
    case_run compose_control 0 ok COMPOSE_ONLY=1,4 --
    grep -q '^COMPOSE pairs=2 pass=2 ' "$T/out" || fail "compose_control: no COMPOSE summary of 2 passing pairs: $(tail -n 1 "$T/out")"
    # The summary line agrees with the per-size lines it summarises.
    awk '
        / ORACLE / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^max=/) { m = substr($i, 5) + 0; mt = substr($i, 5) }
                if ($i ~ /^size=/) { s = substr($i, 6) }
            }
            if (m > worst) { worst = m; worst_text = mt; worst_pair = $1; worst_size = s }
        }
        END { printf "worst=%s worst_pair=%s worst_size=%s\n", worst_text, worst_pair, worst_size }
    ' "$T/out" >"$T/want-summary"
    grep -q "^COMPOSE pairs=2 pass=2 $(cat "$T/want-summary")\$" "$T/out" ||
        fail "compose_control: the summary is not $(cat "$T/want-summary"): $(tail -n 1 "$T/out")"

    # Interpolation: lut-rs trilinear against OCIO's tetrahedral bake, on row 1 (about 0.14 apart at
    # sizes 33 and 65; at 9 the nodes of two 17-point tables can agree under either).
    case_run compose_interp_control 0 ok COMPOSE_ONLY=1 --
    case_run compose_interp 1 compare COMPOSE_ONLY=1 LUT_RS_ORACLE_FAULT=compose-trilinear --

    # Order: `then` before `first` on row 4, which does not commute (a swap on a pair that commutes
    # would pass).
    case_run compose_order_control 0 ok COMPOSE_ONLY=4 --
    case_run compose_order 1 compare COMPOSE_ONLY=4 LUT_RS_ORACLE_FAULT=compose-swap --

    # The bound's margin, on both sides: row 7 (identity_1d_17 then invert_17) differs from
    # ociobakelut by 0 today, so a bump of x shows as e = x.
    case_run compose_bump_over 1 compare COMPOSE_ONLY=7 LUT_RS_ORACLE_FAULT=compose-bump=1.5e-6 --
    case_run compose_bump_under 0 ok COMPOSE_ONLY=7 LUT_RS_ORACLE_FAULT=compose-bump=0.9e-6 --

    # The pair count: a copy of the list with its last row removed.
    grep -v '^#' "$here/compose_pairs.tsv" | grep -v '^$' >"$T/pairs-good.tsv"
    sed '$d' "$T/pairs-good.tsv" >"$T/pairs-short.tsv"
    if cmp -s "$T/pairs-good.tsv" "$T/pairs-short.tsv"; then fail "compose_pair_count: the short list equals the good one"; fi
    case_run compose_pair_count_control 0 ok COMPOSE_PAIRS="$T/pairs-good.tsv" COMPOSE_ONLY=7 --
    case_run compose_pair_count 1 pair_count COMPOSE_PAIRS="$T/pairs-short.tsv" COMPOSE_ONLY=7 --
    grep -q 'got 10 wanted 11' "$T/out" || fail "compose_pair_count: the message does not give the counts: $(tail -n 2 "$T/out")"

    # The size count: three sizes of four still pass every comparison they make, so only the count of
    # comparisons (pairs x EXPECTED_SIZES) fails it; a repeated size passes that count, so only the
    # count of distinct sizes fails it.
    case_run compose_size_count_control 0 ok COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33,65 --
    case_run compose_size_count 1 comparison_count COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33 --
    grep -q 'got 3 wanted 4' "$T/out" || fail "compose_size_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run compose_size_repeat 1 size_count COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33,33 --
    grep -q 'got 3 wanted 4' "$T/out" || fail "compose_size_repeat: the message does not give the counts: $(tail -n 2 "$T/out")"

    # The domain: OCIO bakes over [0, 1], so a first table with another domain is not compared. The
    # example is run directly, on a file with a DOMAIN_MIN and DOMAIN_MAX, then on row 1's files.
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_compose --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_compose example failed"
    composer=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_compose
    [ -x "$composer" ] || usage_error harness "no example binary at $composer"
    rc=0
    "$composer" "$root/tests/corpus/tier1/domain_only.cube" "$root/tests/corpus/tier1/gamma2_17.cube" 9 "$T/dom.f32" >"$T/out" 2>&1 || rc=$?
    [ "$rc" -eq 2 ] || fail "compose_domain: exit $rc, wanted 2: $(tail -n 2 "$T/out")"
    grep -q 'reason=domain' "$T/out" || fail "compose_domain: no reason=domain: $(tail -n 2 "$T/out")"
    printf 'ok   %s\n' compose_domain
    rc=0
    "$composer" "$root/tests/corpus/tier2/iridas_acescg_to_srgb_17.cube" "$root/tests/corpus/tier2/iridas_srgb_to_g22_17.cube" 9 "$T/dom.f32" >"$T/out" 2>&1 || rc=$?
    [ "$rc" -eq 0 ] || fail "compose_domain_control: exit $rc, wanted 0: $(tail -n 2 "$T/out")"
    printf 'ok   %s\n' compose_domain_control

    # A fault name the example does not know is a tool error, not a pass.
    case_run compose_unknown_fault_control 0 ok COMPOSE_ONLY=7 LUT_RS_ORACLE_FAULT= --
    case_run compose_unknown_fault 2 harness COMPOSE_ONLY=7 LUT_RS_ORACLE_FAULT=bogus --

    echo "compose selftest: all cases passed"
}

# ---------------------------------------------------------------- main

selftest=0
while [ "$#" -gt 0 ]; do
    case $1 in
        --selftest) selftest=1 ;;
        *) usage_error usage "unknown argument $1; usage: oracle/compose.sh | --selftest" ;;
    esac
    shift
done

if [ "$selftest" -eq 1 ]; then
    run_selftest
else
    run_driver
fi
