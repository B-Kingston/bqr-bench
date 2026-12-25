# bqr 0.2.0 benchmark (against qrcode 0.15.0)

bqr commit 3c53d36; Intel(R) Core(TM) i5-10500T CPU @ 2.30GHz, Linux, 12 threads; rounds=31, 20 ms per sample, sides interleaved. Load average (1, 5, 15 min) at start: 2.15 1.64 0.94.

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
| v1 byte M | 1518 (4%) | 158574 (2%) | 158473 (1%) | 0.010 | 0.010 | 0.009 |
| v3 byte M | 1949 (2%) | 346294 (3%) | 347934 (3%) | 0.006 | 0.006 | 0.005 |
| v10 byte L | 5446 (3%) | 1360758 (2%) | 1361099 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte M | 5487 (3%) | 1382555 (3%) | 1383968 (3%) | 0.004 | 0.004 | 0.004 |
| v10 byte Q | 5486 (4%) | 1441199 (1%) | 1444383 (1%) | 0.004 | 0.004 | 0.004 |
| v10 byte H | 5497 (3%) | 1461394 (1%) | 1463000 (1%) | 0.004 | 0.004 | 0.004 |
| v25 byte M | 17676 (4%) | 5555323 (2%) | 5554472 (2%) | 0.003 | 0.003 | 0.003 |
| v40 byte M | 36298 (5%) | 12131867 (3%) | 12140694 (1%) | 0.003 | 0.003 | 0.003 |
| 2300 bytes | 36644 (4%) | 11249418 (1%) | 11239548 (1%) | 0.003 | 0.003 | 0.003 |
| URL 37 bytes | 1954 (3%) | 355922 (4%) | 354599 (3%) | 0.005 | 0.006 | 0.005 |
| 1000 digits | 11755 (4%) | 3044810 (2%) | 3042652 (1%) | 0.004 | 0.004 | 0.004 |
| 1000 alphanumeric | 16687 (4%) | 4714326 (1%) | 4719513 (1%) | 0.004 | 0.004 | 0.003 |

## Drawing time

Both draw the same matrix (bqr is given qrcode's mask) from an already encoded code, 4-module quiet zone, black on white. Pixmap: RGBA8 on both sides. PNG: bqr writes 1-bit indexed; qrcode renders 8-bit grey and the `image` crate encodes it with default settings. SVG: bqr's has module coordinates and no pixel size; qrcode's has pixel coordinates at the scale shown. All decoded files gave identical pixels.

| case | bqr ns | qrcode ns | ratio | ratio (fastest samples) |
|---|---:|---:|---:|---:|
| svg v3, 37 px | 5598 (5%) | 40837 (2%) | 0.137 | 0.135 |
| svg v3, 296 px | 5961 (4%) | 43883 (4%) | 0.136 | 0.136 |
| svg v10, 65 px | 17042 (2%) | 148764 (1%) | 0.115 | 0.113 |
| svg v10, 520 px | 16893 (1%) | 150697 (1%) | 0.112 | 0.111 |
| svg v40, 185 px | 148163 (2%) | 1478244 (2%) | 0.100 | 0.101 |
| svg v40, 1480 px | 149385 (4%) | 1482497 (4%) | 0.101 | 0.100 |
| pixmap v3, 37 px | 1794 (6%) | 2974 (4%) | 0.603 | 0.602 |
| pixmap v3, 296 px | 10927 (5%) | 39468 (1%) | 0.277 | 0.278 |
| pixmap v10, 65 px | 4816 (2%) | 11516 (4%) | 0.418 | 0.422 |
| pixmap v10, 520 px | 37334 (6%) | 152983 (3%) | 0.244 | 0.232 |
| pixmap v40, 185 px | 36059 (1%) | 192887 (0%) | 0.187 | 0.186 |
| pixmap v40, 1480 px | 786464 (11%) | 2089567 (4%) | 0.376 | 0.378 |
| png v3, 37 px | 6364 (1%) | 12273 (3%) | 0.519 | 0.531 |
| png v3, 296 px | 50542 (3%) | 68791 (3%) | 0.735 | 0.731 |
| png v10, 65 px | 12864 (3%) | 38960 (5%) | 0.330 | 0.339 |
| png v10, 520 px | 165065 (3%) | 227912 (5%) | 0.724 | 0.723 |
| png v40, 185 px | 120660 (2%) | 398636 (1%) | 0.303 | 0.303 |
| png v40, 1480 px | 1182263 (1%) | 2041977 (1%) | 0.579 | 0.578 |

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
| encode 2300 bytes | 1.83 | 2.32 | 0.79 |
| plain_pixmap v40, 185 px | 1.96 | 2.38 | 0.82 |
| plain_pixmap v40, 1480 px | 10.19 | 10.67 | 0.95 |
| to_pixmap v40, 185 px | 2.15 | 2.39 | 0.90 |
| to_pixmap v40, 1480 px | 10.38 | 10.67 | 0.97 |
| plain_png v40, 185 px | 2.00 | 2.44 | 0.82 |
| plain_png v40, 1480 px | 2.24 | 4.52 | 0.49 |
| to_png v40, 185 px | 2.37 | 2.43 | 0.98 |
| to_png v40, 1480 px | 2.61 | 4.51 | 0.58 |
| svg v40, 185 px | 2.13 | 2.57 | 0.83 |
| svg v40, 1480 px | 2.13 | 2.56 | 0.83 |

## Binary size (stripped, bytes)

| program | bqr | qrcode | ratio |
|---|---:|---:|---:|
| minimal encode | 133496 | 352928 | 0.378 |
| empty program | 95480 | 311968 | 0.306 |

Load average (1, 5, 15 min) at end: 1.85 1.64 1.00.
