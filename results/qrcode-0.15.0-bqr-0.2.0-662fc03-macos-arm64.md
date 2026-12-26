# bqr 0.2.0 benchmark (against qrcode 0.15.0)

bqr commit 662fc03; Apple M4 Pro, Darwin, 14 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 3.54 3.12 2.92. Built for apple-m1.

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
| v1 byte M | 736.2 (1%) | 85586 (1%) | 85916 (2%) | 0.009 | 0.009 | 0.009 |
| v3 byte M | 965.7 (1%) | 179731 (1%) | 179200 (2%) | 0.005 | 0.005 | 0.005 |
| v10 byte L | 2752 (1%) | 795268 (3%) | 797929 (3%) | 0.003 | 0.003 | 0.004 |
| v10 byte M | 2726 (1%) | 813941 (3%) | 823742 (4%) | 0.003 | 0.003 | 0.003 |
| v10 byte Q | 2736 (1%) | 877490 (4%) | 867040 (5%) | 0.003 | 0.003 | 0.003 |
| v10 byte H | 2719 (1%) | 869055 (3%) | 867692 (4%) | 0.003 | 0.003 | 0.003 |
| v25 byte M | 9228 (1%) | 3751308 (3%) | 3782717 (2%) | 0.002 | 0.002 | 0.003 |
| v40 byte M | 19516 (2%) | 8337666 (2%) | 8251292 (1%) | 0.002 | 0.002 | 0.002 |
| 2300 bytes | 20022 (1%) | 7619438 (1%) | 7633417 (2%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 979.7 (2%) | 185899 (4%) | 184411 (4%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 6952 (2%) | 2059838 (2%) | 2069602 (2%) | 0.003 | 0.003 | 0.003 |
| 1000 alphanumeric | 9288 (2%) | 3170742 (5%) | 3219764 (4%) | 0.003 | 0.003 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 3048 (1%) | 20516 (2%) | 0.149 | 0.149 |
| svg v3, 296 px | 3041 (2%) | 21420 (3%) | 0.142 | 0.146 |
| svg v10, 65 px | 9681 (2%) | 76439 (3%) | 0.127 | 0.129 |
| svg v10, 520 px | 9641 (1%) | 77653 (1%) | 0.124 | 0.125 |
| svg v40, 185 px | 94497 (4%) | 780220 (2%) | 0.121 | 0.123 |
| svg v40, 1480 px | 94038 (3%) | 779575 (3%) | 0.121 | 0.123 |
| pixmap v3, 37 px | 734.2 (6%) | 1831 (1%) | 0.401 | 0.389 |
| pixmap v3, 296 px | 4753 (2%) | 25033 (8%) | 0.190 | 0.205 |
| pixmap v10, 65 px | 2217 (5%) | 6531 (2%) | 0.340 | 0.323 |
| pixmap v10, 520 px | 14119 (1%) | 79104 (10%) | 0.178 | 0.197 |
| pixmap v40, 185 px | 18534 (5%) | 64207 (3%) | 0.289 | 0.277 |
| pixmap v40, 1480 px | 122304 (7%) | 704183 (6%) | 0.174 | 0.174 |
| png v3, 37 px | 3925 (1%) | 4238 (1%) | 0.926 | 0.935 |
| png v3, 296 px | 22571 (2%) | 37999 (4%) | 0.594 | 0.604 |
| png v10, 65 px | 6933 (1%) | 10854 (1%) | 0.639 | 0.635 |
| png v10, 520 px | 64819 (3%) | 125234 (4%) | 0.518 | 0.519 |
| png v40, 185 px | 49835 (2%) | 96363 (1%) | 0.517 | 0.515 |
| png v40, 1480 px | 538552 (3%) | 1109355 (5%) | 0.485 | 0.493 |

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
| encode 2300 bytes | 1.64 | 2.23 | 0.73 |
| plain_pixmap v40, 185 px | 1.83 | 2.00 | 0.91 |
| plain_pixmap v40, 1480 px | 10.06 | 10.30 | 0.98 |
| to_pixmap v40, 185 px | 2.14 | 2.00 | 1.07 |
| to_pixmap v40, 1480 px | 10.22 | 10.30 | 0.99 |
| plain_png v40, 185 px | 1.91 | 2.17 | 0.88 |
| plain_png v40, 1480 px | 2.16 | 4.28 | 0.50 |
| to_png v40, 185 px | 2.09 | 2.17 | 0.96 |
| to_png v40, 1480 px | 2.34 | 4.28 | 0.55 |
| svg v40, 185 px | 1.97 | 2.22 | 0.89 |
| svg v40, 1480 px | 1.97 | 2.25 | 0.88 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 185612 | 335632 | 0.553 |
| empty program | 136010 | 302528 | 0.450 |

Load average (1, 5, 15 min) at end: 3.06 3.09 2.92.
