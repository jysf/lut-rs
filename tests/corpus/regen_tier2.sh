#!/bin/sh
# Tier 2 of the test corpus: LUTs baked with OpenColorIO's `ociobakelut` (DEC-009).
#
#   tests/corpus/regen_tier2.sh              bake every case, rewrite tier2/*.cube, the sidecars
#                                            (tier2/*.cmd) and the tier-2 block of NOTICE
#   tests/corpus/regen_tier2.sh --check      re-run the command recorded in each sidecar in a
#                                            temporary directory and compare bytes (exit 1 on a
#                                            difference, naming the file; with ORACLE_HOST=1 a
#                                            byte difference is informational, see below)
#   tests/corpus/regen_tier2.sh --adopt DIR  take the cubes named by the cases from DIR (the files
#                                            a container run produced) instead of baking, and
#                                            rewrite the sidecars and the tier-2 block of NOTICE
#   tests/corpus/regen_tier2.sh --selftest   show --check red against damaged copies, each next
#                                            to a control that passes
#
# The tools run through oracle/run.sh (the pinned container; ORACLE_HOST=1 uses the host's own
# tools for development). They are run, never read. The committed bytes are the pinned
# container's: another build of the same version (macOS, or another architecture) can print other
# digits in the last place, so a host byte difference is reported as informational and is not a
# failure; the container run (CI) is strict.
#
# Environment:
#   CORPUS_TIER2_DIR, CORPUS_NOTICE  override the directories (the self-test uses them on copies)
#   CORPUS_FRESH_DIR                 --check also copies each freshly baked cube here (CI uploads it)
#   CORPUS_STRICT=1                  a host byte difference fails too (the self-test sets it)
#   CORPUS_PRODUCED_BY               the `produced_by:` text a regeneration writes

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tier2=${CORPUS_TIER2_DIR:-$here/tier2}
notice=${CORPUS_NOTICE:-$here/NOTICE}

# The built-in configuration OCIO=ocio://default resolves to in OpenColorIO 2.6.0.
CONFIG="cg-config-v5.0.0_aces-v2.1_ocio-v2.6, built into OpenColorIO 2.6.0"

# name|arguments. The output is <name>.cube. 17 points for 3D, 1024 for the shaper, so each
# file stays near 150 KB. The colour spaces are the config's own aliases (no spaces in them).
cases() {
    cat <<'EOF'
iridas_srgb_to_g22_17|--inputspace srgb_tx --outputspace g22_rec709_tx --cubesize 17 --format iridas_cube
iridas_acescg_to_srgb_17|--inputspace ACEScg --outputspace srgb_tx --cubesize 17 --format iridas_cube
resolve_3d_acescg_to_srgb_17|--inputspace ACEScg --outputspace srgb_tx --cubesize 17 --format resolve_cube
resolve_1d_srgb_to_g22_17|--inputspace srgb_tx --outputspace g22_rec709_tx --cubesize 17 --format resolve_cube
resolve_shaper_3d_17|--inputspace ACEScg --outputspace srgb_tx --shaperspace ACEScct --shapersize 1024 --cubesize 17 --format resolve_cube
EOF
}

T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM

fail() {
    printf 'regen_tier2: %s\n' "$*" >&2
    exit 1
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

# bake DIR COMMANDLINE: run `ociobakelut ... <name>.cube` with DIR as the working directory.
# The output file is deleted first and must exist and be non-empty afterwards, so a stale
# file can never stand in for a failed run.
bake() {
    dir=$1
    line=$2
    case $line in
        "ociobakelut "*) ;;
        *) fail "sidecar command must start with ociobakelut: $line" ;;
    esac
    out=${line##* }
    case $out in
        *.cube) ;;
        *) fail "sidecar command must end with an output name ending in .cube: $line" ;;
    esac
    case $out in
        */* | .*) fail "output name must be a plain file name: $out" ;;
    esac
    rm -f "$dir/$out"
    # The arguments contain no quoted strings, so word splitting is the intended parse.
    set -f
    # shellcheck disable=SC2086
    set -- $line
    set +f
    ORACLE_MOUNT=$dir "$root/oracle/run.sh" exec env OCIO=ocio://default "$@" ||
        fail "ociobakelut failed for $out"
    [ -s "$dir/$out" ] || fail "ociobakelut wrote no $out"
}

# The version OpenColorIO's own banner prints (any file works; a 2-point identity is used).
tool_version() {
    mkdir -p "$T/ver"
    printf 'LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n' >"$T/ver/v.cube"
    ORACLE_MOUNT=$T/ver "$root/oracle/run.sh" exec env OCIO=ocio://default ociochecklut -v v.cube |
        sed -n 's/^OCIO Version: //p' | head -n 1
}

sidecar_value() {
    sed -n "s/^$2: //p" "$1" | head -n 1
}

mode=${1:-regen}
adopt_dir=${2:-}
case $mode in
    regen | --adopt)
        if [ "$mode" = --adopt ]; then
            [ -d "$adopt_dir" ] || fail "--adopt needs a directory of baked cubes"
        fi
        version=$(tool_version)
        [ -n "$version" ] || fail "could not read the OpenColorIO version"
        if [ -n "${CORPUS_PRODUCED_BY:-}" ]; then
            produced=$CORPUS_PRODUCED_BY
        elif [ "${ORACLE_HOST:-}" = 1 ] && [ "$mode" = regen ]; then
            produced="host tools ($(uname -s) $(uname -m))"
        else
            produced="the pinned container"
        fi
        mkdir -p "$tier2" "$T/bake"
        : >"$T/block"
        cases | while IFS='|' read -r name args; do
            line="ociobakelut $args $name.cube"
            if [ "$mode" = --adopt ]; then
                [ -s "$adopt_dir/$name.cube" ] || fail "--adopt: no $name.cube in $adopt_dir"
                cp "$adopt_dir/$name.cube" "$T/bake/$name.cube"
            else
                bake "$T/bake" "$line"
            fi
            cp "$T/bake/$name.cube" "$tier2/$name.cube"
            sum=$(sha256_of "$tier2/$name.cube")
            {
                printf 'command: %s\n' "$line"
                printf 'environment: OCIO=ocio://default\n'
                printf 'config: %s\n' "$CONFIG"
                printf 'ocio_version: %s\n' "$version"
                printf 'sha256: %s\n' "$sum"
                printf 'produced_by: %s\n' "$produced"
            } >"$tier2/$name.cmd"
            printf 'file: tier2/%s.cube | sha256: %s | origin: baked with ociobakelut, command in tier2/%s.cmd | config: %s | licence: BSD-3-Clause (the OpenColorIO wheel licence file; the configuration carries no separate notice)\n' \
                "$name" "$sum" "$name" "$CONFIG" >>"$T/block"
            printf 'wrote tier2/%s.cube\n' "$name"
        done
        # Rewrite the generated block of NOTICE between its markers.
        grep -q '^# BEGIN tier2' "$notice" && grep -q '^# END tier2' "$notice" ||
            fail "NOTICE has no '# BEGIN tier2' and '# END tier2' markers"
        awk -v block="$T/block" '
            /^# BEGIN tier2/ { print; while ((getline l < block) > 0) print l; skip = 1; next }
            /^# END tier2/ { skip = 0 }
            !skip { print }
        ' "$notice" >"$T/notice.new"
        cat "$T/notice.new" >"$notice"
        ;;

    --check)
        version=$(tool_version)
        mkdir -p "$T/check"
        status=0
        found=0
        for sidecar in "$tier2"/*.cmd; do
            [ -f "$sidecar" ] || continue
            found=1
            base=$(basename "$sidecar" .cmd)
            line=$(sidecar_value "$sidecar" command)
            [ -n "$line" ] || { printf 'tier2/%s.cube: sidecar has no command line\n' "$base" >&2; status=1; continue; }
            want=$(sidecar_value "$sidecar" ocio_version)
            if [ "$want" != "$version" ]; then
                printf 'tier2/%s.cube: sidecar records OpenColorIO %s but the tool reports %s\n' "$base" "$want" "$version" >&2
                status=1
                continue
            fi
            bake "$T/check" "$line"
            if [ -n "${CORPUS_FRESH_DIR:-}" ]; then
                mkdir -p "$CORPUS_FRESH_DIR"
                cp "$T/check/${line##* }" "$CORPUS_FRESH_DIR/"
            fi
            if cmp -s "$T/check/${line##* }" "$tier2/$base.cube"; then
                printf 'ok   tier2/%s.cube\n' "$base"
            else
                where=$(cmp "$T/check/${line##* }" "$tier2/$base.cube" 2>&1 | head -n 1 | sed 's/^.* differ: //')
                if [ "${ORACLE_HOST:-}" = 1 ] && [ "${CORPUS_STRICT:-}" != 1 ]; then
                    printf 'INFO tier2/%s.cube: host bytes differ from the committed container bytes (%s); not a failure on the host (README.md)\n' "$base" "$where"
                else
                    printf 'tier2/%s.cube: bytes differ from a fresh run of its sidecar command (%s)\n' "$base" "$where" >&2
                    status=1
                fi
            fi
        done
        [ "$found" -eq 1 ] || fail "no sidecars (*.cmd) in $tier2"
        exit "$status"
        ;;

    --selftest)
        # Each red case damages a copy of the committed tier 2 and expects --check to fail
        # naming the file; the control on an undamaged copy must pass.
        want_file=iridas_srgb_to_g22_17
        red() {
            label=$1 pattern=$2
            rc=0
            CORPUS_STRICT=1 CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || rc=$?
            [ "$rc" -eq 1 ] || { cat "$T/out"; fail "$label: --check exited $rc, wanted 1"; }
            grep -q "tier2/$want_file.cube: $pattern" "$T/out" || { cat "$T/out"; fail "$label: no failure naming tier2/$want_file.cube ($pattern)"; }
            printf 'ok   %s\n' "$label"
        }
        fresh() {
            rm -rf "$T/copy"
            mkdir -p "$T/copy"
            cp "$tier2"/* "$T/copy/"
        }
        fresh
        CORPUS_STRICT=1 CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || { cat "$T/out"; fail "control: --check failed on an undamaged copy"; }
        printf 'ok   control (undamaged copy passes)\n'
        # A different cube size in the sidecar command, one point either side of 17.
        for size in 16 18; do
            fresh
            sed "s/--cubesize 17/--cubesize $size/" "$T/copy/$want_file.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$want_file.cmd"
            red "sidecar command with cubesize $size" 'bytes differ'
        done
        # One appended byte in the committed cube.
        fresh
        printf '\n' >>"$T/copy/$want_file.cube"
        red "committed cube with one extra byte" 'bytes differ'
        # A sidecar that records a different tool version.
        fresh
        sed "s/^ocio_version: .*/ocio_version: 0.0.0/" "$T/copy/$want_file.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$want_file.cmd"
        red "sidecar with another OpenColorIO version" 'sidecar records OpenColorIO'
        # A sidecar whose command is not ociobakelut is refused (nothing is run).
        fresh
        sed "s/^command: ociobakelut/command: echo/" "$T/copy/$want_file.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$want_file.cmd"
        rc=0
        CORPUS_STRICT=1 CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || rc=$?
        [ "$rc" -eq 1 ] && grep -q 'must start with ociobakelut' "$T/out" || { cat "$T/out"; fail "a non-ociobakelut command was not refused"; }
        printf 'ok   sidecar command that is not ociobakelut is refused\n'
        ;;

    *)
        fail "usage: regen_tier2.sh [--check | --selftest | --adopt DIR]"
        ;;
esac
