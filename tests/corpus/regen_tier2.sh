#!/bin/sh
# Tier 2 of the test corpus: LUTs baked with OpenColorIO's `ociobakelut` (DEC-009).
#
#   tests/corpus/regen_tier2.sh              bake every case, rewrite tier2/*.cube, the sidecars
#                                            (tier2/*.cmd) and the tier-2 block of NOTICE
#   tests/corpus/regen_tier2.sh --check      re-run the command recorded in each sidecar in a
#                                            temporary directory and compare bytes (exit 1 on a
#                                            difference, naming the file; with host tools a
#                                            byte difference in the three files known to differ
#                                            is informational, see below)
#   tests/corpus/regen_tier2.sh --adopt DIR  take the cubes named by the cases from DIR (the files
#                                            a container run produced) instead of baking, and
#                                            rewrite the sidecars and the tier-2 block of NOTICE
#   tests/corpus/regen_tier2.sh --selftest   show --check red against damaged copies, each next
#                                            to a control that passes
#
# The tools run through oracle/run.sh (the pinned container; ORACLE_HOST=1 uses the host's own
# tools for development). They are run, never read. The committed bytes are the pinned
# container's: another build of the same version (macOS, or another architecture) can print other
# digits in the last place. With host or native tools a byte difference is informational only
# for the files whose sidecar says `host_differs: yes`; every committed cube is first checked
# against its sidecar sha256 (always strict), and the container run is strict for every file.
# Every sidecar must say `host_differs: yes` or `host_differs: no` (--check refuses one that does
# not, before it runs any tool). tests/corpus.rs pins the three `yes` names in a second file.
#
# Environment:
#   CORPUS_TIER2_DIR, CORPUS_NOTICE  override the directories (the self-test uses them on copies)
#   CORPUS_FRESH_DIR                 --check also copies each freshly baked cube here (CI uploads it)
#   CORPUS_ASSUME_HOST=0|1           decides the leniency. Unset, it follows the run's mode
#                                    (`run.sh --mode`): host and native are lenient, container is
#                                    strict. The self-test sets it to show both paths.
#   CORPUS_RUN_SH                    the oracle/run.sh to use (default oracle/run.sh)
#   CORPUS_PRODUCED_BY               the `produced_by:` text a regeneration writes

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tier2=${CORPUS_TIER2_DIR:-$here/tier2}
notice=${CORPUS_NOTICE:-$here/NOTICE}
run_sh=${CORPUS_RUN_SH:-$root/oracle/run.sh}

# Host leniency. CORPUS_ASSUME_HOST=1 or 0 decides it. Otherwise it follows the mode the run
# resolves to: host and native tools are lenient, the container is strict. The mode is read from
# the run.sh in use (CORPUS_RUN_SH), once.
lenient_cache=
host_lenient() {
    if [ -z "$lenient_cache" ]; then
        case ${CORPUS_ASSUME_HOST:-} in
            1) lenient_cache=yes; run_mode=host ;;
            0) lenient_cache=no; run_mode=container ;;
            *)
                run_mode=$("$run_sh" --mode) || { printf 'regen_tier2: could not read the run mode from %s\n' "$run_sh" >&2; exit 2; }
                case $run_mode in
                    host | native) lenient_cache=yes ;;
                    container) lenient_cache=no ;;
                    *) printf 'regen_tier2: unknown run mode %s\n' "$run_mode" >&2; exit 2 ;;
                esac
                ;;
        esac
    fi
    [ "$lenient_cache" = yes ]
}

# One line on standard error with what the run resolved: the mode, and whether a listed file whose
# bytes differ is informational (lenient) or a failure (strict). The self-test reads it, so a case
# checks what the script did, not the variable the case set (SPEC-014).
report_mode() {
    if host_lenient; then word=lenient; else word=strict; fi
    printf 'regen_tier2: mode %s, host-differs %s\n' "$run_mode" "$word" >&2
}

# differs_on_host NAME: does NAME's sidecar in $tier2 say it may differ on the host? The set of
# such files lives in the sidecars (the `host_differs:` line, README.md), not in this script.
differs_on_host() {
    [ "$(sidecar_value "$tier2/$1.cmd" host_differs)" = yes ]
}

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
    ORACLE_MOUNT=$dir "$run_sh" exec env OCIO=ocio://default "$@" ||
        fail "ociobakelut failed for $out"
    [ -s "$dir/$out" ] || fail "ociobakelut wrote no $out"
}

# The version OpenColorIO's own banner prints (any file works; a 2-point identity is used).
tool_version() {
    mkdir -p "$T/ver"
    printf 'LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n' >"$T/ver/v.cube"
    ORACLE_MOUNT=$T/ver "$run_sh" exec env OCIO=ocio://default ociochecklut -v v.cube |
        sed -n 's/^OCIO Version: //p' | head -n 1
}

sidecar_value() {
    sed -n "s/^$2: //p" "$1" | head -n 1
}

# check_host_differs: every sidecar in $tier2 must say `host_differs: yes` or `host_differs: no`,
# exactly. Prints a line for each that does not and returns 1 if there is one. A missing line is
# not "no".
check_host_differs() {
    bad=0
    for sidecar in "$tier2"/*.cmd; do
        [ -f "$sidecar" ] || continue
        case $(sidecar_value "$sidecar" host_differs) in
            yes | no) ;;
            *)
                printf 'tier2/%s.cmd: host_differs must be yes or no\n' "$(basename "$sidecar" .cmd)" >&2
                bad=1
                ;;
        esac
    done
    return "$bad"
}

# names_with_host_differs VALUE: the case names whose sidecar in $tier2 says host_differs: VALUE.
names_with_host_differs() {
    for sidecar in "$tier2"/*.cmd; do
        [ -f "$sidecar" ] || continue
        if [ "$(sidecar_value "$sidecar" host_differs)" = "$1" ]; then basename "$sidecar" .cmd; fi
    done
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
            # host_differs is kept as it is: read it before the sidecar is rewritten.
            host_differs=
            if [ -f "$tier2/$name.cmd" ]; then host_differs=$(sidecar_value "$tier2/$name.cmd" host_differs); fi
            case $host_differs in
                yes | no) ;;
                *) fail "tier2/$name.cmd: host_differs must be yes or no" ;;
            esac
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
                printf 'host_differs: %s\n' "$host_differs"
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
        # The sidecars are validated before any tool runs.
        check_host_differs || exit 1
        report_mode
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
            # The committed cube must match the checksum its sidecar records, whatever the tools say.
            if [ ! -f "$tier2/$base.cube" ] || [ "$(sha256_of "$tier2/$base.cube")" != "$(sidecar_value "$sidecar" sha256)" ]; then
                printf 'tier2/%s.cube: sidecar sha256 does not match the committed cube\n' "$base" >&2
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
                if host_lenient && differs_on_host "$base"; then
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
        # naming the file; each control must pass. Two modes are shown: "container" (strict for
        # every file: CORPUS_ASSUME_HOST=0) and "host" (CORPUS_ASSUME_HOST=1, lenient only for the
        # files whose sidecar says host_differs: yes), and then the mode a run resolves to with
        # CORPUS_ASSUME_HOST unset. The tools are whatever oracle/run.sh runs, so this works on a
        # host (the controls use only files whose host bytes equal the container's) and in the
        # container.
        want_file=iridas_srgb_to_g22_17 # host_differs: no
        diff_file=resolve_shaper_3d_17  # host_differs: yes
        # The two sets, read from the committed sidecars.
        stable_names=$(names_with_host_differs no)
        differ_names=$(names_with_host_differs yes)
        [ -n "$stable_names" ] && [ -n "$differ_names" ] || fail "the committed sidecars have no host_differs yes/no files"
        fresh() {
            rm -rf "$T/copy"
            mkdir -p "$T/copy"
            cp "$tier2"/* "$T/copy/"
        }
        # stable_only: a copy without the host_differs: yes files, so the control passes on any host.
        stable_only() {
            fresh
            for f in $differ_names; do rm -f "$T/copy/$f.cube" "$T/copy/$f.cmd"; done
        }
        # only NAME: a copy holding just NAME, so the exit status of --check can come only from
        # it (on a host, the other listed files differ from the container's bytes in strict mode).
        only() {
            fresh
            for f in $stable_names $differ_names; do
                if [ "$f" != "$1" ]; then rm -f "$T/copy/$f.cube" "$T/copy/$f.cmd"; fi
            done
        }
        # edit_cmd FILE SED: edit a sidecar in the copy.
        edit_cmd() {
            sed "$2" "$T/copy/$1.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$1.cmd"
        }
        # resum FILE: make the sidecar's sha256 agree with the (damaged) cube, so only the byte
        # comparison can notice the damage.
        resum() {
            sum=$(sha256_of "$T/copy/$1.cube")
            edit_cmd "$1" "s/^sha256: .*/sha256: $sum/"
        }
        # check ASSUME: run --check on the copy; leaves the exit code in RC and output in $T/out.
        check() {
            RC=0
            CORPUS_ASSUME_HOST=$1 CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || RC=$?
        }
        # check_mode MODE: as check, but with CORPUS_ASSUME_HOST unset and a run.sh whose --mode
        # prints MODE (everything else goes to the real one), so the mode alone decides.
        check_mode() {
            printf '#!/bin/sh\nif [ "$1" = --mode ]; then echo %s; exit 0; fi\nexec sh "%s" "$@"\n' "$1" "$root/oracle/run.sh" >"$T/mode_run.sh" && chmod +x "$T/mode_run.sh"
            RC=0
            env -u CORPUS_ASSUME_HOST CORPUS_RUN_SH="$T/mode_run.sh" CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || RC=$?
        }
        # red_sidecar LABEL FILE: --check must exit 1 with `tier2/FILE.cmd: host_differs must be
        # yes or no`, and must not have run a tool (a run.sh that records its use).
        red_sidecar() {
            label=$1 file=$2
            printf '#!/bin/sh\ntouch "%s/tool_ran"\nexec sh "%s" "$@"\n' "$T" "$root/oracle/run.sh" >"$T/spy_run.sh" && chmod +x "$T/spy_run.sh"
            rm -f "$T/tool_ran"
            RC=0
            CORPUS_ASSUME_HOST=0 CORPUS_RUN_SH="$T/spy_run.sh" CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || RC=$?
            [ "$RC" -eq 1 ] || { cat "$T/out"; fail "$label: --check exited $RC, wanted 1"; }
            grep -q "^tier2/$file.cmd: host_differs must be yes or no\$" "$T/out" || { cat "$T/out"; fail "$label: no host_differs message for $file"; }
            [ ! -e "$T/tool_ran" ] || fail "$label: a tool ran before the sidecars were checked"
            printf 'ok   %s\n' "$label"
        }
        # reported MODE: the last run's own line says it resolved MODE, with the leniency MODE means
        # (host and native: lenient; container: strict). It reads what the script printed, not the
        # variable the case set, so a case that ran in the wrong mode fails here.
        reported() {
            case $1 in container) want_word=strict ;; *) want_word=lenient ;; esac
            grep -q "^regen_tier2: mode $1, host-differs $want_word\$" "$T/out" || { cat "$T/out"; fail "the run did not report mode $1 with host-differs $want_word"; }
        }
        red() {
            label=$1 assume=$2 file=$3 pattern=$4
            check "$assume"
            [ "$RC" -eq 1 ] || { cat "$T/out"; fail "$label: --check exited $RC, wanted 1"; }
            grep -q "tier2/$file.cube: $pattern" "$T/out" || { cat "$T/out"; fail "$label: no failure naming tier2/$file.cube ($pattern)"; }
            printf 'ok   %s\n' "$label"
        }
        green() {
            label=$1 assume=$2
            check "$assume"
            [ "$RC" -eq 0 ] || { cat "$T/out"; fail "$label: --check exited $RC, wanted 0"; }
            printf 'ok   %s\n' "$label"
        }

        # Controls: the host-stable files pass in both modes; the full copy passes in host mode.
        stable_only
        green "control, container mode (host-stable files)" 0
        green "control, host mode (host-stable files)" 1
        fresh
        green "control, host mode (all files; INFO for those that differ)" 1

        # Container mode is strict for every file. A listed file with different bytes (checksum
        # kept consistent) is informational on the host but a failure here: this is the case that
        # goes red if the container run is made lenient.
        fresh
        printf '\n' >>"$T/copy/$diff_file.cube"
        resum "$diff_file"
        red "container mode: a host_differs: yes file with other bytes fails" 0 "$diff_file" 'bytes differ'
        green "host mode: the same damage is informational (the bound of the leniency)" 1

        # Host leniency stops at the listed files: the same damage to a host-stable file fails.
        fresh
        printf '\n' >>"$T/copy/$want_file.cube"
        resum "$want_file"
        red "host mode: a host-stable file with other bytes fails" 1 "$want_file" 'bytes differ'
        red "container mode: a host-stable file with other bytes fails" 0 "$want_file" 'bytes differ'
        # The same for every host_differs: no file, not just the first.
        for f in $stable_names; do
            fresh
            printf '\n' >>"$T/copy/$f.cube"
            resum "$f"
            red "host mode: host-stable $f with other bytes fails" 1 "$f" 'bytes differ'
            red "container mode: host-stable $f with other bytes fails" 0 "$f" 'bytes differ'
        done

        # The sidecar checksum is checked first, in both modes and for listed files too.
        # The label is the mode the case intends; each run must report that mode (`reported`).
        for mname in host container; do
            case $mname in host) assume=1 ;; container) assume=0 ;; esac
            only "$want_file"
            printf '\n' >>"$T/copy/$want_file.cube"
            red "$mname mode: a changed cube whose sidecar sha256 is stale fails" "$assume" "$want_file" 'sidecar sha256 does not match'
            reported "$mname"
            only "$diff_file"
            printf '\n' >>"$T/copy/$diff_file.cube"
            red "$mname mode: a changed listed cube with a stale sidecar sha256 fails" "$assume" "$diff_file" 'sidecar sha256 does not match'
            reported "$mname"
            only "$want_file"
            edit_cmd "$want_file" "s/^sha256: .*/sha256: 0000/"
            red "$mname mode: a wrong sidecar sha256 fails" "$assume" "$want_file" 'sidecar sha256 does not match'
            reported "$mname"
        done

        # The leniency follows the run's mode when CORPUS_ASSUME_HOST is unset: a listed file
        # with other bytes (checksum kept consistent) fails under container, passes with INFO
        # under native and under host. A host-stable file fails under native: the leniency stops
        # at the listed files.
        fresh
        printf '\n' >>"$T/copy/$diff_file.cube"
        resum "$diff_file"
        check_mode container
        { [ "$RC" -eq 1 ] && grep -q "tier2/$diff_file.cube: bytes differ" "$T/out"; } || { cat "$T/out"; fail "mode container, CORPUS_ASSUME_HOST unset: a listed file with other bytes did not fail"; }
        reported container
        printf 'ok   mode container (CORPUS_ASSUME_HOST unset): a listed file with other bytes fails\n'
        for m in native host; do
            check_mode $m
            { [ "$RC" -eq 0 ] && grep -q "INFO tier2/$diff_file.cube" "$T/out"; } || { cat "$T/out"; fail "mode $m, CORPUS_ASSUME_HOST unset: a listed file with other bytes was not informational"; }
            reported "$m"
            printf 'ok   mode %s (CORPUS_ASSUME_HOST unset): the same damage is informational\n' "$m"
        done
        # CORPUS_ASSUME_HOST=0 beats a native mode.
        RC=0
        CORPUS_ASSUME_HOST=0 CORPUS_RUN_SH="$T/mode_run.sh" CORPUS_TIER2_DIR=$T/copy sh "$here/regen_tier2.sh" --check >"$T/out" 2>&1 || RC=$?
        { [ "$RC" -eq 1 ] && grep -q "tier2/$diff_file.cube: bytes differ" "$T/out"; } || { cat "$T/out"; fail "CORPUS_ASSUME_HOST=0 was ignored under a native mode"; }
        reported container
        printf 'ok   CORPUS_ASSUME_HOST=0 beats a native mode\n'
        fresh
        printf '\n' >>"$T/copy/$want_file.cube"
        resum "$want_file"
        check_mode native
        { [ "$RC" -eq 1 ] && grep -q "tier2/$want_file.cube: bytes differ" "$T/out"; } || { cat "$T/out"; fail "mode native: a host-stable file with other bytes did not fail"; }
        reported native
        printf 'ok   mode native (CORPUS_ASSUME_HOST unset): a host-stable file with other bytes fails\n'

        # host_differs: every sidecar says exactly yes or no, checked before any tool runs. A
        # missing line is not "no" and not "yes".
        fresh
        sed '/^host_differs: /d' "$T/copy/$want_file.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$want_file.cmd"
        red_sidecar "a sidecar without host_differs (a no file) is refused" "$want_file"
        fresh
        sed '/^host_differs: /d' "$T/copy/$diff_file.cmd" >"$T/copy/edited" && mv "$T/copy/edited" "$T/copy/$diff_file.cmd"
        red_sidecar "a sidecar without host_differs (a yes file) is refused" "$diff_file"
        for bad in maybe Yes 'yes ' ''; do
            fresh
            edit_cmd "$want_file" "s/^host_differs: .*/host_differs: $bad/"
            red_sidecar "a sidecar with host_differs: '$bad' is refused" "$want_file"
        done

        # A different cube size in the sidecar command, one point either side of 17.
        for size in 16 18; do
            stable_only
            edit_cmd "$want_file" "s/--cubesize 17/--cubesize $size/"
            red "sidecar command with cubesize $size" 0 "$want_file" 'bytes differ'
        done
        # A sidecar that records a different tool version.
        stable_only
        edit_cmd "$want_file" "s/^ocio_version: .*/ocio_version: 0.0.0/"
        red "sidecar with another OpenColorIO version" 0 "$want_file" 'sidecar records OpenColorIO'
        # A sidecar whose command is not ociobakelut is refused (nothing is run).
        stable_only
        edit_cmd "$want_file" "s/^command: ociobakelut/command: echo/"
        check 0
        { [ "$RC" -eq 1 ] && grep -q 'must start with ociobakelut' "$T/out"; } || { cat "$T/out"; fail "a non-ociobakelut command was not refused"; }
        printf 'ok   sidecar command that is not ociobakelut is refused\n'
        # An output name that could leave the temporary directory, or hide, is refused before
        # anything runs; the control is the plain name (the controls above).
        for bad in '../x.cube' '/x.cube' '.hidden.cube' 'sub/x.cube'; do
            stable_only
            edit_cmd "$want_file" "s|^\(command: .* \)$want_file.cube\$|\1$bad|"
            check 0
            { [ "$RC" -eq 1 ] && grep -q "output name must be a plain file name: $bad" "$T/out"; } || { cat "$T/out"; fail "output name $bad was not refused"; }
            printf 'ok   output name %s is refused\n' "$bad"
        done
        ;;

    *)
        fail "usage: regen_tier2.sh [--check | --selftest | --adopt DIR]"
        ;;
esac
