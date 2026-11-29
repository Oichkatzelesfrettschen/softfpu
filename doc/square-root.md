# Square root

For a normalized positive magnitude `m × 2^(e − 63)`, take `n = m × 2^64` for
odd `e` and `n = m × 2^63` for even `e`. Then `s = √n` lies in `[2^63, 2^64)`
and the result exponent is `floor(e/2)`. The extended kernel needs `floor(4s)`
and a sticky bit. The narrower formats use the same initial approximation and
stop earlier.

Write `n = x × 2^64 + low`. For an odd exponent `x = m` and `low = 0`. For an
even exponent `x = floor(m/2)` and `low` is zero or `2^63`. Let `X = x/2^62` and
`Y = 1/√X`. Then `1 ≤ X < 4` and `s = 2^63 √X (1 + λ)` with `0 ≤ λ < 2^-64`.

## Seed table

Index `i = floor(256X)` runs from 256 through 1023. Entry `y0` approximates
`2^16/√X` at the midpoint `(2i + 1)/512` of the interval. The initializer
computes `(isqrt(floor(2^63/(2i+1))) + 2^10) >> 11`. The leading 256 unused
entries allow the kernel to index the table directly with ten bits.

Write `y0 = 2^16 Y (1 + e0)`. The square of `1 + e0` increases linearly with `X`
for each constant entry. Thus these integer inequalities on the two endpoints
suffice to establish `|e0| ≤ 2^-10` for the entire table:

    1023² × 2^20 ≤ y0² × i
    y0² × (i + 1) ≤ 1025² × 2^20

There are 768 pairs to check. At `X = 1`, `y0 = 65472` attains the lower bound.

## Reciprocal-root refinement

A Newton step maps a relative error `t` to `−3t²/2 − t³/2` before truncation.
The first step uses the high word of `x`.

    xh = floor(x/2^32)
    y1 = 3 y0 × 2^15 − floor(y0² × floor(y0 xh/2^16) / 2^31)

| Source           | Loss                                                                          |
| ---------------- | ----------------------------------------------------------------------------- |
| High word of `x` | Relative loss below `2^-30`                                                   |
| Inner floor      | Relative loss below `2^-29.99`, since its argument is at least `0.999 × 2^30` |
| Outer floor      | `0 ≤ θ < 1` unit of `y1`                                                      |

The first two losses together give a relative loss `τ < 2^-28.99` in the cubic
term. The outer floor increases `y1` because the kernel subtracts the product.

```math
\begin{aligned}
y_1 &= 2^{32}Y(1+e_1), \\
e_1 &= -\frac{3e_0^2}{2}-\frac{e_0^3}{2}
        +\frac{(1+e_0)^3\tau}{2}+\frac{\theta}{2^{32}Y}, \\
-2^{-19.41} &< e_1 < 2^{-29.3}.
\end{aligned}
```

For `X ≥ 1 + 2^-27` the decrease in `Y` exceeds the upper error. Closer to one
the first table entry makes the quadratic term dominate. Thus `y1 < 2^32` and
its square fits in a word.

The second refinement truncates both factors of a product `P`. Dropping 23 bits
from `x` loses a relative fraction below `2^-39`. Dropping 23 bits from `y1²`
loses less than `2^-38.99`. The combined loss is `τ′`.

    P = floor(x/2^23) × floor(y1²/2^23) = 2^80 (1 + e1)^2 (1 − τ′)
    0 ≤ τ′ < 2^-37.99
    −2^51.8 < 2^80 − P < 2^61.6

The residual fits in a signed word. Since `2^80` is divisible by `2^64`, the
signed low word of `−P` gives the residual exactly. The next two floors lose a
total of `ρ` units of `y2`.

```math
\begin{aligned}
r &= \left\lfloor\frac{2^{80}-P}{2^{32}}\right\rfloor, \\
y_2 &= 2^8 y_1+\left\lfloor\frac{y_1 r}{2^{41}}\right\rfloor = 2^{40}Y(1+e_2), \\
e_2 &= -\frac{3e_1^2}{2}-\frac{e_1^3}{2}
        +\frac{(1+e_1)^3\tau'}{2}-\frac{\rho}{2^{40}Y},
        \qquad 0\le\rho<1+2^{-9}, \\
-2^{-37.56} &< e_2 < 2^{-38.98}.
\end{aligned}
```

## Extended root estimate

All three formats compute `g1` from the first reciprocal refinement. Its root
error `Δ1` bounds the residual `d1`.

```math
\begin{aligned}
g_1 &= \left\lfloor\frac{x_h y_1}{2^{30}}\right\rfloor, \\
\Delta_1 &= s-g_1\,2^{31}, \qquad -2^{34.7}<\Delta_1<2^{44.6}, \\
d_1 &= \frac{n}{2^{62}}-g_1^2 = \frac{\Delta_1(2s-\Delta_1)}{2^{62}}.
\end{aligned}
```

The low 62 bits of `n` are zero and `|d1| < 2^47.7`, so subtracting the low
words recovers the signed integer `d1`. The next correction uses `y1` again. Let
`κ` be its relative error before truncation and `ρg` the loss from its two
floors, in units of `g`.

```math
\begin{aligned}
g &= 2^6 g_1+\left\lfloor\frac{y_1}{2^{39}}\left\lfloor\frac{d_1}{2^{20}}\right\rfloor\right\rfloor, \\
\kappa &= \left(1-\frac{\Delta_1}{2s}\right)(1+e_1)(1+\lambda)-1, \\
\frac{d_1 y_1}{2^{59}} &= \frac{\Delta_1}{2^{25}}(1+\kappa).
\end{aligned}
```

The bounds `−2^-18.82 < κ < 2^-28.7` and `0 ≤ ρg < 1 + 2^-7` give

```math
\begin{aligned}
\Delta &= s-g\,2^{25}=-\Delta_1\kappa+2^{25}\rho_g, \\
-2^{16} &< \Delta < 2^{26.46}.
\end{aligned}
```

## Extended final correction

The next residual `d` is also an exact signed word. Multiplication by `y2` gives
the correction `C` before truncation.

```math
\begin{aligned}
d &= \frac{n}{2^{50}}-g^2 = \frac{\Delta(2s-\Delta)}{2^{50}}, \qquad |d|<2^{41.46}, \\
C &= \frac{d y_2}{2^{54}}=\Delta(1+\kappa_2), \\
\kappa_2 &= \left(1-\frac{\Delta}{2s}\right)(1+e_2)(1+\lambda)-1.
\end{aligned}
```

Splitting `y2` at bit 20 keeps each partial product in a signed word. The shift
of the low product loses a fraction `θ`, worth `θ/2^34` in the root estimate
`S`. With `0 ≤ θ < 1` and `−2^-36.54 < κ₂ < 2^-38.97`, the estimate satisfies

```math
\begin{aligned}
S &= g\,2^{25}+C-\frac{\theta}{2^{34}}, \\
|S-s| &= \left|\Delta\kappa_2-\frac{\theta}{2^{34}}\right|
         < 2^{26.46}\,2^{-36.54}+2^{-34}<2^{-10}.
\end{aligned}
```

### Selecting the candidate

The kernel adds `2^31` to the split product before shifting. This adds half a
unit to the estimate in quarters. The quotient gives the candidate `B`, and the
low 32 bits encode its signed fractional error `f`.

    rounded/2^32 = 4(S − g × 2^25) + 1/2
    B = floor(4S + 1/2)                     f = 4S − B
    w = rounded mod 2^32 = (f + 1/2) × 2^32

Since `|4S − 4s| < 2^-8`, the required floor is `B` or `B − 1`. Under the
encoding above, `−1/32 ≤ f < 1/32` becomes `0x7800_0000 ≤ w < 0x8800_0000`. The
interval starts at `2^31 − 2^27` and has width `2^28`. The unsigned test
`w.wrapping_sub(0x7800_0000) < 0x1000_0000` selects exactly that interval.

- Inside the interval, `V = 16n − B² = (4s − B)(4s + B)` has magnitude below
  `(1/32 + 2^-8) × 2^67 < 2^63`. Since `16n` is divisible by `2^64`, the signed
  low word of `−B²` gives `V` exactly. A negative value selects `B − 1`. Zero
  identifies an exact root.
- Outside the interval, the sign of `f` gives the sign of `4s − B`. The kernel
  selects `B − 1` when `w < 2^31`.

Splitting the floor into its high word and two low bits gives the normalized
significand and the first two tail bits. Even the largest radicand is at most
`(2^64 − 1) × 2^64 < (2^64 − 1/2)²`, so the high word fits for either candidate.

## Binary64

The low 11 input bits are zero, so `low = 0` and `s = √(x × 2^64)`. The 55-bit
root is `floor(s/512)`. The approximation `g` needs one correction using `y1`.
With `d = x × 2^14 − g²` the estimate is

    S = g × 2^25 + floor(floor(d/2^12) y1/2^34).

The exact correction is `Δ (1 − Δ/(2s))(1 + e1)`. Its relative error lies
between `−2^-19.40` and `2^-29.29`. The shifts lose less than 1.25 units, giving
`−135 < S − s < 1`. Adding 64 before rounding to units of 512 compensates for
the one-sided error. The candidate differs from `s/512` by less than 0.64, so
the signed residual `x × 2^46 − B²` selects the floor and detects exactness. Its
magnitude is below `2^56`.

## Binary32

The low 40 input bits are zero. Here `n′ = x/2^12` is integral and the 26-bit
target is `floor(√n′) = floor(s/2^38)`. The bound on `Δ` puts `g/2^13` within
`2^-11.5` of `√n′`. Rounding that estimate to an integer gives either the floor
or one more. Both `n′` and the candidate square fit in a word. Their signed
difference determines the final decrement and whether to set the sticky bit.
