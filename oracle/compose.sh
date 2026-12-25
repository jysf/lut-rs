#!/bin/sh
# The OpenColorIO check of `compose` (SPEC-032, DEC-009).
#
#   oracle/compose.sh             compose every pair of oracle/compose_pairs.tsv at sizes 2, 9, 33 and 65 and compare
#   oracle/compose.sh --selftest  show the comparison red against its faults, each next to a control
#
# `ociobakelut --lut F --lut G --cubesize M --format resolve_cube` applies F then G at each node of a
# size-M table over [0, 1], tetrahedrally (it has no interpolation option). For each pair of
# oracle/compose_pairs.tsv and each size M, `oracle.py cube-table` reads what it wrote,
# examples/oracle_compose.rs writes lut-rs's tetrahedral `compose`, and `oracle.py compare --kind f32
# --max-rel 1e-6` compares them (DEC-009's bound; e = |a - o| / max(1, |o|), and resolve_cube writes 6
# decimals). Only the nodes are compared: between them both sides bake the same table, so the large
# loss against sequential application (docs/api-contract.md) is not what this check measures.
#
# Exactly EXPECTED_PAIRS pairs must be listed, or the run fails with reason=pair_count. The lists are
# also pinned by content in oracle/LIST_PINS (a count is not a pin): the pair rows by hash and the
# sizes that ran by value. The last line is
#
#   COMPOSE pairs=<n> pass=<n> worst=<max e> worst_pair=<first>+<then> worst_size=<m>
#
# Exit 0 only if every comparison passed; 1 for a failed comparison (reason=compare), a pair-count
# mismatch (reason=pair_count), a hash of the pair rows other than COMPOSE_PAIRS_SHA256
# (reason=list_pin, checked after the count and before COMPOSE_ONLY narrows the list), a comparison
# count other than pairs x EXPECTED_SIZES (reason=comparison_count, 44 for the full run), a number of
# distinct sizes other than EXPECTED_SIZES (reason=size_count) or a set of sizes that ran other than
# COMPOSE_SIZES (reason=size_set, checked last); 2 for a usage or tool error, among them an example that refuses a
# pair whose first table is not over [0, 1] (reason=harness, quoting reason=domain). The tools come
# from oracle/run.sh, so ORACLE_MODE (native, the default, or container) picks where OpenColorIO runs;
# the example always runs on the host with cargo. In container mode the working files are under a
# directory mounted with ORACLE_MOUNT.
#
# Environment, for the self-test only (only `--selftest` and the cases it runs set them):
#   COMPOSE_PAIRS   another pair list in place of oracle/compose_pairs.tsv
#   COMPOSE_SIZES   the sizes to compose to, in place of "2 9 33 65" (separated by spaces or commas)
#   COMPOSE_ONLY    check only these row numbers (1-based, separated by spaces or commas), after the
#                   pair-count check on the whole list
# LUT_RS_ORACLE_FAULT selects a fault inside the example (see examples/oracle_compose.rs).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/compose.sh

# sha256_stdin: the sha256 of standard input, 64 hex digits. The same two tools in the same order as
# sha256_of in oracle/native.sh, which cannot be sourced (it runs commands when it is read).
sha256_stdin() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum | cut -d' ' -f1
    else
        shasum -a 256 | cut -d' ' -f1
    fi
}

# The number of listed pairs. A different count means the list was edited (or damaged), and the
# measurements would silently cover another set.
EXPECTED_PAIRS=11
# DEC-009's OCIO bound.
MAX_REL=1e-6
# The sizes composed to: the smallest, 9 and the sizes (33, 65) where trilinear and tetrahedral differ
# visibly on the ACEScg pairs.
SIZES=$(printf '%s' "${COMPOSE_SIZES:-2 9 33 65}" | tr ',' ' ')
# The number of distinct sizes the list above must hold. A repeated size still passes the comparison
# count, so the run counts the distinct sizes as well.
EXPECTED_SIZES=4

usage_error() {
    echo "compose.sh: reason=$1 $2" >&2
    exit 2
}

# read_pins: PIN_SIZES and PIN_PAIRS_SHA256 from oracle/LIST_PINS. The file is sourced in a
# subshell because its COMPOSE_SIZES is also the self-test's override variable.
read_pins() {
    # shellcheck disable=SC1091
    PIN_SIZES=$(. "$here/LIST_PINS" && printf '%s' "$COMPOSE_SIZES") ||
        usage_error harness "cannot read COMPOSE_SIZES from oracle/LIST_PINS"
    # shellcheck disable=SC1091
    PIN_PAIRS_SHA256=$(. "$here/LIST_PINS" && printf '%s' "$COMPOSE_PAIRS_SHA256") ||
        usage_error harness "cannot read COMPOSE_PAIRS_SHA256 from oracle/LIST_PINS"
}

# build_composer: build the example once and set `composer` to the binary.
build_composer() {
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_compose --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_compose example failed"
    composer=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_compose
    [ -x "$composer" ] || usage_error harness "no example binary at $composer"
}

# ---------------------------------------------------------------- the driver

run_driver() {
    read_pins
    mode=$("$here/run.sh" --mode) || exit 2
    pairs=${COMPOSE_PAIRS:-$here/compose_pairs.tsv}

    W=$(mktemp -d)
    trap 'rm -rf "$W"' EXIT INT TERM

    # The rows: comment and blank lines are skipped; each row is `first<TAB>then`.
    awk -F'\t' '!/^#/ && NF > 0 { print $1 "\t" $2 }' "$pairs" >"$W/list"
    count=$(wc -l <"$W/list" | tr -d ' ')
    if [ "$count" -ne "$EXPECTED_PAIRS" ]; then
        echo "compose.sh: reason=pair_count got $count wanted $EXPECTED_PAIRS" >&2
        exit 1
    fi
    # The count does not say which pairs ran: a row replaced by another keeps it. The rows are pinned
    # by hash, on the whole list, before COMPOSE_ONLY narrows it.
    got_pairs=$(sha256_stdin <"$W/list")
    if [ "$got_pairs" != "$PIN_PAIRS_SHA256" ]; then
        echo "compose.sh: reason=list_pin got $got_pairs wanted $PIN_PAIRS_SHA256" >&2
        exit 1
    fi
    if [ -n "${COMPOSE_ONLY:-}" ]; then
        : >"$W/only"
        for row in $(printf '%s' "$COMPOSE_ONLY" | tr ',' ' '); do
            case $row in
                '' | *[!0-9]*) usage_error usage "COMPOSE_ONLY names $row, which is not a row number" ;;
            esac
            [ "$row" -ge 1 ] && [ "$row" -le "$count" ] || usage_error usage "COMPOSE_ONLY names row $row, which is not in 1 to $count"
            sed -n "${row}p" "$W/list" >>"$W/only"
        done
        cp "$W/only" "$W/list"
    fi

    build_composer

    # tool_path NAME: where the oracle's tools see the file NAME of the working directory.
    if [ "$mode" = container ]; then
        ORACLE_MOUNT=$W
        export ORACLE_MOUNT
        tool_path() { printf '/data/%s' "$1"; }
    else
        tool_path() { printf '%s/%s' "$W" "$1"; }
    fi

    tab=$(printf '\t')
    : >"$W/results"
    npairs=0
    passed=0
    while IFS=$tab read -r first second; do
        npairs=$((npairs + 1))
        label="$first+$second"
        # The tools read copies under the working directory, so the path is the same in every mode.
        cp "$root/tests/corpus/$first" "$W/first.cube"
        cp "$root/tests/corpus/$second" "$W/then.cube"
        pair_ok=1
        for m in $SIZES; do
            rm -f "$W/ocio.cube" "$W/ocio.f32" "$W/lutrs.f32"
            "$here/run.sh" exec ociobakelut --lut "$(tool_path first.cube)" --lut "$(tool_path then.cube)" \
                --cubesize "$m" --format resolve_cube "$(tool_path ocio.cube)" >/dev/null ||
                usage_error harness "$label: ociobakelut failed at size $m"
            "$here/run.sh" cube-table "$(tool_path ocio.cube)" "$(tool_path ocio.f32)" >/dev/null ||
                usage_error harness "$label: cube-table failed at size $m"
            "$composer" "$root/tests/corpus/$first" "$root/tests/corpus/$second" "$m" "$W/lutrs.f32" >"$W/said" 2>&1 ||
                usage_error harness "$label: the example failed at size $m: $(cat "$W/said")"
            rc=0
            line=$("$here/run.sh" compare "$(tool_path lutrs.f32)" "$(tool_path ocio.f32)" --kind f32 \
                --max-rel "$MAX_REL") || rc=$?
            printf '%s size=%s %s\n' "$label" "$m" "$line"
            if [ "$rc" -eq 2 ]; then
                usage_error harness "$label: compare failed at size $m"
            fi
            max=$(printf '%s\n' "$line" | tr ' ' '\n' | sed -n 's/^max=//p')
            printf '%s %s %s\n' "$label" "$m" "$max" >>"$W/results"
            if [ "$rc" -ne 0 ]; then
                pair_ok=0
                echo "compose.sh: reason=compare $label at size $m is not within $MAX_REL of ociobakelut" >&2
            fi
        done
        if [ "$pair_ok" -eq 1 ]; then passed=$((passed + 1)); fi
    done <"$W/list"

    # Exactly one comparison per pair and size must have run, and the sizes must be EXPECTED_SIZES
    # different ones (a repeated size passes the first count).
    comparisons=$(wc -l <"$W/results" | tr -d ' ')
    wanted=$((npairs * EXPECTED_SIZES))
    if [ "$comparisons" -ne "$wanted" ]; then
        echo "compose.sh: reason=comparison_count got $comparisons wanted $wanted" >&2
        exit 1
    fi
    distinct=$(awk '{ print $2 }' "$W/results" | sort -u | wc -l | tr -d ' ')
    if [ "$distinct" -ne "$EXPECTED_SIZES" ]; then
        echo "compose.sh: reason=size_count got $distinct wanted $EXPECTED_SIZES" >&2
        exit 1
    fi
    # The sizes that ran, from the results, against the pin: another fourth size keeps every count.
    got_sizes=$(awk '{ print $2 }' "$W/results" | sort -n -u | tr '\n' ' ' | sed 's/ $//')
    if [ "$got_sizes" != "$PIN_SIZES" ]; then
        echo "compose.sh: reason=size_set got \"$got_sizes\" wanted \"$PIN_SIZES\"" >&2
        exit 1
    fi

    # The worst finite max e over every pair and size.
    summary=$(awk '
        $3 != "nan" && (worst_pair == "" || $3 + 0 > worst) { worst = $3 + 0; worst_text = $3; worst_pair = $1; worst_size = $2 }
        END { printf "worst=%s worst_pair=%s worst_size=%s", (worst_pair == "" ? "nan" : worst_text), (worst_pair == "" ? "none" : worst_pair), (worst_pair == "" ? "none" : worst_size) }
    ' "$W/results")
    echo "COMPOSE pairs=$npairs pass=$passed $summary"
    [ "$passed" -eq "$npairs" ] || exit 1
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

    # The pair list: row 5 replaced by a copy of row 1 keeps the count of 11, so only the pin on the
    # rows (oracle/LIST_PINS) can fail it. The control is compose_pair_count_control above.
    { sed -n 1,4p "$T/pairs-good.tsv"; sed -n 1p "$T/pairs-good.tsv"; sed -n '6,$p' "$T/pairs-good.tsv"; } >"$T/pairs-substitute.tsv"
    if cmp -s "$T/pairs-good.tsv" "$T/pairs-substitute.tsv"; then fail "compose_pair_substitute: the substitute list equals the good one"; fi
    case_run compose_pair_substitute 1 list_pin COMPOSE_PAIRS="$T/pairs-substitute.tsv" COMPOSE_ONLY=7 --
    if grep -q 'reason=pair_count' "$T/out"; then fail "compose_pair_substitute: the count changed, so the case does not test the pin: $(tail -n 2 "$T/out")"; fi

    # The size count: three sizes of four still pass every comparison they make, so only the count of
    # comparisons (pairs x EXPECTED_SIZES) fails it; a repeated size passes that count, so only the
    # count of distinct sizes fails it.
    case_run compose_size_count_control 0 ok COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33,65 --
    case_run compose_size_count 1 comparison_count COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33 --
    grep -q 'got 3 wanted 4' "$T/out" || fail "compose_size_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run compose_size_repeat 1 size_count COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33,33 --
    grep -q 'got 3 wanted 4' "$T/out" || fail "compose_size_repeat: the message does not give the counts: $(tail -n 2 "$T/out")"
    # Another fourth size keeps both counts, so only the sizes themselves (oracle/LIST_PINS) can fail
    # it. The control is compose_size_count_control above.
    case_run compose_size_other 1 size_set COMPOSE_ONLY=7 COMPOSE_SIZES=2,9,33,64 --
    grep -q 'got "2 9 33 64" wanted "2 9 33 65"' "$T/out" || fail "compose_size_other: the message does not give the sizes: $(tail -n 2 "$T/out")"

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
