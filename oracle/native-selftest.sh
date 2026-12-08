#!/bin/sh
# Self-test for native oracle mode (SPEC-006, DEC-009, DEC-012). Every case asserts the exit
# code AND the `reason=` text, and each red case has a passing control and an at-the-bound case,
# so a case cannot go red or green for the wrong reason (constraint oracles-shown-red).
#
#   oracle/native-selftest.sh            run every case; exit 1 on the first wrong result
#   oracle/native-selftest.sh CASE...    run only the named cases
#
# Cases that need no real ffmpeg build use a tiny file:// tarball with a stub ./configure and
# Makefile, and a copy of oracle/PINS carrying the stub tarball's checksum (ORACLE_PINS and
# ORACLE_FFMPEG_URL, which exist for this script). One case needs the network (the real wheel
# from PyPI): without it the case prints `SKIP native_wheel_hash_red: no network` and the
# script exits 3 with `NETWORK_REQUIRED=1`, so CI cannot skip it silently.
#
# Every run uses a fresh cache directory under a temporary directory, so no stale output from an
# earlier run can make a case pass or fail.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
native="$here/native.sh"
run_sh="$here/run.sh"
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT INT TERM
# Keep a copy of the caller's PATH: some cases build a PATH of their own.
REAL_PATH=$PATH
skipped=0

fail() {
    printf 'FAIL %s\n' "$*" >&2
    exit 1
}

pass() {
    printf 'ok   %s\n' "$*"
}

# ---------------------------------------------------------------- helpers

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}

# new_cache: a fresh, not yet existing cache directory (printed).
# It runs in a command substitution, so the counter lives in a file.
new_cache() {
    n_cache=$(($(cat "$T/n_cache" 2>/dev/null || echo 0) + 1))
    echo "$n_cache" >"$T/n_cache"
    printf '%s/cache%s' "$T" "$n_cache"
}

# last_digit_changed HEX: the same hex string with its last digit changed (0 becomes 1, anything
# else 0): the smallest edit that still looks like a checksum.
last_digit_changed() {
    head=${1%?}
    last=${1#"$head"}
    if [ "$last" = 0 ]; then printf '%s1' "$head"; else printf '%s0' "$head"; fi
}

# flip_byte IN OUT OFFSET: copy IN to OUT with the byte at OFFSET changed.
flip_byte() {
    cp "$1" "$2"
    old=$(dd if="$1" bs=1 skip="$3" count=1 2>/dev/null | od -An -tx1 | tr -d ' \n')
    if [ "$old" = 00 ]; then new='\001'; else new='\000'; fi
    # shellcheck disable=SC2059 # the escape is the data
    printf "$new" | dd of="$2" bs=1 seek="$3" conv=notrunc 2>/dev/null
    cmp -s "$1" "$2" && fail "flip_byte: the copy is unchanged"
    return 0
}

# Real pins, read once in a subshell so nothing leaks into this script.
pin() {
    # shellcheck disable=SC1091
    (. "$here/PINS" && eval "printf '%s' \"\${$1}\"")
}
FFMPEG_VERSION=$(pin FFMPEG_VERSION)
OCIO_VERSION=$(pin OCIO_VERSION)
NATIVE_PYTHON_MINORS=$(pin NATIVE_PYTHON_MINORS)

# make_stub DIR: DIR/ffmpeg-VERSION.tar.xz holding a stub ./configure (records its arguments) and
# a Makefile whose `ffmpeg` target writes a script that prints a version line and the arguments
# configure saw, so a case can see which flags reached configure.
make_stub() {
    mkdir -p "$1/ffmpeg-$FFMPEG_VERSION"
    cat >"$1/ffmpeg-$FFMPEG_VERSION/configure" <<'STUB'
#!/bin/sh
printf '%s\n' "$@" >config.args
exit 0
STUB
    chmod +x "$1/ffmpeg-$FFMPEG_VERSION/configure"
    {
        printf 'ffmpeg:\n'
        printf '\t{ echo "#!/bin/sh"; echo "echo ffmpeg version %s stub"; ' "$FFMPEG_VERSION"
        # shellcheck disable=SC2016 # $$ is make's escape for a shell $
        printf 'echo "# configure-args: $$(tr "\\n" " " < config.args)"; } > ffmpeg\n'
        printf '\tchmod +x ffmpeg\n'
    } >"$1/ffmpeg-$FFMPEG_VERSION/Makefile"
    (cd "$1" && tar -cJf "ffmpeg-$FFMPEG_VERSION.tar.xz" "ffmpeg-$FFMPEG_VERSION")
}

# pins_with_sha OUT SHA: a copy of the real PINS with FFMPEG_SHA256 replaced.
pins_with_sha() {
    sed "s/^FFMPEG_SHA256=.*/FFMPEG_SHA256=$2/" "$here/PINS" >"$1"
}

# Set up the stub tarball once: STUB_TAR, STUB_PINS (with its checksum) and STUB_SHA.
mkdir -p "$T/stub"
make_stub "$T/stub"
STUB_TAR="$T/stub/ffmpeg-$FFMPEG_VERSION.tar.xz"
STUB_SHA=$(sha256_of "$STUB_TAR")
STUB_PINS="$T/PINS.stub"
pins_with_sha "$STUB_PINS" "$STUB_SHA"

# nat CACHE PINS URL ARGS...: run native.sh with that environment. Exit code in RC, stdout and
# stderr together in $T/out. $T/out is removed first so an earlier run cannot be read.
nat() {
    ncache=$1 npins=$2 nurl=$3
    shift 3
    rm -f "$T/out"
    RC=0
    ORACLE_CACHE=$ncache ORACLE_PINS=$npins ORACLE_FFMPEG_URL=$nurl \
        sh "$native" "$@" >"$T/out" 2>&1 || RC=$?
}

# want NAME RC REASON: assert the last nat() exit code and, unless REASON is `-`, its reason.
want() {
    [ "$RC" -eq "$2" ] || fail "$1: exit $RC, wanted $2: $(cat "$T/out")"
    if [ "$3" != - ]; then
        grep -q "reason=$3\([^a-z_]\|\$\)" "$T/out" || fail "$1: wanted reason=$3, got: $(cat "$T/out")"
    fi
}

# only_dirs CACHE PREFIX: how many entries in CACHE start with PREFIX.
count_dirs() {
    n=0
    for entry in "$1"/"$2"*; do
        [ -e "$entry" ] && n=$((n + 1))
    done
    printf '%s' "$n"
}

stub_ffmpeg_dir() {
    for d in "$1"/ffmpeg-"$FFMPEG_VERSION"-*; do
        [ -d "$d" ] && { printf '%s' "$d"; return 0; }
    done
    return 1
}

# ---------------------------------------------------------------- cases

case_native_tarball_checksum_red() {
    # Control: the unchanged tarball passes the checksum step and builds, and the flags in PINS
    # reached ./configure (the stub records them).
    c=$(new_cache)
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want "native_tarball_checksum_control" 0 -
    d=$(stub_ffmpeg_dir "$c") || fail "native_tarball_checksum_control: no ffmpeg directory under the cache"
    [ -x "$d/bin/ffmpeg" ] || fail "native_tarball_checksum_control: no bin/ffmpeg"
    flags=$(pin FFMPEG_CONFIGURE)
    [ -n "$flags" ] || fail "native_tarball_checksum_control: FFMPEG_CONFIGURE is empty in PINS"
    # shellcheck disable=SC2086 # the pinned flags are separate words
    for flag in $flags; do
        grep -q -- "# configure-args:.* $flag\( \|\$\)\|# configure-args: $flag\( \|\$\)" "$d/bin/ffmpeg" ||
            fail "native_tarball_checksum_control: configure did not receive $flag"
    done

    # Red: one byte of the tarball changed (the pin is unchanged).
    flip_byte "$STUB_TAR" "$T/bad-ffmpeg-$FFMPEG_VERSION.tar.xz" 30
    c=$(new_cache)
    nat "$c" "$STUB_PINS" "file://$T/bad-ffmpeg-$FFMPEG_VERSION.tar.xz" provision ffmpeg
    want native_tarball_checksum_red 1 tarball_sha256
    [ ! -e "$c/dl/ffmpeg-$FFMPEG_VERSION.tar.xz" ] || fail "native_tarball_checksum_red: the bad download was kept"
    [ "$(count_dirs "$c" ffmpeg-)" -eq 0 ] || fail "native_tarball_checksum_red: an ffmpeg-* directory exists"
    [ "$(count_dirs "$c" build)" -eq 0 ] || fail "native_tarball_checksum_red: a build directory was left"

    # At the bound: the tarball is fine; the pin differs in the last hex digit only.
    pins_with_sha "$T/PINS.lastdigit" "$(last_digit_changed "$STUB_SHA")"
    c=$(new_cache)
    nat "$c" "$T/PINS.lastdigit" "file://$STUB_TAR" provision ffmpeg
    want native_tarball_checksum_last_digit 1 tarball_sha256
    [ ! -e "$c/dl/ffmpeg-$FFMPEG_VERSION.tar.xz" ] || fail "native_tarball_checksum_last_digit: the download was kept"
    [ "$(count_dirs "$c" ffmpeg-)" -eq 0 ] || fail "native_tarball_checksum_last_digit: an ffmpeg-* directory exists"
    pass native_tarball_checksum_red
}

# A download already in dl/ is checksummed again before it is used: a corrupted kept tarball is
# discarded, not built.
case_native_kept_tarball_rechecked() {
    c=$(new_cache)
    mkdir -p "$c/dl"
    flip_byte "$STUB_TAR" "$c/dl/ffmpeg-$FFMPEG_VERSION.tar.xz" 30
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_kept_tarball_rechecked 0 -
    d=$(stub_ffmpeg_dir "$c") || fail "native_kept_tarball_rechecked: nothing built"
    [ -x "$d/bin/ffmpeg" ] || fail "native_kept_tarball_rechecked: no bin/ffmpeg"
    # The corrupted copy was replaced by the good one (its checksum is the pin).
    [ "$(sha256_of "$c/dl/ffmpeg-$FFMPEG_VERSION.tar.xz")" = "$STUB_SHA" ] ||
        fail "native_kept_tarball_rechecked: the kept tarball is not the verified one"
    # Second run needs no network: an unusable URL still passes because dl/ verifies.
    nat "$c" "$STUB_PINS" "file://$T/does-not-exist.tar.xz" provision ffmpeg
    want native_kept_tarball_second_run 0 -
    pass native_kept_tarball_rechecked
}

case_native_wheel_hash_red() {
    if ! curl -fsS -m 15 -o /dev/null -I https://pypi.org/simple/opencolorio/ 2>/dev/null; then
        printf 'SKIP native_wheel_hash_red: no network\n'
        printf 'NETWORK_REQUIRED=1\n'
        skipped=1
        return 0
    fi
    key=$(sh "$native" wheel-key) || fail "native_wheel_hash_red: wheel-key failed: $key"
    good=$(pin "$key")
    [ -n "$good" ] || fail "native_wheel_hash_red: no pin named $key"

    # Control: the real hash installs, and the import reports OCIO_VERSION.
    c=$(new_cache)
    nat "$c" "$here/PINS" "file://$T/unused" provision venv
    want native_wheel_hash_control 0 -
    py=$(ORACLE_CACHE=$c sh "$native" paths | sed -n 's/^ORACLE_PYTHON=//p')
    [ -x "$py" ] || fail "native_wheel_hash_control: no venv python"
    got=$("$py" -c 'import PyOpenColorIO as o; print(o.GetVersion())')
    [ "$got" = "$OCIO_VERSION" ] || fail "native_wheel_hash_control: GetVersion $got, wanted $OCIO_VERSION"

    # Red (and at the bound): the pin differs from the real hash in the last hex digit only.
    sed "s/^$key=.*/$key=$(last_digit_changed "$good")/" "$here/PINS" >"$T/PINS.wheel"
    c=$(new_cache)
    nat "$c" "$T/PINS.wheel" "file://$T/unused" provision venv
    want native_wheel_hash_red 1 wheel_hash
    [ "$(count_dirs "$c" venv-)" -eq 0 ] || fail "native_wheel_hash_red: a venv exists under the final name"
    pass native_wheel_hash_red
}

case_native_cache_tamper_red() {
    c=$(new_cache)
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_cache_tamper_setup 0 -
    d=$(stub_ffmpeg_dir "$c") || fail "native_cache_tamper_setup: no ffmpeg directory"
    good_sha=$(sha256_of "$d/bin/ffmpeg")
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_cache_tamper_control 0 -

    # Red, at the bound: one byte appended.
    printf 'x' >>"$d/bin/ffmpeg"
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_cache_tamper_red 1 binary_sha256
    # provision does not trust it: it rebuilds, and check passes again with the original bytes.
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_cache_tamper_rebuild 0 -
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_cache_tamper_rebuilt_check 0 -
    [ "$(sha256_of "$d/bin/ffmpeg")" = "$good_sha" ] || fail "native_cache_tamper_rebuild: the binary was not rebuilt"

    # A missing MANIFEST is a failure of its own kind.
    rm "$d/MANIFEST"
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_cache_no_manifest 1 no_manifest
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_cache_no_manifest_rebuild 0 -
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_cache_no_manifest_rebuilt 0 -
    pass native_cache_tamper_red
}

case_native_stale_pins_red() {
    c=$(new_cache)
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_stale_pins_setup 0 -
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" check ffmpeg
    want native_stale_pins_control 0 -

    # FFMPEG_CONFIGURE edited (one extra flag).
    sed 's/^FFMPEG_CONFIGURE="/FFMPEG_CONFIGURE="--disable-network /' "$STUB_PINS" >"$T/PINS.cfg"
    cmp -s "$STUB_PINS" "$T/PINS.cfg" && fail "native_stale_pins_red: the configure edit did not apply"
    nat "$c" "$T/PINS.cfg" "file://$STUB_TAR" check ffmpeg
    want native_stale_pins_configure 1 stale_pins

    # FFMPEG_SHA256 edited in the last digit only (the version, hence the directory, is unchanged).
    pins_with_sha "$T/PINS.sha" "$(last_digit_changed "$STUB_SHA")"
    nat "$c" "$T/PINS.sha" "file://$STUB_TAR" check ffmpeg
    want native_stale_pins_sha 1 stale_pins

    # FFMPEG_VERSION edited: the cache directory is named by version, so the new version finds
    # nothing (not_provisioned); the same directory under the new name is stale_pins.
    sed 's/^FFMPEG_VERSION=.*/FFMPEG_VERSION=0.0.1/' "$STUB_PINS" >"$T/PINS.ver"
    nat "$c" "$T/PINS.ver" "file://$STUB_TAR" check ffmpeg
    want native_stale_pins_version_new_dir 1 not_provisioned
    d=$(stub_ffmpeg_dir "$c")
    cp -R "$d" "$c/ffmpeg-0.0.1-${d#"$c"/ffmpeg-"$FFMPEG_VERSION"-}"
    nat "$c" "$T/PINS.ver" "file://$STUB_TAR" check ffmpeg
    want native_stale_pins_version 1 stale_pins
    pass native_stale_pins_red
}

# ORACLE_NO_PROVISION=1 never builds: it fails with not_provisioned and creates nothing.
case_native_no_provision() {
    c=$(new_cache)
    rm -f "$T/out"
    RC=0
    ORACLE_NO_PROVISION=1 ORACLE_CACHE=$c ORACLE_PINS=$STUB_PINS ORACLE_FFMPEG_URL=file://$STUB_TAR \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_no_provision_red 1 not_provisioned
    [ "$(count_dirs "$c" ffmpeg-)" -eq 0 ] || fail "native_no_provision_red: a directory was built"
    # Control: once provisioned, the same setting passes.
    nat "$c" "$STUB_PINS" "file://$STUB_TAR" provision ffmpeg
    want native_no_provision_setup 0 -
    rm -f "$T/out"
    RC=0
    ORACLE_NO_PROVISION=1 ORACLE_CACHE=$c ORACLE_PINS=$STUB_PINS ORACLE_FFMPEG_URL=file://$STUB_TAR \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_no_provision_control 0 -
    pass native_no_provision
}

# no_cc_path DIR: a PATH directory of links to the standard tools, without any compiler.
make_limited_bin() {
    mkdir -p "$1"
    for tool in sh dirname basename uname mkdir rm mv cp cat sed awk tr grep head tail cut sort \
        wc date test od dd cmp ls ln chmod mktemp id env sleep find tar xz curl make python3 \
        shasum sha256sum getconf otool; do
        found=$(PATH=$REAL_PATH command -v "$tool" 2>/dev/null || true)
        case $found in
            /*) ln -sf "$found" "$1/$tool" ;;
        esac
    done
}

case_native_no_silent_fallback() {
    make_limited_bin "$T/bin-nocc"
    [ ! -e "$T/bin-nocc/cc" ] || fail "native_no_silent_fallback: the limited PATH has cc"
    mkdir -p "$T/bin-docker"
    cat >"$T/bin-docker/docker" <<STUB
#!/bin/sh
echo started >"$T/docker-marker"
exit 0
STUB
    chmod +x "$T/bin-docker/docker"

    # Red: no compiler. Exit 2, missing_tool naming cc, the container named as the way out,
    # and the stub docker never ran.
    rm -f "$T/docker-marker" "$T/out"
    c=$(new_cache)
    RC=0
    PATH="$T/bin-docker:$T/bin-nocc" ORACLE_CACHE=$c sh "$run_sh" selftest >"$T/out" 2>&1 || RC=$?
    want native_no_silent_fallback 2 missing_tool
    grep -q 'cc' "$T/out" || fail "native_no_silent_fallback: cc is not named: $(cat "$T/out")"
    grep -q 'tool=cc' "$T/out" || fail "native_no_silent_fallback: wanted tool=cc: $(cat "$T/out")"
    grep -q 'ORACLE_MODE=container' "$T/out" || fail "native_no_silent_fallback: no way out named: $(cat "$T/out")"
    [ ! -e "$T/docker-marker" ] || fail "native_no_silent_fallback: docker was started"
    [ "$(count_dirs "$c" ffmpeg-)" -eq 0 ] || fail "native_no_silent_fallback: a cache entry exists"

    # Control: the same PATH with a compiler passes the tool check (the stub tarball builds);
    # docker still did not run.
    ln -sf "$(PATH=$REAL_PATH command -v cc)" "$T/bin-nocc/cc"
    c=$(new_cache)
    rm -f "$T/out"
    RC=0
    PATH="$T/bin-docker:$T/bin-nocc" ORACLE_CACHE=$c ORACLE_PINS=$STUB_PINS ORACLE_FFMPEG_URL=file://$STUB_TAR \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_no_silent_fallback_control 0 -
    [ ! -e "$T/docker-marker" ] || fail "native_no_silent_fallback_control: docker was started"
    rm "$T/bin-nocc/cc"

    # Another failure (a checksum mismatch) through run.sh: exit 2, the reason, the way out, no docker.
    flip_byte "$STUB_TAR" "$T/bad2-ffmpeg-$FFMPEG_VERSION.tar.xz" 30
    c=$(new_cache)
    rm -f "$T/docker-marker" "$T/out"
    RC=0
    PATH="$T/bin-docker:$REAL_PATH" ORACLE_CACHE=$c ORACLE_PINS=$STUB_PINS \
        ORACLE_FFMPEG_URL="file://$T/bad2-ffmpeg-$FFMPEG_VERSION.tar.xz" \
        sh "$run_sh" selftest >"$T/out" 2>&1 || RC=$?
    want native_no_silent_fallback_checksum 2 tarball_sha256
    grep -q 'ORACLE_MODE=container' "$T/out" || fail "native_no_silent_fallback_checksum: no way out named"
    [ ! -e "$T/docker-marker" ] || fail "native_no_silent_fallback_checksum: docker was started"
    pass native_no_silent_fallback
}

# stub_venv CACHE PINS VERSION [HASH]: a complete-looking venv for this host under CACHE whose
# python prints VERSION for anything it is asked, with `.provisioned` holding HASH (default: the
# hash PINS names for this host). Prints the venv directory.
stub_venv() {
    sv_py=$(ORACLE_CACHE=$1 sh "$native" paths | sed -n 's/^ORACLE_PYTHON=//p')
    sv_dir=$(dirname "$(dirname "$sv_py")")
    mkdir -p "$sv_dir/bin"
    printf '#!/bin/sh\necho "%s"\n' "$3" >"$sv_dir/bin/python"
    chmod +x "$sv_dir/bin/python"
    sv_key=$(sh "$native" wheel-key)
    # shellcheck disable=SC1090
    sv_hash=${4:-$(. "$2" && eval "printf '%s' \"\${$sv_key}\"")}
    printf '%s' "$sv_hash" >"$sv_dir/.provisioned"
    printf '%s' "$sv_dir"
}

# The venv counterpart of native_cache_tamper_red: check recomputes what it trusts. Offline.
case_native_venv_cache_red() {
    key=$(sh "$native" wheel-key) || fail "native_venv_cache_red: wheel-key failed: $key"
    good=$(pin "$key")
    c=$(new_cache)
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_absent 1 not_provisioned
    v=$(stub_venv "$c" "$here/PINS" "$OCIO_VERSION")
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_control 0 -

    # stale_pins: PINS names another wheel hash (the last digit only); the venv holds the old one.
    sed "s/^$key=.*/$key=$(last_digit_changed "$good")/" "$here/PINS" >"$T/PINS.venvhash"
    nat "$c" "$T/PINS.venvhash" "file://$T/unused" check venv
    want native_venv_cache_stale_pins 1 stale_pins
    # ...and a venv installed from the other hash is stale against the real PINS.
    printf '%s' "$(last_digit_changed "$good")" >"$v/.provisioned"
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_stale_pins_installed 1 stale_pins
    printf '%s' "$good" >"$v/.provisioned"

    # ocio_version: the venv imports another OCIO (last digit of the patch version only).
    other="${OCIO_VERSION%?}$(( ${OCIO_VERSION##*.} + 1 ))"
    printf '#!/bin/sh\necho "%s"\n' "$other" >"$v/bin/python"
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_ocio_version 1 ocio_version
    printf '#!/bin/sh\necho "%s"\n' "$OCIO_VERSION" >"$v/bin/python"
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_restored 0 -

    # An incomplete venv (no marker, or no python) is not provisioned.
    rm "$v/.provisioned"
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_no_marker 1 not_provisioned
    printf '%s' "$good" >"$v/.provisioned"
    rm "$v/bin/python"
    nat "$c" "$here/PINS" "file://$T/unused" check venv
    want native_venv_cache_no_python 1 not_provisioned
    # ORACLE_NO_PROVISION refuses to repair a failing venv.
    rm -f "$T/out"
    RC=0
    ORACLE_NO_PROVISION=1 ORACLE_CACHE=$c sh "$native" provision venv >"$T/out" 2>&1 || RC=$?
    want native_venv_cache_no_provision 1 not_provisioned
    pass native_venv_cache_red
}

# The wheel counterpart of native_kept_tarball_rechecked (needs the network for the first download).
case_native_kept_wheel_rechecked() {
    if ! curl -fsS -m 15 -o /dev/null -I https://pypi.org/simple/opencolorio/ 2>/dev/null; then
        printf 'SKIP native_kept_wheel_rechecked: no network\n'
        printf 'NETWORK_REQUIRED=1\n'
        skipped=1
        return 0
    fi
    key=$(sh "$native" wheel-key) || fail "native_kept_wheel_rechecked: wheel-key failed"
    good=$(pin "$key")
    c1=$(new_cache)
    nat "$c1" "$here/PINS" "file://$T/unused" provision venv
    want native_kept_wheel_setup 0 -
    wheel=
    for w in "$c1"/dl/*.whl; do wheel=$w; done
    [ -f "$wheel" ] || fail "native_kept_wheel_setup: no wheel kept in dl/"
    [ "$(sha256_of "$wheel")" = "$good" ] || fail "native_kept_wheel_setup: the kept wheel is not the pinned one"

    # Control: an untampered kept wheel installs with no network (the index is a closed port).
    c2=$(new_cache)
    mkdir -p "$c2/dl"
    cp "$wheel" "$c2/dl/"
    rm -f "$T/out"
    RC=0
    PIP_INDEX_URL=http://127.0.0.1:9/ ORACLE_CACHE=$c2 sh "$native" provision venv >"$T/out" 2>&1 || RC=$?
    want native_kept_wheel_control 0 -

    # Red, at the bound: one byte appended (a zip still opens, so only the checksum can tell).
    c3=$(new_cache)
    mkdir -p "$c3/dl"
    cp "$wheel" "$c3/dl/"
    printf 'x' >>"$c3/dl/$(basename "$wheel")"
    nat "$c3" "$here/PINS" "file://$T/unused" provision venv
    want native_kept_wheel_rechecked 0 -
    [ "$(sha256_of "$c3/dl/$(basename "$wheel")")" = "$good" ] ||
        fail "native_kept_wheel_rechecked: the tampered wheel is still in dl/"
    # And with no network the tampered wheel is refused, never installed.
    c4=$(new_cache)
    mkdir -p "$c4/dl"
    cp "$wheel" "$c4/dl/"
    printf 'x' >>"$c4/dl/$(basename "$wheel")"
    rm -f "$T/out"
    RC=0
    PIP_INDEX_URL=http://127.0.0.1:9/ ORACLE_CACHE=$c4 sh "$native" provision venv >"$T/out" 2>&1 || RC=$?
    [ "$RC" -ne 0 ] || fail "native_kept_wheel_offline_red: a tampered kept wheel was installed offline"
    [ "$(count_dirs "$c4" venv-)" -eq 0 ] || fail "native_kept_wheel_offline_red: a venv exists under the final name"

    # provision repairs a failing venv from the kept wheel, offline (the index is a closed port).
    # First start: .provisioned holds another hash. Second: the venv's python reports another
    # OCIO version. Each leaves a marker file in the old venv, which the repair must delete.
    v=$(dirname "$(dirname "$(ORACLE_CACHE=$c1 sh "$native" paths | sed -n 's/^ORACLE_PYTHON=//p')")")
    [ -x "$v/bin/python" ] || fail "native_venv_repair: no venv in the setup cache"
    for start in stale_hash wrong_ocio; do
        touch "$v/old-venv-marker"
        if [ "$start" = stale_hash ]; then
            printf '%s' "$(last_digit_changed "$good")" >"$v/.provisioned"
        else
            cp "$v/bin/python" "$T/python.real" 2>/dev/null || true
            rm -f "$v/bin/python"
            printf '#!/bin/sh\necho "%s"\n' "${OCIO_VERSION%?}$(( ${OCIO_VERSION##*.} + 1 ))" >"$v/bin/python"
            chmod +x "$v/bin/python"
        fi
        nat "$c1" "$here/PINS" "file://$T/unused" check venv
        want "native_venv_repair_red ($start)" 1 -
        rm -f "$T/out"
        RC=0
        PIP_INDEX_URL=http://127.0.0.1:9/ ORACLE_CACHE=$c1 sh "$native" provision venv >"$T/out" 2>&1 || RC=$?
        want "native_venv_repair ($start)" 0 -
        [ "$(cat "$v/.provisioned")" = "$good" ] || fail "native_venv_repair ($start): .provisioned is not the pinned hash"
        [ ! -e "$v/old-venv-marker" ] || fail "native_venv_repair ($start): the old venv was not deleted before reinstalling"
        nat "$c1" "$here/PINS" "file://$T/unused" check venv
        want "native_venv_repair_check ($start)" 0 -
    done
    pass native_kept_wheel_rechecked
}

# stub_python DIR NAME MINOR: DIR/NAME, a python that reports 3.MINOR whatever it is asked.
stub_python() {
    mkdir -p "$1"
    cat >"$1/$2" <<STUB
#!/bin/sh
echo "3 $3"
STUB
    chmod +x "$1/$2"
}

# python_tag_with DIR: run `native.sh python-tag` with DIR first on a PATH that has no python of
# its own (the standard tools only), so the stubs in DIR are the only interpreters.
python_tag_with() {
    make_limited_bin "$T/bin-nopy"
    rm -f "$T/bin-nopy/python3"
    rm -f "$T/out"
    RC=0
    PATH="$1:$T/bin-nopy" sh "$native" python-tag >"$T/out" 2>&1 || RC=$?
}

case_native_unsupported_python_red() {
    n=0
    # Controls: every supported minor as `python3` passes and names its tag.
    for minor in $NATIVE_PYTHON_MINORS; do
        m=${minor#3.}
        n=$((n + 1))
        stub_python "$T/py$n" python3 "$m"
        python_tag_with "$T/py$n"
        [ "$RC" -eq 0 ] || fail "native_unsupported_python_control $minor: exit $RC: $(cat "$T/out")"
        [ "$(cat "$T/out")" = "cp3$m" ] || fail "native_unsupported_python_control $minor: got $(cat "$T/out")"
    done
    # Red: 3.9, and the two minors just outside the supported range (at the bound).
    lowest=${NATIVE_PYTHON_MINORS%% *}
    highest=${NATIVE_PYTHON_MINORS##* }
    for minor in 3.9 "3.$((${lowest#3.} - 1))" "3.$((${highest#3.} + 1))"; do
        m=${minor#3.}
        n=$((n + 1))
        stub_python "$T/py$n" python3 "$m"
        python_tag_with "$T/py$n"
        want "native_unsupported_python_red $minor" 2 python_minor
        grep -q "$NATIVE_PYTHON_MINORS" "$T/out" || fail "native_unsupported_python_red $minor: supported minors not listed: $(cat "$T/out")"
        grep -q "$minor" "$T/out" || fail "native_unsupported_python_red $minor: the minor is not named: $(cat "$T/out")"
    done
    # A newer default python3 (3.15, as on the macos-15 runner) with a supported python3.13 beside it:
    # the supported one is used. A supported python3 is preferred over a supported python3.14.
    stub_python "$T/pyfall" python3 15
    stub_python "$T/pyfall" python3.13 13
    python_tag_with "$T/pyfall"
    [ "$RC" -eq 0 ] && [ "$(cat "$T/out")" = cp313 ] || fail "native_python_fallback: exit $RC, got $(cat "$T/out")"
    stub_python "$T/pyprefer" python3 12
    stub_python "$T/pyprefer" python3.14 14
    python_tag_with "$T/pyprefer"
    [ "$RC" -eq 0 ] && [ "$(cat "$T/out")" = cp312 ] || fail "native_python_prefers_python3: exit $RC, got $(cat "$T/out")"
    # Red: a candidate that is also unsupported does not rescue it (python3.15 beside python3.15).
    stub_python "$T/pynone" python3 15
    stub_python "$T/pynone" python3.13 11
    python_tag_with "$T/pynone"
    want native_python_fallback_red 2 python_minor
    # No python at all: a missing tool, not a python_minor.
    mkdir -p "$T/emptydir"
    python_tag_with "$T/emptydir"
    want native_python_missing 2 missing_tool
    pass native_unsupported_python_red
}

# stub_uname S M: a uname reporting the given system and machine for -s and -m.
stub_uname() {
    mkdir -p "$T/bin-uname"
    cat >"$T/bin-uname/uname" <<STUB
#!/bin/sh
case "\$*" in
    -s) echo "$1" ;;
    -m) echo "$2" ;;
    -sm) echo "$1 $2" ;;
    *) echo "$1" ;;
esac
STUB
    chmod +x "$T/bin-uname/uname"
}

case_native_unsupported_platform_red() {
    for pair in "Darwin arm64" "Linux x86_64" "Linux aarch64"; do
        # shellcheck disable=SC2086 # two words on purpose
        stub_uname $pair
        rm -f "$T/out"
        RC=0
        PATH="$T/bin-uname:$REAL_PATH" sh "$native" platform >"$T/out" 2>&1 || RC=$?
        [ "$RC" -eq 0 ] || fail "native_unsupported_platform_control ($pair): exit $RC: $(cat "$T/out")"
    done
    # macOS x86_64 is refused (no runner, no developer need); so are the others.
    for pair in "Darwin x86_64" "Linux riscv64" "FreeBSD amd64" "Linux armv7l"; do
        # shellcheck disable=SC2086
        stub_uname $pair
        rm -f "$T/out"
        RC=0
        PATH="$T/bin-uname:$REAL_PATH" sh "$native" platform >"$T/out" 2>&1 || RC=$?
        want "native_unsupported_platform_red ($pair)" 2 unsupported_platform
    done
    pass native_unsupported_platform_red
}

# No message from native.sh contains the home directory (DEC-011): the default cache lives under
# it, so a fake HOME is searched for in what is printed.
case_native_no_home_path() {
    fakehome="$T/home/someone-private"
    mkdir -p "$fakehome"
    rm -f "$T/out"
    RC=0
    HOME=$fakehome XDG_CACHE_HOME='' ORACLE_CACHE='' ORACLE_PINS=$STUB_PINS ORACLE_FFMPEG_URL=file://$STUB_TAR \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_no_home_path 0 -
    if grep -q "$fakehome" "$T/out"; then fail "native_no_home_path: the output names the home directory: $(cat "$T/out")"; fi
    [ -f "$fakehome/.cache/lut-rs-oracle/dl/ffmpeg-$FFMPEG_VERSION.tar.xz" ] ||
        fail "native_no_home_path: the default cache is not under HOME/.cache/lut-rs-oracle"
    # Control for the XDG branch: with XDG_CACHE_HOME set the cache lands under it, not in HOME/.cache.
    rm -rf "$fakehome/.cache"
    xdg="$T/xdg-cache"
    rm -f "$T/out"
    RC=0
    HOME=$fakehome XDG_CACHE_HOME=$xdg ORACLE_CACHE='' ORACLE_PINS=$STUB_PINS ORACLE_FFMPEG_URL=file://$STUB_TAR \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_xdg_cache 0 -
    [ -f "$xdg/lut-rs-oracle/dl/ffmpeg-$FFMPEG_VERSION.tar.xz" ] || fail "native_xdg_cache: the cache is not under XDG_CACHE_HOME"
    [ ! -e "$fakehome/.cache" ] || fail "native_xdg_cache: something was written under HOME/.cache"
    # A failing run prints no home path either.
    flip_byte "$STUB_TAR" "$T/bad3-ffmpeg-$FFMPEG_VERSION.tar.xz" 30
    rm -rf "$fakehome/.cache"
    rm -f "$T/out"
    RC=0
    HOME=$fakehome XDG_CACHE_HOME='' ORACLE_CACHE='' ORACLE_PINS=$STUB_PINS \
        ORACLE_FFMPEG_URL="file://$T/bad3-ffmpeg-$FFMPEG_VERSION.tar.xz" \
        sh "$native" provision ffmpeg >"$T/out" 2>&1 || RC=$?
    want native_no_home_path_failure 1 tarball_sha256
    if grep -q "$fakehome" "$T/out"; then fail "native_no_home_path: the failure names the home directory: $(cat "$T/out")"; fi
    pass native_no_home_path
}

# mode CASE-NAME EXPECTED ENV...: run `run.sh --mode` with the given variables and nothing else.
case_mode_selection() {
    c=$(new_cache)
    modecheck() {
        mname=$1 mwant=$2
        shift 2
        rm -f "$T/out"
        RC=0
        env -u ORACLE_HOST -u ORACLE_MODE ORACLE_CACHE="$c" "$@" sh "$run_sh" --mode >"$T/out" 2>&1 || RC=$?
        [ "$RC" -eq 0 ] || fail "mode_selection $mname: exit $RC: $(cat "$T/out")"
        [ "$(cat "$T/out")" = "$mwant" ] || fail "mode_selection $mname: printed $(cat "$T/out"), wanted $mwant"
    }
    modecheck default native
    modecheck host_alias host ORACLE_HOST=1
    modecheck container container ORACLE_MODE=container
    modecheck host host ORACLE_MODE=host
    modecheck native native ORACLE_MODE=native
    modecheck empty_mode native ORACLE_MODE=
    modecheck host_alias_with_host host ORACLE_HOST=1 ORACLE_MODE=host
    modecheck host_zero_is_not_host native ORACLE_HOST=0

    # Red: an unknown mode exits 2 naming the value; the control is the known names above.
    badcheck() {
        mname=$1 mreason=$2 mpat=$3
        shift 3
        rm -f "$T/out"
        RC=0
        env -u ORACLE_HOST -u ORACLE_MODE ORACLE_CACHE="$c" "$@" sh "$run_sh" --mode >"$T/out" 2>&1 || RC=$?
        want "mode_selection $mname" 2 "$mreason"
        grep -q -- "$mpat" "$T/out" || fail "mode_selection $mname: $mpat is not named: $(cat "$T/out")"
    }
    badcheck bogus bad_mode bogus ORACLE_MODE=bogus
    badcheck near_miss bad_mode Native ORACLE_MODE=Native
    badcheck host_conflicts_with_container mode_conflict container ORACLE_HOST=1 ORACLE_MODE=container
    # Asking for the mode provisions nothing.
    [ ! -e "$c" ] || fail "mode_selection: --mode created the cache"
    pass mode_selection
}

# ci_check FILE: assert the workflow's rules; prints reason=... and returns 1 on a violation.
ci_check() {
    wf=$1
    grep -q '^  native:' "$wf" || { echo "reason=missing_job native"; return 1; }
    grep -q '^  container:' "$wf" || { echo "reason=missing_job container"; return 1; }
    if grep -q 'ORACLE_HOST' "$wf"; then echo "reason=ci_sets_host"; return 1; fi
    # The native job is the lines from `  native:` to the next job (two-space key).
    awk '/^  native:/ { on = 1; next } on && /^  [a-z][a-z0-9_-]*:/ { on = 0 } on { print }' "$wf" >"$T/native-job"
    if grep -q -- '-latest' "$T/native-job"; then echo "reason=floating_runner"; return 1; fi
    # Every `uses:` line is pinned by a full 40-hex commit SHA.
    if grep 'uses:' "$wf" | grep -qv '@[0-9a-f]\{40\}\( \|$\)'; then echo "reason=unpinned_action"; return 1; fi
    # The three legs (x86_64 Linux, aarch64 Linux, macOS) are named, and the cache key carries the
    # runner's architecture so two architectures never share a cached venv or ffmpeg build.
    grep -q 'os: \[ubuntu-24.04, ubuntu-24.04-arm, macos-15\]' "$T/native-job" || { echo "reason=matrix_legs"; return 1; }
    grep -q 'key: oracle-native-.*runner\.arch' "$wf" || { echo "reason=cache_key_no_arch"; return 1; }
    # No step may be conditioned on the leg (matrix.os, runner.os or runner.arch): every leg runs every step.
    if grep -E '^[[:space:]]*(- )?if:.*(matrix\.os|runner\.os|runner\.arch)' "$T/native-job" >/dev/null; then echo "reason=leg_skips_step"; return 1; fi
    echo ok
}

case_ci_never_sets_host() {
    wf="$here/../.github/workflows/oracle.yml"
    [ "$(ci_check "$wf")" = ok ] || fail "ci_never_sets_host: the real workflow fails: $(ci_check "$wf")"
    # Red: ORACLE_HOST added.
    sed 's/^    steps:/    env:\n      ORACLE_HOST: 1\n    steps:/' "$wf" >"$T/oracle.host.yml"
    cmp -s "$wf" "$T/oracle.host.yml" && fail "ci_never_sets_host: the host edit did not apply"
    out=$(ci_check "$T/oracle.host.yml" || true)
    [ "$out" = reason=ci_sets_host ] || fail "ci_never_sets_host: wanted reason=ci_sets_host, got: $out"
    # Red: the native job on a floating runner. The edit is limited to the native job.
    awk '/^  native:/ { on = 1 } on && /^  container:/ { on = 0 }
         on && /runs-on:/ { sub(/runs-on:.*/, "runs-on: ubuntu-latest") } { print }' "$wf" >"$T/oracle.float.yml"
    cmp -s "$wf" "$T/oracle.float.yml" && fail "ci_never_sets_host: the runner edit did not apply"
    out=$(ci_check "$T/oracle.float.yml" || true)
    [ "$out" = reason=floating_runner ] || fail "ci_never_sets_host: wanted reason=floating_runner, got: $out"
    # Red: a matrix entry that floats (macos-latest) in the native job.
    sed 's/macos-15/macos-latest/' "$wf" >"$T/oracle.macfloat.yml"
    cmp -s "$wf" "$T/oracle.macfloat.yml" && fail "ci_never_sets_host: the macOS edit did not apply"
    out=$(ci_check "$T/oracle.macfloat.yml" || true)
    [ "$out" = reason=floating_runner ] || fail "ci_never_sets_host: wanted reason=floating_runner for macos-latest, got: $out"
    # Red: an action pinned by tag.
    sed 's/actions\/cache@[0-9a-f]\{40\}/actions\/cache@v5/' "$wf" >"$T/oracle.tag.yml"
    cmp -s "$wf" "$T/oracle.tag.yml" && fail "ci_never_sets_host: the tag edit did not apply"
    out=$(ci_check "$T/oracle.tag.yml" || true)
    [ "$out" = reason=unpinned_action ] || fail "ci_never_sets_host: wanted reason=unpinned_action, got: $out"
    # At the bound: the pin must be exactly 40 hex digits. A 7-digit prefix, 39 digits and 41 digits
    # all fail; the control (40) is the real workflow above.
    for variant in 's/actions\/cache@\([0-9a-f]\{7\}\)[0-9a-f]\{33\}/actions\/cache@\1/' \
        's/actions\/cache@\([0-9a-f]\{39\}\)[0-9a-f]/actions\/cache@\1/' \
        's/actions\/cache@\([0-9a-f]\{40\}\)/actions\/cache@\1a/'; do
        sed "$variant" "$wf" >"$T/oracle.sha.yml"
        cmp -s "$wf" "$T/oracle.sha.yml" && fail "ci_never_sets_host: the SHA edit did not apply ($variant)"
        out=$(ci_check "$T/oracle.sha.yml" || true)
        [ "$out" = reason=unpinned_action ] || fail "ci_never_sets_host: wanted unpinned_action for $variant, got: $out"
    done
    # Red: the arm leg dropped from the matrix; the cache key without the architecture.
    sed 's/ubuntu-24.04-arm, //' "$wf" >"$T/oracle.noarm.yml"
    cmp -s "$wf" "$T/oracle.noarm.yml" && fail "ci_never_sets_host: the matrix edit did not apply"
    out=$(ci_check "$T/oracle.noarm.yml" || true)
    [ "$out" = reason=matrix_legs ] || fail "ci_never_sets_host: wanted matrix_legs, got: $out"
    sed 's/-\${{ runner.arch }}//' "$wf" >"$T/oracle.noarch.yml"
    cmp -s "$wf" "$T/oracle.noarch.yml" && fail "ci_never_sets_host: the cache key edit did not apply"
    out=$(ci_check "$T/oracle.noarch.yml" || true)
    [ "$out" = reason=cache_key_no_arch ] || fail "ci_never_sets_host: wanted cache_key_no_arch, got: $out"
    # Red: a step that skips on the arm leg (the condition is added to the first step of the native job).
    awk '/^  native:/ { on = 1 } on && /^      - name: Restore the oracle cache/ { print; print "        if: runner.arch != '"'"'ARM64'"'"'"; on = 0; next } { print }' "$wf" >"$T/oracle.skiparm.yml"
    cmp -s "$wf" "$T/oracle.skiparm.yml" && fail "ci_never_sets_host: the skip edit did not apply"
    out=$(ci_check "$T/oracle.skiparm.yml" || true)
    [ "$out" = reason=leg_skips_step ] || fail "ci_never_sets_host: wanted leg_skips_step, got: $out"
    # Red: a missing job.
    sed 's/^  container:/  containers:/' "$wf" >"$T/oracle.nojob.yml"
    out=$(ci_check "$T/oracle.nojob.yml" || true)
    [ "$out" = "reason=missing_job container" ] || fail "ci_never_sets_host: wanted missing_job container, got: $out"
    pass ci_never_sets_host
}

# ---------------------------------------------------------------- run

all_cases="native_tarball_checksum_red native_kept_tarball_rechecked native_wheel_hash_red
    native_cache_tamper_red native_venv_cache_red native_kept_wheel_rechecked native_stale_pins_red native_no_provision native_no_silent_fallback
    native_unsupported_python_red native_unsupported_platform_red native_no_home_path
    mode_selection ci_never_sets_host"

[ -f "$native" ] || fail "oracle/native.sh does not exist"

if [ "$#" -eq 0 ]; then
    # shellcheck disable=SC2086 # a list of names
    set -- $all_cases
fi
for name in "$@"; do
    case " $all_cases " in
        *[[:space:]]"$name"[[:space:]]*) ;;
        *) fail "unknown case $name" ;;
    esac
    "case_$name"
done

if [ "$skipped" -ne 0 ]; then
    echo "native selftest: a case needing the network was skipped" >&2
    exit 3
fi
echo "native selftest: all cases passed"
