#!/bin/sh
# Load or reject: do OpenColorIO and ffmpeg read the files the writer wrote? (SPEC-011, DEC-009)
#
#   tests/write_oracle.sh              write the sample set, run both tools on every file, compare
#   tests/write_oracle.sh --selftest   the control (must exit 0), the fault (must exit 1), a wrong
#                                      quoted reason (1), a missing python (2) and ffmpeg missing under a
#                                      running oracle.py (2), each shown
#
# `examples/write_samples.rs` writes the files named in tests/write_oracle.tsv. Each file goes to
# `oracle.py ocio-eval` (linear, the 8 corners of the unit cube) and to `oracle.py ffmpeg-apply`
# (the filter in the TSV, `interp` omitted, a 2x2 rgb48le image), both through oracle/run.sh: the
# default is native mode, ORACLE_HOST=1 is for development only. The tools are run, never read.
#
# Output, one line per file and tool: file<TAB>tool<TAB>load|reject<TAB>expected. The tool's own
# message for a reject goes to stderr, and it must contain the text the TSV quotes for it.
# Exit 0 when every result matches its row, 1 on any mismatch, 2 when a tool cannot be run at
# all. A tool that is missing or broken is never a "reject": a reject is the tool's own refusal
# of the file (OCIO: "OCIO failed on", ffmpeg: "ffmpeg failed (exit").
#
# WRITE_ORACLE_SELFTEST_ONLY=<case> is a test-only hook: --selftest runs just that case (the
# self-test's own proof that `ffmpeg-missing` does not lean on an earlier case).
#
# WRITE_ORACLE_FAULT=truncate drops the last data row of every written file before the tools
# run, so every `load` row must mismatch. This is not run in CI, because the oracle is not.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
# WRITE_ORACLE_TSV is a test-only hook: the selftest points it at a doctored copy.
tsv=${WRITE_ORACLE_TSV:-$here/write_oracle.tsv}

if [ "${1:-}" = --selftest ]; then
    only=${WRITE_ORACLE_SELFTEST_ONLY:-}
    run_case() {
        label=$1
        expected=$2
        shift 2
        if [ -n "$only" ] && [ "$only" != "$label" ]; then return 0; fi
        rc=0
        out=$(mktemp)
        "$@" >"$out" 2>&1 || rc=$?
        printf 'selftest\t%s\texit %s\texpected %s\n' "$label" "$rc" "$expected"
        # WANT_TEXT (set by the caller for one case) must be in the output: the exit code alone
        # cannot tell the reason, since a missing python also exits 2.
        ok=1
        if [ -n "${WANT_TEXT:-}" ] && ! grep -q "$WANT_TEXT" "$out"; then
            printf 'selftest\t%s\tno "%s" in the output\n' "$label" "$WANT_TEXT"
            ok=0
        fi
        rm -f "$out"
        [ "$rc" -eq "$expected" ] && [ "$ok" -eq 1 ]
    }
    status=0
    run_case control 0 sh "$0" || status=1
    run_case fault-truncate 1 env WRITE_ORACLE_FAULT=truncate sh "$0" || status=1
    # A tool that cannot run is an error of the harness, not a reject.
    run_case tool-missing 2 env ORACLE_HOST=1 ORACLE_PYTHON=/nonexistent/python3 sh "$0" || status=1
    # oracle.py runs here but ffmpeg is missing: it exits 2 with a message that is not a refusal
    # of the file, so the script must exit 2 too (not count every exit 2 as a reject). The
    # python is the native venv's, which has PyOpenColorIO; FFMPEG is honoured in host mode.
    # The venv is provisioned here (built if missing, checked if there), so this case does not
    # depend on the control case having done it. If that fails, the case fails for that reason, not
    # with an exit 2 that the case under test would also give.
    if [ -z "$only" ] || [ "$only" = ffmpeg-missing ]; then
        if sh "$root/oracle/native.sh" provision venv >/dev/null 2>&1; then
            venv_python=$(sh "$root/oracle/native.sh" paths | sed -n 's/^ORACLE_PYTHON=//p')
            WANT_TEXT='ffmpeg could not be run'
            run_case ffmpeg-missing 2 env ORACLE_HOST=1 ORACLE_PYTHON="$venv_python" FFMPEG=/nonexistent/ffmpeg sh "$0" || status=1
            WANT_TEXT=
        else
            printf 'selftest\tffmpeg-missing: native venv not available\n'
            status=1
        fi
    fi
    # One quoted reason in a copy of the TSV is wrong: the message does not contain it, exit 1.
    doctored=$(mktemp)
    sed "s/Unsupported tag: 'TITLE'/Unsupported tag: 'FOO'/" "$tsv" >"$doctored"
    run_case wrong-reason 1 env WRITE_ORACLE_TSV="$doctored" sh "$0" || status=1
    rm -f "$doctored"
    exit "$status"
fi

T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM

cd "$root"
cargo run --locked --quiet --example write_samples -- "$T/files" >/dev/null

# In container mode the directory is mounted at /data; otherwise the host path is used as is.
base=$T/files
if [ "$("$root/oracle/run.sh" --mode)" = container ]; then
    ORACLE_MOUNT=$T/files
    export ORACLE_MOUNT
    base=/data
fi

if [ "${WRITE_ORACLE_FAULT:-}" = truncate ]; then
    # Before the tools run: the last data row of every written file is gone.
    for f in "$T"/files/*.cube; do
        sed '$d' "$f" >"$f.tmp"
        mv "$f.tmp" "$f"
    done
fi

# classify <tool> <exit code> <output file>: prints load or reject, or fails with 2.
classify() {
    tool=$1
    rc=$2
    out=$3
    case $tool in
        ocio) refusal='OCIO failed on' ;;
        ffmpeg) refusal='ffmpeg failed (exit' ;;
    esac
    if [ "$rc" -eq 0 ]; then
        echo load
    elif [ "$rc" -eq 2 ] && grep -q "$refusal" "$out"; then
        echo reject
    else
        echo "write_oracle: $tool could not be run (exit $rc):" >&2
        cat "$out" >&2
        return 2
    fi
}

mismatch=0
: >"$T/results.tsv"
# The TSV is read by a here-document-free loop over a fixed file, with tabs as separators.
while IFS='	' read -r name how filter want_ocio want_ffmpeg why_ocio why_ffmpeg; do
    case $name in '' | '#'*) continue ;; esac
    for tool in ocio ffmpeg; do
        out=$T/$tool.out
        rm -f "$T/files/result.bin"
        rc=0
        if [ "$tool" = ocio ]; then
            "$root/oracle/run.sh" ocio-eval --lut "$base/$name" --interp linear \
                --points "$base/corners.f32" --out "$base/result.bin" >"$out" 2>&1 || rc=$?
            want=$want_ocio
            why=$why_ocio
        else
            "$root/oracle/run.sh" ffmpeg-apply --filter "$filter" --lut "$base/$name" --interp omit \
                --in "$base/image.rgb48le" --size 2x2 --out "$base/result.bin" >"$out" 2>&1 || rc=$?
            want=$want_ffmpeg
            why=$why_ffmpeg
        fi
        got=$(classify "$tool" "$rc" "$out") || exit 2
        printf '%s\t%s\t%s\t%s\n' "$name" "$tool" "$got" "$want"
        if [ "$got" = reject ]; then
            message=$(tr '\r\n\t' '   ' <"$out" | sed 's/  */ /g; s/^ //; s/ $//')
            printf '# %s %s: %s\n' "$name" "$tool" "$message" >&2
            case $message in
                *"$why"*) ;;
                *)
                    printf '# %s %s: the message does not contain the quoted reason: %s\n' "$name" "$tool" "$why" >&2
                    mismatch=1
                    ;;
            esac
        fi
        [ "$got" = "$want" ] || mismatch=1
    done
done <"$tsv"

exit "$mismatch"
