# bqr 0.1.1 benchmark (against qrcode 0.15.0)

bqr commit 7ce74c5; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 5.96 6.71 4.91.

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
| v1 byte M | 1550 (15%) | 197063 (17%) | 190216 (11%) | 0.008 | 0.008 | 0.008 |
| v3 byte M | 2177 (14%) | 447659 (17%) | 449681 (23%) | 0.005 | 0.005 | 0.005 |
| v10 byte L | 6681 (16%) | 1648255 (11%) | 1685888 (6%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 6380 (10%) | 1635123 (8%) | 1653127 (9%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5466 (10%) | 1552411 (11%) | 1584441 (11%) | 0.004 | 0.003 | 0.003 |
| v10 byte H | 5361 (6%) | 1532539 (4%) | 1516121 (5%) | 0.003 | 0.004 | 0.004 |
| v25 byte M | 17866 (9%) | 5764023 (7%) | 5654040 (8%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 36932 (4%) | 12325219 (4%) | 12420114 (11%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 37664 (4%) | 11447686 (2%) | 11394600 (3%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1760 (3%) | 364928 (3%) | 365019 (2%) | 0.005 | 0.005 | 0.005 |
| 1000 digits | 11738 (4%) | 3124305 (3%) | 3120366 (3%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 17222 (3%) | 4861614 (3%) | 4879045 (3%) | 0.004 | 0.004 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 6239 (12%) | 45606 (4%) | 0.137 | 0.136 |
| svg v3, 296 px | 6102 (4%) | 46085 (2%) | 0.132 | 0.132 |
| svg v10, 65 px | 18471 (3%) | 163591 (3%) | 0.113 | 0.113 |
| svg v10, 520 px | 18580 (3%) | 163928 (3%) | 0.113 | 0.114 |
| svg v40, 185 px | 162354 (6%) | 1609825 (4%) | 0.101 | 0.100 |
| svg v40, 1480 px | 162497 (6%) | 1633022 (3%) | 0.100 | 0.099 |
| pixmap v3, 37 px | 5644 (2%) | 3317 (2%) | 1.701 | 1.686 |
| pixmap v3, 296 px | 56863 (4%) | 44146 (3%) | 1.288 | 1.288 |
| pixmap v10, 65 px | 17439 (3%) | 12071 (4%) | 1.445 | 1.432 |
| pixmap v10, 520 px | 176627 (7%) | 168217 (10%) | 1.050 | 1.036 |
| pixmap v40, 185 px | 156340 (3%) | 200910 (2%) | 0.778 | 0.775 |
| pixmap v40, 1480 px | 3046651 (18%) | 2549106 (9%) | 1.195 | 1.064 |
| png v3, 37 px | 9411 (4%) | 13525 (3%) | 0.696 | 0.693 |
| png v3, 296 px | 135501 (8%) | 80995 (4%) | 1.673 | 1.693 |
| png v10, 65 px | 24649 (3%) | 44546 (3%) | 0.553 | 0.542 |
| png v10, 520 px | 387633 (17%) | 268125 (5%) | 1.446 | 1.387 |
| png v40, 185 px | 225411 (5%) | 450471 (4%) | 0.500 | 0.506 |
| png v40, 1480 px | 2669844 (6%) | 2571862 (6%) | 1.038 | 1.057 |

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
| encode 2300 bytes, pinned | 3.3 | 2.7 | 1.25 |
| encode 2300 bytes, auto | 3.3 | 2.7 | 1.24 |
| pixmap v40, 185 px | 3.8 | 2.6 | 1.45 |
| pixmap v40, 1480 px | 20.2 | 10.8 | 1.86 |
| png v40, 185 px | 4.1 | 2.6 | 1.61 |
| png v40, 1480 px | 5.8 | 4.7 | 1.24 |
| svg v40, 185 px | 3.8 | 2.7 | 1.40 |
| svg v40, 1480 px | 3.8 | 2.8 | 1.38 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 159928 | 352928 | 0.453 |
| empty program | 95480 | 311968 | 0.306 |

Load average (1, 5, 15 min) at end: 5.78 6.41 4.99.
