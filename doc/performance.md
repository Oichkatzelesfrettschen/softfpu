# Performance

The tables show softfpu's throughput relative to Berkeley SoftFloat 3e. At
2.00×, softfpu completes twice as many operations per second. Both libraries
produced matching checksums for every operation on every machine.

## Native

Across five processors, softfpu had higher throughput in 39 of 40 comparisons
and effectively tied Berkeley on the remaining one. On the Apple M3 Max, f64
multiplication averaged 2.0 ns/op for both libraries to the nearest tenth. The
faster library varied by run.

| Operation          | Zen 4 | Skylake | Gracemont | Cortex-A76 | Apple M3 Max |
| ------------------ | ----: | ------: | --------: | ---------: | -----------: |
| f64 add            | 1.35× |   1.31× |     1.31× |      1.45× |        1.61× |
| f64 multiply       | 2.01× |   2.09× |     1.95× |      1.79× |        1.02× |
| f64 divide         | 1.59× |   1.22× |     1.45× |      1.41× |        1.47× |
| f64 square root    | 1.43× |   1.59× |     1.42× |      1.36× |        1.60× |
| 80-bit add         | 1.45× |   1.30× |     1.35× |      1.22× |        1.73× |
| 80-bit multiply    | 2.54× |   1.57× |     2.41× |      1.69× |        2.98× |
| 80-bit divide      | 1.61× |   1.36× |     1.37× |      1.10× |        2.23× |
| 80-bit square root | 1.72× |   1.53× |     1.55× |      1.13× |        2.10× |

<details>
<summary>Timings in ns/op</summary>

Each cell gives softfpu / Berkeley, rounded to the nearest tenth.

| Operation          |       Zen 4 |     Skylake |   Gracemont |  Cortex-A76 | Apple M3 Max |
| ------------------ | ----------: | ----------: | ----------: | ----------: | -----------: |
| f64 add            |  7.4 / 10.0 | 16.1 / 21.1 | 11.7 / 15.4 | 11.4 / 16.5 |    5.6 / 9.0 |
| f64 multiply       |   3.4 / 6.8 |  6.5 / 13.5 |  5.2 / 10.2 |  6.6 / 11.8 |    2.0 / 2.0 |
| f64 divide         |   5.9 / 9.4 | 21.8 / 26.6 | 11.4 / 16.6 | 11.7 / 16.5 |    3.4 / 5.0 |
| f64 square root    |  7.8 / 11.2 | 13.2 / 21.0 | 13.0 / 18.5 | 15.4 / 20.8 |    4.2 / 6.7 |
| 80-bit add         |  8.3 / 12.1 | 19.5 / 25.3 | 13.9 / 18.9 | 16.0 / 19.6 |   6.5 / 11.2 |
| 80-bit multiply    |   3.2 / 8.1 |  9.3 / 14.6 |  5.4 / 12.9 |  8.3 / 14.0 |    2.0 / 5.9 |
| 80-bit divide      | 11.2 / 18.1 | 32.5 / 44.3 | 25.0 / 34.3 | 29.4 / 32.4 |   6.4 / 14.2 |
| 80-bit square root | 10.5 / 18.0 | 21.7 / 33.2 | 19.4 / 30.0 | 29.1 / 32.9 |   7.8 / 16.4 |

</details>

## wasm32 under V8

softfpu had higher throughput on all eight operations on all three processors.
For 80-bit division, throughput ranged from 1.27× Berkeley's on Gracemont to
1.95× on the Apple M3 Max. For 80-bit multiplication, the range was wider, from
1.11× on Zen 4 to 2.37× on the M3 Max.

| Operation          | Zen 4 | Gracemont | Apple M3 Max |
| ------------------ | ----: | --------: | -----------: |
| f64 add            | 1.18× |     1.16× |        1.36× |
| f64 multiply       | 1.14× |     1.12× |        1.18× |
| f64 divide         | 1.18× |     1.14× |        1.36× |
| f64 square root    | 1.18× |     1.23× |        1.57× |
| 80-bit add         | 1.14× |     1.20× |        1.49× |
| 80-bit multiply    | 1.11× |     1.44× |        2.37× |
| 80-bit divide      | 1.32× |     1.27× |        1.95× |
| 80-bit square root | 1.28× |     1.25× |        1.86× |

<details>
<summary>Timings in ns/op</summary>

Each cell gives softfpu / Berkeley, rounded to the nearest tenth.

| Operation          |       Zen 4 |   Gracemont | Apple M3 Max |
| ------------------ | ----------: | ----------: | -----------: |
| f64 add            |  9.1 / 10.8 | 14.1 / 16.3 |    6.5 / 8.9 |
| f64 multiply       |   5.6 / 6.3 |   8.8 / 9.8 |    3.2 / 3.8 |
| f64 divide         |   7.2 / 8.5 | 13.3 / 15.1 |    4.4 / 6.0 |
| f64 square root    |  9.5 / 11.1 | 14.6 / 17.9 |    5.4 / 8.5 |
| 80-bit add         | 12.7 / 14.4 | 17.9 / 21.5 |   8.6 / 12.9 |
| 80-bit multiply    | 10.4 / 11.6 | 12.2 / 17.6 |   4.4 / 10.5 |
| 80-bit divide      | 15.0 / 19.8 | 26.8 / 34.1 |   8.9 / 17.4 |
| 80-bit square root | 15.5 / 19.8 | 24.3 / 30.4 |  10.6 / 19.6 |

</details>

## Method

- The operands are 2^20 pairs natively and 2^18 pairs in wasm32. Exponents lie
  within 30 binades of 1, and significands and signs are random. Square root
  takes the magnitude of the first operand.
- Every operation rounds to nearest, with masked exceptions and the x86 NaN
  rules. 80-bit results round at full precision.
- Each operation runs in its own loop. A native result is the best of 7 passes.
  A wasm32 result is the best of 9 passes after 3 warm-up passes. A native
  timing is the mean of two runs, or of five on the Apple M3 Max, whose runs
  varied by up to 9%. A wasm32 timing is the mean of six runs. Throughput ratios
  divide Berkeley's mean time by softfpu's before rounding.
- `cargo bench --bench operations` times softfpu's side on the same distribution
  of operands.
- Each run was pinned to one core, except on the Apple M3 Max.
- The machines are an AMD EPYC Genoa cloud VM (Zen 4), an Intel Core i5-6200U
  (Skylake), an Intel N100 (Gracemont), a Raspberry Pi 5 (Cortex-A76) and an
  Apple M3 Max.
- Native softfpu builds use `lto = "fat"` and `codegen-units = 1` for each
  machine's default target, which is baseline x86-64 on the x86 machines. Native
  Berkeley builds use its `8086-SSE` specialization with `-O2 -flto`, compiled
  by GCC 14.2 on Linux and Apple clang 17 on macOS.
- For wasm32, softfpu was built with Rust 1.100 for `wasm32-unknown-unknown`
  with the same settings. Berkeley was built with Zig 0.17 for
  `wasm32-freestanding` with `-O2 -flto`, without `SOFTFLOAT_INTRINSIC_INT128`,
  which is slower on wasm32. Both ran under V8 15.6.
- `-O2` is Berkeley's default. At `-O3` it was at most 4.5% faster on any
  operation tested.
