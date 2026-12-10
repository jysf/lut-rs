#!/bin/sh
# The whole-image ffmpeg check (SPEC-020, DEC-009's ffmpeg row).
#
#   oracle/per_image.sh [--interp trilinear|tetrahedral]   check the accepted corpus files on one 256 by 256 image
#   oracle/per_image.sh --selftest              show each rule red against its fault, next to a control
#
# The accepted set is the 50 files oracle/per_sample.sh uses. The files listed in
# oracle/ffmpeg_exclusions.tsv (10) are left out of the bound, and every run checks that each
# one still behaves as its row says (ffmpeg refuses it, or reads it differently). That leaves 40
# files: 36 with a 3D table, run through ffmpeg's `lut3d` with the requested interpolation, and 4
# 1D files, run through `lut1d` with linear interpolation under both settings. The interpolation
# is always written out in the filter graph (the `ffmpeg-graph=` text of each line).
#
# One image (`oracle.py gen-image --seed 20`, 256 by 256, rgb48le) goes through lut-rs
# (examples/oracle_image.rs: `apply_u16`, and `apply_f32` on v / 65535) and through ffmpeg
# (`oracle.py ffmpeg-apply`). Two bounds, both on every file (the user's decision of 2026-12-09):
#
#   oracle.py compare --kind u16 --max-codes 1       apply_u16 against ffmpeg's code
#   oracle.py compare-floor --scale 65535 --low -0.05 --high 1.05
#                                                    x - b, with x = apply_f32's output times 65535,
#                                                    clamped to [0, 65535], and b ffmpeg's code
#
# Samples whose unclamped apply_f32 output times 65535 is non-finite or at least 2^31 in magnitude
# are skipped by both comparisons (the user's decision of 2026-12-09): ffmpeg's float to integer
# conversion overflows there, and x86 and ARM do it differently. The skip depends only on lut-rs's
# output, so `skipped=<n>` (on each ORACLE line, and summed over the compared files in the PERIMAGE
# line) is the same on every platform.
#
# ffmpeg rounds down and lut-rs rounds half up, so x - b is about [0, 1) and the bound is [-0.05, 1.05].
# One line per file, then
#
#   PERIMAGE files=<n> pass=<n> worst_low=<min x-b> worst_high=<max x-b> worst_file=<name> excluded=<n> skipped=<n> interp=<name>
#
# `worst_file` is the file that comes closest to either end of the bound (the smallest margin);
# `excluded` is the number of excluded files whose row still held.
#
# Exit 0 only if every file passed and every exclusion still held; 1 for a failed bound, a moved
# exclusion or a file-count mismatch; 2 for a usage or tool error. The tools come from
# oracle/run.sh, so ORACLE_MODE (native, the default, or container) picks where ffmpeg runs; the
# example always runs on the host with cargo. In container mode the working files are under a
# directory mounted with ORACLE_MOUNT.
#
# Environment, for the self-test only (only `--selftest` and the cases it runs set them):
#   PERIMAGE_ONLY           check only these tier-relative names (space or comma separated), after
#                           the file-count checks on the whole lists; a kept name is compared, an
#                           excluded name has its row checked
#   PERIMAGE_EXCLUSIONS     another exclusions file in place of oracle/ffmpeg_exclusions.tsv
#   PERIMAGE_LUTRS_INTERP   the interpolation lut-rs runs (default: the one requested)
#   PERIMAGE_EXTRA_DIR      compare the *.cube files of this directory in place of the corpus ones
#   PERIMAGE_FFMPEG_INTERP  `omit` leaves the interpolation off ffmpeg's filter (the driver then
#                           refuses, reason=interp_explicit, exit 2)
# LUT_RS_ORACLE_FAULT selects a fault inside the example (see examples/oracle_image.rs).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/per_image.sh

# The size of the accepted set, of the exclusion list and of what is left. A different count
# means the corpus, a manifest column or the list moved, and the measurements would silently
# cover another set.
EXPECTED_FILES=50
EXPECTED_EXCLUDED=10
EXPECTED_KEPT=40
# The image: the probe's (SPEC-020 fact list).
IMG_W=256
IMG_H=256
IMG_SEED=20
# DEC-009's ffmpeg row, as amended on 2026-12-09.
MAX_CODES=1
FLOOR_SCALE=65535
# Pinned to within 0.001 on each side by perimage_floor_high_inside/_outside and
# perimage_floor_low_inside/_outside (SPEC-021): x - b of 1.0495, 1.0505, -0.0495 and -0.0505.
FLOOR_LOW=-0.05
FLOOR_HIGH=1.05
# A `differs` exclusion needs MORE than this many of the 196,608 samples outside the bound. Pinned
# exactly by perimage_differs_at_threshold (1000 samples moved: the row does not hold) and
# perimage_differs_above_threshold (1001: it holds), which also fix the `-gt` (SPEC-021).
DIFFERS_MIN_OUTSIDE=1000
# ffmpeg's float to integer conversion overflows from here (an output times 65535 of 2^31).
SKIP_AT=2147483648

usage_error() {
    echo "per_image.sh: reason=$1 $2" >&2
    exit 2
}

# build_image_tool: build the example once and set `imgtool` to the binary.
build_image_tool() {
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_image --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_image example failed"
    imgtool=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_image
    [ -x "$imgtool" ] || usage_error harness "no example binary at $imgtool"
}

# ---------------------------------------------------------------- the driver

run_driver() {
    # comm needs the same sort order on both sides.
    LC_ALL=C
    export LC_ALL
    mode=$("$here/run.sh" --mode) || exit 2
    manifest=$root/tests/corpus/tier1/MANIFEST.tsv
    exclusions=${PERIMAGE_EXCLUSIONS:-$here/ffmpeg_exclusions.tsv}
    lutrs_interp=${PERIMAGE_LUTRS_INTERP:-$interp}

    W=$(mktemp -d)
    trap 'rm -rf "$W"' EXIT INT TERM
    list=$W/list

    # The accepted set, as per_sample.sh builds it: tier 1 files that lut-rs accepts (lenient
    # column accept or accept+warn) and OpenColorIO accepts, then every file in tiers 2 and 3.
    awk -F'\t' '!/^#/ && $1 != "file" && $1 != "" && ($3 == "accept" || $3 == "accept+warn") && $5 == "accept" { print "tier1/" $1 }' \
        "$manifest" >"$list"
    for tier in tier2 tier3; do
        for f in "$root/tests/corpus/$tier/"*.cube; do
            [ -e "$f" ] || continue
            echo "$tier/$(basename "$f")" >>"$list"
        done
    done
    count=$(wc -l <"$list" | tr -d ' ')
    if [ "$count" -ne "$EXPECTED_FILES" ]; then
        echo "per_image.sh: reason=file_count got $count accepted files, wanted $EXPECTED_FILES" >&2
        exit 1
    fi

    # The exclusions: file, expect and reason columns, with comment rows and the header skipped.
    [ -r "$exclusions" ] || usage_error usage "cannot read the exclusions file $exclusions"
    awk -F'\t' '!/^#/ && $1 != "file" && $1 != "" { print $1 "\t" $2 }' "$exclusions" >"$W/excl"
    excluded_count=$(wc -l <"$W/excl" | tr -d ' ')
    if [ "$excluded_count" -ne "$EXPECTED_EXCLUDED" ]; then
        echo "per_image.sh: reason=file_count got $excluded_count excluded files, wanted $EXPECTED_EXCLUDED" >&2
        exit 1
    fi
    while IFS="$(printf '\t')" read -r name expect; do
        grep -qx "$name" "$list" || usage_error usage "the exclusions file names $name, which is not in the accepted set"
        case $expect in
            refused | differs) ;;
            *) usage_error usage "the exclusions file gives $name the expectation '$expect', not refused or differs" ;;
        esac
    done <"$W/excl"
    # What is left after the exclusions.
    cut -f1 "$W/excl" | sort >"$W/excl-names"
    sort "$list" | comm -23 - "$W/excl-names" >"$W/kept"
    kept_count=$(wc -l <"$W/kept" | tr -d ' ')
    if [ "$kept_count" -ne "$EXPECTED_KEPT" ]; then
        echo "per_image.sh: reason=file_count got $kept_count files after the exclusions, wanted $EXPECTED_KEPT" >&2
        exit 1
    fi

    if [ -n "${PERIMAGE_ONLY:-}" ]; then
        : >"$W/only"
        for name in $(printf '%s' "$PERIMAGE_ONLY" | tr ',' ' '); do
            grep -qx "$name" "$list" || usage_error usage "PERIMAGE_ONLY names $name, which is not in the accepted set"
            echo "$name" >>"$W/only"
        done
        sort "$W/only" >"$W/only-sorted"
        sort "$W/kept" | comm -12 - "$W/only-sorted" >"$W/kept-run"
        sort "$W/excl-names" | comm -12 - "$W/only-sorted" >"$W/excl-run"
    else
        cp "$W/kept" "$W/kept-run"
        cp "$W/excl-names" "$W/excl-run"
    fi

    # Self-test only: compare the files of another directory instead (named extra/<file>), after the
    # file-count checks on the real lists. This lets the self-test run tables the corpus does not hold.
    if [ -n "${PERIMAGE_EXTRA_DIR:-}" ]; then
        : >"$W/kept-run"
        : >"$W/excl-run"
        for f in "$PERIMAGE_EXTRA_DIR"/*.cube; do
            echo "extra/$(basename "$f")" >>"$W/kept-run"
        done
    fi

    build_image_tool

    # tool_path NAME: where the oracle's tools see the file NAME of the working directory.
    if [ "$mode" = container ]; then
        ORACLE_MOUNT=$W
        export ORACLE_MOUNT
        tool_path() { printf '/data/%s' "$1"; }
    else
        tool_path() { printf '%s/%s' "$W" "$1"; }
    fi

    "$here/run.sh" gen-image --width "$IMG_W" --height "$IMG_H" --seed "$IMG_SEED" --out "$(tool_path in.rgb48)" >/dev/null ||
        usage_error harness "gen-image failed"

    # run_file NAME: lut-rs and ffmpeg on NAME. Sets `graph`, `ff_rc` (ffmpeg-apply's exit code) and
    # `ff_refused` (1 when ffmpeg itself ran and exited non-zero).
    run_file() {
        rm -f "$W/lutrs.u16" "$W/lutrs.f32" "$W/ff.rgb48" "$W/ff.err"
        # The tools read a copy under the working directory, so the path is the same in every mode.
        case $1 in
            extra/*) src=$PERIMAGE_EXTRA_DIR/${1#extra/} ;;
            *) src=$root/tests/corpus/$1 ;;
        esac
        cp "$src" "$W/lut.cube"
        body=$("$imgtool" "$src" "$W/in.rgb48" "$W/lutrs.u16" "$W/lutrs.f32" "$lutrs_interp") ||
            usage_error harness "$1: the oracle_image step failed"
        # A 1D file has one interpolation: lut1d linear under both settings.
        case $body in
            body=d1) filter=lut1d ff_interp=linear ;;
            *) filter=lut3d ff_interp=$interp ;;
        esac
        ff_arg=$ff_interp
        [ "${PERIMAGE_FFMPEG_INTERP:-}" != omit ] || ff_arg=omit
        ff_rc=0
        graph=$("$here/run.sh" ffmpeg-apply --filter "$filter" --lut "$(tool_path lut.cube)" --interp "$ff_arg" \
            --in "$(tool_path in.rgb48)" --size "${IMG_W}x${IMG_H}" --out "$(tool_path ff.rgb48)" 2>"$W/ff.err") || ff_rc=$?
        # Whatever happened, the graph the run was given must name the interpolation.
        case $graph in
            *"ffmpeg-graph="*":interp=$ff_interp,format="*) ;;
            *) usage_error interp_explicit "$1: the ffmpeg graph does not name interp=$ff_interp: $graph" ;;
        esac
        graph=$(printf '%s' "$graph" | sed -n 's/^\(ffmpeg-graph=.*\)$/\1/p' | head -n 1)
        ff_refused=0
        if [ "$ff_rc" -ne 0 ]; then
            grep -q 'ffmpeg failed (exit' "$W/ff.err" || usage_error harness "$1: ffmpeg-apply failed: $(cat "$W/ff.err")"
            ff_refused=1
        fi
    }

    : >"$W/results"
    files=0
    passed=0
    while IFS= read -r name; do
        files=$((files + 1))
        run_file "$name"
        if [ "$ff_refused" -eq 1 ]; then
            printf '%s %s reason=ffmpeg_refused %s\n' "$name" "$graph" "$(tr '\n' ' ' <"$W/ff.err")"
            continue
        fi
        rc_codes=0
        codes=$("$here/run.sh" compare "$(tool_path lutrs.u16)" "$(tool_path ff.rgb48)" --kind u16 --max-codes "$MAX_CODES" \
            --skip-f32 "$(tool_path lutrs.f32)" --skip-scale "$FLOOR_SCALE" --skip-at "$SKIP_AT") || rc_codes=$?
        rc_floor=0
        floor=$("$here/run.sh" compare-floor "$(tool_path lutrs.f32)" "$(tool_path ff.rgb48)" \
            --scale "$FLOOR_SCALE" --low "$FLOOR_LOW" --high "$FLOOR_HIGH" --skip-at "$SKIP_AT") || rc_floor=$?
        printf '%s %s %s %s\n' "$name" "$graph" "$codes" "$floor"
        if [ "$rc_codes" -eq 2 ] || [ "$rc_floor" -eq 2 ]; then
            usage_error harness "$name: compare failed"
        fi
        min_d=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^min_d=//p')
        max_d=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^max_d=//p')
        skipped_file=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^skipped=//p')
        printf '%s %s %s %s\n' "$name" "$min_d" "$max_d" "$skipped_file" >>"$W/results"
        if [ "$rc_codes" -eq 0 ] && [ "$rc_floor" -eq 0 ]; then passed=$((passed + 1)); fi
    done <"$W/kept-run"

    # Each exclusion is tried and its row checked.
    moved=0
    held=0
    while IFS= read -r name; do
        expect=$(awk -F'\t' -v n="$name" '$1 == n { print $2 }' "$W/excl")
        run_file "$name"
        got=
        outside=0
        if [ "$ff_refused" -eq 1 ]; then
            got=refused
        else
            rc_floor=0
            floor=$("$here/run.sh" compare-floor "$(tool_path lutrs.f32)" "$(tool_path ff.rgb48)" \
                --scale "$FLOOR_SCALE" --low "$FLOOR_LOW" --high "$FLOOR_HIGH" --skip-at "$SKIP_AT") || rc_floor=$?
            [ "$rc_floor" -ne 2 ] || usage_error harness "$name: compare-floor failed"
            outside=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^outside=//p')
            if [ "$rc_floor" -eq 1 ] && [ "$outside" -gt "$DIFFERS_MIN_OUTSIDE" ]; then
                got=differs
            else
                got=agrees
            fi
        fi
        if [ "$got" = "$expect" ]; then
            held=$((held + 1))
            printf '%s excluded expect=%s got=%s outside=%s reason=ok %s\n' "$name" "$expect" "$got" "$outside" "$graph"
        else
            moved=$((moved + 1))
            printf '%s reason=exclusion_moved %s: expected %s, got %s (outside=%s)\n' "$name" "$name" "$expect" "$got" "$outside"
        fi
    done <"$W/excl-run"

    # The extremes of x - b over the files, and the file closest to either end of the bound.
    summary=$(awk -v lo="$FLOOR_LOW" -v hi="$FLOOR_HIGH" '
        {
            if (wl == "" || $2 + 0 < wl + 0) { wl = $2 }
            if (wh == "" || $3 + 0 > wh + 0) { wh = $3 }
            m1 = $2 - lo; m2 = hi - $3; m = (m1 < m2) ? m1 : m2
            if (wf == "" || m < wm) { wm = m; wf = $1 }
        }
        END { printf "worst_low=%s worst_high=%s worst_file=%s", (wl == "" ? "nan" : wl), (wh == "" ? "nan" : wh), (wf == "" ? "none" : wf) }
    ' "$W/results")
    skipped_total=$(awk '{ s += $4 } END { print s + 0 }' "$W/results")
    echo "PERIMAGE files=$files pass=$passed $summary excluded=$held skipped=$skipped_total interp=$interp"
    [ "$passed" -eq "$files" ] || exit 1
    [ "$moved" -eq 0 ] || exit 1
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

    mode=$("$here/run.sh" --mode) || exit 2
    # tool_path NAME: where the oracle's tools see the file NAME of $T.
    if [ "$mode" = container ]; then
        tool_path() { printf '/data/%s' "$1"; }
    else
        tool_path() { printf '%s/%s' "$T" "$1"; }
    fi

    # case_run NAME WANT_RC WANT_REASON [VAR=value ...] -- [ARGS...]
    #   Run the driver with the given environment and arguments, then assert the exit code and that
    #   the output carries `reason=WANT_REASON` (an extended regular expression, on an ORACLE line
    #   or the driver's own message). The output is left in $T/out for further checks.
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
        grep -Eq "reason=($want_reason)" "$T/out" || fail "$name: no reason=$want_reason: $(tail -n 3 "$T/out")"
        printf 'ok   %s\n' "$name"
    }

    # kind_field FILE KIND KEY: the value of KEY=... on the ORACLE segment of KIND (u16 or floor).
    kind_field() {
        sed -n "s/.*ORACLE kind=$2 \\(.*\\)/\\1/p" "$1" | head -n 1 | sed 's/ ORACLE .*//' | tr ' ' '\n' | sed -n "s/^$3=//p" | head -n 1
    }

    in_range() {
        awk -v v="$2" -v lo="$3" -v hi="$4" 'BEGIN { exit !(v + 0 >= lo + 0 && v + 0 <= hi + 0) }' ||
            fail "$1: $2 is outside [$3, $4]"
    }

    IRIDAS=tier2/iridas_acescg_to_srgb_17.cube
    IDENT=tier1/identity_17.cube
    ONE_D=tier1/identity_1d_17.cube
    SUBSET="$IRIDAS $IDENT $ONE_D"

    # The image itself: fixed by seed and size (a checksum of the file), so a different seed or
    # size changes the checksum, which agreement with ffmpeg alone would not show.
    ORACLE_MOUNT=$T "$here/run.sh" gen-image --width "$IMG_W" --height "$IMG_H" --seed "$IMG_SEED" --out "$(tool_path image.rgb48)" >/dev/null ||
        fail "perimage_image_golden: gen-image failed"
    [ "$(cksum <"$T/image.rgb48" | awk '{ print $1 }')" = 2627010346 ] || fail "perimage_image_golden: the image checksum is $(cksum <"$T/image.rgb48" | awk '{ print $1 }')"
    printf 'ok   perimage_image_golden\n'

    # ---- compare-floor, run directly, at the edges of the bound. The scale is 65536 and the
    # bound is [-1/16, 1 + 1/16] so that every x and every x - b is exact in double arithmetic, and
    # "just below" and "just above" are the next f32 either side of the input that gives the bound.
    MKBIN='import struct, sys
kind, out = sys.argv[1], sys.argv[2]
def step(x, d):
    b = struct.unpack("<I", struct.pack("<f", x))[0] + d
    return struct.unpack("<f", struct.pack("<I", b))[0]
vals = []
for w in sys.argv[3:]:
    if w.startswith("up:") or w.startswith("dn:"):
        base, d = w[3:], (1 if w[:2] == "up" else -1)
    else:
        base, d = w, 0
    if "/" in base:
        n, m = base.split("/")
        v = float(n) / float(m)
    else:
        v = float(base)
    vals.append(step(v, d) if d else v)
if kind == "f32":
    data = struct.pack("<%df" % len(vals), *vals)
else:
    data = struct.pack("<%dH" % len(vals), *[int(v) for v in vals])
open(out, "wb").write(data)'
    mk() {
        # mk KIND NAME VALUE...: write a binary file NAME in $T.
        kind=$1 file=$2
        shift 2
        ORACLE_MOUNT=$T "$here/run.sh" exec python3 -c "$MKBIN" "$kind" "$file" "$@" ||
            fail "mk: could not write $file"
    }
    # floor_case NAME WANT_RC WANT_REASON A_VALUES B_VALUES: compare-floor on two small files.
    floor_case() {
        name=$1 want_rc=$2 want_reason=$3 a_values=$4 b_values=$5
        # a_values and b_values are lists of words without spaces, so they are split on purpose.
        # shellcheck disable=SC2086
        mk f32 fa.f32 $a_values
        # shellcheck disable=SC2086
        mk u16 fb.u16 $b_values
        rc=0
        ORACLE_MOUNT=$T "$here/run.sh" compare-floor "$(tool_path fa.f32)" "$(tool_path fb.u16)" \
            --scale 65536 --low -0.0625 --high 1.0625 --skip-at 2147483648 >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq "$want_rc" ] || fail "$name: exit $rc, wanted $want_rc: $(tail -n 3 "$T/out")"
        grep -q "reason=$want_reason" "$T/out" || fail "$name: no reason=$want_reason: $(tail -n 3 "$T/out")"
        printf 'ok   %s\n' "$name"
    }
    # 40000 - 1/16 is 39999.9375: x - b = -1/16, the low end, with x = (39999.9375 / 65536) * 65536.
    LOW_EDGE=39999.9375/65536
    HIGH_EDGE=40001.0625/65536
    floor_case compare_floor_low_exact 0 ok "$LOW_EDGE" 40000
    floor_case compare_floor_low_below 1 floor_low "dn:$LOW_EDGE" 40000
    floor_case compare_floor_high_exact 0 ok "$HIGH_EDGE" 40000
    floor_case compare_floor_high_above 1 floor_high "up:$HIGH_EDGE" 40000
    floor_case compare_floor_middle 0 ok 0.5 32768
    # A one-sided check would pass the case on the other side of each pair above.
    floor_case compare_floor_both_sides 1 floor_low "$HIGH_EDGE dn:$LOW_EDGE" "40000 40000"
    # Both ends violated at once: low is reported first, and both are counted.
    floor_case compare_floor_both_violated 1 floor_low "up:$HIGH_EDGE dn:$LOW_EDGE" "40000 40000"
    [ "$(kind_field "$T/out" floor outside)" = 2 ] || fail "compare_floor_both_violated: outside is $(kind_field "$T/out" floor outside), wanted 2"
    # The clamp to [0, scale]: an output above 1 or below 0 is compared as 65536 and 0.
    floor_case compare_floor_clamp_high 0 ok 2.0 65535
    floor_case compare_floor_clamp_low 0 ok -0.5 0
    # Skipped samples (the rule of 2026-12-09). At scale 65536 the skip is at |x| = 32768. The code
    # is 0, so a compared 32768 - epsilon is clamped to 65536 and fails the bound.
    floor_case compare_floor_below_skip 1 floor_high "dn:32768" 0
    [ "$(kind_field "$T/out" floor skipped)" = 0 ] || fail "compare_floor_below_skip: skipped is $(kind_field "$T/out" floor skipped), wanted 0"
    floor_case compare_floor_at_skip 0 ok "32768" 0
    [ "$(kind_field "$T/out" floor skipped)" = 1 ] || fail "compare_floor_at_skip: skipped is $(kind_field "$T/out" floor skipped), wanted 1"
    [ "$(kind_field "$T/out" floor n)" = 1 ] || fail "compare_floor_at_skip: n is $(kind_field "$T/out" floor n), wanted 1"
    # The magnitude counts: -32768 is skipped, and the next value inside it is compared (clamped to 0,
    # so it passes against code 0, and is not counted as skipped).
    floor_case compare_floor_skip_negative 0 ok "-32768 -40000" "0 0"
    [ "$(kind_field "$T/out" floor skipped)" = 2 ] || fail "compare_floor_skip_negative: skipped is $(kind_field "$T/out" floor skipped), wanted 2"
    floor_case compare_floor_below_skip_negative 0 ok "dn:-32768" 0
    [ "$(kind_field "$T/out" floor skipped)" = 0 ] || fail "compare_floor_below_skip_negative: skipped is $(kind_field "$T/out" floor skipped), wanted 0"
    # Non-finite values are skipped and counted, not failed; the compared sample still decides.
    floor_case compare_floor_nonfinite_skipped 0 ok "0.5 nan inf -inf" "32768 0 0 0"
    [ "$(kind_field "$T/out" floor skipped)" = 3 ] || fail "compare_floor_nonfinite_skipped: skipped is $(kind_field "$T/out" floor skipped), wanted 3"
    floor_case compare_floor_skip_not_masking 1 floor_high "0.5 nan up:$HIGH_EDGE" "32768 0 40000"
    [ "$(kind_field "$T/out" floor skipped)" = 1 ] || fail "compare_floor_skip_not_masking: skipped is $(kind_field "$T/out" floor skipped), wanted 1"
    floor_case compare_floor_length 2 length "0.5 0.5" 32768
    floor_case compare_floor_n_counts 0 ok "0.25 0.5 0.75" "16384 32768 49152"
    # The extremes it reports are the smallest and the largest x - b (both at the edges here).
    floor_case compare_floor_extremes 0 ok "$HIGH_EDGE 0.5 $LOW_EDGE" "40000 32768 40000"
    [ "$(kind_field "$T/out" floor min_d)" = -0.062500 ] || fail "compare_floor_extremes: min_d is $(kind_field "$T/out" floor min_d), wanted -0.062500"
    [ "$(kind_field "$T/out" floor max_d)" = 1.062500 ] || fail "compare_floor_extremes: max_d is $(kind_field "$T/out" floor max_d), wanted 1.062500"
    # The count of values outside: 2 of 3.
    floor_case compare_floor_outside 1 floor_high "up:$HIGH_EDGE up:$HIGH_EDGE $HIGH_EDGE" "40000 40000 40000"
    [ "$(kind_field "$T/out" floor outside)" = 2 ] || fail "compare_floor_outside: outside is $(kind_field "$T/out" floor outside), wanted 2"
    [ "$(kind_field "$T/out" floor n)" = 3 ] || fail "compare_floor_outside: n is $(kind_field "$T/out" floor n), wanted 3"
    : >"$T/empty.bin"
    rc=0
    ORACLE_MOUNT=$T "$here/run.sh" compare-floor "$(tool_path empty.bin)" "$(tool_path empty.bin)" \
        --scale 65536 --low -0.0625 --high 1.0625 --skip-at 2147483648 >"$T/out" 2>&1 || rc=$?
    [ "$rc" -eq 2 ] || fail "compare_floor_badfile: exit $rc, wanted 2"
    grep -q 'reason=badfile' "$T/out" || fail "compare_floor_badfile: no reason=badfile"
    printf 'ok   compare_floor_badfile\n'
    # The u16 comparison with a skip file (compare --kind u16 --skip-f32 ...), at scale 65536.
    codes_case() {
        name=$1 want_rc=$2 want_reason=$3 want_skipped=$4 skip_values=$5
        # shellcheck disable=SC2086
        mk f32 cs.f32 $skip_values
        mk u16 ca.u16 1000 65535
        mk u16 cb.u16 1000 0
        rc=0
        ORACLE_MOUNT=$T "$here/run.sh" compare "$(tool_path ca.u16)" "$(tool_path cb.u16)" --kind u16 --max-codes 1 \
            --skip-f32 "$(tool_path cs.f32)" --skip-scale 65536 --skip-at 2147483648 >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq "$want_rc" ] || fail "$name: exit $rc, wanted $want_rc: $(tail -n 3 "$T/out")"
        grep -q "reason=$want_reason" "$T/out" || fail "$name: no reason=$want_reason: $(tail -n 3 "$T/out")"
        [ "$(kind_field "$T/out" u16 skipped)" = "$want_skipped" ] || fail "$name: skipped is $(kind_field "$T/out" u16 skipped), wanted $want_skipped"
        printf 'ok   %s\n' "$name"
    }
    codes_case compare_codes_below_skip 1 max_codes 0 "0.5 dn:32768"
    codes_case compare_codes_at_skip 0 ok 1 "0.5 32768"
    codes_case compare_codes_nonfinite_skipped 0 ok 1 "0.5 nan"
    # The three skip arguments go together.
    rc=0
    ORACLE_MOUNT=$T "$here/run.sh" compare "$(tool_path ca.u16)" "$(tool_path cb.u16)" --kind u16 --skip-f32 "$(tool_path cs.f32)" >"$T/out" 2>&1 || rc=$?
    [ "$rc" -eq 2 ] || fail "compare_skip_together: exit $rc, wanted 2"
    printf 'ok   compare_skip_together\n'
    # The four arguments are required.
    for missing in --scale --low --high --skip-at; do
        rc=0
        case $missing in
            --scale) set -- --low -0.05 --high 1.05 --skip-at 2147483648 ;;
            --low) set -- --scale 65535 --high 1.05 --skip-at 2147483648 ;;
            --high) set -- --scale 65535 --low -0.05 --skip-at 2147483648 ;;
            --skip-at) set -- --scale 65535 --low -0.05 --high 1.05 ;;
        esac
        ORACLE_MOUNT=$T "$here/run.sh" compare-floor "$(tool_path fa.f32)" "$(tool_path fb.u16)" "$@" >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq 2 ] || fail "compare_floor_required: without $missing the exit is $rc, wanted 2"
    done
    printf 'ok   compare_floor_required\n'

    # ---- the driver

    # The control: both interpolations pass, the summary names what it summarised, and every
    # line carries the interpolation in its filter graph.
    case_run perimage_control 0 ok "PERIMAGE_ONLY=$(printf '%s' "$SUBSET" | tr ' ' ',')" --
    grep -q '^PERIMAGE files=3 pass=3 .* excluded=0 skipped=[0-9][0-9]* interp=trilinear$' "$T/out" || fail "perimage_control: no PERIMAGE summary of 3 passing files: $(tail -n 1 "$T/out")"
    # The summary agrees with the per-file lines (worst low and high, and the file closest to a bound).
    awk '
        / ORACLE kind=floor / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^min_d=/) { lo = substr($i, 7) }
                if ($i ~ /^max_d=/) { hi = substr($i, 7) }
            }
            if (nl == 0 || lo + 0 < wl + 0) { wl = lo }
            if (nh == 0 || hi + 0 > wh + 0) { wh = hi }
            nl = 1; nh = 1
            m1 = lo + 0.05; m2 = 1.05 - hi; m = (m1 < m2) ? m1 : m2
            if (wf == "" || m < wm) { wm = m; wf = $1 }
        }
        END { printf "worst_low=%s worst_high=%s worst_file=%s\n", wl, wh, wf }
    ' "$T/out" >"$T/want-summary"
    want_skipped=$(awk '/ ORACLE kind=floor / { for (i = 1; i <= NF; i++) if ($i ~ /^skipped=/) s += substr($i, 9) } END { print s + 0 }' "$T/out")
    grep -q "^PERIMAGE files=3 pass=3 $(cat "$T/want-summary") excluded=0 skipped=$want_skipped interp=trilinear\$" "$T/out" ||
        fail "perimage_control: the summary is not $(cat "$T/want-summary"): $(tail -n 1 "$T/out")"
    in_range "perimage_control floor min_d" "$(kind_field "$T/out" floor min_d)" -0.05 1.05
    in_range "perimage_control floor max_d" "$(kind_field "$T/out" floor max_d)" -0.05 1.05
    case_run perimage_control_tetrahedral 0 ok "PERIMAGE_ONLY=$(printf '%s' "$SUBSET" | tr ' ' ',')" -- --interp tetrahedral
    grep -q '^PERIMAGE files=3 pass=3 .* excluded=0 skipped=[0-9][0-9]* interp=tetrahedral$' "$T/out" || fail "perimage_control_tetrahedral: no PERIMAGE summary with interp=tetrahedral: $(tail -n 1 "$T/out")"

    # A file whose table holds 1e37: the overflow samples are skipped, by both comparisons and by
    # the same count, and the summary carries that count. (Without the skip, ffmpeg on x86_64 gives
    # codes near 0 there and the file fails; on other platforms the skip changes nothing visible.)
    case_run perimage_overflow_skipped 0 ok PERIMAGE_ONLY=tier1/number_1e37.cube --
    # The count depends only on lut-rs's output, so it is the same on every platform: it is pinned.
    [ "$(kind_field "$T/out" u16 skipped)" = 65535 ] || fail "perimage_overflow_skipped: skipped is $(kind_field "$T/out" u16 skipped) on the u16 line, wanted 65535"
    [ "$(kind_field "$T/out" u16 skipped)" = "$(kind_field "$T/out" floor skipped)" ] || fail "perimage_overflow_skipped: the two skip counts differ"
    grep -q " skipped=$(kind_field "$T/out" floor skipped) interp=trilinear\$" "$T/out" || fail "perimage_overflow_skipped: the summary does not carry the count: $(tail -n 1 "$T/out")"
    # The skip threshold itself, through the driver: a constant table whose red output times 65535
    # is below, and above, 2^31 (32768 * 65535 = 2147450880; 32769 * 65535 = 2147516415).
    mkdir "$T/extra-below" "$T/extra-above"
    for pair in below:32768 above:32769; do
        dir=$T/extra-${pair%%:*}
        {
            echo "LUT_3D_SIZE 2"
            for _ in 1 2 3 4 5 6 7 8; do echo "${pair#*:} 0 0"; done
        } >"$dir/const_red.cube"
    done
    case_run perimage_skip_threshold_below 0 ok "PERIMAGE_EXTRA_DIR=$T/extra-below" --
    [ "$(kind_field "$T/out" u16 skipped)" = 0 ] || fail "perimage_skip_threshold_below: skipped is $(kind_field "$T/out" u16 skipped), wanted 0"
    [ "$(kind_field "$T/out" floor skipped)" = 0 ] || fail "perimage_skip_threshold_below: floor skipped is $(kind_field "$T/out" floor skipped), wanted 0"
    case_run perimage_skip_threshold_above 0 ok "PERIMAGE_EXTRA_DIR=$T/extra-above" --
    [ "$(kind_field "$T/out" u16 skipped)" = 65536 ] || fail "perimage_skip_threshold_above: skipped is $(kind_field "$T/out" u16 skipped), wanted 65536"
    [ "$(kind_field "$T/out" floor skipped)" = 65536 ] || fail "perimage_skip_threshold_above: floor skipped is $(kind_field "$T/out" floor skipped), wanted 65536"
    case_run perimage_overflow_skipped_tetrahedral 0 ok PERIMAGE_ONLY=tier1/number_1e37.cube -- --interp tetrahedral
    [ "$(kind_field "$T/out" u16 skipped)" = 21882 ] || fail "perimage_overflow_skipped_tetrahedral: skipped is $(kind_field "$T/out" u16 skipped) on the u16 line, wanted 21882"
    [ "$(kind_field "$T/out" u16 skipped)" = "$(kind_field "$T/out" floor skipped)" ] || fail "perimage_overflow_skipped_tetrahedral: the two skip counts differ"
    grep -q " skipped=21882 interp=tetrahedral\$" "$T/out" || fail "perimage_overflow_skipped_tetrahedral: the summary does not carry the count: $(tail -n 1 "$T/out")"
    # The two interpolations tell each other apart on a non-separable file (fact 3 of SPEC-020).
    case_run perimage_interp_swap_control 0 ok PERIMAGE_ONLY=$IRIDAS --
    case_run perimage_interp_swap 1 'floor_high|floor_low' PERIMAGE_ONLY=$IRIDAS PERIMAGE_LUTRS_INTERP=tetrahedral --
    case_run perimage_interp_swap_other_way 1 'floor_high|floor_low' PERIMAGE_ONLY=$IRIDAS PERIMAGE_LUTRS_INTERP=trilinear -- --interp tetrahedral

    # The two sides of the floor bound, and the code bound, each red alone.
    case_run perimage_floor_high 1 floor_high PERIMAGE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=floor_up --
    grep -q 'reason=ok' "$T/out" || fail "perimage_floor_high: the u16 check should still pass: $(tail -n 3 "$T/out")"
    case_run perimage_floor_low 1 floor_low PERIMAGE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=floor_down --
    grep -q 'reason=ok' "$T/out" || fail "perimage_floor_low: the u16 check should still pass: $(tail -n 3 "$T/out")"
    if grep -q 'reason=floor_high' "$T/out"; then fail "perimage_floor_low: the fault also tripped floor_high"; fi
    # SPEC-021: FLOOR_HIGH and FLOOR_LOW, each pinned to within 0.001 on both sides. A constant
    # table of 1.678e-5 per channel has lut-rs's output times 65535 at 1.0996774, and ffmpeg gives
    # it the code 1 under both interpolations (measured: x - b is 0.099677 on every sample), so
    # with `floor_up:<d>` x - b is 0.099677 + d on every sample. The cases run trilinear
    # (tetrahedral gives the same x - b on a constant table). d puts x - b at 1.0495, 1.0505,
    # -0.0495 or -0.0505; the f32 grid at this magnitude is 1e-7 codes, far under the 0.0005 margin.
    # Each case asserts the min_d and max_d it printed, so it cannot pass or fail on another sample.
    mkdir "$T/extra-floor"
    {
        echo "LUT_3D_SIZE 2"
        for _ in 1 2 3 4 5 6 7 8; do echo "0.00001678 0.00001678 0.00001678"; done
    } >"$T/extra-floor/const_floor.cube"
    # floor_pin NAME WANT_RC WANT_REASON D LO HI: the run with floor_up:D prints min_d and max_d in [LO, HI].
    floor_pin() {
        case_run "$1" "$2" "$3" "PERIMAGE_EXTRA_DIR=$T/extra-floor" "LUT_RS_ORACLE_FAULT=floor_up:$4" --
        in_range "$1 floor min_d" "$(kind_field "$T/out" floor min_d)" "$5" "$6"
        in_range "$1 floor max_d" "$(kind_field "$T/out" floor max_d)" "$5" "$6"
        [ "$(kind_field "$T/out" u16 max)" = 0 ] || fail "$1: the u16 check should still agree exactly: $(tail -n 3 "$T/out")"
        # The measured values go to the log, so each job's figures can be read there.
        printf '     %s: min_d=%s max_d=%s outside=%s\n' "$1" "$(kind_field "$T/out" floor min_d)" "$(kind_field "$T/out" floor max_d)" "$(kind_field "$T/out" floor outside)"
    }
    floor_pin perimage_floor_control 0 ok 0 0.099 0.1
    floor_pin perimage_floor_high_inside 0 ok 0.949823 1.049 1.05
    floor_pin perimage_floor_high_outside 1 floor_high 0.950823 1.050001 1.051
    floor_pin perimage_floor_low_inside 0 ok -0.149177 -0.05 -0.049
    floor_pin perimage_floor_low_outside 1 floor_low -0.150177 -0.051 -0.050001
    case_run perimage_codes_zero 0 ok PERIMAGE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=codes_up:0 --
    # One code more than the baseline's own worst sample is already over the bound of 1.
    case_run perimage_codes_one 1 max_codes PERIMAGE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=codes_up:1 --
    case_run perimage_codes 1 max_codes PERIMAGE_ONLY=$IRIDAS LUT_RS_ORACLE_FAULT=codes_up --
    grep -q 'reason=floor' "$T/out" && fail "perimage_codes: the fault also tripped the floor check: $(tail -n 3 "$T/out")"

    # The exclusions are re-checked on every run. The control: every row holds.
    EXCLUDED_ALL="tier1/domain_only.cube,tier1/input_range_1d.cube,tier1/shaper_3d.cube,tier2/resolve_shaper_3d_17.cube,tier1/input_range_only.cube,tier1/input_range_unused.cube,tier1/shaper_3d_reversed.cube,tier1/shaper_ranges.cube,tier1/whitespace_padding.cube,tier1/keyword_case.cube"
    case_run perimage_exclusions_control 0 ok "PERIMAGE_ONLY=$EXCLUDED_ALL" --
    grep -q '^PERIMAGE files=0 pass=0 .* excluded=10 skipped=0 interp=trilinear$' "$T/out" || fail "perimage_exclusions_control: not all 10 exclusions held: $(tail -n 3 "$T/out")"
    case_run perimage_exclusions_control_tetrahedral 0 ok "PERIMAGE_ONLY=$EXCLUDED_ALL" -- --interp tetrahedral
    grep -q '^PERIMAGE files=0 pass=0 .* excluded=10 skipped=0 interp=tetrahedral$' "$T/out" || fail "perimage_exclusions_control_tetrahedral: not all 10 exclusions held: $(tail -n 3 "$T/out")"
    # A file that ffmpeg reads like lut-rs, listed as `differs` (domain_only's row replaced).
    awk -F'\t' -v OFS='\t' '$1 == "tier1/domain_only.cube" { $1 = "tier1/identity_17.cube" } { print }' \
        "$here/ffmpeg_exclusions.tsv" >"$T/excl-moved.tsv"
    # A file that ffmpeg runs, listed as `refused`.
    awk -F'\t' -v OFS='\t' '$1 == "tier1/domain_only.cube" { $2 = "refused" } { print }' \
        "$here/ffmpeg_exclusions.tsv" >"$T/excl-refused.tsv"
    # A file that ffmpeg refuses, listed as `differs`.
    awk -F'\t' -v OFS='\t' '$1 == "tier1/input_range_only.cube" { $2 = "differs" } { print }' \
        "$here/ffmpeg_exclusions.tsv" >"$T/excl-refused-as-differs.tsv"
    # input_range_only (ffmpeg refuses it) kept, with identity_17 listed in its place.
    awk -F'\t' -v OFS='\t' '$1 == "tier1/input_range_only.cube" { $1 = "tier1/identity_17.cube"; $2 = "differs" } { print }' \
        "$here/ffmpeg_exclusions.tsv" >"$T/excl-kept-refused.tsv"
    # An 11th row.
    { cat "$here/ffmpeg_exclusions.tsv"; printf 'tier1/identity_2.cube\tdiffers\tnot a real reason\n'; } >"$T/excl-eleven.tsv"
    for f in excl-moved excl-refused excl-refused-as-differs excl-eleven; do
        if cmp -s "$here/ffmpeg_exclusions.tsv" "$T/$f.tsv"; then fail "perimage_exclusions: the copy $f equals the list"; fi
    done
    case_run perimage_exclusion_moved 1 exclusion_moved PERIMAGE_ONLY=tier1/identity_17.cube "PERIMAGE_EXCLUSIONS=$T/excl-moved.tsv" --
    grep -q 'exclusion_moved tier1/identity_17.cube' "$T/out" || fail "perimage_exclusion_moved: the file is not named: $(tail -n 2 "$T/out")"
    # show_excl NAME: the exclusion line the case produced, without the filter graph, for the log.
    show_excl() {
        grep -E ' excluded | reason=exclusion_moved ' "$T/out" | head -n 1 | sed -e 's/ ffmpeg-graph=.*//' -e "s/^/     $1: /"
    }
    # SPEC-021: DIFFERS_MIN_OUTSIDE. identity_17 agrees with ffmpeg, so listing it as `differs`
    # (excl-moved.tsv) is a moved row, until `floor_out:<n>` pushes exactly n samples 2 codes up,
    # out of the bound. The row holds only with MORE than 1000 samples outside.
    case_run perimage_differs_none 1 exclusion_moved PERIMAGE_ONLY=tier1/identity_17.cube "PERIMAGE_EXCLUSIONS=$T/excl-moved.tsv" LUT_RS_ORACLE_FAULT=floor_out:0 --
    grep -q 'expected differs, got agrees (outside=0)' "$T/out" || fail "perimage_differs_none: not outside=0: $(tail -n 2 "$T/out")"
    show_excl perimage_differs_none
    case_run perimage_differs_at_threshold 1 exclusion_moved PERIMAGE_ONLY=tier1/identity_17.cube "PERIMAGE_EXCLUSIONS=$T/excl-moved.tsv" LUT_RS_ORACLE_FAULT=floor_out:1000 --
    grep -q 'expected differs, got agrees (outside=1000)' "$T/out" || fail "perimage_differs_at_threshold: not outside=1000: $(tail -n 2 "$T/out")"
    show_excl perimage_differs_at_threshold
    case_run perimage_differs_above_threshold 0 ok PERIMAGE_ONLY=tier1/identity_17.cube "PERIMAGE_EXCLUSIONS=$T/excl-moved.tsv" LUT_RS_ORACLE_FAULT=floor_out:1001 --
    grep -q 'tier1/identity_17.cube excluded expect=differs got=differs outside=1001 reason=ok' "$T/out" || fail "perimage_differs_above_threshold: not outside=1001: $(tail -n 2 "$T/out")"
    show_excl perimage_differs_above_threshold
    case_run perimage_exclusion_refused 1 exclusion_moved PERIMAGE_ONLY=tier1/domain_only.cube "PERIMAGE_EXCLUSIONS=$T/excl-refused.tsv" --
    grep -q 'exclusion_moved tier1/domain_only.cube' "$T/out" || fail "perimage_exclusion_refused: the file is not named: $(tail -n 2 "$T/out")"
    case_run perimage_exclusion_refused_as_differs 1 exclusion_moved PERIMAGE_ONLY=tier1/input_range_only.cube "PERIMAGE_EXCLUSIONS=$T/excl-refused-as-differs.tsv" --
    case_run perimage_exclusion_control 0 ok PERIMAGE_ONLY=tier1/domain_only.cube --
    # A file in the 40 that ffmpeg refuses fails the run (and does not count as a pass).
    case_run perimage_ffmpeg_refused 1 ffmpeg_refused PERIMAGE_ONLY=tier1/input_range_only.cube "PERIMAGE_EXCLUSIONS=$T/excl-kept-refused.tsv" --
    grep -q 'pass=0' "$T/out" || fail "perimage_ffmpeg_refused: a refused file counted as a pass: $(tail -n 1 "$T/out")"
    # The file count: the exclusion list has an 11th row.
    case_run perimage_file_count 1 file_count PERIMAGE_ONLY=$IRIDAS "PERIMAGE_EXCLUSIONS=$T/excl-eleven.tsv" --
    grep -q 'got 11 excluded files' "$T/out" || fail "perimage_file_count: the message does not give the count: $(tail -n 2 "$T/out")"
    grep -q 'wanted 10' "$T/out" || fail "perimage_file_count: the message does not give the wanted count: $(tail -n 2 "$T/out")"
    case_run perimage_file_count_control 0 ok PERIMAGE_ONLY=$IRIDAS "PERIMAGE_EXCLUSIONS=$here/ffmpeg_exclusions.tsv" --

    # ffmpeg's interpolation is always written out, for both settings and for a 1D file.
    for want in trilinear tetrahedral; do
        case_run perimage_interp_explicit_$want 0 ok "PERIMAGE_ONLY=$IRIDAS,$ONE_D" -- --interp "$want"
        grep -q "^$IRIDAS ffmpeg-graph=.*lut3d=file=[^ ]*:interp=$want,format=rgb48le " "$T/out" ||
            fail "perimage_interp_explicit: the 3D graph does not say interp=$want: $(grep ffmpeg-graph "$T/out" | head -n 2)"
        grep -q "^$ONE_D ffmpeg-graph=.*lut1d=file=[^ ]*:interp=linear,format=rgb48le " "$T/out" ||
            fail "perimage_interp_explicit: the 1D graph does not say interp=linear: $(grep ffmpeg-graph "$T/out" | head -n 2)"
        n_lines=$(grep -c ' ffmpeg-graph=' "$T/out")
        n_interp=$(grep ' ffmpeg-graph=' "$T/out" | grep -c ':interp=[a-z]*,format=rgb48le')
        [ "$n_lines" -ge 2 ] && [ "$n_lines" -eq "$n_interp" ] || fail "perimage_interp_explicit: $n_interp of $n_lines graphs name an interpolation"
    done
    # The driver refuses a graph without it.
    case_run perimage_interp_omitted 2 interp_explicit PERIMAGE_ONLY=$IRIDAS PERIMAGE_FFMPEG_INTERP=omit --

    # Usage errors are exit 2, and a fault name that is not known is refused.
    case_run perimage_interp_control 0 ok PERIMAGE_ONLY=tier1/identity_2.cube -- --interp trilinear
    case_run perimage_unknown_interp 2 unknown_interp PERIMAGE_ONLY=tier1/identity_2.cube -- --interp cubic
    case_run perimage_unknown_fault_control 0 ok PERIMAGE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT= --
    case_run perimage_unknown_fault 2 harness PERIMAGE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT=bogus --
    case_run perimage_only_unknown 2 usage PERIMAGE_ONLY=tier1/nothing.cube --

    echo "per_image selftest: all cases passed"
}

# ---------------------------------------------------------------- main

interp=trilinear
selftest=0
while [ "$#" -gt 0 ]; do
    case $1 in
        --selftest) selftest=1 ;;
        --interp)
            [ "$#" -ge 2 ] || usage_error usage "--interp needs a value"
            interp=$2
            shift
            ;;
        *) usage_error usage "unknown argument $1; usage: oracle/per_image.sh [--interp trilinear|tetrahedral] | --selftest" ;;
    esac
    shift
done
case $interp in
    trilinear | tetrahedral) ;;
    *) usage_error unknown_interp "--interp $interp: use trilinear or tetrahedral" ;;
esac

if [ "$selftest" -eq 1 ]; then
    run_selftest
else
    run_driver
fi
