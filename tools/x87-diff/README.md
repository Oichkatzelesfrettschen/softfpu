# x87-diff

`x87-diff` runs softfpu's x87 kernels and the host FPU on the same operands
and compares the result registers, the exception flags in the status word, and
the condition codes C0 through C3. It lives outside the library because the
library forbids `unsafe` and the harness needs inline assembly. It builds on
x86-64 only.

```sh
cd tools/x87-diff
cargo run --release -- check [cases]   # default 20000 operand pairs per instruction
cargo run --release -- dump            # FXAM and constant-load readings
```

Each case runs under all four rounding controls. FSCALE, FPREM, FPREM1 and
the transcendentals also run with the overflow and underflow exceptions
unmasked. The harness reads the state with FNSAVE, a no-wait instruction, so
a pending unmasked exception cannot fault before the read. The comparison
leaves out DE, which the instruction caller reports.

## Coverage

| Class | Instructions | Comparison |
|---|---|---|
| architectural | FSCALE, FXTRACT, FPREM, FPREM1, FBLD, FBSTP, FXAM, FABS, FCHS, FCOM, FUCOM, FTST, FRNDINT, FLD1, FLDL2T, FLDL2E, FLDPI, FLDLG2, FLDLN2, FLDZ | exact; a mismatch fails the run |
| vendor | FSIN, FCOS, FSINCOS, FPTAN, F2XM1, FYL2X, FYL2XP1, FPATAN | exact; a mismatch fails the run only on `GenuineIntel` |

The transcendental kernels reproduce Intel's microcode. Other vendors
return different last-bit results and set C1 differently, so the harness
reports their mismatches without failing the run. A run on an Intel
processor settles the class: `tests/data/x87-transcendentals.bin` holds the
recorded Intel results.

Operands include zeros, infinities, quiet and signalling NaNs with payloads,
denormals, the exponent extremes, and values near the exponent of the other
operand so that FPREM and FPREM1 reach both complete and partial reductions.
FXAM, FABS and FCHS also see unnormals, pseudo-denormals, pseudo-infinities
and pseudo-NaNs. The comparisons and FRNDINT use canonical operands.

## Calibration

A deliberate fault in a kernel must fail the run. Changing the last bit of
the π constant fails `fldpi`, swapping a quotient bit of FPREM fails the
condition-code comparison, and adding a rounding bit to the FSCALE count fails
the value comparison.
## Timing (experimental)

`bench` times each native instruction in an unrolled `asm!` loop, subtracts a
load-and-pop baseline, and times the matching kernel. `sweep` repeats FSIN,
FCOS and FPTAN across arguments.

The native column is not calibrated. The loops reload operands, so successive
iterations overlap and the loop measures throughput, and an instruction cheaper
than the baseline reads as zero. On one AMD Zen 3 core the cost of FSIN and
FCOS switched between about 31 ns and about 9 ns with the argument 1.5,
which no operand property explains, so a timing artifact is the leading
candidate. Read the soft column and the ranking of the expensive instructions,
and discard a native figure below 1 ns. A latency chain per instruction with a
pinned core clock would settle the native column.
