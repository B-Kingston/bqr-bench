# bqr 0.2.0 benchmark (against qrcode 0.15.0)

bqr commit 662fc03; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 2.62 1.87 1.73. Built for x86-64-v3.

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
| v1 byte M | 1512 (2%) | 158501 (2%) | 158111 (1%) | 0.010 | 0.010 | 0.009 |
| v3 byte M | 1960 (4%) | 347746 (2%) | 349312 (2%) | 0.006 | 0.006 | 0.005 |
| v10 byte L | 5424 (2%) | 1354660 (1%) | 1359860 (2%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 5521 (3%) | 1394320 (3%) | 1385790 (3%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5380 (4%) | 1447613 (3%) | 1451828 (3%) | 0.004 | 0.004 | 0.004 |
| v10 byte H | 5544 (3%) | 1458707 (1%) | 1460832 (1%) | 0.004 | 0.004 | 0.004 |
| v25 byte M | 17688 (4%) | 5546486 (1%) | 5569585 (2%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 36727 (5%) | 12122952 (1%) | 12139810 (2%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 36745 (4%) | 11263100 (1%) | 11261903 (1%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1926 (2%) | 354580 (2%) | 354420 (2%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 11780 (3%) | 3070204 (3%) | 3056104 (2%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 16852 (4%) | 7509044 (1%) | 7516178 (2%) | 0.002 | 0.002 | 0.002 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 5850 (8%) | 42225 (7%) | 0.139 | 0.137 |
| svg v3, 296 px | 5631 (3%) | 41713 (3%) | 0.135 | 0.135 |
| svg v10, 65 px | 16541 (1%) | 148268 (1%) | 0.112 | 0.111 |
| svg v10, 520 px | 16643 (2%) | 150613 (3%) | 0.111 | 0.110 |
| svg v40, 185 px | 148194 (3%) | 1480018 (2%) | 0.100 | 0.099 |
| svg v40, 1480 px | 147863 (2%) | 1478616 (3%) | 0.100 | 0.099 |
| pixmap v3, 37 px | 1710 (3%) | 3012 (3%) | 0.568 | 0.569 |
| pixmap v3, 296 px | 10174 (5%) | 42968 (5%) | 0.237 | 0.232 |
| pixmap v10, 65 px | 4658 (2%) | 11417 (3%) | 0.408 | 0.417 |
| pixmap v10, 520 px | 34537 (4%) | 146516 (1%) | 0.236 | 0.229 |
| pixmap v40, 185 px | 35719 (1%) | 194483 (1%) | 0.184 | 0.185 |
| pixmap v40, 1480 px | 368051 (4%) | 2229458 (2%) | 0.165 | 0.162 |
| png v3, 37 px | 6409 (3%) | 12160 (2%) | 0.527 | 0.537 |
| png v3, 296 px | 53548 (3%) | 69860 (2%) | 0.767 | 0.755 |
| png v10, 65 px | 12872 (2%) | 39136 (3%) | 0.329 | 0.342 |
| png v10, 520 px | 169281 (5%) | 228650 (4%) | 0.740 | 0.743 |
| png v40, 185 px | 124298 (1%) | 397637 (1%) | 0.313 | 0.312 |
| png v40, 1480 px | 1190305 (1%) | 2040645 (1%) | 0.583 | 0.583 |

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
| encode 2300 bytes | 1.81 | 2.22 | 0.82 |
| plain_pixmap v40, 185 px | 1.95 | 2.29 | 0.85 |
| plain_pixmap v40, 1480 px | 10.17 | 10.62 | 0.96 |
| to_pixmap v40, 185 px | 2.16 | 2.31 | 0.93 |
| to_pixmap v40, 1480 px | 10.38 | 10.61 | 0.98 |
| plain_png v40, 185 px | 1.99 | 2.44 | 0.81 |
| plain_png v40, 1480 px | 2.22 | 4.47 | 0.50 |
| to_png v40, 185 px | 2.35 | 2.44 | 0.96 |
| to_png v40, 1480 px | 2.62 | 4.46 | 0.59 |
| svg v40, 185 px | 2.10 | 2.45 | 0.86 |
| svg v40, 1480 px | 2.10 | 2.53 | 0.83 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 138056 | 352928 | 0.391 |
| empty program | 97864 | 311968 | 0.314 |

Load average (1, 5, 15 min) at end: 1.66 1.74 1.69.
