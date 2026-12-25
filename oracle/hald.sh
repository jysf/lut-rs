#!/bin/sh
# The ffmpeg check of `lut_from_hald` (SPEC-033, DEC-009's ffmpeg row).
#
#   oracle/hald.sh             check the looks of oracle/hald_looks.tsv at six Hald levels
#   oracle/hald.sh --selftest  show each check red against its fault, next to a control
#
# A Hald CLUT image of level L is L^3 by L^3 pixels (P-07). For each look of oracle/hald_looks.tsv
# (10) and each level of LEVELS (2, 3, 4, 6, 8 and 16), `oracle.py hald-make` has ffmpeg make the
# image: `haldclutsrc` in rgb48le (its default rgb24 is off by up to 548 codes) with the look applied
# by `lut3d` (tetrahedral, rgb48le). Then, for each of tetrahedral and trilinear, the seed-20 image
# of per_image.sh goes through ffmpeg's `haldclut` (`oracle.py hald-apply`, the interpolation written
# in the graph) and through lut-rs (examples/oracle_hald.rs: `lut_from_hald` on the image decoded as
# v / 65535, then `apply_u16` and `apply_f32` on v / 65535). Two bounds, as per_image.sh (DEC-009):
#
#   oracle.py compare --kind u16 --max-codes 1        apply_u16 against ffmpeg's code
#   oracle.py compare-floor --scale 65535 --low -0.05 --high 1.05
#                                                     x - b, with x = apply_f32's output times 65535
#                                                     and b ffmpeg's code (round-down floor)
#
# No skip file: a 16-bit Hald table holds [0, 1], so no output reaches per_image.sh's overflow skip.
# Each level also has an identity check: the identity image `haldclutsrc` makes, read by
# `lut_from_hald`, is within one code of k * 65535 / (N - 1) at every node (`oracle_hald identity`).
#
# One line per comparison, then
#
#   HALD looks=<n> levels=<n> comparisons=<n> pass=<n> identity=<n> identity_worst=<codes> worst_low=<x-b> worst_high=<x-b> worst_look=<name> worst_level=<L> worst_interp=<name>
#
# `worst_look`, `worst_level` and `worst_interp` name the comparison that comes closest to either
# end of the floor bound. Exactly EXPECTED_LOOKS rows must be listed (reason=look_count), none twice
# (reason=look_repeat); after the loops the comparisons must number looks x EXPECTED_LEVELS x 2
# (reason=comparison_count), the identity checks EXPECTED_LEVELS (reason=identity_count) and the
# distinct levels EXPECTED_LEVELS (reason=level_count). The lists are also pinned by content in
# oracle/LIST_PINS (a count is not a pin): the look rows by hash (reason=list_pin, checked after the
# count and repeat checks and before HALD_ONLY narrows the list) and the levels that ran by value
# (reason=level_set, checked after the distinct-level count).
#
# Exit 0 only if every check passed; 1 for a failed comparison (the compare tool's reason:
# max_codes, floor_low or floor_high), a failed identity check (reason=identity), a count
# mismatch, a hash of the look rows other than HALD_LOOKS_SHA256 (reason=list_pin) or a set of
# levels that ran other than HALD_LEVELS (reason=level_set); 2 for a usage or tool error. The tools come from oracle/run.sh, so ORACLE_MODE (native,
# the default, or container) picks where ffmpeg runs; the example always runs on the host with
# cargo. In container mode the working files are under a directory mounted with ORACLE_MOUNT.
#
# Environment, for the self-test only (only `--selftest` and the cases it runs set them):
#   HALD_LOOKS           another look list in place of oracle/hald_looks.tsv
#   HALD_LEVELS          the levels, in place of "2 3 4 6 8 16" (separated by spaces or commas)
#   HALD_ONLY            check only these row numbers (1-based, separated by spaces or commas), after
#                        the look count and repeat checks on the whole list
#   HALD_FFMPEG_FAULT    `trilinear`: the driver asks hald-apply for trilinear when tetrahedral is
#                        wanted (read here, not in oracle.py, so it works in container mode too;
#                        oracle/run.sh removes it before running oracle.py or a tool in host and
#                        native mode, and the container never receives it, so a read there never sees it)
# LUT_RS_ORACLE_FAULT selects a fault inside the example (see examples/oracle_hald.rs).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/hald.sh

# sha256_stdin: the sha256 of standard input, 64 hex digits. The same two tools in the same order as
# sha256_of in oracle/native.sh, which cannot be sourced (it runs commands when it is read).
sha256_stdin() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum | cut -d' ' -f1
    else
        shasum -a 256 | cut -d' ' -f1
    fi
}

# The number of listed looks. A different count means the list was edited (or damaged), and the
# measurements would silently cover another set.
EXPECTED_LOOKS=10
# The levels run: 2, 3, 4, 6, 8 and 16 (sizes 4, 9, 16, 36, 64 and 256). A repeated level still
# passes the comparison count, so the run counts the distinct levels as well.
EXPECTED_LEVELS=6
LEVELS=$(printf '%s' "${HALD_LEVELS:-2 3 4 6 8 16}" | tr ',' ' ')
# The image: per_image.sh's (SPEC-020 fact list).
IMG_W=256
IMG_H=256
IMG_SEED=20
# DEC-009's ffmpeg row, as per_image.sh has it.
MAX_CODES=1
FLOOR_SCALE=65535
FLOOR_LOW=-0.05
FLOOR_HIGH=1.05
# `compare-floor` needs a skip threshold; ffmpeg's float to integer conversion overflows from an
# output times 65535 of 2^31, which a table over [0, 1] never reaches.
SKIP_AT=2147483648

usage_error() {
    echo "hald.sh: reason=$1 $2" >&2
    exit 2
}

# read_pins: PIN_LEVELS and PIN_LOOKS_SHA256 from oracle/LIST_PINS. The file is sourced in a
# subshell because its HALD_LEVELS is also the self-test's override variable.
read_pins() {
    # shellcheck disable=SC1091
    PIN_LEVELS=$(. "$here/LIST_PINS" && printf '%s' "$HALD_LEVELS") ||
        usage_error harness "cannot read HALD_LEVELS from oracle/LIST_PINS"
    # shellcheck disable=SC1091
    PIN_LOOKS_SHA256=$(. "$here/LIST_PINS" && printf '%s' "$HALD_LOOKS_SHA256") ||
        usage_error harness "cannot read HALD_LOOKS_SHA256 from oracle/LIST_PINS"
}

# ---------------------------------------------------------------- the driver

# build_tool: build the example once and set `haldtool` to the binary.
build_tool() {
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_hald --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_hald example failed"
    haldtool=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_hald
    [ -x "$haldtool" ] || usage_error harness "no example binary at $haldtool"
}

run_driver() {
    read_pins
    mode=$("$here/run.sh" --mode) || exit 2
    looks=${HALD_LOOKS:-$here/hald_looks.tsv}

    W=$(mktemp -d)
    trap 'rm -rf "$W"' EXIT INT TERM

    # The rows: comment and blank lines are skipped; each row is one tier-relative look.
    awk -F'\t' '!/^#/ && NF > 0 { print $1 }' "$looks" >"$W/list"
    count=$(wc -l <"$W/list" | tr -d ' ')
    if [ "$count" -ne "$EXPECTED_LOOKS" ]; then
        echo "hald.sh: reason=look_count got $count wanted $EXPECTED_LOOKS" >&2
        exit 1
    fi
    repeated=$(sort "$W/list" | uniq -d | head -n 1)
    if [ -n "$repeated" ]; then
        echo "hald.sh: reason=look_repeat $repeated is listed twice" >&2
        exit 1
    fi
    # The count and the repeat check do not say which looks ran: a row replaced by another keeps
    # both. The rows are pinned by hash, on the whole list, before HALD_ONLY narrows it.
    got_looks=$(sha256_stdin <"$W/list")
    if [ "$got_looks" != "$PIN_LOOKS_SHA256" ]; then
        echo "hald.sh: reason=list_pin got $got_looks wanted $PIN_LOOKS_SHA256" >&2
        exit 1
    fi
    if [ -n "${HALD_ONLY:-}" ]; then
        : >"$W/only"
        for row in $(printf '%s' "$HALD_ONLY" | tr ',' ' '); do
            case $row in
                '' | *[!0-9]*) usage_error usage "HALD_ONLY names $row, which is not a row number" ;;
            esac
            [ "$row" -ge 1 ] && [ "$row" -le "$count" ] || usage_error usage "HALD_ONLY names row $row, which is not in 1 to $count"
            sed -n "${row}p" "$W/list" >>"$W/only"
        done
        cp "$W/only" "$W/list"
    fi

    build_tool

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

    # The identity check of each level: the image ffmpeg makes with no look, read by lut-rs.
    : >"$W/identity"
    identity_failed=0
    for level in $LEVELS; do
        "$here/run.sh" hald-make --level "$level" --out "$(tool_path id.hald)" >/dev/null ||
            usage_error harness "hald-make failed at level $level (identity)"
        rc=0
        "$haldtool" identity "$level" "$W/id.hald" >"$W/said" 2>&1 || rc=$?
        cat "$W/said"
        if [ "$rc" -eq 2 ]; then
            usage_error harness "the example failed at level $level (identity): $(tr '\n' ' ' <"$W/said")"
        fi
        worst=$(tr ' ' '\n' <"$W/said" | sed -n 's/^worst_codes=//p' | head -n 1)
        printf '%s %s\n' "$level" "$worst" >>"$W/identity"
        if [ "$rc" -ne 0 ]; then
            identity_failed=$((identity_failed + 1))
            echo "hald.sh: reason=identity level $level is not within one code of the identity" >&2
        fi
    done

    : >"$W/results"
    nlooks=0
    comparisons=0
    passed=0
    while IFS= read -r name; do
        nlooks=$((nlooks + 1))
        # The tools read a copy under the working directory, so the path is the same in every mode.
        cp "$root/tests/corpus/$name" "$W/lut.cube"
        for level in $LEVELS; do
            rm -f "$W/look.hald"
            "$here/run.sh" hald-make --level "$level" --lut "$(tool_path lut.cube)" --out "$(tool_path look.hald)" >/dev/null ||
                usage_error harness "$name: hald-make failed at level $level"
            for interp in tetrahedral trilinear; do
                rm -f "$W/lutrs.u16" "$W/lutrs.f32" "$W/ff.rgb48"
                # Self-test fault on ffmpeg's side: ask for trilinear where tetrahedral is wanted.
                # Decided here, in the driver, because in container mode oracle.py runs where the
                # environment is not passed.
                ff_interp=$interp
                if [ "${HALD_FFMPEG_FAULT:-}" = trilinear ] && [ "$interp" = tetrahedral ]; then ff_interp=trilinear; fi
                graph=$("$here/run.sh" hald-apply --level "$level" --hald "$(tool_path look.hald)" --in "$(tool_path in.rgb48)" \
                    --size "${IMG_W}x${IMG_H}" --interp "$ff_interp" --out "$(tool_path ff.rgb48)") ||
                    usage_error harness "$name: hald-apply failed at level $level ($interp)"
                "$haldtool" apply "$level" "$W/look.hald" "$W/in.rgb48" "$W/lutrs.u16" "$W/lutrs.f32" "$interp" >"$W/said" 2>&1 ||
                    usage_error harness "$name: the example failed at level $level ($interp): $(tr '\n' ' ' <"$W/said")"
                rc_codes=0
                codes=$("$here/run.sh" compare "$(tool_path lutrs.u16)" "$(tool_path ff.rgb48)" --kind u16 --max-codes "$MAX_CODES") || rc_codes=$?
                rc_floor=0
                floor=$("$here/run.sh" compare-floor "$(tool_path lutrs.f32)" "$(tool_path ff.rgb48)" \
                    --scale "$FLOOR_SCALE" --low "$FLOOR_LOW" --high "$FLOOR_HIGH" --skip-at "$SKIP_AT") || rc_floor=$?
                printf '%s level=%s interp=%s %s %s %s\n' "$name" "$level" "$interp" "$graph" "$codes" "$floor"
                if [ "$rc_codes" -eq 2 ] || [ "$rc_floor" -eq 2 ]; then
                    usage_error harness "$name: compare failed at level $level ($interp)"
                fi
                min_d=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^min_d=//p')
                max_d=$(printf '%s\n' "$floor" | tr ' ' '\n' | sed -n 's/^max_d=//p')
                printf '%s %s %s %s %s\n' "$name" "$level" "$interp" "$min_d" "$max_d" >>"$W/results"
                comparisons=$((comparisons + 1))
                if [ "$rc_codes" -eq 0 ] && [ "$rc_floor" -eq 0 ]; then
                    passed=$((passed + 1))
                else
                    echo "hald.sh: $name at level $level ($interp) is outside the bounds of ffmpeg's haldclut (reasons are on the ORACLE lines above)" >&2
                fi
            done
        done
    done <"$W/list"

    # Exactly one comparison per look, level and interpolation must have run, one identity check per
    # level, and the levels must be EXPECTED_LEVELS different ones (a repeated level passes the
    # first count).
    wanted=$((nlooks * EXPECTED_LEVELS * 2))
    if [ "$comparisons" -ne "$wanted" ]; then
        echo "hald.sh: reason=comparison_count got $comparisons wanted $wanted" >&2
        exit 1
    fi
    identities=$(wc -l <"$W/identity" | tr -d ' ')
    if [ "$identities" -ne "$EXPECTED_LEVELS" ]; then
        echo "hald.sh: reason=identity_count got $identities wanted $EXPECTED_LEVELS" >&2
        exit 1
    fi
    distinct=$(awk '{ print $2 }' "$W/results" | sort -u | wc -l | tr -d ' ')
    if [ "$distinct" -ne "$EXPECTED_LEVELS" ]; then
        echo "hald.sh: reason=level_count got $distinct wanted $EXPECTED_LEVELS" >&2
        exit 1
    fi
    # The levels that ran, from the results, against the pin: another sixth level keeps every count.
    got_levels=$(awk '{ print $2 }' "$W/results" | sort -n -u | tr '\n' ' ' | sed 's/ $//')
    if [ "$got_levels" != "$PIN_LEVELS" ]; then
        echo "hald.sh: reason=level_set got \"$got_levels\" wanted \"$PIN_LEVELS\"" >&2
        exit 1
    fi

    # The extremes of x - b, the comparison closest to either end of the bound, and the worst
    # identity distance.
    summary=$(awk -v lo="$FLOOR_LOW" -v hi="$FLOOR_HIGH" '
        {
            if (wl == "" || $4 + 0 < wl + 0) { wl = $4 }
            if (wh == "" || $5 + 0 > wh + 0) { wh = $5 }
            m1 = $4 - lo; m2 = hi - $5; m = (m1 < m2) ? m1 : m2
            if (wf == "" || m < wm) { wm = m; wf = $1; wlv = $2; wi = $3 }
        }
        END { printf "worst_low=%s worst_high=%s worst_look=%s worst_level=%s worst_interp=%s", (wl == "" ? "nan" : wl), (wh == "" ? "nan" : wh), (wf == "" ? "none" : wf), (wf == "" ? "none" : wlv), (wf == "" ? "none" : wi) }
    ' "$W/results")
    identity_worst=$(awk '{ if (w == "" || $2 + 0 > w + 0) w = $2 } END { print (w == "" ? "nan" : w) }' "$W/identity")
    echo "HALD looks=$nlooks levels=$distinct comparisons=$comparisons pass=$passed identity=$identities identity_worst=$identity_worst $summary"
    [ "$passed" -eq "$comparisons" ] || exit 1
    [ "$identity_failed" -eq 0 ] || exit 1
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

    # The row numbers: 1 is gamma2_17 (worst x - b 1.0085, channels independent), 7 is
    # iridas_acescg_to_srgb_17 (trilinear and tetrahedral differ there, so the layout and
    # interpolation faults show on it, SPEC-033 probe 3).
    ROW_GAMMA=1
    ROW_ACESCG=7

    # The control: rows 1 and 7, every level, both interpolations, within the bounds. The summary
    # line agrees with the per-comparison lines it summarises.
    case_run hald_control 0 ok HALD_ONLY=1,7 --
    grep -q '^HALD looks=2 levels=6 comparisons=24 pass=24 identity=6 ' "$T/out" ||
        fail "hald_control: no HALD summary of 24 passing comparisons: $(tail -n 1 "$T/out")"
    awk '
        / ORACLE kind=floor / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^min_d=/) { lo = substr($i, 7) }
                if ($i ~ /^max_d=/) { hi = substr($i, 7) }
            }
            if (!seen || lo + 0 < wl + 0) { wl = lo }
            if (!seen || hi + 0 > wh + 0) { wh = hi }
            seen = 1
        }
        END { printf "worst_low=%s worst_high=%s\n", wl, wh }
    ' "$T/out" >"$T/want-summary"
    # The summary carries the same numbers, as the same text, as the floor lines.
    got_low=$(tr ' ' '\n' <"$T/out" | sed -n 's/^worst_low=//p' | tail -n 1)
    got_high=$(tr ' ' '\n' <"$T/out" | sed -n 's/^worst_high=//p' | tail -n 1)
    [ -n "$got_low" ] && [ "worst_low=$got_low worst_high=$got_high" = "$(cat "$T/want-summary")" ] ||
        fail "hald_control: the summary (worst_low=$got_low worst_high=$got_high) is not the floor lines' ($(cat "$T/want-summary"))"

    # Layout and interpolation, each on row 7, each next to the control (exit 0, above): the code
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

    # The code check on its own: apply_u16's output 2 codes high is within the floor bound (the
    # floor reads apply_f32, which this fault leaves alone), so only `compare --kind u16` can
    # fail it. Row 1, whose floor figures are the narrowest.
    case_run hald_codes_up_control 0 ok HALD_ONLY=$ROW_GAMMA --
    case_run hald_codes_up 1 max_codes HALD_ONLY=$ROW_GAMMA LUT_RS_ORACLE_FAULT=hald-codes-up --
    grep -q 'ORACLE kind=floor ' "$T/out" || fail "hald_codes_up: no floor line: $(tail -n 3 "$T/out")"
    if grep 'ORACLE kind=floor ' "$T/out" | grep -vq 'reason=ok'; then fail "hald_codes_up: a floor line is not ok: $(grep 'ORACLE kind=floor ' "$T/out" | grep -v 'reason=ok' | head -n 1)"; fi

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
    grep -q 'got 9 wanted 10' "$T/out" || fail "hald_look_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run hald_look_repeat 1 look_repeat HALD_LOOKS="$T/looks-repeat.tsv" HALD_ONLY=$ROW_GAMMA --
    grep -q 'tier1/gamma2_17.cube' "$T/out" || fail "hald_look_repeat: the message does not name the repeated row: $(tail -n 2 "$T/out")"

    # The look list: row 10 replaced by tier1/number_1e37.cube (the row the list held before
    # e812e87) keeps the count of 10 and repeats nothing, so only the pin on the rows
    # (oracle/LIST_PINS) can fail it. The control is hald_look_control above.
    { sed '$d' "$T/looks-good.tsv"; echo tier1/number_1e37.cube; } >"$T/looks-substitute.tsv"
    if cmp -s "$T/looks-good.tsv" "$T/looks-substitute.tsv"; then fail "hald_look_substitute: the substitute list equals the good one"; fi
    case_run hald_look_substitute 1 list_pin HALD_LOOKS="$T/looks-substitute.tsv" HALD_ONLY=$ROW_GAMMA --
    if grep -Eq 'reason=look_count|reason=look_repeat' "$T/out"; then fail "hald_look_substitute: a count check fired, so the case does not test the pin: $(tail -n 2 "$T/out")"; fi

    # The level counts: five of six levels pass every comparison they make, so only the count of
    # comparisons fails it; a repeated level passes that count, so only the count of distinct levels
    # fails it.
    case_run hald_level_control 0 ok HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8,16 --
    case_run hald_level_count 1 comparison_count HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8 --
    grep -q 'got 10 wanted 12' "$T/out" || fail "hald_level_count: the message does not give the counts: $(tail -n 2 "$T/out")"
    case_run hald_level_repeat 1 level_count HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8,8 --
    grep -q 'got 5 wanted 6' "$T/out" || fail "hald_level_repeat: the message does not give the counts: $(tail -n 2 "$T/out")"

    # Another sixth level keeps every count, so only the levels themselves (oracle/LIST_PINS) can
    # fail it. The control is hald_level_control above.
    case_run hald_level_other 1 level_set HALD_ONLY=$ROW_GAMMA HALD_LEVELS=2,3,4,6,8,15 --
    grep -q 'got "2 3 4 6 8 15" wanted "2 3 4 6 8 16"' "$T/out" || fail "hald_level_other: the message does not give the levels: $(tail -n 2 "$T/out")"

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
