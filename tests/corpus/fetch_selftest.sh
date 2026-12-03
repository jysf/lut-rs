#!/bin/sh
# Self-test for tests/corpus/fetch_tier4.sh (DEC-009, constraint oracles-shown-red). Every red
# case asserts the exit code, a message that names the rule and the state of the cache, and has
# a control that passes. No network is used: the URLs are file:// URLs into a temporary directory.
#
#   tests/corpus/fetch_selftest.sh

set -eu

here=$(cd "$(dirname "$0")" && pwd)
fetch=$here/fetch_tier4.sh
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM
tab=$(printf '\t')

fail() {
    printf 'FAIL %s\n' "$*" >&2
    exit 1
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

printf 'LUT_3D_SIZE 2\n' >"$T/served.cube"
good=$(sha256_of "$T/served.cube")
wrong=0000000000000000000000000000000000000000000000000000000000000000

# run NAME RC PATTERN LISTLINE: run the fetcher on a one-line list with a fresh cache under
# $T/work/cache (its parent, $T/work, is where an escape would land). Leaves the output in $T/out.
run() {
    name=$1 want_rc=$2 pattern=$3 line=$4
    printf '%s\n' "$line" >"$T/list"
    rc=0
    LUT_RS_CORPUS_CACHE=$T/work/cache LUT_RS_CORPUS_LIST=$T/list sh "$fetch" >"$T/out" 2>&1 || rc=$?
    [ "$rc" -eq "$want_rc" ] || { cat "$T/out" >&2; fail "$name: exit $rc, wanted $want_rc"; }
    grep -q -e "$pattern" "$T/out" || { cat "$T/out" >&2; fail "$name: output does not say '$pattern'"; }
}

fresh() {
    rm -rf "$T/work"
    mkdir -p "$T/work"
}

# Nothing but the cache may exist under $T/work, and the cache holds only what is named.
only_in_cache() {
    stray=$(find "$T/work" -mindepth 1 -maxdepth 1 ! -name cache | head -n 1)
    [ -z "$stray" ] || fail "$1: wrote outside the cache: $stray"
}

# 1. Control: a file:// URL with the right checksum lands in the cache, byte for byte.
fresh
run "right checksum" 0 'fetched and verified' "ok.cube${tab}file://$T/served.cube${tab}$good${tab}control"
cmp -s "$T/work/cache/ok.cube" "$T/served.cube" || fail "right checksum: the cached bytes differ from the source"
leftover=$(find "$T/work/cache" -name '.fetch.*' | head -n 1)
[ -z "$leftover" ] || fail "right checksum: left a temporary directory: $leftover"
printf 'ok   %s\n' "right checksum lands in the cache"

# 1b. A second run finds the verified file and does not download again.
rc=0
LUT_RS_CORPUS_CACHE=$T/work/cache LUT_RS_CORPUS_LIST=$T/list sh "$fetch" >"$T/out" 2>&1 || rc=$?
[ "$rc" -eq 0 ] && grep -q 'already cached and verified' "$T/out" || fail "second run did not reuse the cached file"
printf 'ok   %s\n' "a verified cached file is reused"

# 2. Red: the wrong checksum exits 1, names the mismatch and leaves no file (not even a temp one).
fresh
run "wrong checksum" 1 'sha256 mismatch' "bad.cube${tab}file://$T/served.cube${tab}$wrong${tab}red"
[ ! -e "$T/work/cache/bad.cube" ] || fail "wrong checksum: the file is still in the cache"
[ -z "$(ls -A "$T/work/cache")" ] || fail "wrong checksum: the cache is not empty: $(ls -A "$T/work/cache")"
printf 'ok   %s\n' "wrong checksum exits 1 and leaves no file"

# 2b. Red: a stale cached file with the same name must not survive a failed fetch.
fresh
mkdir -p "$T/work/cache"
printf 'stale\n' >"$T/work/cache/bad.cube"
run "stale file, wrong checksum" 1 'sha256 mismatch' "bad.cube${tab}file://$T/served.cube${tab}$wrong${tab}red"
[ ! -e "$T/work/cache/bad.cube" ] || fail "stale file: it still stands in for the failed fetch"
printf 'ok   %s\n' "a stale cached file is removed, not trusted"

# 2c. A stale file with the right name and the right checksum entry is replaced by the download.
fresh
mkdir -p "$T/work/cache"
printf 'stale\n' >"$T/work/cache/ok.cube"
run "stale file, right checksum" 0 'fetched and verified' "ok.cube${tab}file://$T/served.cube${tab}$good${tab}control"
cmp -s "$T/work/cache/ok.cube" "$T/served.cube" || fail "stale file, right checksum: not replaced"
printf 'ok   %s\n' "a stale cached file is replaced when the checksum is right"

# 3. A missing list exits 0 and says so; an empty list too.
fresh
rc=0
LUT_RS_CORPUS_CACHE=$T/work/cache LUT_RS_CORPUS_LIST=$T/no-such-list sh "$fetch" >"$T/out" 2>&1 || rc=$?
[ "$rc" -eq 0 ] && grep -q 'nothing to fetch' "$T/out" || { cat "$T/out" >&2; fail "missing list: expected exit 0 and a message"; }
[ ! -e "$T/work/cache" ] || fail "missing list: created the cache"
printf '# only a comment\n\n' >"$T/list"
rc=0
LUT_RS_CORPUS_CACHE=$T/work/cache LUT_RS_CORPUS_LIST=$T/list sh "$fetch" >"$T/out" 2>&1 || rc=$?
[ "$rc" -eq 0 ] && grep -q 'nothing to fetch' "$T/out" || { cat "$T/out" >&2; fail "empty list: expected exit 0 and a message"; }
printf 'ok   %s\n' "a missing or empty list exits 0"

# 4. Red: a name that could leave the cache is refused and nothing is written outside it.
# The controls are single dots, which are fine.
for bad in '../escape.cube' 'sub/x.cube' 'a..b.cube' '..' '.hidden.cube' '/tmp/abs.cube'; do
    fresh
    run "name $bad" 1 'refused name' "$bad${tab}file://$T/served.cube${tab}$good${tab}red"
    only_in_cache "name $bad"
    [ ! -e "$T/escape.cube" ] && [ ! -e "$T/work/escape.cube" ] || fail "name $bad: escaped the cache"
    [ ! -e "$T/work/cache" ] || [ -z "$(ls -A "$T/work/cache")" ] || fail "name $bad: put something in the cache"
done
fresh
run "name with single dots" 0 'fetched and verified' "a.b.cube${tab}file://$T/served.cube${tab}$good${tab}control"
[ -f "$T/work/cache/a.b.cube" ] || fail "name with single dots: not cached"
printf 'ok   %s\n' "names that could escape the cache are refused (controls with single dots pass)"

# 5. Red: a scheme other than https:// and file:// is refused; a checksum that is not 64 hex digits too.
fresh
run "http url" 1 'only https' "x.cube${tab}http://example.invalid/x.cube${tab}$good${tab}red"
run "short checksum" 1 'sha256 must be 64' "x.cube${tab}file://$T/served.cube${tab}${good%?}${tab}red"
run "upper-case checksum" 1 'sha256 must be 64' "x.cube${tab}file://$T/served.cube${tab}$(printf '%s' "$good" | tr 'a-f' 'A-F')${tab}red"
printf 'ok   %s\n' "a bad scheme or checksum is refused"

# 6. A download that fails for a reason other than the network is an error and leaves no file;
# an unreachable host is not (tier 4 is never required).
fresh
run "missing source" 1 'download failed' "gone.cube${tab}file://$T/no-such-file${tab}$good${tab}red"
[ -z "$(ls -A "$T/work/cache")" ] || fail "missing source: the cache is not empty"
fresh
run "connection refused" 0 'no network' "off.cube${tab}https://127.0.0.1:1/off.cube${tab}$good${tab}control"
[ -z "$(ls -A "$T/work/cache")" ] || fail "connection refused: the cache is not empty"
printf 'ok   %s\n' "a failed download is an error; no network is not"

echo "fetch_selftest: all cases passed"
