#!/bin/sh
# The ffmpeg check of `lut_from_hald` (SPEC-033, DEC-009's ffmpeg row).
#
#   oracle/hald.sh             check the looks of oracle/hald_looks.tsv at six Hald levels
#   oracle/hald.sh --selftest  show each check red against its fault, next to a control
#
# STUB (SPEC-033 build, step 1): the self-test below is written first; the driver is not.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/hald.sh

EXPECTED_LOOKS=11
EXPECTED_LEVELS=6

usage_error() {
    echo "hald.sh: reason=$1 $2" >&2
    exit 2
}

# ---------------------------------------------------------------- the driver

run_driver() {
    echo "HALD stub"
    exit 0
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
    #   the output carries `reason=WANT_REASON` (on an ORACLE line or the driver's own message). The
    #   output is left in $T/out for further checks. A value holds no space (HALD_ONLY and
    #   HALD_LEVELS separate their items by commas here).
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

    # The row numbers: 1 is gamma2_17 (worst x - b 1.0085, channels independent), 8 is
    # iridas_acescg_to_srgb_17 (trilinear and tetrahedral differ there, so the layout and
    # interpolation faults show on it, SPEC-033 probe 3).
    ROW_GAMMA=1
    ROW_ACESCG=8

    # The control: rows 1 and 8, every level, both interpolations, within the bounds. The summary
    # line agrees with the per-comparison lines it summarises.
    case_run hald_control 0 ok HALD_ONLY=1,8 --
    grep -q '^HALD looks=2 levels=6 comparisons=24 pass=24 identity=6 ' "$T/out" ||
        fail "hald_control: no HALD summary of 24 passing comparisons: $(tail -n 1 "$T/out")"
    awk '
        / ORACLE kind=floor / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^min_d=/) { lo = substr($i, 7) + 0 }
                if ($i ~ /^max_d=/) { hi = substr($i, 7) + 0 }
            }
            if (!seen || lo < wl) { wl = lo }
            if (!seen || hi > wh) { wh = hi }
            seen = 1
        }
        END { printf "worst_low=%s worst_high=%s\n", wl, wh }
    ' "$T/out" >"$T/want-summary"
    # The summary prints the same numbers the floor lines carry (compare as numbers, not text).
    got_low=$(tr ' ' '\n' <"$T/out" | sed -n 's/^worst_low=//p' | tail -n 1)
    got_high=$(tr ' ' '\n' <"$T/out" | sed -n 's/^worst_high=//p' | tail -n 1)
    want_low=$(tr ' ' '\n' <"$T/want-summary" | sed -n 's/^worst_low=//p')
    want_high=$(tr ' ' '\n' <"$T/want-summary" | sed -n 's/^worst_high=//p')
    awk -v a="$got_low" -v b="$want_low" -v c="$got_high" -v d="$want_high" \
        'BEGIN { exit !(a != "" && c != "" && a + 0 == b + 0 && c + 0 == d + 0) }' ||
        fail "hald_control: the summary ($got_low, $got_high) is not the floor lines' ($want_low, $want_high)"

    # Layout and interpolation, each on row 8, each next to the control (exit 0, above): the code
    # check fails, at some level.
    case_run hald_swap_control 0 ok HALD_ONLY=$ROW_ACESCG --
    case_run hald_swap 1 max_codes HALD_ONLY=$ROW_ACESCG LUT_RS_ORACLE_FAULT=hald-swap --
    case_run hald_transpose 1 max_codes HALD_ONLY=$ROW_ACESCG LUT_RS_ORACLE_FAULT=hald-transpose --
    case_run hald_interp 1 max_codes HALD_ONLY=$ROW_ACESCG LUT_RS_ORACLE_FAULT=hald-trilinear --

    # The scale: v / 65536 stays within one code (the code check passes) and only the floor fails
    # (SPEC-033 probe 3), which is why both comparisons are kept.
    case_run hald_scale 1 floor_low HALD_ONLY=$ROW_ACESCG LUT_RS_ORACLE_FAULT=hald-scale --
    grep -q 'ORACLE kind=u16 .*reason=ok' "$T/out" || fail "hald_scale: the code check should still pass: $(tail -n 3 "$T/out")"
    if grep -q 'reason=max_codes' "$T/out"; then fail "hald_scale: the fault also tripped max_codes"; fi

    # ffmpeg's side: haldclut run trilinear when tetrahedral is asked, against lut-rs tetrahedral.
    case_run hald_ffmpeg_interp 1 max_codes HALD_ONLY=$ROW_ACESCG HALD_FFMPEG_FAULT=trilinear --

    # The edge of the floor bound, on both sides: row 1's worst x - b is 1.0085, so a bump of 0.06
    # code is outside 1.05 and a bump of 0.03 inside.
    case_run hald_bump_over 1 floor_high HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT=hald-bump=0.06 --
    case_run hald_bump_under 0 ok HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT=hald-bump=0.03 --

    # The identity check: pixels read blue fastest turn the identity into another table.
    case_run hald_identity_swap_control 0 ok HALD_ONLY=$ROW_GAMMA --
    case_run hald_identity_swap 1 identity HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT=identity-swap --

    # The look count and the repeat check, on copies of the list (both run before any comparison).
    grep -v '^#' "$here/hald_looks.tsv" | grep -v '^$' >"$T/looks-good.tsv"
    sed '$d' "$T/looks-good.tsv" >"$T/looks-short.tsv"
    { sed '$d' "$T/looks-good.tsv"; sed -n 1p "$T/looks-good.tsv"; } >"$T/looks-repeat.tsv"
    if cmp -s "$T/looks-good.tsv" "$T/looks-short.tsv"; then fail "hald_look_count: the short list equals the good one"; fi
    if cmp -s "$T/looks-good.tsv" "$T/looks-repeat.tsv"; then fail "hald_look_repeat: the repeat list equals the good one"; fi
    case_run hald_look_control 0 ok HALD_LOOKS="$T/looks-good.tsv" HALD_ONLY=$ROW_GAMMA --
    case_run hald_look_count 1 look_count HALD_LOOKS="$T/looks-short.tsv" HALD_ONLY=$ROW_GAMMA --
    grep -q 'got 10 wanted 11' "$T/out" || fail "hald_look_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run hald_look_repeat 1 look_repeat HALD_LOOKS="$T/looks-repeat.tsv" HALD_ONLY=$ROW_GAMMA --
    grep -q 'tier1/gamma2_17.cube' "$T/out" || fail "hald_look_repeat: the message does not name the repeated row: $(tail -n 2 "$T/out")"

    # The level counts: five of six levels pass every comparison they make, so only the count of
    # comparisons fails it; a repeated level passes that count, so only the count of distinct levels
    # fails it.
    case_run hald_level_control 0 ok HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8,16 --
    case_run hald_level_count 1 comparison_count HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8 --
    grep -q 'got 10 wanted 12' "$T/out" || fail "hald_level_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run hald_level_repeat 1 level_count HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8,8 --
    grep -q 'got 5 wanted 6' "$T/out" || fail "hald_level_repeat: the message does not give the counts: $(tail -n 2 "$T/out")"

    # A fault name the example does not know is a tool error, not a pass.
    case_run hald_unknown_fault_control 0 ok HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT= --
    case_run hald_unknown_fault 2 harness HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT=bogus --

    echo "hald selftest: all cases passed"
}

# ---------------------------------------------------------------- main

selftest=0
while [ "$#" -gt 0 ]; do
    case $1 in
        --selftest) selftest=1 ;;
        *) usage_error usage "unknown argument $1; usage: oracle/hald.sh | --selftest" ;;
    esac
    shift
done

if [ "$selftest" -eq 1 ]; then
    run_selftest
else
    run_driver
fi
