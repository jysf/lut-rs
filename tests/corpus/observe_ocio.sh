#!/bin/sh
# Run OpenColorIO's `ociochecklut` on tier-1 files and print what it did (DEC-009).
#
#   tests/corpus/observe_ocio.sh                 every tier-1 file
#   tests/corpus/observe_ocio.sh a.cube b.cube   the named files (names relative to tier1/)
#   tests/corpus/observe_ocio.sh --update        also rewrite the `ocio` column of tier1/MANIFEST.tsv
#   tests/corpus/observe_ocio.sh --selftest      show the version check below red, next to a control
#
# Output, one line per file: file<TAB>accept|reject<TAB>message. The message is the tool's
# own error or warning text on one line. Exit 0 when every file produced a result, 2 when the
# tool could not be run at all (a missing tool is not a "reject").
#
# The version the tool prints (`OCIO Version:` in `ociochecklut -v`) must be the one pinned as
# OCIO_VERSION in oracle/PINS, compared as a whole string. With --update, any run whose version
# differs or is missing makes this print `observe_ocio: OpenColorIO <seen> is not the pinned
# <pinned>; --update refused`, exit 2, and leave MANIFEST.tsv as it was. Without --update the same
# text is a note on standard error and the exit status follows the rules above.
#
# The tool runs through oracle/run.sh (native mode by default; ORACLE_MODE=container or
# ORACLE_HOST=1 as oracle/run.sh says). The tool is run, never read (DEC-009).
#
# Test hooks (the self-test uses them): OBSERVE_OCIO_RUN_SH names the run.sh to use (default
# oracle/run.sh); OBSERVE_OCIO_TIER1 names the tier-1 directory (default the real one).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tier1=${OBSERVE_OCIO_TIER1:-$here/tier1}
run_sh=${OBSERVE_OCIO_RUN_SH:-$root/oracle/run.sh}

update=0
selftest=0
if [ "${1:-}" = --update ]; then
    update=1
    shift
elif [ "${1:-}" = --selftest ]; then
    selftest=1
    shift
fi

T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

pinned=$(sed -n 's/^OCIO_VERSION=//p' "$root/oracle/PINS" | head -n 1 | tr -d '"')
[ -n "$pinned" ] || { echo "observe_ocio: no OCIO_VERSION in oracle/PINS" >&2; exit 2; }

if [ "$selftest" -eq 1 ]; then
    # A stub run.sh stands in for the oracle: it prints the version named in $STUB_DIR/ver.<file>
    # (2.6.0 when there is no such file; the word `none` prints no version line) and a fixed
    # accept. --update runs on a copy of the manifest whose `ocio` column is made stale first.
    stub_dir=$T/stub
    mkdir -p "$stub_dir" "$T/tier1"
    cat >"$stub_dir/run.sh" <<'STUB'
#!/bin/sh
# stub: oracle/run.sh exec env OCIO=... ociochecklut -v NAME
for last; do :; done
v=2.6.0
if [ -f "$STUB_DIR/ver.$last" ]; then v=$(cat "$STUB_DIR/ver.$last"); fi
if [ "$v" != none ]; then echo "OCIO Version: $v"; fi
echo "Transform operators :"
printf '\t<MatrixOffsetOp>\n'
STUB
    chmod +x "$stub_dir/run.sh"
    first=identity_2.cube
    second=identity_17.cube
    cp "$tier1/$first" "$tier1/$second" "$T/tier1/"
    # A stale `ocio` column for the two files, so a write is visible.
    awk -F '\t' -v OFS='\t' -v a="$first" -v b="$second" '($1 == a || $1 == b) { $5 = "stale" } { print }'         "$tier1/MANIFEST.tsv" >"$T/tier1/MANIFEST.tsv"
    cp "$T/tier1/MANIFEST.tsv" "$T/manifest.stale"
    # The stale marker must really be in the copy: a field separator that did not expand would leave
    # the manifest untouched, and a no-op --update would then look like a correct one.
    stale_tab=$(printf '\t')
    [ "$(grep -c "${stale_tab}stale${stale_tab}" "$T/manifest.stale")" -eq 2 ] || { echo "observe_ocio: the self-test could not mark two ocio cells stale (the awk field separator did not expand?)" >&2; exit 2; }
    [ "$pinned" = 2.6.0 ] || { echo "observe_ocio: the self-test stub prints 2.6.0 as the pinned version, PINS says $pinned" >&2; exit 2; }
    status=0
    # selfrun ARGS...: run observe_ocio.sh against the stub; leaves RC and $T/out.
    selfrun() {
        RC=0
        STUB_DIR=$stub_dir OBSERVE_OCIO_RUN_SH=$stub_dir/run.sh OBSERVE_OCIO_TIER1=$T/tier1             sh "$here/observe_ocio.sh" "$@" >"$T/out" 2>&1 || RC=$?
    }
    ok() { printf 'ok   %s\n' "$1"; }
    bad() {
        printf 'FAIL %s\n' "$1"
        cat "$T/out"
        status=1
    }
    refused_text() { printf 'observe_ocio: OpenColorIO %s is not the pinned %s; --update refused' "$1" "$pinned"; }
    # red LABEL SEEN FILES...: --update must exit 2 with the refusal naming SEEN, manifest unchanged.
    red() {
        label=$1 seen=$2
        shift 2
        cp "$T/manifest.stale" "$T/tier1/MANIFEST.tsv"
        before=$(sha256_of "$T/tier1/MANIFEST.tsv")
        selfrun --update "$@"
        if [ "$RC" -eq 2 ] && grep -qxF "$(refused_text "$seen")" "$T/out" &&
            [ "$(sha256_of "$T/tier1/MANIFEST.tsv")" = "$before" ]; then
            ok "$label"
        else
            bad "$label (exit $RC, wanted 2, the refusal text and a byte-identical manifest)"
        fi
    }

    rm -f "$stub_dir"/ver.*
    # Control: the pinned version. --update exits 0 and writes the column.
    cp "$T/manifest.stale" "$T/tier1/MANIFEST.tsv"
    selfrun --update "$first" "$second"
    if [ "$RC" -eq 0 ] && ! grep -q 'refused' "$T/out" &&
        [ "$(awk -F '\t' -v a="$first" '$1 == a { print $5 }' "$T/tier1/MANIFEST.tsv")" = accept ] &&
        [ "$(awk -F '\t' -v a="$second" '$1 == a { print $5 }' "$T/tier1/MANIFEST.tsv")" = accept ]; then
        ok "control: the pinned version, --update exits 0 and writes the column"
    else
        bad "control: the pinned version, --update exits 0 and writes the column (exit $RC)"
    fi
    # Red: another version on every file.
    echo 0.0.0 >"$stub_dir/ver.$first"
    echo 0.0.0 >"$stub_dir/ver.$second"
    red "another version: --update exits 2, the manifest is unchanged" 0.0.0 "$first" "$second"
    # Red: the wrong version on the second file only (a check of the first file alone passes it).
    rm -f "$stub_dir"/ver.*
    echo 0.0.0 >"$stub_dir/ver.$second"
    red "another version on the second file only" 0.0.0 "$first" "$second"
    # Red: a prefix of the pinned version is not the pinned version.
    echo 2.6 >"$stub_dir/ver.$second"
    red "a prefix of the pinned version (2.6)" 2.6 "$first" "$second"
    # Red: a longer string that starts with the pinned version is not it either.
    echo 2.6.0.1 >"$stub_dir/ver.$second"
    red "a longer version (2.6.0.1)" 2.6.0.1 "$first" "$second"
    # Red: no version line at all.
    echo none >"$stub_dir/ver.$second"
    red "no OCIO Version line" unknown "$first" "$second"
    # Without --update: the same text as a note, the exit status is the usual one (0), and the
    # manifest is not touched.
    rm -f "$stub_dir"/ver.*
    echo 0.0.0 >"$stub_dir/ver.$second"
    cp "$T/manifest.stale" "$T/tier1/MANIFEST.tsv"
    selfrun "$first" "$second"
    if [ "$RC" -eq 0 ] && grep -qxF "$(refused_text 0.0.0)" "$T/out" &&
        [ "$(sha256_of "$T/tier1/MANIFEST.tsv")" = "$(sha256_of "$T/manifest.stale")" ]; then
        ok "without --update: a note, exit 0, the manifest is not touched"
    else
        bad "without --update: a note, exit 0, the manifest is not touched (exit $RC)"
    fi
    exit "$status"
fi

off_version=

if [ "$#" -eq 0 ]; then
    # The names are plain file names without spaces; the glob is expanded on purpose.
    set -- $(cd "$tier1" && ls ./*.cube | sed 's|^\./||')
fi

: >"$T/observed.tsv"
for name in "$@"; do
    # A fresh output file per run, so a stale result can never stand in for a failed run.
    out=$T/out.txt
    rm -f "$out"
    [ -f "$tier1/$name" ] || { echo "observe_ocio: no such tier-1 file: $name" >&2; exit 2; }
    rc=0
    ORACLE_MOUNT=$tier1 "$run_sh" exec env OCIO=ocio://default \
        ociochecklut -v "$name" >"$out" 2>&1 || rc=$?
    if [ "$rc" -eq 0 ] && grep -q '^Transform operators' "$out"; then
        verdict=accept
    elif [ "$rc" -eq 1 ] && grep -q '^ERROR' "$out" && ! grep -q 'could not be located' "$out"; then
        verdict=reject
    else
        echo "observe_ocio: ociochecklut did not give a result for $name (exit $rc):" >&2
        cat "$out" >&2
        exit 2
    fi
    # One line: drop the version banner and the operator listing, join the rest. Parsing
    # warnings, if the tool printed any, stay in the text. Tabs and newlines would break the TSV.
    # The version this run printed, for the pin check after the loop (a run that prints none counts).
    seen=$(sed -n 's/^OCIO Version: //p' "$out" | head -n 1)
    if [ "$seen" != "$pinned" ] && [ -z "$off_version" ]; then
        off_version=${seen:-unknown}
    fi
    tab=$(printf '\t')
    message=$(grep -v -e '^$' -e '^OCIO Version' -e '^Transform operators' -e "^$tab<" "$out" |
        tr '\r\n\t' '   ' | sed "s/  */ /g; s/^ //; s/ \$//; s/^ERROR: The specified transform file '[^']*' could not be loaded\. All formats have been tried\. (Enable debug log for errors from all formats\.) The formats for the file's extension gave the errors: //")
    printf '%s\t%s\t%s\n' "$name" "$verdict" "$message" >>"$T/observed.tsv"
done

cat "$T/observed.tsv"

# The pin check comes before anything is written.
if [ -n "$off_version" ]; then
    printf 'observe_ocio: OpenColorIO %s is not the pinned %s; --update refused\n' "$off_version" "$pinned" >&2
    if [ "$update" -eq 1 ]; then exit 2; fi
fi

if [ "$update" -eq 1 ]; then
    manifest=$tier1/MANIFEST.tsv
    awk -F '\t' -v OFS='\t' -v obs="$T/observed.tsv" '
        BEGIN {
            while ((getline line < obs) > 0) {
                n = split(line, f, "\t")
                text = f[2]
                if (f[3] != "") text = text " " f[3]
                seen[f[1]] = text
            }
        }
        /^#/ || $1 == "file" { print; next }
        ($1 in seen) { $5 = seen[$1] }
        { print }
    ' "$manifest" >"$T/manifest.new"
    cat "$T/manifest.new" >"$manifest"
fi
