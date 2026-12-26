# bqr 0.2.0 benchmark (against qrcode 0.15.0)

bqr commit e8713c1; Apple M4 Pro, Darwin, 14 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 3.34 3.06 2.79. Built for apple-m1.

## What each library produced

Every code was decoded with rqrr and matched the input, version and ECL. With qrcode's mask forced, bqr gives the single-segment qrcode matrix module for module.

| case | version bqr / qrcode pinned / auto | mask bqr / pinned / auto | qrcode auto segments |
|---|---|---|---|
| v1 byte M | 1 / 1 / 1 | 0 / 4 / 4 | Byte:13 |
| v3 byte M | 3 / 3 / 3 | 3 / 3 / 3 | Byte:13 |
| v10 byte L | 10 / 10 / 10 | 2 / 2 / 2 | Byte:13 |
| v10 byte M | 10 / 10 / 10 | 0 / 0 / 0 | Byte:13 |
| v10 byte Q | 10 / 10 / 10 | 2 / 2 / 2 | Byte:13 |
| v10 byte H | 10 / 10 / 10 | 2 / 2 / 2 | Byte:13 |
| v25 byte M | 25 / 25 / 25 | 2 / 2 / 2 | Byte:13 |
| v40 byte M | 40 / 40 / 40 | 4 / 4 / 4 | Byte:13 |
| 2300 bytes | 40 / 40 / 40 | 1 / 1 / 1 | Byte:2300 |
| URL 37 bytes | 3 / 3 / 3 | 2 / 2 / 3 | Byte:27,Numeric:5,Byte:1,Numeric:4 |
| 1000 digits | 16 / 16 / 16 | 4 / 4 / 4 | Numeric:1000 |
| 1000 alphanumeric | 21 / 21 / 21 | 1 / 1 / 1 | Alphanumeric:1000 |

## Encode time

Median ns per code; IQR as % of median in brackets. *pinned*: one segment in the same mode and version as bqr. *auto*: qrcode's default API, with its own segmentation. All choose the mask themselves. A ratio below 1 means bqr is faster.

| case | bqr | qrcode pinned | qrcode auto | bqr / pinned | bqr / auto | bqr / pinned (fastest samples) |
|---|---:|---:|---:|---:|---:|---:|
| v1 byte M | 730.6 (1%) | 84838 (2%) | 85630 (2%) | 0.009 | 0.009 | 0.009 |
| v3 byte M | 957.5 (2%) | 179478 (2%) | 179579 (2%) | 0.005 | 0.005 | 0.005 |
| v10 byte L | 2715 (2%) | 787788 (3%) | 792378 (3%) | 0.003 | 0.003 | 0.004 |
| v10 byte M | 2691 (1%) | 809601 (3%) | 808007 (3%) | 0.003 | 0.003 | 0.003 |
| v10 byte Q | 2700 (1%) | 843686 (3%) | 842030 (3%) | 0.003 | 0.003 | 0.003 |
| v10 byte H | 2671 (1%) | 859495 (3%) | 861580 (1%) | 0.003 | 0.003 | 0.003 |
| v25 byte M | 9062 (1%) | 3666167 (1%) | 3679792 (2%) | 0.002 | 0.002 | 0.002 |
| v40 byte M | 19191 (1%) | 8204042 (1%) | 8228250 (2%) | 0.002 | 0.002 | 0.002 |
| 2300 bytes | 19744 (2%) | 7564792 (2%) | 7612188 (2%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 953.2 (1%) | 179543 (2%) | 179001 (2%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 6749 (2%) | 1962050 (3%) | 1956854 (3%) | 0.003 | 0.003 | 0.003 |
| 1000 alphanumeric | 9121 (2%) | 3183431 (4%) | 3202806 (4%) | 0.003 | 0.003 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 3000 (2%) | 20240 (2%) | 0.148 | 0.149 |
| svg v3, 296 px | 3003 (2%) | 20968 (2%) | 0.143 | 0.142 |
| svg v10, 65 px | 9487 (3%) | 75868 (3%) | 0.125 | 0.127 |
| svg v10, 520 px | 9468 (2%) | 77309 (3%) | 0.122 | 0.121 |
| svg v40, 185 px | 93383 (5%) | 763572 (2%) | 0.122 | 0.122 |
| svg v40, 1480 px | 92266 (3%) | 763638 (2%) | 0.121 | 0.122 |
| pixmap v3, 37 px | 726.9 (6%) | 1808 (1%) | 0.402 | 0.384 |
| pixmap v3, 296 px | 4963 (1%) | 24184 (9%) | 0.205 | 0.218 |
| pixmap v10, 65 px | 2288 (8%) | 6506 (2%) | 0.352 | 0.330 |
| pixmap v10, 520 px | 14163 (1%) | 77224 (8%) | 0.183 | 0.199 |
| pixmap v40, 185 px | 17818 (5%) | 63550 (0%) | 0.280 | 0.271 |
| pixmap v40, 1480 px | 121488 (7%) | 664649 (8%) | 0.183 | 0.174 |
| png v3, 37 px | 3796 (2%) | 4179 (1%) | 0.908 | 0.912 |
| png v3, 296 px | 22320 (2%) | 37367 (4%) | 0.597 | 0.611 |
| png v10, 65 px | 6769 (1%) | 10741 (1%) | 0.630 | 0.618 |
| png v10, 520 px | 64140 (2%) | 119278 (4%) | 0.538 | 0.522 |
| png v40, 185 px | 48754 (1%) | 94801 (1%) | 0.514 | 0.515 |
| png v40, 1480 px | 519712 (2%) | 1083613 (3%) | 0.480 | 0.492 |

## PNG size (bytes)

| case | bqr | qrcode + image default | ratio | qrcode + image smallest | ratio |
|---|---:|---:|---:|---:|---:|
| v3, 37 px | 243 | 471 | 0.516 | 276 | 0.880 |
| v3, 296 px | 368 | 2099 | 0.175 | 771 | 0.477 |
| v10, 65 px | 616 | 1273 | 0.484 | 682 | 0.903 |
| v10, 520 px | 933 | 5566 | 0.168 | 2358 | 0.396 |
| v40, 185 px | 3293 | 10164 | 0.324 | 3786 | 0.870 |
| v40, 1480 px | 6059 | 45116 | 0.134 | 17733 | 0.342 |

## SVG size (bytes)

| case | bqr | qrcode | ratio |
|---|---:|---:|---:|
| v3, qrcode at 1 px/module | 5676 | 6191 | 0.917 |
| v3, qrcode at 8 px/module | 5676 | 6986 | 0.812 |
| v10, qrcode at 1 px/module | 20999 | 22704 | 0.925 |
| v10, qrcode at 8 px/module | 20999 | 25802 | 0.814 |
| v40, qrcode at 1 px/module | 220952 | 236981 | 0.932 |
| v40, qrcode at 8 px/module | 220952 | 263897 | 0.837 |

## Peak memory (MiB, median of 5 runs)

Each task has its own small program on both sides, which repeats it. The programs behind the timings hold every task, and their unused code counted here before. `plain_*` draw square modules in two colours, all that qrcode does; `to_*` also hold bqr's shapes, and are run with `Options.default()`, which leaves out the picture decoders.

| case | bqr | qrcode | ratio |
|---|---:|---:|---:|
| encode 2300 bytes | 1.62 | 2.23 | 0.73 |
| plain_pixmap v40, 185 px | 1.80 | 2.00 | 0.90 |
| plain_pixmap v40, 1480 px | 10.05 | 10.30 | 0.98 |
| to_pixmap v40, 185 px | 1.97 | 2.00 | 0.98 |
| to_pixmap v40, 1480 px | 10.20 | 10.30 | 0.99 |
| plain_png v40, 185 px | 1.89 | 2.30 | 0.82 |
| plain_png v40, 1480 px | 2.45 | 4.42 | 0.55 |
| to_png v40, 185 px | 2.09 | 2.28 | 0.92 |
| to_png v40, 1480 px | 2.69 | 4.44 | 0.61 |
| svg v40, 185 px | 1.97 | 2.22 | 0.89 |
| svg v40, 1480 px | 1.97 | 2.25 | 0.88 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 168796 | 335632 | 0.503 |
| empty program | 135706 | 302528 | 0.449 |

Load average (1, 5, 15 min) at end: 3.63 3.14 2.84.
