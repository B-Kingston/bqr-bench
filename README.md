# bqr-bench

Speed, memory, binary size and output size for [bqr](https://github.com/B-Kingston/bqr)
against Rust's fast_qr 0.15.0 and qrcode 0.15.0. The figures at
https://blood-qr.org/speed/ come from here.

```sh
git clone https://github.com/B-Kingston/bqr blood-qr
git clone https://github.com/B-Kingston/bqr-bench
cd bqr-bench
./benchmark                  # the checkout at ../blood-qr
./benchmark --bqr PATH       # any other bqr checkout
./benchmark-qrcode           # against qrcode; also takes --bqr PATH
./differential               # same output as fast_qr? also takes --bqr PATH
```

Results are printed and saved to `results/<version>-<commit>.md` (`-dirty` when
the checkout has uncommitted library changes). Run on a quiet machine. Runs on
anything but x86-64 Linux add the platform to the name.

Needs Blood, Python 3, git, and either cargo or Docker. The first run builds the
Rust side and takes longer; `.work/` caches it.

- `conform/`: Blood program that runs the bqr side; update it when the API changes.
  `PROTOCOL.md` describes what it answers.
- `oracle/`: the fast_qr side.
- `results/`: saved runs. The site uses the newest pair.

## Same output as fast_qr

`./differential` sends about 300,000 random requests to both sides and compares
the answers byte for byte: matrices (including every version, level, mode and
mask), terminal text, SVG and rendered pixels. `--seed N` gives a different set.
It leaves out logos in pictures, compares pixels before PNG encoding, and for SVG
and pictures only checks that both sides refuse, not the wording.

Take x86-64 Linux as the reference. fast_qr draws some circle edges differently on
arm64 (bqr draws the same on both), so a few more differences show up there.

## Against qrcode

`qrcode-side/` holds both programs; results go to
`results/qrcode-0.15.0-bqr-<version>-<commit>.md`. Before timing, every code is
decoded with rqrr, and bqr with qrcode's mask forced must give qrcode's matrix
module for module. Rendered files must decode and give identical pixels.

Read the numbers with these in mind:

- The libraries score masks differently (bqr follows fast_qr), so the chosen
  mask can differ: here only the v1 case did. Encode times include each one's
  own choice; drawing times use qrcode's mask on both sides.
- qrcode mixes modes within one code; bqr writes one segment. *pinned* makes
  qrcode do the same, *auto* is its default API.
- PNG: bqr writes 1-bit indexed, qrcode's usual path is 8-bit grey through the
  `image` crate. Both are what a user gets, not the same encoder settings.
- SVG: the two formats differ (bqr has no pixel size, qrcode does).
- qrcode draws square modules only, so bqr's shapes, layers and logos are not
  compared.
- Peak memory is polled from `VmHWM` (on macOS, the kernel's `ru_maxrss`) and
  includes each runtime's baseline. Don't compare memory or binary sizes across
  platforms.
- The saved runs were made on a machine with other work on it; each file gives its
  load at the start. Ratios agree closely between runs; absolute times have moved
  by up to about 20%, and peak memory by about 0.1 MiB.
- `to_png` and `to_pixmap` are measured with `Options.default()`. Since 0.2.0 that
  leaves the picture decoders out; a program that adds a logo is larger and uses
  more memory.
