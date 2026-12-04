#!/bin/sh
# Native oracle mode (SPEC-006, DEC-009): provision the pinned ffmpeg and OpenColorIO into a cache
# directory from checksummed inputs, with no Docker. It runs the same pinned steps as
# oracle/Dockerfile: the ffmpeg release tarball (sha256 checked before extraction, built with the
# flags in PINS) and the hashed OpenColorIO wheel (pip --require-hashes) in a virtual environment.
#
#   oracle/native.sh provision [ffmpeg|venv]   build/install what is missing or fails `check`
#   oracle/native.sh check [ffmpeg|venv]       verify the cache against the manifest and PINS
#   oracle/native.sh paths                     print FFMPEG= and ORACLE_PYTHON= (no check)
#   oracle/native.sh python-tag                the wheel tag of the python it will use (cp312, ...)
#   oracle/native.sh platform                  the platform key (macos_arm64, linux_x86_64, ...)
#   oracle/native.sh wheel-key                 the PINS name of the wheel hash this host needs
#   oracle/native.sh --help
#
# Without a target, provision and check act on both. Every failure prints one line
#   native: reason=<reason> <detail>
# on stderr and exits 1 (the cache or a checksum is wrong) or 2 (this host cannot be used).
# Nothing is written outside the cache, and no package manager is run.
#
# Environment:
#   ORACLE_CACHE          cache directory (default ${XDG_CACHE_HOME:-$HOME/.cache}/lut-rs-oracle)
#   ORACLE_NO_PROVISION=1 fail with reason=not_provisioned instead of building or installing
#   ORACLE_PINS           the PINS file to read (for tests only; default oracle/PINS)
#   ORACLE_FFMPEG_URL     the tarball URL (for tests only; default the ffmpeg.org release URL)
#
# Cache layout: dl/ (the tarball and the wheel, kept so a rebuild needs no network),
# ffmpeg-<version>-<os>-<arch>/ (bin/ffmpeg and MANIFEST), venv-<ocio>-<cpXYZ>-<os>-<arch>/.
# The cache is an accelerator, never an authority: `check` recomputes what it trusts, and
# `provision` rebuilds whatever fails it.

set -eu

LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
pins=${ORACLE_PINS:-$here/PINS}
# shellcheck disable=SC1090
. "$pins"

# The cache path in messages uses ~ for the home directory (DEC-011: no home path in logs).
cache=${ORACLE_CACHE:-${XDG_CACHE_HOME:-${HOME:?HOME is not set; set ORACLE_CACHE}/.cache}/lut-rs-oracle}

usage() {
    sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
}

# tilde TEXT: TEXT with the home directory written as ~ .
tilde() {
    if [ -n "${HOME:-}" ]; then
        printf '%s' "$1" | awk -v home="$HOME" '{ i = index($0, home); if (i) $0 = substr($0, 1, i - 1) "~" substr($0, i + length(home)); print }'
    else
        printf '%s\n' "$1"
    fi
}

# die REASON DETAIL EXIT
die() {
    printf 'native: reason=%s %s\n' "$1" "$(tilde "$2")" >&2
    exit "$3"
}

say() {
    printf 'native: %s\n' "$(tilde "$*")"
}

# ---------------------------------------------------------------- host

# need TOOL...: every tool is on PATH, or exit 2 naming the first missing one.
need() {
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 ||
            die missing_tool "tool=$tool is not installed" 2
    done
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}

need_sha() {
    command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1 ||
        die missing_tool "tool=sha256sum (or shasum) is not installed" 2
}

# platform: sets OS, ARCH (as uname prints them, lower case) and PLAT (the PINS key suffix).
platform() {
    OS=$(uname -s | tr '[:upper:]' '[:lower:]')
    ARCH=$(uname -m)
    case "$OS $ARCH" in
        "darwin arm64") PLAT=MACOS_ARM64 ;;
        "linux x86_64") PLAT=X86_64 ;;
        "linux aarch64") PLAT=AARCH64 ;;
        *) die unsupported_platform "$OS $ARCH; supported: darwin arm64, linux x86_64, linux aarch64" 2 ;;
    esac
}

# pytag: sets PYBIN (the python used) and PYTAG (cp313), or exit 2. `python3` is
# used when its minor is supported. Otherwise the supported minors are tried newest first as
# python3.14, python3.13, python3.12, because a runner or a developer machine can have a newer
# default python3 than the pinned wheels cover (macos-15 had 3.15) next to older ones.
pytag() {
    need python3
    PYBIN=
    first=
    for cand in python3 python3.14 python3.13 python3.12; do
        command -v "$cand" >/dev/null 2>&1 || continue
        ver=$("$cand" -c 'import sys; print(sys.version_info[0], sys.version_info[1])' 2>/dev/null) || continue
        major=${ver%% *}
        minor=${ver##* }
        [ -n "$first" ] || first=$major.$minor
        case " $NATIVE_PYTHON_MINORS " in
            *" $major.$minor "*)
                PYBIN=$cand
                PYTAG=cp$major$minor
                return 0
                ;;
        esac
    done
    die python_minor "python ${first:-3 (unknown)} is not supported; supported minors: $NATIVE_PYTHON_MINORS" 2
}

# wheelkey: sets WKEY (the PINS name) and WHASH (its value).
wheelkey() {
    pytag
    platform
    WKEY=OCIO_WHEEL_SHA256_$(printf '%s' "$PYTAG" | tr '[:lower:]' '[:upper:]')_$PLAT
    eval "WHASH=\${$WKEY:-}"
    [ -n "$WHASH" ] || die no_wheel_pin "PINS has no $WKEY" 2
}

ffmpeg_dir() { printf '%s/ffmpeg-%s-%s-%s' "$cache" "$FFMPEG_VERSION" "$OS" "$ARCH"; }
venv_dir() { printf '%s/venv-%s-%s-%s-%s' "$cache" "$OCIO_VERSION" "$PYTAG" "$OS" "$ARCH"; }

# manifest_get FILE KEY: the first KEY=value in FILE.
manifest_get() {
    sed -n "s/^$2=//p" "$1" | head -n 1
}

# ---------------------------------------------------------------- ffmpeg

# ffmpeg_state: 0 when the cached ffmpeg verifies; else 1 with FAIL_REASON and FAIL_DETAIL set.
ffmpeg_state() {
    d=$(ffmpeg_dir)
    if [ ! -d "$d" ] || [ ! -f "$d/bin/ffmpeg" ]; then
        FAIL_REASON=not_provisioned
        FAIL_DETAIL="no ffmpeg under the cache for $FFMPEG_VERSION $OS $ARCH"
        return 1
    fi
    if [ ! -f "$d/MANIFEST" ]; then
        FAIL_REASON=no_manifest
        FAIL_DETAIL="the cached ffmpeg has no MANIFEST"
        return 1
    fi
    if [ "$(manifest_get "$d/MANIFEST" ffmpeg_version)" != "$FFMPEG_VERSION" ] ||
        [ "$(manifest_get "$d/MANIFEST" tarball_sha256)" != "$FFMPEG_SHA256" ] ||
        [ "$(manifest_get "$d/MANIFEST" configure)" != "$FFMPEG_CONFIGURE" ]; then
        FAIL_REASON=stale_pins
        FAIL_DETAIL="the cached ffmpeg was built for other pins (version, tarball sha256 or configure flags)"
        return 1
    fi
    if [ "$(sha256_of "$d/bin/ffmpeg")" != "$(manifest_get "$d/MANIFEST" binary_sha256)" ]; then
        FAIL_REASON=binary_sha256
        FAIL_DETAIL="bin/ffmpeg does not match the sha256 in MANIFEST"
        return 1
    fi
    return 0
}

# jobs: the number of CPUs.
jobs_count() {
    getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2
}

# fetch_tarball: leave a verified tarball at $tarball or exit 1 (reason=tarball_sha256).
fetch_tarball() {
    tarball=$cache/dl/ffmpeg-$FFMPEG_VERSION.tar.xz
    mkdir -p "$cache/dl"
    # A kept download is trusted only after its checksum is computed again.
    if [ -f "$tarball" ]; then
        if [ "$(sha256_of "$tarball")" = "$FFMPEG_SHA256" ]; then return 0; fi
        say "the kept tarball fails its checksum; downloading it again"
        rm -f "$tarball"
    fi
    url=${ORACLE_FFMPEG_URL:-https://ffmpeg.org/releases/ffmpeg-$FFMPEG_VERSION.tar.xz}
    part=$tarball.part
    rm -f "$part"
    if ! curl -fsSL -o "$part" "$url"; then
        rm -f "$part"
        die download "cannot download $url; with no network, provision once online" 2
    fi
    got=$(sha256_of "$part")
    if [ "$got" != "$FFMPEG_SHA256" ]; then
        rm -f "$part"
        die tarball_sha256 "got $got, pinned $FFMPEG_SHA256" 1
    fi
    mv "$part" "$tarball"
}

provision_ffmpeg() {
    platform
    need_sha
    if ffmpeg_state; then
        return 0
    fi
    if [ "${ORACLE_NO_PROVISION:-}" = 1 ]; then
        die not_provisioned "ffmpeg: $FAIL_REASON ($FAIL_DETAIL) and ORACLE_NO_PROVISION=1" 1
    fi
    need curl tar xz make cc
    say "ffmpeg $FFMPEG_VERSION: $FAIL_REASON; building from the checksummed tarball"
    d=$(ffmpeg_dir)
    # A cache entry that failed its check is never kept: remove it before building.
    rm -rf "$d"
    fetch_tarball
    # The build directory has a fixed name relative to the cache, so two caches see the same
    # relative layout; the finished directory gets its final name only by a single mv.
    work=$cache/build-ffmpeg-$FFMPEG_VERSION-$OS-$ARCH
    stage=$cache/stage-ffmpeg-$FFMPEG_VERSION-$OS-$ARCH
    rm -rf "$work" "$stage"
    # shellcheck disable=SC2064 # expand now: the paths are fixed for this run
    trap "rm -rf '$work' '$stage'" EXIT INT TERM
    mkdir -p "$work/src" "$stage/bin"
    tar -xJf "$tarball" -C "$work/src" --strip-components=1
    log=$work/build.log
    # shellcheck disable=SC2086 # FFMPEG_CONFIGURE is a list of flags
    if ! (cd "$work/src" && ./configure $FFMPEG_CONFIGURE && make -j"$(jobs_count)" ffmpeg) >"$log" 2>&1; then
        tail -n 40 "$log" | while IFS= read -r line; do tilde "$line"; done >&2
        die build_failed "ffmpeg did not build; the last lines of the log are above" 1
    fi
    [ -f "$work/src/ffmpeg" ] || die build_failed "make wrote no ffmpeg binary" 1
    cp "$work/src/ffmpeg" "$stage/bin/ffmpeg"
    chmod +x "$stage/bin/ffmpeg"
    {
        printf 'ffmpeg_version=%s\n' "$FFMPEG_VERSION"
        printf 'tarball_sha256=%s\n' "$FFMPEG_SHA256"
        printf 'configure=%s\n' "$FFMPEG_CONFIGURE"
        printf 'cc=%s\n' "$(cc --version 2>&1 | head -n 1)"
        printf 'uname=%s\n' "$(uname -sm)"
        printf 'binary_sha256=%s\n' "$(sha256_of "$stage/bin/ffmpeg")"
        if [ "$OS" = darwin ] && command -v otool >/dev/null 2>&1; then
            otool -L "$stage/bin/ffmpeg" | sed -n '2,$p' | sed 's/^[[:space:]]*//' | while IFS= read -r line; do
                printf 'linked=%s\n' "$line"
            done
        fi
    } >"$stage/MANIFEST"
    mv "$stage" "$d"
    rm -rf "$work"
    trap - EXIT INT TERM
    say "ffmpeg $FFMPEG_VERSION built"
}

# ---------------------------------------------------------------- venv

venv_state() {
    v=$(venv_dir)
    if [ ! -x "$v/bin/python" ] || [ ! -f "$v/.provisioned" ]; then
        FAIL_REASON=not_provisioned
        FAIL_DETAIL="no complete venv for opencolorio $OCIO_VERSION $PYTAG $OS $ARCH"
        return 1
    fi
    if [ "$(cat "$v/.provisioned")" != "$WHASH" ]; then
        FAIL_REASON=stale_pins
        FAIL_DETAIL="the venv was installed from another wheel hash than PINS names"
        return 1
    fi
    got=$("$v/bin/python" -c 'import PyOpenColorIO as o; print(o.GetVersion())' 2>/dev/null) || got=
    if [ "$got" != "$OCIO_VERSION" ]; then
        FAIL_REASON=ocio_version
        FAIL_DETAIL="the venv imports OpenColorIO '$got', pinned $OCIO_VERSION"
        return 1
    fi
    return 0
}

provision_venv() {
    wheelkey
    if venv_state; then
        return 0
    fi
    if [ "${ORACLE_NO_PROVISION:-}" = 1 ]; then
        die not_provisioned "venv: $FAIL_REASON ($FAIL_DETAIL) and ORACLE_NO_PROVISION=1" 1
    fi
    need_sha
    say "opencolorio $OCIO_VERSION: $FAIL_REASON; installing the hashed $PYTAG wheel"
    v=$(venv_dir)
    mkdir -p "$cache/dl"
    rm -rf "$v"
    # shellcheck disable=SC2064
    trap "rm -rf '$v' '$cache/dl/wheel.part'" EXIT INT TERM
    "$PYBIN" -m venv "$v" >/dev/null 2>"$cache/venv.log" || die venv_failed "$PYBIN -m venv failed" 2
    req=$cache/dl/requirements-$PYTAG-$PLAT.txt
    echo "opencolorio==$OCIO_VERSION --hash=sha256:$WHASH" >"$req"
    pipflags="--disable-pip-version-check --no-cache-dir"
    # A kept wheel is installed offline when its hash verifies; otherwise it is downloaded
    # into a scratch directory and moved into dl/ only after pip and this script both check it.
    # shellcheck disable=SC2086
    if ! "$v/bin/python" -m pip install $pipflags --no-deps --only-binary :all: --require-hashes \
        --no-index --find-links "$cache/dl" -r "$req" >"$cache/venv.log" 2>&1; then
        rm -rf "$cache/dl/wheel.part"
        mkdir -p "$cache/dl/wheel.part"
        # shellcheck disable=SC2086
        if ! "$v/bin/python" -m pip download $pipflags --no-deps --only-binary :all: --require-hashes \
            -r "$req" --dest "$cache/dl/wheel.part" >"$cache/venv.log" 2>&1; then
            if grep -qi 'do not match the hashes\|Expected sha256' "$cache/venv.log"; then
                die wheel_hash "the downloaded wheel does not match the pinned sha256 $WHASH" 1
            fi
            tail -n 5 "$cache/venv.log" | while IFS= read -r line; do tilde "$line"; done >&2
            die download "cannot download the wheel; with no network, provision once online" 2
        fi
        for wheel in "$cache/dl/wheel.part"/*.whl; do
            [ "$(sha256_of "$wheel")" = "$WHASH" ] ||
                die wheel_hash "a downloaded wheel does not match the pinned sha256 $WHASH" 1
            mv "$wheel" "$cache/dl/"
        done
        rm -rf "$cache/dl/wheel.part"
        # shellcheck disable=SC2086
        "$v/bin/python" -m pip install $pipflags --no-deps --only-binary :all: --require-hashes \
            --no-index --find-links "$cache/dl" -r "$req" >"$cache/venv.log" 2>&1 ||
            die wheel_hash "the wheel does not install by hash" 1
    fi
    got=$("$v/bin/python" -c 'import PyOpenColorIO as o; print(o.GetVersion())' 2>/dev/null) || got=
    [ "$got" = "$OCIO_VERSION" ] || die ocio_version "the venv imports OpenColorIO '$got', pinned $OCIO_VERSION" 1
    printf '%s' "$WHASH" >"$v/.provisioned"
    rm -f "$cache/venv.log"
    trap - EXIT INT TERM
    say "opencolorio $OCIO_VERSION installed"
}

# ---------------------------------------------------------------- commands

target=${2:-all}
case $target in
    all | ffmpeg | venv) ;;
    *) die usage "unknown target $target; use ffmpeg or venv" 2 ;;
esac

case ${1:-} in
    --help | -h | help)
        usage
        ;;
    platform)
        platform
        printf '%s\n' "$(printf '%s_%s' "$OS" "$ARCH")"
        ;;
    python-tag)
        pytag
        printf '%s\n' "$PYTAG"
        ;;
    wheel-key)
        wheelkey
        printf '%s\n' "$WKEY"
        ;;
    paths)
        platform
        pytag
        printf 'FFMPEG=%s/bin/ffmpeg\n' "$(ffmpeg_dir)"
        printf 'ORACLE_PYTHON=%s/bin/python\n' "$(venv_dir)"
        ;;
    provision)
        platform
        if [ "$target" != venv ]; then provision_ffmpeg; fi
        if [ "$target" != ffmpeg ]; then provision_venv; fi
        ;;
    check)
        platform
        status=0
        if [ "$target" != venv ]; then
            if ffmpeg_state; then
                say "ffmpeg $FFMPEG_VERSION ok"
            else
                printf 'native: reason=%s %s\n' "$FAIL_REASON" "$FAIL_DETAIL" >&2
                status=1
            fi
        fi
        if [ "$target" != ffmpeg ]; then
            wheelkey
            if venv_state; then
                say "opencolorio $OCIO_VERSION ok"
            else
                printf 'native: reason=%s %s\n' "$FAIL_REASON" "$FAIL_DETAIL" >&2
                status=1
            fi
        fi
        exit "$status"
        ;;
    *)
        usage >&2
        exit 2
        ;;
esac
