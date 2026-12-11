#!/bin/sh
# Decides whether a pull request needs the three slow CI jobs, `fuzz`,
# `bench` and `gates-selftest` (DEC-010, as amended 2026-12-11). Prints `slow=true` or
# `slow=false`, and appends the same line to $GITHUB_OUTPUT when that is set.
#
#   ci/slow-gates-needed.sh <base-sha> <head-sha>
#
# The answer is `false` only when every changed path is on the list below,
# none of which the fuzz targets or the gates read. Anything else, a new
# top-level directory included, gives `true`. So does any error: no
# arguments, a commit that is missing, or an empty diff. The workflow also
# runs the slow jobs when this job fails or gives no answer, and on every
# push to main.
#
# The fast gates still run on every change: the tests read docs/api-contract.md,
# docs/provenance.md and the brief, so a docs-only change can turn `test` red.
#
# POSIX sh; command output is captured to a file before it is inspected.

set -eu

cd "$(dirname "$0")/.."

answer() {
    echo "slow=$1"
    if [ -n "${GITHUB_OUTPUT:-}" ]; then
        echo "slow=$1" >> "$GITHUB_OUTPUT"
    fi
    exit 0
}

if [ "$#" -ne 2 ]; then
    echo "slow-gates-needed: expected <base-sha> <head-sha>; running the slow gates" >&2
    answer true
fi

list=$(mktemp "${TMPDIR:-/tmp}/lut-rs-changed.XXXXXX")
trap 'rm -f "$list"' EXIT

if ! git diff --name-only "$1...$2" > "$list"; then
    echo "slow-gates-needed: git diff failed; running the slow gates" >&2
    answer true
fi

if [ ! -s "$list" ]; then
    echo "slow-gates-needed: no changed paths found; running the slow gates" >&2
    answer true
fi

while IFS= read -r path; do
    case "$path" in
        docs/*|projects/*|decisions/*|guidance/*|feedback/*|reports/*) ;;
        */*) echo "needs the slow gates: $path"; answer true ;;
        *.md|LICENSE-*|VERSION|.variant|.repo-context.yaml) ;;
        *) echo "needs the slow gates: $path"; answer true ;;
    esac
done < "$list"

echo "only docs and project files changed; the slow gates are skipped"
answer false
