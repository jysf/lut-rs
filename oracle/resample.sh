#!/bin/sh
# The OpenColorIO check of `Lut3d::resample` (SPEC-031, DEC-009).
#
#   oracle/resample.sh             resample every checked corpus file to 2, 9, 33 and 65 and compare
#   oracle/resample.sh --selftest  show the comparison red against its faults, each next to a control
#
# `ociobakelut --lut F --cubesize M --format resolve_cube` resamples a table tetrahedrally over
# [0, 1] (it has no interpolation option, and it ignores a source DOMAIN_* or LUT_3D_INPUT_RANGE).
# For each file and each size M, `oracle.py cube-table` reads what it wrote, examples/oracle_resample.rs
# writes lut-rs's tetrahedral `resample`, and `oracle.py compare --kind f32 --max-rel 1e-6` compares
# them (DEC-009's bound; e = |a - o| / max(1, |o|), and resolve_cube writes 6 decimals).
#
# The files are selected as per_sample.sh selects them: every tier-1 file that lut-rs accepts (lenient
# column accept or accept+warn) and OpenColorIO accepts, plus every tier-2 and tier-3 file. The
# example skips a file whose body is not a plain 3D table or whose domain is not [0, 1]; exactly
# EXPECTED_FILES must remain, or the run fails with reason=file_count. The lists are also pinned by
# content in oracle/LIST_PINS (a count is not a pin): the sorted names of the checked files by hash,
# and the sizes that ran by value. The last line is
#
#   RESAMPLE files=<n> pass=<n> worst=<max e> worst_file=<name> worst_size=<m>
#
# Exit 0 only if every comparison passed; 1 for a failed comparison (reason=compare), a file-count
# mismatch (reason=file_count), a hash of the checked file names other than RESAMPLE_FILES_SHA256
# (reason=list_pin, checked after the count and before RESAMPLE_ONLY narrows the list), a comparison
# count other than files x EXPECTED_SIZES (reason=comparison_count, 156 for the full run) or a set of
# sizes that ran other than RESAMPLE_SIZES (reason=size_set, checked last); 2 for a usage or tool
# error. The tools come from oracle/run.sh, so
# ORACLE_MODE (native, the default, or container) picks where OpenColorIO runs; the example always
# runs on the host with cargo. In container mode the working files are under a directory mounted
# with ORACLE_MOUNT.
#
# Environment, for the self-test only (only `--selftest` and the cases it runs set them):
#   RESAMPLE_MANIFEST   another manifest in place of tests/corpus/tier1/MANIFEST.tsv
#   RESAMPLE_SIZES      the sizes to resample to, in place of "2 9 33 65" (separated by spaces or commas)
#   RESAMPLE_ONLY       check only these tier-relative names (separated by spaces or commas), after
#                       the file-count check on the whole list
# LUT_RS_ORACLE_FAULT selects a fault inside the example (see examples/oracle_resample.rs).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/resample.sh

# sha256_stdin: the sha256 of standard input, 64 hex digits. The same two tools in the same order as
# sha256_of in oracle/native.sh, which cannot be sourced (it runs commands when it is read).
sha256_stdin() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum | cut -d' ' -f1
    else
        shasum -a 256 | cut -d' ' -f1
    fi
}

# The number of checked files: the accepted unit-domain 3D files. A different count means the corpus,
# a manifest column or the example's skip rule moved, and the measurements would silently cover
# another set.
EXPECTED_FILES=39
# DEC-009's OCIO bound.
MAX_REL=1e-6
# The sizes resampled to: the smallest, two refinements of the 17-point files' neighbours and the
# largest the reader accepts by default.
SIZES=$(printf '%s' "${RESAMPLE_SIZES:-2 9 33 65}" | tr ',' ' ')
# The number of sizes the list above must hold. A shorter list (an edit, or RESAMPLE_SIZES) would
# still pass every comparison it makes, so the run counts its comparisons against files x this.
EXPECTED_SIZES=4

usage_error() {
    echo "resample.sh: reason=$1 $2" >&2
    exit 2
}

# read_pins: PIN_SIZES and PIN_FILES_SHA256 from oracle/LIST_PINS. The file is sourced in a
# subshell because its RESAMPLE_SIZES is also the self-test's override variable.
read_pins() {
    # shellcheck disable=SC1091
    PIN_SIZES=$(. "$here/LIST_PINS" && printf '%s' "$RESAMPLE_SIZES") ||
        usage_error harness "cannot read RESAMPLE_SIZES from oracle/LIST_PINS"
    # shellcheck disable=SC1091
    PIN_FILES_SHA256=$(. "$here/LIST_PINS" && printf '%s' "$RESAMPLE_FILES_SHA256") ||
        usage_error harness "cannot read RESAMPLE_FILES_SHA256 from oracle/LIST_PINS"
}

# build_resampler: build the example once and set `resampler` to the binary.
build_resampler() {
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_resample --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_resample example failed"
    resampler=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_resample
    [ -x "$resampler" ] || usage_error harness "no example binary at $resampler"
}

# ---------------------------------------------------------------- the driver

run_driver() {
    read_pins
    mode=$("$here/run.sh" --mode) || exit 2
    manifest=${RESAMPLE_MANIFEST:-$root/tests/corpus/tier1/MANIFEST.tsv}

    W=$(mktemp -d)
    trap 'rm -rf "$W"' EXIT INT TERM
    list=$W/list

    # Tier 1: lenient accepts and OCIO accepts. Comment rows and the header are skipped.
    awk -F'\t' '!/^#/ && $1 != "file" && $1 != "" && ($3 == "accept" || $3 == "accept+warn") && $5 == "accept" { print "tier1/" $1 }' \
        "$manifest" >"$list"
    for tier in tier2 tier3; do
        for f in "$root/tests/corpus/$tier/"*.cube; do
            [ -e "$f" ] || continue
            echo "$tier/$(basename "$f")" >>"$list"
        done
    done

    build_resampler

    # The files the example does not skip (a plain 3D table over [0, 1]), found by resampling each
    # to size 2. The count is checked on this whole set, before RESAMPLE_ONLY narrows it.
    : >"$W/checked"
    while IFS= read -r name; do
        said=$("$resampler" "$root/tests/corpus/$name" 2 "$W/probe.f32") ||
            usage_error harness "$name: the example failed"
        case $said in
            ok*) echo "$name" >>"$W/checked" ;;
            skip*) ;;
            *) usage_error harness "$name: the example said '$said'" ;;
        esac
    done <"$list"
    count=$(wc -l <"$W/checked" | tr -d ' ')
    if [ "$count" -ne "$EXPECTED_FILES" ]; then
        echo "resample.sh: reason=file_count got $count checked files, wanted $EXPECTED_FILES" >&2
        exit 1
    fi
    # The count does not say which files ran: a swap of one checked file for another keeps it. The
    # sorted names are pinned by hash, on the whole set, before RESAMPLE_ONLY narrows it.
    got_files=$(LC_ALL=C sort "$W/checked" | sha256_stdin)
    if [ "$got_files" != "$PIN_FILES_SHA256" ]; then
        echo "resample.sh: reason=list_pin got $got_files wanted $PIN_FILES_SHA256" >&2
        exit 1
    fi
    if [ -n "${RESAMPLE_ONLY:-}" ]; then
        : >"$W/only"
        for name in $(printf '%s' "$RESAMPLE_ONLY" | tr ',' ' '); do
            grep -qx "$name" "$W/checked" || usage_error usage "RESAMPLE_ONLY names $name, which is not in the checked set"
            echo "$name" >>"$W/only"
        done
        cp "$W/only" "$W/checked"
    fi

    # tool_path NAME: where the oracle's tools see the file NAME of the working directory.
    if [ "$mode" = container ]; then
        ORACLE_MOUNT=$W
        export ORACLE_MOUNT
        tool_path() { printf '/data/%s' "$1"; }
    else
        tool_path() { printf '%s/%s' "$W" "$1"; }
    fi

    : >"$W/results"
    files=0
    passed=0
    while IFS= read -r name; do
        files=$((files + 1))
        # The tools read a copy under the working directory, so the path is the same in every mode.
        cp "$root/tests/corpus/$name" "$W/lut.cube"
        file_ok=1
        for m in $SIZES; do
            rm -f "$W/ocio.cube" "$W/ocio.f32" "$W/lutrs.f32"
            "$here/run.sh" exec ociobakelut --lut "$(tool_path lut.cube)" --cubesize "$m" --format resolve_cube \
                "$(tool_path ocio.cube)" >/dev/null ||
                usage_error harness "$name: ociobakelut failed at size $m"
            "$here/run.sh" cube-table "$(tool_path ocio.cube)" "$(tool_path ocio.f32)" >/dev/null ||
                usage_error harness "$name: cube-table failed at size $m"
            "$resampler" "$root/tests/corpus/$name" "$m" "$W/lutrs.f32" >/dev/null ||
                usage_error harness "$name: the example failed at size $m"
            rc=0
            line=$("$here/run.sh" compare "$(tool_path lutrs.f32)" "$(tool_path ocio.f32)" --kind f32 \
                --max-rel "$MAX_REL") || rc=$?
            printf '%s size=%s %s\n' "$name" "$m" "$line"
            if [ "$rc" -eq 2 ]; then
                usage_error harness "$name: compare failed at size $m"
            fi
            max=$(printf '%s\n' "$line" | tr ' ' '\n' | sed -n 's/^max=//p')
            printf '%s %s %s\n' "$name" "$m" "$max" >>"$W/results"
            if [ "$rc" -ne 0 ]; then
                file_ok=0
                echo "resample.sh: reason=compare $name at size $m is not within $MAX_REL of ociobakelut" >&2
            fi
        done
        if [ "$file_ok" -eq 1 ]; then passed=$((passed + 1)); fi
    done <"$W/checked"

    # Exactly one comparison per file and size must have run.
    comparisons=$(wc -l <"$W/results" | tr -d ' ')
    wanted=$((files * EXPECTED_SIZES))
    if [ "$comparisons" -ne "$wanted" ]; then
        echo "resample.sh: reason=comparison_count got $comparisons wanted $wanted" >&2
        exit 1
    fi
    # The sizes that ran, from the results, against the pin: a repeated or another size keeps both
    # counts above.
    got_sizes=$(awk '{ print $2 }' "$W/results" | sort -n -u | tr '\n' ' ' | sed 's/ $//')
    if [ "$got_sizes" != "$PIN_SIZES" ]; then
        echo "resample.sh: reason=size_set got \"$got_sizes\" wanted \"$PIN_SIZES\"" >&2
        exit 1
    fi

    # The worst finite max e over every file and size.
    summary=$(awk '
        $3 != "nan" && (worst_file == "" || $3 + 0 > worst) { worst = $3 + 0; worst_text = $3; worst_file = $1; worst_size = $2 }
        END { printf "worst=%s worst_file=%s worst_size=%s", (worst_file == "" ? "nan" : worst_text), (worst_file == "" ? "none" : worst_file), (worst_file == "" ? "none" : worst_size) }
    ' "$W/results")
    echo "RESAMPLE files=$files pass=$passed $summary"
    [ "$passed" -eq "$files" ] || exit 1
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
    #   The output is left in $T/out for further checks. A value holds no space (RESAMPLE_ONLY
    #   separates names by commas here).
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

    IRIDAS=tier2/iridas_acescg_to_srgb_17.cube
    GAMMA=tier1/gamma2_17.cube
    IDENT=tier1/identity_17.cube

    # The control: two files, every size, within the bound.
    case_run resample_control 0 ok RESAMPLE_ONLY=$GAMMA,$IRIDAS --
    grep -q '^RESAMPLE files=2 pass=2 ' "$T/out" || fail "resample_control: no RESAMPLE summary of 2 passing files: $(tail -n 1 "$T/out")"
    # The summary line agrees with the per-size lines it summarises.
    awk '
        / ORACLE / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^max=/) { m = substr($i, 5) + 0; mt = substr($i, 5) }
                if ($i ~ /^size=/) { s = substr($i, 6) }
            }
            if (m > worst) { worst = m; worst_text = mt; worst_file = $1; worst_size = s }
        }
        END { printf "worst=%s worst_file=%s worst_size=%s\n", worst_text, worst_file, worst_size }
    ' "$T/out" >"$T/want-summary"
    grep -q "^RESAMPLE files=2 pass=2 $(cat "$T/want-summary")\$" "$T/out" ||
        fail "resample_control: the summary is not $(cat "$T/want-summary"): $(tail -n 1 "$T/out")"

    # The nearest wrong run: lut-rs trilinear against ociobakelut's tetrahedral, on a file that is
    # neither separable nor affine (about 0.12 apart).
    case_run resample_interp_control 0 ok RESAMPLE_ONLY=$IRIDAS --
    case_run resample_interp 1 compare RESAMPLE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=resample-trilinear --

    # The bound's margin, on both sides: identity_17 differs from ociobakelut by 0 today (its nodes
    # are exact in 6 decimals at every size), so a bump of x shows as e = x.
    case_run resample_bump_over 1 compare RESAMPLE_ONLY=$IDENT LUT_RS_ORACLE_FAULT=resample-bump=1.5e-6 --
    case_run resample_bump_under 0 ok RESAMPLE_ONLY=$IDENT LUT_RS_ORACLE_FAULT=resample-bump=0.9e-6 --

    # The file count: a manifest copy with one accepted unit-domain 3D row marked as rejected.
    cp "$root/tests/corpus/tier1/MANIFEST.tsv" "$T/manifest-good.tsv"
    awk -F'\t' -v OFS='\t' '$1 == "identity_2.cube" { $5 = "reject damaged" } { print }' \
        "$root/tests/corpus/tier1/MANIFEST.tsv" >"$T/manifest-bad.tsv"
    if cmp -s "$T/manifest-good.tsv" "$T/manifest-bad.tsv"; then fail "resample_file_count: the damaged manifest equals the good one"; fi
    case_run resample_file_count_control 0 ok RESAMPLE_MANIFEST="$T/manifest-good.tsv" RESAMPLE_ONLY=tier1/identity_2.cube --
    case_run resample_file_count 1 file_count RESAMPLE_MANIFEST="$T/manifest-bad.tsv" RESAMPLE_ONLY=tier1/identity_2.cube --
    grep -q 'got 38' "$T/out" || fail "resample_file_count: the message does not give the count: $(tail -n 2 "$T/out")"
    grep -q 'wanted 39' "$T/out" || fail "resample_file_count: the message does not give the wanted count: $(tail -n 2 "$T/out")"

    # The comparison count: the size list cut to three of four sizes still passes every comparison it
    # makes, so only the count of comparisons (files x EXPECTED_SIZES) can fail it.
    case_run resample_size_count_control 0 ok RESAMPLE_ONLY=$GAMMA "RESAMPLE_SIZES=2,9,33,65" --
    case_run resample_size_count 1 comparison_count RESAMPLE_ONLY=$GAMMA "RESAMPLE_SIZES=2,9,33" --
    grep -q 'got 3 wanted 4' "$T/out" || fail "resample_size_count: the message does not give the counts: $(tail -n 2 "$T/out")"

    # The size set: both counts above hold for a repeated size and for another size, so only the
    # sizes themselves (the pin in oracle/LIST_PINS) can fail them. The control is
    # resample_size_count_control above.
    case_run resample_size_repeat 1 size_set RESAMPLE_ONLY=$GAMMA "RESAMPLE_SIZES=2,9,33,33" --
    grep -q 'got "2 9 33" wanted "2 9 33 65"' "$T/out" || fail "resample_size_repeat: the message does not give the sizes: $(tail -n 2 "$T/out")"
    case_run resample_size_other 1 size_set RESAMPLE_ONLY=$GAMMA "RESAMPLE_SIZES=2,9,33,64" --
    grep -q 'got "2 9 33 64" wanted "2 9 33 65"' "$T/out" || fail "resample_size_other: the message does not give the sizes: $(tail -n 2 "$T/out")"

    # The file list: a manifest copy that makes identity_2 not checked and comment_trailing (which
    # lut-rs accepts and OpenColorIO rejects) checked still leaves 39 files, so only the pin on the
    # names (oracle/LIST_PINS) can fail it. The control is resample_file_count_control above.
    awk -F'\t' -v OFS='\t' '$1 == "identity_2.cube" { $5 = "reject swapped" } $1 == "comment_trailing.cube" { $5 = "accept" } { print }' \
        "$root/tests/corpus/tier1/MANIFEST.tsv" >"$T/manifest-swap.tsv"
    if cmp -s "$T/manifest-good.tsv" "$T/manifest-swap.tsv"; then fail "resample_file_swap: the swapped manifest equals the good one"; fi
    case_run resample_file_swap 1 list_pin RESAMPLE_MANIFEST="$T/manifest-swap.tsv" RESAMPLE_ONLY=$GAMMA --
    if grep -q 'reason=file_count' "$T/out"; then fail "resample_file_swap: the count changed, so the case does not test the pin: $(tail -n 2 "$T/out")"; fi

    # A fault name the example does not know is a tool error, not a pass.
    case_run resample_unknown_fault_control 0 ok RESAMPLE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT= --
    case_run resample_unknown_fault 2 harness RESAMPLE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT=bogus --

    # `oracle.py cube-table`: a data row of two numbers is exit 2 with its reason; a good file is
    # exit 0 and writes 125 entries of 12 bytes. A row count that is not a cube is exit 2 too.
    mode=$("$here/run.sh" --mode) || exit 2
    if [ "$mode" = container ]; then
        ORACLE_MOUNT=$T
        export ORACLE_MOUNT
        tool_path() { printf '/data/%s' "$1"; }
    else
        tool_path() { printf '%s/%s' "$T" "$1"; }
    fi
    awk 'BEGIN { print "LUT_3D_SIZE 5"; for (i = 0; i < 125; i++) printf "%.6f %.6f %.6f\n", i / 125, 0.5, 1 }' >"$T/table_good.cube"
    awk 'BEGIN { print "LUT_3D_SIZE 5"; for (i = 0; i < 125; i++) { if (i == 60) print "0.5 0.5"; else printf "%.6f %.6f %.6f\n", i / 125, 0.5, 1 } }' >"$T/table_bad_row.cube"
    awk 'BEGIN { print "LUT_3D_SIZE 5"; for (i = 0; i < 124; i++) printf "%.6f %.6f %.6f\n", i / 125, 0.5, 1 }' >"$T/table_bad_count.cube"
    table_case() {
        # table_case NAME FILE WANT_RC WANT_REASON
        rc=0
        "$here/run.sh" cube-table "$(tool_path "$2")" "$(tool_path table.f32)" >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq "$3" ] || fail "$1: exit $rc, wanted $3: $(tail -n 2 "$T/out")"
        grep -q "$4" "$T/out" || fail "$1: no $4: $(tail -n 2 "$T/out")"
        printf 'ok   %s\n' "$1"
    }
    table_case resample_cube_table_control table_good.cube 0 'size=5 rows=125'
    [ "$(wc -c <"$T/table.f32" | tr -d ' ')" -eq 1500 ] || fail "resample_cube_table_control: table.f32 is not 1500 bytes"
    table_case resample_cube_table_bad_row table_bad_row.cube 2 'reason=row'
    table_case resample_cube_table_bad_count table_bad_count.cube 2 'reason=count'

    echo "resample selftest: all cases passed"
}

# ---------------------------------------------------------------- main

selftest=0
while [ "$#" -gt 0 ]; do
    case $1 in
        --selftest) selftest=1 ;;
        *) usage_error usage "unknown argument $1; usage: oracle/resample.sh | --selftest" ;;
    esac
    shift
done

if [ "$selftest" -eq 1 ]; then
    run_selftest
else
    run_driver
fi
