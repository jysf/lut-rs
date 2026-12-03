#!/bin/sh
# Tier 4 of the test corpus (DEC-009): fetch freely downloadable, non-redistributable LUTs into
# an ignored cache. Nothing here is committed, and `cargo test` neither runs this script nor
# needs its result.
#
#   tests/corpus/fetch_tier4.sh
#
# Reads tests/corpus/tier4.list (name<TAB>url<TAB>sha256<TAB>note per line), downloads each URL
# into tests/corpus/cache/, checks its sha256 and deletes a file whose checksum differs. It
# never writes outside the cache directory.
#
# Environment:
#   LUT_RS_CORPUS_CACHE  cache directory (default tests/corpus/cache)
#   LUT_RS_CORPUS_LIST   list file (default tests/corpus/tier4.list)
#
# Exit codes: 0 every entry is cached and verified, or there is nothing to do (an absent or
# empty list, or no network); 1 an entry was refused, failed to download or failed its checksum.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
cache=${LUT_RS_CORPUS_CACHE:-$here/cache}
list=${LUT_RS_CORPUS_LIST:-$here/tier4.list}
tab=$(printf '\t')

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

if [ ! -f "$list" ]; then
    echo "fetch_tier4: no list at $list; nothing to fetch (tier 4 is never required)"
    exit 0
fi
if ! grep -q -v -e '^#' -e '^[[:space:]]*$' "$list"; then
    echo "fetch_tier4: the list has no entries; nothing to fetch (tier 4 is never required)"
    exit 0
fi

status=0

# Entries are read from a copy so the loop does not hold the list open.
entries=$(grep -v -e '^#' -e '^[[:space:]]*$' "$list")
printf '%s\n' "$entries" | while IFS=$tab read -r name url sum note; do
    : "$note"
    # A name is one plain path component: nothing that could leave the cache directory.
    case $name in
        '' | .* | *..* | */* | *\\* | *[!A-Za-z0-9._-]*)
            echo "fetch_tier4: refused name '$name' (plain file names only, no '..' or slash)" >&2
            exit 1
            ;;
    esac
    case $sum in
        *[!0-9a-f]*) echo "fetch_tier4: $name: sha256 must be 64 lower-case hex digits" >&2; exit 1 ;;
    esac
    [ "${#sum}" -eq 64 ] || { echo "fetch_tier4: $name: sha256 must be 64 lower-case hex digits" >&2; exit 1; }
    case $url in
        https://* | file://*) ;;
        *) echo "fetch_tier4: $name: only https:// and file:// URLs are accepted" >&2; exit 1 ;;
    esac

    mkdir -p "$cache"
    # A cached file is trusted only if its checksum still matches; otherwise it is removed
    # first, so a stale file can never stand in for a failed download.
    if [ -f "$cache/$name" ]; then
        if [ "$(sha256_of "$cache/$name")" = "$sum" ]; then
            echo "fetch_tier4: $name already cached and verified"
            continue
        fi
        rm -f "$cache/$name"
        echo "fetch_tier4: $name: removed a cached file whose checksum differs" >&2
    fi

    part=$(mktemp -d "$cache/.fetch.XXXXXX")
    rc=0
    curl --fail --silent --show-error --location --max-time 120 --output "$part/data" -- "$url" || rc=$?
    if [ "$rc" -ne 0 ]; then
        rm -rf "$part"
        case $rc in
            # 6 cannot resolve host, 7 cannot connect, 28 timed out: no network is not a failure.
            6 | 7 | 28)
                echo "fetch_tier4: $name: no network (curl exit $rc); skipping, tier 4 is never required"
                continue
                ;;
        esac
        echo "fetch_tier4: $name: download failed (curl exit $rc)" >&2
        exit 1
    fi
    if [ "$(sha256_of "$part/data")" != "$sum" ]; then
        rm -rf "$part"
        echo "fetch_tier4: $name: sha256 mismatch; the download was deleted" >&2
        exit 1
    fi
    mv "$part/data" "$cache/$name"
    rm -rf "$part"
    echo "fetch_tier4: $name fetched and verified"
done || status=$?

# The loop runs in a subshell and stops at the first refused or failed entry; its status is
# the script's.
exit "$status"
