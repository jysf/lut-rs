#!/bin/sh
# Run OpenColorIO's `ociochecklut` on tier-1 files and print what it did (DEC-009).
#
#   tests/corpus/observe_ocio.sh                 every tier-1 file
#   tests/corpus/observe_ocio.sh a.cube b.cube   the named files (names relative to tier1/)
#   tests/corpus/observe_ocio.sh --update        also rewrite the `ocio` column of tier1/MANIFEST.tsv
#
# Output, one line per file: file<TAB>accept|reject<TAB>message. The message is the tool's
# own error or warning text on one line. Exit 0 when every file produced a result, 2 when the
# tool could not be run at all (a missing tool is not a "reject").
#
# The tool runs through oracle/run.sh (the pinned container; ORACLE_HOST=1 uses the host's
# tools for development). The tool is run, never read (DEC-009).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tier1=$here/tier1

update=0
if [ "${1:-}" = --update ]; then
    update=1
    shift
fi

T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM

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
    ORACLE_MOUNT=$tier1 "$root/oracle/run.sh" exec env OCIO=ocio://default \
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
    message=$(grep -v -e '^$' -e '^OCIO Version' -e '^Transform operators' -e '^	<' "$out" |
        tr '\r\n\t' '   ' | sed "s/  */ /g; s/^ //; s/ \$//; s/^ERROR: The specified transform file '[^']*' could not be loaded\. All formats have been tried\. (Enable debug log for errors from all formats\.) The formats for the file's extension gave the errors: //")
    printf '%s\t%s\t%s\n' "$name" "$verdict" "$message" >>"$T/observed.tsv"
done

cat "$T/observed.tsv"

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
