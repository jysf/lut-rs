# Video

A decoded video frame is a pixel buffer, so `Cube::apply_u16`, `apply_f32` and `apply_u8` already
grade video. lut-rs does no decoding, encoding or file I/O; something else produces the frames.
This page covers when you need lut-rs at all, the example that pipes frames from and to ffmpeg, and
the three things a video caller meets that an image caller does not: row stride, YUV and video
range.

Every ffmpeg command below was run with ffmpeg 9.0.2 (macOS, arm64) on small clips (64x48, 10
frames). `ffmpeg` is not part of lut-rs and is never run by it.

## When ffmpeg alone is enough

To grade a file with a `.cube`, ffmpeg's own filters do it in one command:

```sh
ffmpeg -i in.mov -vf lut3d=grade.cube out.mov
ffmpeg -i in.mov -vf lut1d=grade.cube out.mov   # for a 1D table
```

If that is all you need, use it. (`lut3d` rejects Resolve-format 3D files; see
[`guidance/toolchain-brief.md`](../guidance/toolchain-brief.md).) lut-rs is for a program that
applies the table itself:

- the size-limited parser on a `.cube` file you do not trust;
- output that is bit-identical across x86_64, aarch64 and wasm32 (DEC-006), with a documented
  rounding rule ([`api-contract.md`](api-contract.md));
- a per-pixel strength mask (`Strength::PerPixel`);
- the GPU export, for real-time playback.

## The example

[`examples/raw_video.rs`](../examples/raw_video.rs) reads raw `rgb48le` frames on stdin, applies a
cube with `apply_u16`, and writes the frames to stdout:

```sh
ffmpeg -i in.mov -f rawvideo -pix_fmt rgb48le - \
  | cargo run --release --example raw_video -- grade.cube 1920 1080 \
  | ffmpeg -f rawvideo -pix_fmt rgb48le -s 1920x1080 -r 24 -i - -c:v ffv1 out.mkv
```

- The first `ffmpeg` decodes `in.mov` and converts it to `rgb48le`: little-endian 16-bit R, G, B
  per pixel, one frame after another, no header and no row padding.
- `raw_video` takes the `.cube` file and the frame size. Optional flags: `--interp
  tetrahedral|trilinear` (default `tetrahedral`, which is also ffmpeg's `lut3d` default) and
  `--strict` (strict parsing; the default is lenient). It applies the table at strength 1, writes
  each frame, and prints the frame count on stderr. Stdout carries only the video.
- The second `ffmpeg` encodes the frames. The pipe carries neither a size nor a frame rate, so copy
  both from the source; `ffprobe` prints them (this prints `64,48,10/1` for the test clip):

  ```sh
  ffprobe -v error -select_streams v:0 -show_entries stream=width,height,r_frame_rate -of csv=p=0 in.mov
  ```

  Swapping the width and height here gives skewed frames, not an error.
- Audio is not carried.
- Input that ends inside a frame is an error (exit code 2, the bytes received and expected on
  stderr) and none of that frame is written; input that ends on a frame boundary is success.

With an identity cube the output frames are the source's, bit for bit: for a 10-frame clip decoded
to `rgb48le`, the `framemd5` of the result (encoded with ffv1, decoded back to `rgb48le`) equals the
source's:

```sh
ffmpeg -i in.mov -f framemd5 -pix_fmt rgb48le src.md5
ffmpeg -i out.mkv -f framemd5 -pix_fmt rgb48le out.md5
```

(compare the lines that do not start with `#`). The example's frame loop has unit tests that run
under `cargo test`.

## Row stride

Some decoders and frame APIs pad each row to an alignment, so a row starts `stride` samples after
the one before, more than `width * channels`. `Cube::apply_f32_strided`, `apply_u16_strided` and
`apply_u8_strided` take that shape and leave the padding alone:

```rust
use lut_rs::{Apply, Layout, Rows};

// `frame` holds `height` rows, each starting `stride` samples after the one before.
let rows = Rows { width, height, stride };
cube.apply_u16_strided(&mut frame, rows, Layout::Rgb, &opts)?;
```

The stride is in samples, not bytes: divide a stride in bytes by the sample size (2 for `u16`)
first. The last row need not be padded. The result equals applying the cube to each row's first
`width * channels` samples in turn, and the padding and anything after the last row are never read
or written. A per-pixel `Strength` holds one value per pixel of the image (`width * height`,
row-major), not one per buffer position. A stride shorter than a row or a buffer too short for its
rows is a typed error before any write. It is also faster than a loop of contiguous calls: the
tables of the fast paths are built once per call, and the `u16` tables are used when the whole
image is large enough, while a single row is not (`docs/benchmarks.md`, "After SPEC-036"). The
`rawvideo` pipe above has no padding, which is why the example applies one contiguous call per
frame.

## YUV

Most video decodes to YUV (NV12, I420, P010). `Layout` is `Rgb`, `Rgba` and `Bgra` only, and
colour-space conversion is out of scope, so convert to RGB first. The example lets ffmpeg do it:
`-pix_fmt rgb48le` converts, and the second `ffmpeg` converts back when it encodes.

Which matrix is used is ffmpeg's behaviour, not lut-rs's. On the test above, a clip tagged
`bt709` was converted with the BT.709 matrix, and a clip with no colour-space tag was converted with
BT.601 (the same red-ish YUV frame gave R, G, B = 65535, 5911, 0 tagged `bt709` and 64764, 0, 0
untagged, also at 1280x720). Tag the source or pass the matrix to ffmpeg if the default is not what
you want.

## Video range

The `LUT_IN_VIDEO_RANGE` and `LUT_OUT_VIDEO_RANGE` keywords are parsed as metadata only
(`Cube::video_range`). lut-rs does not rescale 16-235 codes. A caller whose table expects full-range
input must convert first.

What ffmpeg does with a `tv` (limited range) source when it converts to `rgb48le`: it expands the
range. On a flat `yuv420p` frame left untagged, which ffmpeg treats as `tv`:

```sh
ffmpeg -f lavfi -i "color=c=black:s=16x16,format=yuv420p" -frames:v 1 -f rawvideo -pix_fmt rgb48le tv.raw
od -An -tu2 -N6 tv.raw     # black: 0 0 0
ffmpeg -f lavfi -i "color=c=white:s=16x16,format=yuv420p" -frames:v 1 -f rawvideo -pix_fmt rgb48le tv.raw
od -An -tu2 -N6 tv.raw     # white: 65021 65021 65021
```

Black (Y 16) becomes 0 and white (Y 235) becomes 65021, near but not at 65535; the 8-bit source is
scaled by `swscale`'s default path, so the top is slightly short of full scale. A `pc` (full-range)
source is not expanded: Y 16 gives 4112. The `rgb48le` frames lut-rs receives are therefore
full-range RGB, and a table built for full-range input applies to them as is. The cube is applied to
whatever codes the pipe carries; it does not know the source was `tv`.

## Precision

`rgb48le` keeps 16 bits per channel through the pipe, so the 16-bit codes ffmpeg writes are the
codes `apply_u16` reads. `apply_u16` divides each code by 65535 in `f32`, applies the table, and
rounds the result to a code with halves rounding up; the rule is written out in
[`api-contract.md`](api-contract.md) ("Rounding"). It differs from ffmpeg's `lut3d`, which rounds
down, by up to one code on real tables; that is the comparison `oracle/per_image.sh` makes on images.
An identity cube gives back every code unchanged, so the pipe and the example add no error of their
own. An 8-bit source has only 8 bits of detail, whatever the pipe carries.
