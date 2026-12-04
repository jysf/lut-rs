# Oracle container (SPEC-004, DEC-009): ffmpeg and OpenColorIO, run and never linked.
#
# Every version, digest and configure flag comes from oracle/PINS through build arguments
# (oracle/run.sh passes them; oracle/native.sh reads the same file). No argument has a default,
# so a build without them fails instead of picking a floating tag. No package manager installs
# anything: ffmpeg is compiled from a checksummed release tarball and the OCIO wheel is
# installed by hash.

ARG BUILD_IMAGE
ARG BASE_IMAGE

# ---- stage 1: ffmpeg from the release tarball, no external libraries ----
FROM ${BUILD_IMAGE} AS ffmpeg-build
ARG FFMPEG_VERSION
ARG FFMPEG_SHA256
ARG FFMPEG_CONFIGURE
WORKDIR /build
# The tarball is fetched at build time only; the final image never touches the network.
RUN curl -fsSL -o ffmpeg.tar.xz "https://ffmpeg.org/releases/ffmpeg-${FFMPEG_VERSION}.tar.xz" \
    && echo "${FFMPEG_SHA256}  ffmpeg.tar.xz" | sha256sum -c - \
    && mkdir src && tar -xJf ffmpeg.tar.xz -C src --strip-components=1
WORKDIR /build/src
# The flags are PINS' FFMPEG_CONFIGURE (static, no GPL parts, no autodetected libraries, no x86
# assembly); only the ffmpeg binary is kept. The word splitting of ${FFMPEG_CONFIGURE} is intended.
RUN ./configure --prefix=/opt/ffmpeg ${FFMPEG_CONFIGURE} \
    && make -j"$(nproc)" ffmpeg \
    && install -D ffmpeg /opt/ffmpeg/bin/ffmpeg

# ---- stage 2: runtime ----
FROM ${BASE_IMAGE}
ARG OCIO_VERSION
ARG OCIO_WHEEL_SHA256_X86_64
ARG OCIO_WHEEL_SHA256_AARCH64
COPY --from=ffmpeg-build /opt/ffmpeg/bin/ffmpeg /usr/local/bin/ffmpeg
# pip verifies the wheel against the published hash; --no-deps because the wheel has none
# this tool uses, and --only-binary so nothing is ever compiled here.
RUN case "$(uname -m)" in \
        x86_64)  hash="${OCIO_WHEEL_SHA256_X86_64}" ;; \
        aarch64) hash="${OCIO_WHEEL_SHA256_AARCH64}" ;; \
        *) echo "unsupported architecture $(uname -m)" >&2; exit 1 ;; \
    esac \
    && echo "opencolorio==${OCIO_VERSION} --hash=sha256:${hash}" > /tmp/requirements.txt \
    && pip install --no-cache-dir --no-deps --only-binary :all: --require-hashes -r /tmp/requirements.txt \
    && rm /tmp/requirements.txt
WORKDIR /oracle
COPY PINS oracle.py selftest.sh run.sh ./
ENV PYTHONDONTWRITEBYTECODE=1
# Run with --network none; nothing here needs the network.
CMD ["sh", "selftest.sh"]
