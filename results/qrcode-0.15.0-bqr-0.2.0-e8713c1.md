# bqr 0.2.0 benchmark (against qrcode 0.15.0)

bqr commit e8713c1; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 3.13 2.13 1.16. Built for x86-64-v3.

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
| v1 byte M | 1526 (4%) | 158450 (2%) | 159119 (3%) | 0.010 | 0.010 | 0.009 |
| v3 byte M | 1965 (2%) | 348637 (1%) | 347940 (1%) | 0.006 | 0.006 | 0.005 |
| v10 byte L | 5445 (3%) | 1353472 (0%) | 1355684 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 5511 (3%) | 1384585 (1%) | 1382046 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5505 (3%) | 1437793 (1%) | 1438809 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte H | 5541 (4%) | 1458332 (1%) | 1457840 (1%) | 0.004 | 0.004 | 0.004 |
| v25 byte M | 17644 (5%) | 5551327 (2%) | 5556119 (1%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 35746 (4%) | 12108365 (1%) | 12166370 (3%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 37113 (5%) | 11241673 (2%) | 11266673 (2%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1923 (2%) | 352054 (1%) | 352098 (1%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 11753 (4%) | 3051378 (3%) | 3044143 (3%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 16826 (4%) | 7484956 (1%) | 7508814 (2%) | 0.002 | 0.002 | 0.002 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 5567 (1%) | 40554 (1%) | 0.137 | 0.137 |
| svg v3, 296 px | 5588 (1%) | 41493 (2%) | 0.135 | 0.134 |
| svg v10, 65 px | 16898 (2%) | 148204 (2%) | 0.114 | 0.114 |
| svg v10, 520 px | 16896 (1%) | 149972 (1%) | 0.113 | 0.112 |
| svg v40, 185 px | 148223 (1%) | 1473823 (1%) | 0.101 | 0.101 |
| svg v40, 1480 px | 147895 (1%) | 1476893 (1%) | 0.100 | 0.101 |
| pixmap v3, 37 px | 1782 (1%) | 2997 (1%) | 0.595 | 0.597 |
| pixmap v3, 296 px | 11182 (9%) | 42184 (1%) | 0.265 | 0.257 |
| pixmap v10, 65 px | 4886 (3%) | 11381 (2%) | 0.429 | 0.434 |
| pixmap v10, 520 px | 37463 (6%) | 146616 (1%) | 0.256 | 0.243 |
| pixmap v40, 185 px | 36293 (2%) | 194041 (1%) | 0.187 | 0.188 |
| pixmap v40, 1480 px | 795023 (4%) | 2107922 (2%) | 0.377 | 0.367 |
| png v3, 37 px | 6367 (1%) | 12163 (1%) | 0.523 | 0.536 |
| png v3, 296 px | 52719 (2%) | 69689 (1%) | 0.756 | 0.751 |
| png v10, 65 px | 12795 (1%) | 38678 (4%) | 0.331 | 0.340 |
| png v10, 520 px | 165829 (1%) | 223239 (2%) | 0.743 | 0.741 |
| png v40, 185 px | 124146 (1%) | 398045 (1%) | 0.312 | 0.316 |
| png v40, 1480 px | 1188819 (1%) | 2035474 (0%) | 0.584 | 0.594 |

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
| encode 2300 bytes | 1.83 | 2.27 | 0.80 |
| plain_pixmap v40, 185 px | 1.96 | 2.35 | 0.83 |
| plain_pixmap v40, 1480 px | 10.19 | 10.62 | 0.96 |
| to_pixmap v40, 185 px | 2.16 | 2.41 | 0.89 |
| to_pixmap v40, 1480 px | 10.38 | 10.62 | 0.98 |
| plain_png v40, 185 px | 2.01 | 2.40 | 0.84 |
| plain_png v40, 1480 px | 2.24 | 4.48 | 0.50 |
| to_png v40, 185 px | 2.34 | 2.40 | 0.98 |
| to_png v40, 1480 px | 2.57 | 4.48 | 0.57 |
| svg v40, 185 px | 2.13 | 2.50 | 0.85 |
| svg v40, 1480 px | 2.13 | 2.52 | 0.85 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 136360 | 352928 | 0.386 |
| empty program | 96232 | 311968 | 0.308 |

Load average (1, 5, 15 min) at end: 1.68 1.91 1.17.
