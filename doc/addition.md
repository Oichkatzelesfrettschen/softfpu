# Addition and subtraction

Subtraction reverses the second operand's arithmetic sign. NaN selection still
sees the original operands in their original order. For finite nonzero operands,
let `L` and `s` be the normalized significands in decreasing exponent order, and
`d` the exponent difference. At the larger exponent the magnitude calculation is
`L + s/2^d` or `L − s/2^d`.

## Alignment and cancellation

The sum of two aligned 64-bit significands is below `2^65`. A carry therefore
needs only one right shift. For a difference with `d ≥ 2`, `L ≥ 2^63` and `s/2^d
< 2^62`, so the difference exceeds `2^62`. One left shift suffices. Only a
difference with `d ≤ 1` can lose more than one leading bit. In that case
alignment requires at most one fractional bit, so subtraction can preserve every
bit before normalization. Equal exponents require a significand comparison to
choose the sign. Equal magnitudes cancel exactly.

## Binary32 and binary64

The normalized operands have at least 11 low bits clear. For `d ≤ 1` both
aligned operands fit exactly in a word. The leading-zero count normalizes even a
heavily cancelled difference.

For larger shifts let `t = floor(s/2^d)` and let `lost` indicate a nonzero
remainder. The floor of a sum is `L + t`. The floor of a difference is `L − t −
lost` because a nonzero fractional subtrahend borrows one unit. Setting the
bottom bit of that floor when `lost` preserves stickiness. A carry shifts a sum
right, folding the dropped bit into the sticky bit. A difference shifts left by
at most one. Even then the jammed bit stays below the 55 leading positions
needed by binary64. At `d ≥ 64`, `t = 0` and `lost` is true.

## Extended precision

The same argument uses two words for 80-bit operands. The smaller operand aligns
across both words. For shifts beyond 127 places, the true aligned operand is
strictly between zero and one unit of the low word. Capping the shift at 127
places it between one and two units, inclusive at the lower end. Both sums
retain the same leading 66 bits and both have a nonzero tail. For a difference
just below the larger operand, subtracting it still borrows from the high word
and leaves ones below the rounding position.

For `d ≥ 2` the two-word subtraction includes the borrow for any discarded
fraction. Normalization can move the sticky bit left one place, still below the
required 66 positions. For `d = 1` the low word holds the smaller significand's
last bit at bit 63. Subtracting both words gives an exact difference of at most
65 significant bits. If only the low word survives, it becomes the high word
before normalization. At `d = 0` a single significand subtraction suffices.
Exact cancellation gives negative zero under round-toward-negative and positive
zero otherwise. Two like-signed zeros retain their common effective sign.
