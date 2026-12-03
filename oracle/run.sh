#!/bin/sh
# Run the oracle harness in the pinned container (DEC-009).
#
#   oracle/run.sh selftest [baselines]   build the image, run the self-test in it
#   oracle/run.sh <subcommand> [args]    build the image, run `oracle.py <subcommand> ...` in it
#
# Files named in the arguments must be paths inside the container; mount a directory
# with ORACLE_MOUNT=/host/dir (it appears as /data). The container runs with no network.
#
# ORACLE_HOST=1 runs on the host's own ffmpeg and OpenColorIO instead of the container.
# That is for development only (the host versions are not the pinned container's) and
# the CI job never sets it. ORACLE_PYTHON names a python that can import PyOpenColorIO.

set -eu

here=$(cd "$(dirname "$0")" && pwd)

[ "$#" -ge 1 ] || { echo "usage: oracle/run.sh selftest [baselines] | <subcommand> [args]" >&2; exit 2; }

if [ "${ORACLE_HOST:-}" = 1 ]; then
    if [ "$1" = selftest ]; then
        shift
        exec sh "$here/selftest.sh" "$@"
    fi
    exec "${ORACLE_PYTHON:-python3}" "$here/oracle.py" "$@"
fi

# shellcheck disable=SC1091
. "$here/PINS"
tag=lut-rs-oracle:${FFMPEG_VERSION}-${OCIO_VERSION}

docker build \
    --build-arg BUILD_IMAGE="$BUILD_IMAGE" \
    --build-arg BASE_IMAGE="$BASE_IMAGE" \
    --build-arg FFMPEG_VERSION="$FFMPEG_VERSION" \
    --build-arg FFMPEG_SHA256="$FFMPEG_SHA256" \
    --build-arg OCIO_VERSION="$OCIO_VERSION" \
    --build-arg OCIO_WHEEL_SHA256_X86_64="$OCIO_WHEEL_SHA256_X86_64" \
    --build-arg OCIO_WHEEL_SHA256_AARCH64="$OCIO_WHEEL_SHA256_AARCH64" \
    -t "$tag" "$here"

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
