# bqr 0.1.1 benchmark (against qrcode 0.15.0)

bqr commit 7ce74c5; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 10.07 7.49 4.89.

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
| v1 byte M | 1367 (5%) | 172436 (5%) | 171435 (5%) | 0.008 | 0.008 | 0.008 |
| v3 byte M | 1816 (3%) | 375127 (2%) | 372060 (3%) | 0.005 | 0.005 | 0.005 |
| v10 byte L | 5643 (4%) | 1462015 (4%) | 1470654 (4%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 5411 (3%) | 1404555 (3%) | 1403353 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5265 (2%) | 1462101 (4%) | 1475510 (5%) | 0.004 | 0.004 | 0.004 |
| v10 byte H | 5280 (3%) | 1513061 (4%) | 1507588 (3%) | 0.003 | 0.004 | 0.003 |
| v25 byte M | 17435 (4%) | 5604104 (3%) | 5612559 (3%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 38224 (9%) | 12790135 (11%) | 12432690 (10%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 38199 (9%) | 11756135 (8%) | 11766879 (14%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1869 (8%) | 388540 (5%) | 392042 (6%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 12774 (8%) | 3417528 (7%) | 3401134 (7%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 17554 (7%) | 5113143 (8%) | 5160619 (10%) | 0.003 | 0.003 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 6121 (18%) | 43905 (10%) | 0.139 | 0.138 |
| svg v3, 296 px | 6083 (5%) | 45289 (5%) | 0.134 | 0.136 |
| svg v10, 65 px | 18359 (14%) | 162409 (12%) | 0.113 | 0.114 |
| svg v10, 520 px | 18107 (8%) | 163601 (9%) | 0.111 | 0.111 |
| svg v40, 185 px | 159637 (6%) | 1590250 (4%) | 0.100 | 0.098 |
| svg v40, 1480 px | 164651 (15%) | 1702536 (17%) | 0.097 | 0.100 |
| pixmap v3, 37 px | 5590 (12%) | 3256 (11%) | 1.717 | 1.713 |
| pixmap v3, 296 px | 56613 (10%) | 43330 (8%) | 1.307 | 1.274 |
| pixmap v10, 65 px | 17268 (7%) | 11863 (3%) | 1.456 | 1.450 |
| pixmap v10, 520 px | 178548 (13%) | 168012 (7%) | 1.063 | 1.054 |
| pixmap v40, 185 px | 153284 (3%) | 199781 (6%) | 0.767 | 0.776 |
| pixmap v40, 1480 px | 2639359 (3%) | 2399352 (5%) | 1.100 | 1.130 |
| png v3, 37 px | 9177 (5%) | 13473 (6%) | 0.681 | 0.678 |
| png v3, 296 px | 137782 (10%) | 80310 (4%) | 1.716 | 1.669 |
| png v10, 65 px | 24065 (4%) | 43399 (6%) | 0.555 | 0.562 |
| png v10, 520 px | 396930 (15%) | 279002 (10%) | 1.423 | 1.349 |
| png v40, 185 px | 236823 (8%) | 475284 (10%) | 0.498 | 0.496 |
| png v40, 1480 px | 2664423 (5%) | 2514698 (5%) | 1.060 | 1.053 |

## PNG size (bytes)

| case | bqr | qrcode + image default | ratio | qrcode + image best | ratio |
|---|---:|---:|---:|---:|---:|
| v3, 37 px | 265 | 471 | 0.563 | 352 | 0.753 |
| v3, 296 px | 458 | 2099 | 0.218 | 968 | 0.473 |
| v10, 65 px | 647 | 1273 | 0.508 | 895 | 0.723 |
| v10, 520 px | 1121 | 5566 | 0.201 | 2560 | 0.438 |
| v40, 185 px | 3407 | 10164 | 0.335 | 5005 | 0.681 |
| v40, 1480 px | 6949 | 45116 | 0.154 | 17733 | 0.392 |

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

| case | bqr | qrcode | ratio |
|---|---:|---:|---:|
| encode 2300 bytes, pinned | 3.3 | 2.7 | 1.23 |
| encode 2300 bytes, auto | 3.3 | 2.7 | 1.24 |
| pixmap v40, 185 px | 3.9 | 2.6 | 1.47 |
| pixmap v40, 1480 px | 20.2 | 10.8 | 1.88 |
| png v40, 185 px | 4.1 | 2.6 | 1.60 |
| png v40, 1480 px | 5.9 | 4.6 | 1.27 |
| svg v40, 185 px | 3.8 | 2.7 | 1.40 |
| svg v40, 1480 px | 3.7 | 2.8 | 1.35 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 159928 | 352928 | 0.453 |
| empty program | 95480 | 311968 | 0.306 |

Load average (1, 5, 15 min) at end: 5.96 6.73 4.89.
