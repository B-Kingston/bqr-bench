# bqr-bench

Speed, memory, binary size and output size for bqr against Rust's fast_qr 0.15.0
and qrcode 0.15.0.

```sh
./benchmark                  # the checkout at ../blood-qr
./benchmark --bqr PATH       # any other bqr checkout
./benchmark-qrcode           # against qrcode; also takes --bqr PATH
```

Results are printed and saved to `results/<version>-<commit>.md` (`-dirty` when
the checkout has uncommitted library changes). Run on a quiet machine.

Needs Blood, Python 3, git, and either cargo or Docker. The first run builds the
Rust side and takes longer; `.work/` caches it.

- `conform/`: Blood program that runs the bqr side; update it when the API changes.
  `PROTOCOL.md` describes what it answers.
- `oracle/`: the fast_qr side.
- `results/0.1.0.md`: the numbers published on the site.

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
- Peak memory is polled from `VmHWM` and includes each runtime's baseline.
- The saved runs were made on a busy machine (load 6 to 10). Ratios agreed
  closely between the two runs; absolute times moved by up to about 20%.
