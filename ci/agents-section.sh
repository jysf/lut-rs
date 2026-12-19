#!/bin/sh
# Print named sections of AGENTS.md whole, in the order given (SPEC-030).
#
#   ci/agents-section.sh N [N ...]
#
# A section starts at a line matching `^## N\. ` and ends before the next line that starts with
# `## `, or at the end of the file; its `### ` lines are inside it. With no argument it prints
# `usage: just agents-section N [N ...]` to stderr and exits 2. A number with no section prints
# `agents-section: AGENTS.md has no section N` to stderr and exits 1; the sections before it have
# already been printed. The `agents` gate in ci/gates.sh calls this script, so the read it measures
# is the read a session gets. POSIX sh and awk.

set -eu

cd "$(dirname "$0")/.."

if [ $# -eq 0 ]; then
    echo 'usage: just agents-section N [N ...]' >&2
    exit 2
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
