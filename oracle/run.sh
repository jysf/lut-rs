#!/bin/sh
# Run the oracle harness (DEC-009, SPEC-006).
#
#   oracle/run.sh --mode                 print the mode this run resolves and exit
#   oracle/run.sh selftest [baselines]   run the self-test
#   oracle/run.sh <subcommand> [args]    run `oracle.py <subcommand> ...`
#   oracle/run.sh exec <command> [args]  run any command with the oracle's tools on PATH (for
#                                        example `ociobakelut`); with ORACLE_MOUNT the working
#                                        directory is that directory, so relative file names
#                                        work in every mode (SPEC-005)
#
# ORACLE_MODE selects where the tools come from:
#   native     (default) ffmpeg built from the checksummed release tarball and the hashed
#              OpenColorIO wheel in a venv, both in a cache directory (oracle/native.sh; no
#              Docker). If provisioning fails this exits 2 with the reason: it never falls back
#              to the container.
#   container  build the pinned image from oracle/Dockerfile and run in it with no network.
#              Files named in the arguments must be paths inside the container; mount a
#              directory with ORACLE_MOUNT=/host/dir (it appears as /data).
#   host       the host's own ffmpeg and OpenColorIO, for development only (the versions are
#              checked against PINS by the self-test, nothing is provisioned). ORACLE_PYTHON
#              names a python that can import PyOpenColorIO. ORACLE_HOST=1 means the same.
# CI never sets ORACLE_HOST. See oracle/native.sh for ORACLE_CACHE and ORACLE_NO_PROVISION.
#
# Driver hooks stay with the driver. `HALD_FFMPEG_FAULT` is read by oracle/hald.sh only; the container
# never receives the environment, so in host and native mode this script removes it before it runs
# oracle.py, selftest.sh or an `exec` tool. A hook read anywhere else then fails the self-test case
# `hald_ffmpeg_interp` on every mode, not only in the container.

set -eu

here=$(cd "$(dirname "$0")" && pwd)

[ "$#" -ge 1 ] || { echo "usage: oracle/run.sh --mode | selftest [baselines] | exec <command> [args] | <subcommand> [args]" >&2; exit 2; }

# The mode: ORACLE_MODE, with ORACLE_HOST=1 as an alias for host. The two may not disagree.
mode=${ORACLE_MODE:-}
if [ "${ORACLE_HOST:-}" = 1 ]; then
    case $mode in
        "" | host) mode=host ;;
        *)
            echo "run.sh: reason=mode_conflict ORACLE_HOST=1 means ORACLE_MODE=host, but ORACLE_MODE=$mode is set" >&2
            exit 2
            ;;
    esac
fi
[ -n "$mode" ] || mode=native
case $mode in
    native | container | host) ;;
    *)
        echo "run.sh: reason=bad_mode unknown ORACLE_MODE=$mode; use native, container or host" >&2
        exit 2
        ;;
esac

if [ "$1" = --mode ]; then
    echo "$mode"
    exit 0
fi

# usage_exec: the check shared by the modes that run `exec`.
exec_args_ok() {
    [ "$#" -ge 1 ] || { echo "usage: oracle/run.sh exec <command> [args]" >&2; exit 2; }
}

# run_local: run on this machine with whatever FFMPEG, ORACLE_PYTHON and PATH say (native, host).
run_local() {
    unset HALD_FFMPEG_FAULT
    if [ "$1" = selftest ]; then
        shift
        exec sh "$here/selftest.sh" "$@"
    fi
    if [ "$1" = exec ]; then
        shift
        exec_args_ok "$@"
        if [ -n "${ORACLE_MOUNT:-}" ]; then cd "$ORACLE_MOUNT"; fi
        exec "$@"
    fi
    exec "${ORACLE_PYTHON:-python3}" "$here/oracle.py" "$@"
}

if [ "$mode" = host ]; then
    ORACLE_MODE=host
    export ORACLE_MODE
    run_local "$@"
fi

if [ "$mode" = native ]; then
    if ! sh "$here/native.sh" provision; then
        # No fallback: the container is a choice the caller makes, never a silent retry.
        echo "run.sh: native mode could not provision its tools; use ORACLE_MODE=container to try the container" >&2
        exit 2
    fi
    paths=$(sh "$here/native.sh" paths) || exit 2
    FFMPEG=$(printf '%s\n' "$paths" | sed -n 's/^FFMPEG=//p')
    ORACLE_PYTHON=$(printf '%s\n' "$paths" | sed -n 's/^ORACLE_PYTHON=//p')
    # `exec` commands (ociobakelut and friends) come from the venv; ffmpeg from its own directory.
    PATH=$(dirname "$ORACLE_PYTHON"):$(dirname "$FFMPEG"):$PATH
    ORACLE_MODE=native
    export FFMPEG ORACLE_PYTHON PATH ORACLE_MODE
    run_local "$@"
fi

# ---- container mode ----

# shellcheck disable=SC1091
. "$here/PINS"
tag=lut-rs-oracle:${FFMPEG_VERSION}-${OCIO_VERSION}

docker build \
    --build-arg BUILD_IMAGE="$BUILD_IMAGE" \
    --build-arg BASE_IMAGE="$BASE_IMAGE" \
    --build-arg FFMPEG_VERSION="$FFMPEG_VERSION" \
    --build-arg FFMPEG_SHA256="$FFMPEG_SHA256" \
    --build-arg FFMPEG_CONFIGURE="$FFMPEG_CONFIGURE" \
    --build-arg OCIO_VERSION="$OCIO_VERSION" \
    --build-arg OCIO_WHEEL_SHA256_X86_64="$OCIO_WHEEL_SHA256_X86_64" \
    --build-arg OCIO_WHEEL_SHA256_AARCH64="$OCIO_WHEEL_SHA256_AARCH64" \
    -t "$tag" "$here"

if [ "$1" = exec ]; then
    shift
    exec_args_ok "$@"
    if [ -n "${ORACLE_MOUNT:-}" ]; then
        exec docker run --rm --network none --volume "$ORACLE_MOUNT:/data" --workdir /data "$tag" "$@"
    fi
    exec docker run --rm --network none "$tag" "$@"
fi

if [ "$1" = selftest ]; then
    shift
    cmd="sh selftest.sh"
else
    cmd="python3 oracle.py"
fi
# $cmd is two fixed words, so it is split on purpose.
if [ -n "${ORACLE_MOUNT:-}" ]; then
    # shellcheck disable=SC2086
    exec docker run --rm --network none --volume "$ORACLE_MOUNT:/data" "$tag" $cmd "$@"
fi
# shellcheck disable=SC2086
exec docker run --rm --network none "$tag" $cmd "$@"
