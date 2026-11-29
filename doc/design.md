# Arithmetic design

The core operates on binary32, binary64 and x87 80-bit encodings. Each format
decodes a finite nonzero operand into a sign, an unbiased exponent and a 64-bit
normalized significand. If the exponent is `e` and the significand is `m`, the
magnitude is `m × 2^(e − 63)`. Shifting a denormal up to bit 63 and reducing its
exponent by the same number of places preserves its value.

## Results before rounding

An operation can finish immediately when the caller's precision, rounding mode
and range response cannot change the value. NaN propagation and division by zero
are examples. A finished result carries the flags raised by the operation.

For a finite nonzero result that needs a rounding decision, the kernel returns a
sign, an exponent and two fractional words. Bit 63 of the high word holds the
leading one. The low word holds the next bits and may include a sticky bit. The
caller can use the same intermediate for different range responses. Half the
smallest normal number, for example, is exactly representable as a denormal.
Masked rounding can deliver that denormal, while an unmasked x87 register
underflow adjusts the exponent.

## Precision of an intermediate

Let `p` be the destination format's maximum significand precision. Truncate the
exact normalized significand to `p + 2` bits and set the last retained bit if
any discarded bit was nonzero. This is rounding to odd. The kernel must produce
the same exponent and sign and a fraction that agrees with the exact fraction
after both are rounded to odd at `p + 2` bits.

A kernel can therefore return an exact fraction, or keep leading bits and
combine the rest into a sticky bit. This guarantee suffices for rounding at any
supported precision up to `p`, including onto the denormal grid. It does not
give the caller enough information for further arithmetic on the intermediate.
[Rounding proof](rounding.md#retained-and-discarded-bits)

## Inline and cold paths

Each operation owns its format-specific arithmetic and its special cases.
Addition and multiplication handle normal pairs inline. Extended addition also
tests for a difference of magnitudes with equal or adjacent exponents. Those
differences can cancel by many bits and go to the cold path. Division and square
root normalize finite denormals before calling the same magnitude kernels used
for normal inputs.

A cold arithmetic path returns two words. For a finished result they contain the
encoding and flags. For an intermediate they contain the significand, a signed
24-bit exponent, the sign, and the leading 23 tail bits followed by a sticky
bit. Decoded operands and the exponents these kernels produce fit in the
exponent field. Even at `p = 64` the finalizer needs only two places beyond the
significand for rounding to odd. On a target that returns two words in
registers, the cold and inline paths share a result without a store. On `wasm32`
the two words return through memory.

### Inlining attributes

Choose inlining attributes from compiler reports for a caller in another crate.
In the measured builds, LLVM reported thresholds of 250 for ordinary calls, 325
for callees marked `#[inline]`, and 45 for calls inside a `#[cold]` function.

- Mark public non-generic operations `#[inline]` so downstream callers can
  inline them without LTO. Apply the same attribute to internal helpers that
  public generic methods need to inline across crates. Keep `#[inline]` on
  borderline calls such as `Computed::settle`, where a small change can reverse
  the compiler's decision.
- Move rare cases into functions marked `#[cold]` and `#[inline(never)]` so
  callers can still inline the common path. Force arithmetic helpers into the
  cold function when a separate call would return an intermediate through memory
  on `wasm32`.
- When the compiler still declines a common-path call on cost with `#[inline]`,
  use `#[inline(always)]` unless timing shows a loss elsewhere. The generic add
  driver and the finite-to-integer conversion use this attribute.

Reduced-precision x87 rounding stays out of line. Inlining its rounding step
improved `wasm32` timing but slowed native binary32 and binary64 addition.

### Data-dependent choices

Addition selects the operand with the larger exponent with
`core::hint::select_unpredictable`, which compiles to conditional moves. Without
it, LLVM compiled the binary64 selection to a branch that mispredicted on half
of random additions. Conditional moves made binary64 addition faster on random
operand pairs and slower when the order never changed. An emulator sends every
guest addition through the same kernel, which mixes the orders of the whole
program.

## NaNs and x86

The format recognizes a NaN from its encoding. The policy type supplies the
default NaN, signalling test, quieting and operand selection. Conversion uses a
common payload with the fraction aligned at the high end of a word. Each format
implements one export and one import, so each pair of formats can exchange a NaN
without a separate conversion rule.

The x86 facade selects the policy, maps semantic flags to x86 exception bits and
implements the x87 and SSE unmasked range responses. The instruction caller owns
the masks, denormal-operand detection, destination writes and flush to zero.
This lets it choose the response after it knows which exceptions occurred.
