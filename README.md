# bqr-bench

Speed, memory, binary size and output size for bqr against Rust's fast_qr 0.15.0.

```sh
./benchmark                  # the checkout at ../blood-qr
./benchmark --bqr PATH       # any other bqr checkout
```

Results are printed and saved to `results/<version>-<commit>.md` (`-dirty` when
the checkout has uncommitted library changes). Run on a quiet machine.

Needs Blood, Python 3, git, and either cargo or Docker. The first run builds the
Rust side and takes longer; `.work/` caches it.

- `conform/`: Blood program that runs the bqr side; update it when the API changes.
  `PROTOCOL.md` describes what it answers.
- `oracle/`: the fast_qr side.
- `results/0.1.0.md`: the numbers published on the site.
