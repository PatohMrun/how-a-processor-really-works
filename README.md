# How a Processor Really Works: code and measurements

The test programs and raw results behind the video "How a Processor Really Works".

## What was measured

Test machine: HP EliteBook 840 G6, Intel Core i5-8265U (4 cores, laptop, 2018), Windows 11.

| Figure in the video | Measured | Where |
|---|---|---|
| Adding the grid row by row: about 26 ms | 25.1 and 26.7 ms | `results/matrix_run1.csv`, `matrix_run2.csv`, row `8000` |
| Adding it column by column: about 830 ms, about 30 times slower | 826 and 829 ms (32.9x and 31.1x) | same files |
| One addition: about 0.27 ns | 0.27 to 0.28 ns | `results/latency_run*.csv`, column `add_ns` |
| One number from main memory: well over 100 ns | 141, 129 and 127 ns | `results/latency_run*.csv`, row `262144` |
| Nearly 500 additions fit in that wait | 503, 475 and 471 | same rows, column `cycles` |
| Cache sizes: 32 KB + 32 KB level 1 and 256 KB level 2 per core, 6 MB level 3 shared | as reported by Windows | `results/cache_layout.txt` |

## The programs

- `matrix.rs` adds up an n by n grid of 32-bit numbers twice: along the rows, then down the columns. The grid is one block
  of memory stored row after row, so only the order of the loops differs. It checks that both sums are equal. Each loop runs
  seven times and the middle time is reported. The video uses n = 8000 (64,000,000 additions).
- `latency.rs` times one addition (a chain of additions, each needing the one before) and one memory fetch (following a
  random chain of pointers through blocks of memory from 4 KiB to 256 MiB).

Build and run (Rust, x86-64):

    rustc -O matrix.rs
    rustc -O latency.rs
    ./matrix
    ./latency

## Notes on the method

- Every number is read with `read_volatile`, one at a time. This stops the compiler from using vector instructions, which
  would speed up the row order far more than the column order. The code shown in the video is a shortened form of these loops.
- The memory fetch time is for fetches in random order across 256 MiB and includes address translation.
- The column-order slowdown combines cache misses, address translation and prefetching.
- A grid 8,192 wide (a power of two) gives 36 to 40 times; widths either side of it give about 30. Powers of two are a known
  bad case for caches, which is why the video uses 8,000. `latency.rs` also contains an 8,192-wide run; the video's figures
  come from `matrix.rs`.
- Your numbers will differ on another processor.
- The 3D processor in the video is a general model with colour added, not a picture of this chip.

## Sources

See [SOURCES.md](SOURCES.md).
