# bqr 0.1.2 benchmark (against qrcode 0.15.0)

bqr commit 934a205; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 7.62 5.28 5.06.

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
| v1 byte M | 1542 (3%) | 186329 (1%) | 186428 (1%) | 0.008 | 0.008 | 0.008 |
| v3 byte M | 1797 (8%) | 362173 (10%) | 360140 (12%) | 0.005 | 0.005 | 0.005 |
| v10 byte L | 5229 (3%) | 1359935 (1%) | 1358548 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 5631 (7%) | 1508024 (4%) | 1511805 (4%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5474 (5%) | 1513320 (5%) | 1521187 (7%) | 0.004 | 0.004 | 0.004 |
| v10 byte H | 5573 (8%) | 1565415 (8%) | 1551138 (7%) | 0.004 | 0.004 | 0.003 |
| v25 byte M | 18400 (6%) | 5943945 (4%) | 6009180 (8%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 38183 (4%) | 12641703 (4%) | 12627119 (4%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 40507 (4%) | 12516334 (5%) | 12358742 (4%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1878 (5%) | 384463 (3%) | 390030 (3%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 12108 (7%) | 3234281 (6%) | 3220249 (6%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 17253 (4%) | 4922291 (5%) | 4891080 (6%) | 0.004 | 0.004 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 5531 (2%) | 40594 (0%) | 0.136 | 0.135 |
| svg v3, 296 px | 5557 (6%) | 41384 (1%) | 0.134 | 0.133 |
| svg v10, 65 px | 16985 (2%) | 147854 (0%) | 0.115 | 0.113 |
| svg v10, 520 px | 19111 (8%) | 173212 (9%) | 0.110 | 0.112 |
| svg v40, 185 px | 172308 (8%) | 1766857 (17%) | 0.098 | 0.100 |
| svg v40, 1480 px | 148873 (10%) | 1485500 (17%) | 0.100 | 0.100 |
| pixmap v3, 37 px | 1761 (1%) | 2952 (3%) | 0.597 | 0.595 |
| pixmap v3, 296 px | 11324 (8%) | 39741 (3%) | 0.285 | 0.273 |
| pixmap v10, 65 px | 4827 (2%) | 11637 (3%) | 0.415 | 0.425 |
| pixmap v10, 520 px | 36747 (4%) | 152095 (1%) | 0.242 | 0.236 |
| pixmap v40, 185 px | 36254 (2%) | 193294 (1%) | 0.188 | 0.186 |
| pixmap v40, 1480 px | 816328 (5%) | 2154981 (2%) | 0.379 | 0.366 |
| png v3, 37 px | 6164 (10%) | 12995 (11%) | 0.474 | 0.496 |
| png v3, 296 px | 58386 (6%) | 74839 (6%) | 0.780 | 0.772 |
| png v10, 65 px | 15240 (14%) | 42082 (12%) | 0.362 | 0.377 |
| png v10, 520 px | 187224 (6%) | 250610 (9%) | 0.747 | 0.742 |
| png v40, 185 px | 171512 (5%) | 414703 (6%) | 0.414 | 0.410 |
| png v40, 1480 px | 1256269 (14%) | 2123576 (11%) | 0.592 | 0.587 |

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

Each task has its own small program on both sides, which repeats it. The programs behind the timings hold every task, and their unused code counted here before. `plain_*` draw square modules in two colours, all that qrcode does; `to_*` also hold bqr's shapes and picture decoders.

| case | bqr | qrcode | ratio |
|---|---:|---:|---:|
| encode 2300 bytes | 1.89 | 2.33 | 0.81 |
| plain_pixmap v40, 185 px | 2.03 | 2.48 | 0.82 |
| plain_pixmap v40, 1480 px | 10.25 | 10.70 | 0.96 |
| to_pixmap v40, 185 px | 2.89 | 2.41 | 1.20 |
| to_pixmap v40, 1480 px | 11.08 | 10.69 | 1.04 |
| plain_png v40, 185 px | 2.27 | 2.46 | 0.92 |
| plain_png v40, 1480 px | 2.51 | 4.55 | 0.55 |
| to_png v40, 185 px | 3.16 | 2.52 | 1.25 |
| to_png v40, 1480 px | 3.50 | 4.55 | 0.77 |
| svg v40, 185 px | 2.20 | 2.58 | 0.85 |
| svg v40, 1480 px | 2.20 | 2.58 | 0.85 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 133688 | 352928 | 0.379 |
| empty program | 95480 | 311968 | 0.306 |

Load average (1, 5, 15 min) at end: 4.44 4.81 4.91.
