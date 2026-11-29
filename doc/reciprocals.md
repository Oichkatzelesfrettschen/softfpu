# SSE reciprocal approximations

RCP and RSQRT approximate a reciprocal or a reciprocal square root on each
binary32 lane. The kernels use tables measured on an Intel processor. Intel
specifies a relative-error bound of `1.5 × 2^-12` for the normal approximations.
The measured entries determine the result bits within that bound.

## Table lookup

Let `E` be the biased exponent and `F` the 23-bit fraction field of the input. A
table entry supplies the top 12 bits of the result fraction. Its low 11 bits are
zero.

| Operation | Inputs for table lookup    | Index                          | Result exponent field |
| --------- | -------------------------- | ------------------------------ | --------------------- |
| RCP       | Either sign, `1 ≤ E ≤ 252` | `F >> 12`                      | `253 − E`             |
| RSQRT     | Positive, `1 ≤ E ≤ 254`    | Table `E & 1`, entry `F >> 13` | `⌊(380 − E)/2⌋`       |

RCP preserves the sign and uses one table of 2,048 entries. For one, entry zero
is `0xffe` and the output encoding is `0x3f7ff000`. For `E = 253` or `254` the
instruction returns signed zero. This includes the boundary input `2^126`.

RSQRT uses 1,024 entries per table. An increase of two in `E` multiplies the
input by four and halves its reciprocal square root. The same table entry
therefore serves all exponents of one parity.

## Special operands

Both instructions quiet a NaN by setting its quiet bit, preserving its sign and
payload. Both return a signed infinity for a zero or denormal of that sign. This
rule takes precedence over the RSQRT negative-input rule, so a negative denormal
gives negative infinity. RCP maps either infinity to signed zero. RSQRT maps
positive infinity to positive zero and maps negative normal numbers and negative
infinity to the x86 default NaN.

These operations raise no floating-point exceptions. The lookup takes no
rounding mode, exception masks, DAZ or FTZ setting.

## Error and hardware checks

The crate test visits every fraction at biased exponents 126 and 127. For input
`x` and result `r`, it checks `|r × x − 1|` for RCP and `|r × sqrt(x) − 1|` for
RSQRT. Scaling by a power of two cancels in the RCP check. Scaling by a power of
four cancels in the RSQRT check. The two exponents therefore cover both RSQRT
tables and every RCP bucket that gives a normal result.

The hardware experiment also checked the particular bits in each entry. It
recorded changes in output across consecutive inputs, compared packed and scalar
forms, and sampled eight MXCSR settings. A separate C model matched all 1,024
per-instruction, sign and exponent hashes from the processor. Together those
hashes cover all `2^32` inputs to each instruction. The comparison establishes
the table contents for that processor.
