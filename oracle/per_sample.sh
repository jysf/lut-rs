#!/bin/sh
# The per-sample OpenColorIO check (SPEC-017, DEC-009).
#
#   oracle/per_sample.sh [--interp trilinear|tetrahedral]   check every accepted corpus file, 512 points each
#   oracle/per_sample.sh --selftest             show each comparison rule red against its fault
#
# The accepted set is every tier-1 file that lut-rs accepts (lenient column accept or
# accept+warn) and OpenColorIO accepts (ocio column accept), plus every file in tier 2 and tier 3.
# For each file, examples/oracle_samples.rs writes 512 points and lut-rs's output (and a slack for
# shaped files), `oracle.py ocio-eval` evaluates the same points (`--interp linear` for trilinear;
# for tetrahedral, `--interp tetrahedral` on files with a 3D table and `linear` on 1D files, which have
# one interpolation), and
# `oracle.py compare --max-rel 1e-6` prints one ORACLE line. The last line is
#
#   PERSAMPLE files=<n> pass=<n> worst=<max e> worst_file=<name> slack_used=<total> interp=<name>
#
# Exit 0 only if every file passed; 1 for a failed comparison, a class or file-count mismatch;
# 2 for a usage or tool error. The tools come from oracle/run.sh, so ORACLE_MODE (native, the
# default, or container) picks where OpenColorIO runs; the example always runs on the host with
# cargo. In container mode the working files are under a directory mounted with ORACLE_MOUNT.
#
# Environment, for the self-test only (only `--selftest` and the cases it runs set them):
#   PERSAMPLE_MANIFEST      another manifest in place of tests/corpus/tier1/MANIFEST.tsv
#   PERSAMPLE_ONLY          check only these tier-relative names (space separated), after the
#                           file-count check on the whole list
#   PERSAMPLE_OCIO_INTERP   the interpolation OCIO is asked for, on every file (default: linear for
#                           trilinear; tetrahedral for tetrahedral, except linear on 1D files)
#   PERSAMPLE_LUTRS_INTERP  the interpolation lut-rs runs (default: the one requested)
#   PERSAMPLE_NO_SLACK      1 = compare shaped files without their slack
# LUT_RS_ORACLE_FAULT selects a fault inside the example (see examples/oracle_samples.rs).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
self=$here/per_sample.sh

# The size of the accepted set. A different count means the corpus or a manifest column moved, and
# the measurements would silently cover another set.
EXPECTED_FILES=50
# The bound of DEC-009's OCIO clause (SPEC-017): e = |a - o| / max(1, |o|), with the slack for
# shaped files.
MAX_REL=1e-6
# The classes `points` writes, in order. examples/oracle_samples.rs holds the same table.
EXPECTED_CLASSES='corner 8
node 96
centre 96
edge 96
ood 24
special 8
random 184'

usage_error() {
    echo "per_sample.sh: reason=$1 $2" >&2
    exit 2
}

# build_sampler: build the example once and set `sampler` to the binary.
build_sampler() {
    command -v cargo >/dev/null 2>&1 || usage_error harness "cargo is not on PATH"
    cargo build --quiet --release --locked --example oracle_samples --manifest-path "$root/Cargo.toml" ||
        usage_error harness "cargo build of the oracle_samples example failed"
    sampler=${CARGO_TARGET_DIR:-$root/target}/release/examples/oracle_samples
    [ -x "$sampler" ] || usage_error harness "no example binary at $sampler"
}

# ---------------------------------------------------------------- the driver

run_driver() {
    mode=$("$here/run.sh" --mode) || exit 2
    manifest=${PERSAMPLE_MANIFEST:-$root/tests/corpus/tier1/MANIFEST.tsv}
    lutrs_interp=${PERSAMPLE_LUTRS_INTERP:-$interp}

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
    count=$(wc -l <"$list" | tr -d ' ')
    if [ "$count" -ne "$EXPECTED_FILES" ]; then
        echo "per_sample.sh: reason=file_count got $count accepted files, wanted $EXPECTED_FILES" >&2
        exit 1
    fi
    if [ -n "${PERSAMPLE_ONLY:-}" ]; then
        : >"$W/only"
        for name in $PERSAMPLE_ONLY; do
            grep -qx "$name" "$list" || usage_error usage "PERSAMPLE_ONLY names $name, which is not in the accepted set"
            echo "$name" >>"$W/only"
        done
        cp "$W/only" "$list"
    fi

    build_sampler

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
        rm -f "$W/points.f32" "$W/classes.txt" "$W/lutrs.f32" "$W/slack.f32" "$W/ocio.f32"
        # The tools read a copy under the working directory, so the path is the same in every mode.
        cp "$root/tests/corpus/$name" "$W/lut.cube"

        "$sampler" points "$root/tests/corpus/$name" "$W/points.f32" "$W/classes.txt" ||
            usage_error harness "$name: the points step failed"
        if [ "$(cat "$W/classes.txt")" != "$EXPECTED_CLASSES" ]; then
            echo "per_sample.sh: reason=sample_classes $name: the sample classes are not the expected set: $(tr '\n' ',' <"$W/classes.txt")" >&2
            exit 1
        fi
        body=$("$sampler" run "$root/tests/corpus/$name" "$W/points.f32" "$W/lutrs.f32" "$W/slack.f32" "$lutrs_interp") ||
            usage_error harness "$name: the run step failed"

        # What OCIO is asked for. A 1D file has one interpolation, so a tetrahedral run asks for
        # linear there (ocio-eval refuses tetrahedral for a 1D file).
        if [ -n "${PERSAMPLE_OCIO_INTERP:-}" ]; then
            ocio_interp=$PERSAMPLE_OCIO_INTERP
        elif [ "$interp" = tetrahedral ]; then
            case $body in
                body=d1*) ocio_interp=linear ;;
                *) ocio_interp=tetrahedral ;;
            esac
        else
            ocio_interp=linear
        fi
        case $ocio_interp in
            linear) ocio_want=INTERP_LINEAR ;;
            tetrahedral) ocio_want=INTERP_TETRAHEDRAL ;;
            *) usage_error usage "PERSAMPLE_OCIO_INTERP=$ocio_interp is not linear or tetrahedral" ;;
        esac

        ocio_said=$("$here/run.sh" ocio-eval --lut "$(tool_path lut.cube)" --interp "$ocio_interp" \
            --points "$(tool_path points.f32)" --out "$(tool_path ocio.f32)") ||
            usage_error harness "$name: ocio-eval failed"
        # ocio-eval reads the selection back from the transform; the default and linear give the
        # same numbers in OCIO 2.6.0, so only this line shows that linear was asked for.
        [ "$ocio_said" = "ocio-interp=$ocio_want" ] ||
            usage_error harness "$name: OCIO reports $ocio_said, wanted ocio-interp=$ocio_want"

        # Only a shaped file gets its slack: it is the one body whose output depends on a value
        # that is itself rounded (the shaper's), so a slack on any other body would hide a fault.
        slack_arg=
        case $body in
            body=shaped*)
                if [ "${PERSAMPLE_NO_SLACK:-}" != 1 ]; then slack_arg="--slack $(tool_path slack.f32)"; fi
                ;;
        esac
        rc=0
        # slack_arg is empty or two words, so it is split on purpose.
        # shellcheck disable=SC2086
        line=$("$here/run.sh" compare "$(tool_path lutrs.f32)" "$(tool_path ocio.f32)" --kind f32 \
            --max-rel "$MAX_REL" $slack_arg) || rc=$?
        printf '%s %s\n' "$name" "$line"
        if [ "$rc" -eq 2 ]; then
            usage_error harness "$name: compare failed"
        fi
        max=$(printf '%s\n' "$line" | tr ' ' '\n' | sed -n 's/^max=//p')
        used=$(printf '%s\n' "$line" | tr ' ' '\n' | sed -n 's/^slack_used=//p')
        printf '%s %s %s\n' "$name" "$max" "${used:-0}" >>"$W/results"
        if [ "$rc" -eq 0 ]; then passed=$((passed + 1)); fi
    done <"$list"

    # The worst finite max e over the files (a file with no finite pair has max nan), and the slack
    # used in total.
    summary=$(awk '
        $2 != "nan" && (worst_file == "" || $2 + 0 > worst) { worst = $2 + 0; worst_text = $2; worst_file = $1 }
        { used += $3 }
        END { printf "worst=%s worst_file=%s slack_used=%d", (worst_file == "" ? "nan" : worst_text), (worst_file == "" ? "none" : worst_file), used }
    ' "$W/results")
    echo "PERSAMPLE files=$files pass=$passed $summary interp=$interp"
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
    #   The output is left in $T/out for further checks.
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

    # field FILE KEY: the value of KEY=... on the first ORACLE line of FILE.
    field() {
        grep '^[^ ]* ORACLE ' "$1" | head -n 1 | tr ' ' '\n' | sed -n "s/^$2=//p"
    }

    in_range() {
        awk -v v="$2" -v lo="$3" -v hi="$4" 'BEGIN { exit !(v + 0 >= lo + 0 && v + 0 <= hi + 0) }' ||
            fail "$1: $2 is outside [$3, $4]"
    }

    SHAPER=tier2/resolve_shaper_3d_17.cube

    # The sample set itself, run directly: fixed per file name (a checksum of the points file), and
    # independent of the directory the file is in. A different seed, class order or class count
    # changes the checksum, which agreement with OCIO alone would not show. The checksums are
    # platform independent (plain f64 arithmetic rounded once to f32).
    build_sampler
    points_sum() {
        # points_sum CUBE: the POSIX checksum of the points written for CUBE.
        "$sampler" points "$1" "$T/pts.f32" "$T/classes.txt" || fail "points_sum: the points step failed for $1"
        cksum <"$T/pts.f32" | awk '{ print $1 }'
    }
    check_sum() {
        got=$(points_sum "$root/tests/corpus/$1")
        [ "$got" = "$2" ] || fail "persample_points_golden: $1 has points checksum $got, wanted $2"
    }
    check_sum tier1/identity_2.cube 3347760164
    check_sum tier1/identity_1d_17.cube 3262450722
    check_sum tier2/resolve_shaper_3d_17.cube 3395754655
    check_sum tier1/domain_only.cube 4001193022
    check_sum tier1/input_range_1d.cube 1482917553
    mkdir -p "$T/elsewhere"
    cp "$root/tests/corpus/tier1/identity_2.cube" "$T/elsewhere/identity_2.cube"
    cp "$root/tests/corpus/tier1/identity_2.cube" "$T/elsewhere/renamed.cube"
    [ "$(points_sum "$T/elsewhere/identity_2.cube")" = 3347760164 ] || fail "persample_points_path: the points depend on the directory"
    [ "$(points_sum "$T/elsewhere/renamed.cube")" != 3347760164 ] || fail "persample_points_name: the points do not depend on the file name"
    printf 'ok   persample_points_golden\n'

    # The slack: zero for a plain 3D table and a 1D table, nonzero somewhere for a shaped file.
    slack_nonzero() {
        # slack_nonzero CUBE: the number of nonzero slack bytes the run step writes for CUBE.
        "$sampler" points "$1" "$T/pts.f32" "$T/classes.txt" || fail "slack_nonzero: the points step failed for $1"
        "$sampler" run "$1" "$T/pts.f32" "$T/out.f32" "$T/slack.f32" "${2:-trilinear}" >/dev/null || fail "slack_nonzero: the run step failed for $1"
        LC_ALL=C tr -d '\000' <"$T/slack.f32" | wc -c | tr -d ' '
    }
    [ "$(slack_nonzero "$root/tests/corpus/tier1/identity_17.cube")" = 0 ] || fail "persample_slack_zero: a plain 3D file has a slack"
    [ "$(slack_nonzero "$root/tests/corpus/tier1/identity_1d_17.cube")" = 0 ] || fail "persample_slack_zero: a 1D file has a slack"
    [ "$(slack_nonzero "$root/tests/corpus/tier1/gamma2_17.cube")" = 0 ] || fail "persample_slack_zero: a gamma 3D file has a slack"
    [ "$(slack_nonzero "$root/tests/corpus/$SHAPER")" -gt 0 ] || fail "persample_slack_zero: the shaped file has no slack"
    printf 'ok   persample_slack_zero\n'

    # The lut-rs side, run directly: the outputs and the slack of the shaped file, and each fault's
    # output, are pinned by checksum. Agreement with OCIO shows the outputs are right to 1e-6, the
    # slack cases show it is not zero; these pin the exact slack and the exact fault arithmetic.
    run_sum() {
        # run_sum CUBE FILE FAULT: the checksum of out.f32 or slack.f32 (FILE) written by the run step.
        "$sampler" points "$1" "$T/pts.f32" "$T/classes.txt" || fail "run_sum: the points step failed for $1"
        LUT_RS_ORACLE_FAULT=$3 "$sampler" run "$1" "$T/pts.f32" "$T/out.f32" "$T/slack.f32" "${4:-trilinear}" >/dev/null ||
            fail "run_sum: the run step failed for $1"
        cksum <"$T/$2" | awk '{ print $1 }'
    }
    check_run() {
        # CUBE is a corpus-relative name, or an absolute path (the crafted file below).
        case $1 in
            /*) cube_path=$1 ;;
            *) cube_path=$root/tests/corpus/$1 ;;
        esac
        got=$(run_sum "$cube_path" "$2" "$3" "${5:-trilinear}")
        [ "$got" = "$4" ] || fail "persample_run_golden: $1 $2 under fault '$3' has checksum $got, wanted $4"
    }
    # SPEC-021: a crafted shaped file, written here (it is not a corpus file). Its 1D shaper has
    # outputs in [-1, 1] on all three channels (red and blue linear, green the sign-keeping
    # square), so the sample set reaches negative shaper outputs, where the slack's negative
    # branch (`ordered` and `step_ulp`) runs; no corpus shaper output is negative. Its 3D table
    # covers [-1, 1] and is scaled by 1000, so a sign slip in the slack's ULP steps lifts the slack
    # to about 1000 and the pinned checksums change. It is also offset by 1000: at magnitudes of 1000
    # to 2250 the table's output moves in whole `f32` steps of 6e-5 to 1.2e-4, so the rounding of the
    # output is not monotone in the shaper step, and at a few samples the 1 ULP step (not the 2 ULP
    # one) is the largest, which is what makes dropping either 1 ULP step change the slack. Every
    # value is exact in `f32` and in `awk`, so the file is the same on every
    # platform (its own checksum is pinned).
    CRAFT=$T/crafted_negative_shaper.cube
    awk 'BEGIN {
        print "LUT_1D_SIZE 17"
        print "LUT_3D_SIZE 5"
        print "LUT_3D_INPUT_RANGE -1 1"
        for (i = 0; i < 17; i++) {
            m = -1 + i / 8
            a = (m < 0) ? -m : m
            printf "%.6f %.6f %.6f\n", m, m * a, m
        }
        for (k = 0; k < 5; k++) for (j = 0; j < 5; j++) for (i = 0; i < 5; i++) {
            u = (i - 2) / 2; v = (j - 2) / 2; w = (k - 2) / 2
            printf "%.6f %.6f %.6f\n", 1000 + 1000 * (u * u + 0.5 * v), 1000 + 1000 * (v * v - 0.5 * w), 1000 + 1000 * (w * w + 0.5 * u * v)
        }
    }' >"$CRAFT"
    [ "$(cksum <"$CRAFT" | awk '{ print $1 }')" = 1409842056 ] || fail "persample_crafted_file: the crafted file has checksum $(cksum <"$CRAFT" | awk '{ print $1 }')"
    [ "$(slack_nonzero "$CRAFT")" -gt 0 ] || fail "persample_crafted_file: the crafted file has no slack"
    check_run $SHAPER out.f32 "" 2253536397
    check_run $SHAPER slack.f32 "" 3238835723
    check_run $SHAPER out.f32 shaper-ulp:1 153786187
    check_run $SHAPER slack.f32 shaper-ulp:1 3238835723
    check_run tier1/identity_17.cube out.f32 bump:1e-3 1263246600
    check_run tier1/identity_2.cube out.f32 "" 3468624568
    check_run tier1/identity_2.cube out.f32 nan-out 325131430
    check_run $SHAPER out.f32 "" 3992569863 tetrahedral
    check_run $SHAPER slack.f32 "" 3062016179 tetrahedral
    # The crafted file, under both interpolations.
    check_run "$CRAFT" out.f32 "" 3924650486
    check_run "$CRAFT" slack.f32 "" 1321941849
    check_run "$CRAFT" out.f32 "" 3544694894 tetrahedral
    check_run "$CRAFT" slack.f32 "" 1480592579 tetrahedral
    printf 'ok   persample_run_golden\n'
    for bogus in drop-class:bogus bump:x shaper-ulp:x; do
        rc=0
        LUT_RS_ORACLE_FAULT=$bogus "$sampler" points "$root/tests/corpus/tier1/identity_2.cube" "$T/pts.f32" "$T/classes.txt" 2>/dev/null || rc=$?
        [ "$rc" -eq 2 ] || fail "persample_bad_fault: $bogus gave exit $rc, wanted 2"
    done
    printf 'ok   persample_bad_fault\n'

    case_run persample_control 0 ok --
    grep -q '^PERSAMPLE files=50 pass=50 ' "$T/out" || fail "persample_control: no PERSAMPLE summary of 50 passing files"
    # The summary line agrees with the per-file lines it summarises (worst file and figure, and the
    # slack total), worked out here from the ORACLE lines.
    awk '
        / ORACLE / {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^max=/) { m = substr($i, 5) + 0; mt = substr($i, 5) }
                if ($i ~ /^slack_used=/) { used += substr($i, 12) }
            }
            if (m > worst) { worst = m; worst_text = mt; worst_file = $1 }
        }
        END { printf "worst=%s worst_file=%s slack_used=%d\n", worst_text, worst_file, used }
    ' "$T/out" >"$T/want-summary"
    grep -q "^PERSAMPLE files=50 pass=50 $(cat "$T/want-summary") interp=trilinear\$" "$T/out" ||
        fail "persample_control: the summary is not $(cat "$T/want-summary"): $(tail -n 1 "$T/out")"

    # bump:2e-6 raises the first finite output component by 2e-6 * max(1, |v|), over the bound of 1e-6.
    case_run persample_bump_over 1 max_rel PERSAMPLE_ONLY=tier1/saturation_half_17.cube LUT_RS_ORACLE_FAULT=bump:2e-6 --
    in_range "persample_bump_over max" "$(field "$T/out" max)" 1.9e-6 2.3e-6
    case_run persample_bump_under 0 ok PERSAMPLE_ONLY=tier1/saturation_half_17.cube LUT_RS_ORACLE_FAULT=bump:5e-7 --
    in_range "persample_bump_under max" "$(field "$T/out" max)" 4.5e-7 6.0e-7
    # Close to the bound on both sides (a rounding of the output adds at most about 1.2e-7), so the
    # bound is 1e-6 and not anything between 5e-7 and 2e-6.
    case_run persample_bump_just_under 0 ok PERSAMPLE_ONLY=tier1/saturation_half_17.cube LUT_RS_ORACLE_FAULT=bump:8e-7 --
    case_run persample_bump_just_over 1 max_rel PERSAMPLE_ONLY=tier1/saturation_half_17.cube LUT_RS_ORACLE_FAULT=bump:1.3e-6 --

    # The slack is for shaped files only: the same fault on a plain 3D file or a 1D file must still fail.
    case_run persample_slack_not_global 1 max_rel PERSAMPLE_ONLY=tier1/identity_17.cube LUT_RS_ORACLE_FAULT=bump:2e-6 --
    case_run persample_slack_not_global_control 0 ok PERSAMPLE_ONLY=tier1/identity_17.cube --
    case_run persample_slack_not_1d 1 max_rel PERSAMPLE_ONLY=tier1/identity_1d_17.cube LUT_RS_ORACLE_FAULT=bump:2e-6 --

    # The shaper file: passes with the slack, fails without it, and fails for a 16 ULP fault.
    case_run persample_shaper_control 0 ok PERSAMPLE_ONLY=$SHAPER --
    case_run persample_shaper_fault 1 max_rel PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=shaper-ulp:16 --
    case_run persample_shaper_needs_slack 1 max_rel PERSAMPLE_ONLY=$SHAPER PERSAMPLE_NO_SLACK=1 --
    # The slack is tight: no fault passes, and 1 ULP, 4 ULP and -16 ULP of shaper fault each fail.
    case_run persample_shaper_ulp_0 0 ok PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=shaper-ulp:0 --
    case_run persample_shaper_ulp_1 1 max_rel PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=shaper-ulp:1 --
    case_run persample_shaper_ulp_4 1 max_rel PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=shaper-ulp:4 --
    case_run persample_shaper_ulp_minus_16 1 max_rel PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=shaper-ulp:-16 --

    # A wrong interpolation on OCIO's side: tetrahedral against lut-rs trilinear, on a file that is
    # neither separable nor affine.
    case_run persample_wrong_interp_control 0 ok PERSAMPLE_ONLY=tier2/iridas_acescg_to_srgb_17.cube --
    case_run persample_wrong_interp 1 max_rel PERSAMPLE_ONLY=tier2/iridas_acescg_to_srgb_17.cube PERSAMPLE_OCIO_INTERP=tetrahedral --

    # SPEC-018: tetrahedral. OCIO is asked for tetrahedral on files with a 3D table and for linear on
    # 1D files (which have one interpolation), and lut-rs runs the same interpolation, in the result
    # and in the slack. Each fault below sits next to a control that passes.
    case_run persample_tetra_control 0 ok -- --interp tetrahedral
    grep -q '^PERSAMPLE files=50 pass=50 .* interp=tetrahedral$' "$T/out" ||
        fail "persample_tetra_control: no PERSAMPLE summary of 50 passing files with interp=tetrahedral: $(tail -n 1 "$T/out")"
    IRIDAS=tier2/iridas_acescg_to_srgb_17.cube
    case_run persample_tetra_lutrs_trilinear_control 0 ok PERSAMPLE_ONLY=$IRIDAS -- --interp tetrahedral
    # lut-rs trilinear against OCIO tetrahedral: the nearest wrong run of a tetrahedral check.
    case_run persample_tetra_lutrs_trilinear 1 max_rel PERSAMPLE_ONLY=$IRIDAS PERSAMPLE_LUTRS_INTERP=trilinear -- --interp tetrahedral
    case_run persample_tetra_slack_wrong_interp_control 0 ok PERSAMPLE_ONLY=$SHAPER -- --interp tetrahedral
    # The slack worked out with trilinear during a tetrahedral run is the wrong slack for this file.
    case_run persample_tetra_slack_wrong_interp 1 max_rel PERSAMPLE_ONLY=$SHAPER LUT_RS_ORACLE_FAULT=slack-trilinear -- --interp tetrahedral
    # A 1D file in a tetrahedral run reaches OCIO as linear (the driver reads the selection back
    # from the transform and exits 2 on a mismatch); asking OCIO for tetrahedral there is refused.
    case_run persample_tetra_d1_linear 0 ok PERSAMPLE_ONLY=tier1/identity_1d_17.cube -- --interp tetrahedral
    case_run persample_tetra_d1_asked_tetrahedral 2 harness PERSAMPLE_ONLY=tier1/identity_1d_17.cube PERSAMPLE_OCIO_INTERP=tetrahedral -- --interp tetrahedral
    grep -q "tetrahedral' for a 1D LUT" "$T/out" || fail "persample_tetra_d1_asked_tetrahedral: ocio-eval's refusal is not in the output: $(tail -n 3 "$T/out")"
    # A file whose size keywords come in the other order (3D before 1D) is a 3D file for OCIO too.
    case_run persample_header_order 0 ok PERSAMPLE_ONLY=tier1/shaper_3d_reversed.cube -- --interp tetrahedral
    # The summary names the interpolation of the run.
    case_run persample_interp_in_summary_tetrahedral 0 ok PERSAMPLE_ONLY=tier1/identity_2.cube -- --interp tetrahedral
    grep -q '^PERSAMPLE .* interp=tetrahedral$' "$T/out" || fail "persample_interp_in_summary: the tetrahedral summary has no interp=tetrahedral: $(tail -n 1 "$T/out")"
    case_run persample_interp_in_summary_trilinear 0 ok PERSAMPLE_ONLY=tier1/identity_2.cube -- --interp trilinear
    grep -q '^PERSAMPLE .* interp=trilinear$' "$T/out" || fail "persample_interp_in_summary: the trilinear summary has no interp=trilinear: $(tail -n 1 "$T/out")"

    # A class missing from the sample set.
    case_run persample_missing_class 1 sample_classes PERSAMPLE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT=drop-class:node --

    # The file count: a manifest copy with one accepted row marked as rejected by OCIO.
    cp "$root/tests/corpus/tier1/MANIFEST.tsv" "$T/manifest-good.tsv"
    awk -F'\t' -v OFS='\t' '$1 == "identity_2.cube" { $5 = "reject damaged" } { print }' \
        "$root/tests/corpus/tier1/MANIFEST.tsv" >"$T/manifest-bad.tsv"
    if cmp -s "$T/manifest-good.tsv" "$T/manifest-bad.tsv"; then fail "persample_file_count: the damaged manifest equals the good one"; fi
    case_run persample_file_count_control 0 ok PERSAMPLE_MANIFEST="$T/manifest-good.tsv" PERSAMPLE_ONLY=tier1/identity_2.cube --
    case_run persample_file_count 1 file_count PERSAMPLE_MANIFEST="$T/manifest-bad.tsv" PERSAMPLE_ONLY=tier1/identity_2.cube --
    grep -q 'got 49' "$T/out" || fail "persample_file_count: the message does not give the count: $(tail -n 2 "$T/out")"
    grep -q 'wanted 50' "$T/out" || fail "persample_file_count: the message does not give the wanted count: $(tail -n 2 "$T/out")"

    # A non-finite output where OCIO gives a finite one. The control (NaN against NaN in the specials
    # class) is every passing case above.
    case_run persample_nonfinite 1 nonfinite PERSAMPLE_ONLY=tier1/identity_17.cube LUT_RS_ORACLE_FAULT=nan-out --

    # Usage errors are exit 2.
    case_run persample_interp_control 0 ok PERSAMPLE_ONLY=tier1/identity_2.cube -- --interp trilinear
    case_run persample_unknown_interp 2 unknown_interp PERSAMPLE_ONLY=tier1/identity_2.cube -- --interp cubic
    case_run persample_unknown_fault_control 0 ok PERSAMPLE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT= --
    case_run persample_unknown_fault 2 harness PERSAMPLE_ONLY=tier1/identity_2.cube LUT_RS_ORACLE_FAULT=bogus --

    # The header reader: a lower-case keyword file and a UTF-8 comment file both reach OCIO.
    case_run persample_header_reader_case 0 ok PERSAMPLE_ONLY=tier1/keyword_case.cube --
    case_run persample_header_reader_utf8 0 ok PERSAMPLE_ONLY=tier1/comment_non_ascii.cube --

    echo "per_sample selftest: all cases passed"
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
        *) usage_error usage "unknown argument $1; usage: oracle/per_sample.sh [--interp trilinear|tetrahedral] | --selftest" ;;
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
