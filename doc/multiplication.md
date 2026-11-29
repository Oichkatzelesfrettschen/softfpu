# Multiplication

Two normalized significands `a` and `b` lie in `[2^63, 2^64)`. Their exact
product `P` lies in `[2^126, 2^128)`. If bit 127 is set, the output exponent is
`ea + eb + 1`. Otherwise a one-bit left shift normalizes the product and the
exponent is `ea + eb`. The sign is the exclusive OR of the operand signs.

## Product width

- **Binary32.** Each operand is a 24-bit integer shifted left by 40. Multiplying
  the two integers gives at most 48 bits. The high word of `P` is that product
  shifted left by 16, and its low word is zero.
- **Binary64.** The exact product has at most 106 significant bits. The kernel
  keeps the high word and sets its last bit if the low word is nonzero. After
  normalization that bit occupies position zero or one from the right, below the
  leading 55 bits in either case. Rounding to odd at 55 bits therefore agrees
  with the exact product.
- **Extended.** Both significands can use all 64 bits. Keeping both words
  preserves the exact product.

## Four partial products

On wasm32 the wide multiply uses four 32-by-32 products. Write `a = ah × 2^32 +
al`, and likewise for `b`. The low 32 bits come from `al × bl`. Its upper half
and the low halves of both cross products sum to less than `3 × 2^32`. The low
half of that sum completes the low word. Its carry, the upper halves of both
cross products and `ah × bh` give the high word. They fit because the exact
product is below `2^128`. Other targets use a widening multiplication in `u128`.
