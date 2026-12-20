#!/bin/sh
# Print named sections of AGENTS.md whole, in the order given (SPEC-030).
#
#   ci/agents-section.sh N [N ...]
#   ci/agents-section.sh --write N [N ...]
#
# With --write (what `just agents-section` runs) the sections go to target/agents-section-N-N.md
# and stdout gets one line naming that file, for the session to read whole with its file tool.
# A shell output filter in front of the session (rtk, for one) cuts long command output, and a
# session that sees part of a section misses rules; a file read is not filtered.
#
# A section starts at a line matching `^## N\. ` and ends before the next line that starts with
# `## `, or at the end of the file; its `### ` lines are inside it. With no argument it prints
# `usage: just agents-section N [N ...]` to stderr and exits 2. A number with no section prints
# `agents-section: AGENTS.md has no section N` to stderr and exits 1; the sections before it have
# already been printed. The `agents` gate in ci/gates.sh calls this script, so the read it measures
# is the read a session gets. POSIX sh and awk.

set -eu

cd "$(dirname "$0")/.."

write=0
if [ "${1:-}" = --write ]; then
    write=1
    shift
fi

if [ $# -eq 0 ]; then
    echo 'usage: just agents-section N [N ...]' >&2
    exit 2
fi

if [ "$write" -eq 1 ]; then
    out=target/agents-section-$(printf '%s-' "$@" | sed 's/-$//').md
    mkdir -p target
    # On failure, the partial file is removed and the error is the script's own.
    if ! sh ci/agents-section.sh "$@" >"$out"; then
        rm -f "$out"
        exit 1
    fi
    printf 'agents-section: wrote %s (%s lines, %s bytes); read that file whole\n' \
        "$out" "$(wc -l <"$out" | tr -d ' ')" "$(wc -c <"$out" | tr -d ' ')"
    exit 0
fi

for n in "$@"; do
    # An argument that is not a number would be read as a pattern, so it names no section.
    case $n in
        '' | *[!0-9]*)
            printf 'agents-section: AGENTS.md has no section %s\n' "$n" >&2
            exit 1
            ;;
    esac
    found=0
    awk -v n="$n" '
        $0 ~ "^## " n "\\. " { printing = 1; found = 1; print; next }
        /^## / { printing = 0 }
        printing { print }
        END { exit found ? 0 : 1 }' AGENTS.md || found=1
    if [ "$found" -ne 0 ]; then
        printf 'agents-section: AGENTS.md has no section %s\n' "$n" >&2
        exit 1
    fi
done
