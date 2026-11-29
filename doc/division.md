# Division

Each kernel takes two positive normalized significands `a` and `d`, both in
`[2^63, 2^64)`, and their unbiased exponents `ea` and `eb`. Let `c` be one when
`a < d` and zero otherwise. The normalized ratio is `2^c a/d` and the output
exponent is `ea − eb − c`. At precision `p` the kernel must supply its first
`p + 2` bits and preserve whether any later bit is nonzero.
[Rounding invariant](design.md#precision-of-an-intermediate)

## Binary32

Removing 40 trailing zeros gives 24-bit integers `A` and `D`. The numerator `A ×
2^26` fits in 50 bits. One integer division gives `q = floor(A × 2^26/D)` and
the remainder. When `A < D`, `q` contains the required 26 bits. Otherwise it
contains 27 and its low bit is another discarded quotient bit. The shift places
the first 26 bits at the top of the word in both cases. Setting bit zero for a
nonzero remainder preserves all information needed below them.

## Reciprocal and first quotient

Binary64 and extended share an initial estimate. Write `N = a × 2^63`, `Q = N/d`
and `h = floor(d/2^32)`. The kernel computes `r = floor((2^63 − 1)/h)`. Write
`rh = 2^63 − 1 − ρ` with `0 ≤ ρ < h`, and `d/2^32 = h + φ` with `0 ≤ φ < 1`. The
relative error `ε` satisfies

```math
1+\varepsilon = \frac{rd}{2^{95}}
= \left(1-\frac{1+\rho}{2^{63}}\right)\left(1+\frac{\varphi}{h}\right).
```

The first factor is greater than `1 − 2^-31` and at most one. The second is at
least one and less than `1 + 2^-31`. Hence `|ε| < 2^-31`.

The product `floor(a/2^32) × r` approximates `Q` with that reciprocal error and
a second relative truncation loss below `2^-31`. Its top 30 bits give `q1`.
Dropping the bottom 34 bits adds a loss below `2^34`. Since `Q < 2^64`, the
residual in quotient units satisfies

    Δ = Q − q1 × 2^34,       −2^33 < Δ < 2^35.

## Binary64 correction

Let `A = a/2^11` and `D = d/2^11`. The integer remainder `R = A × 2^29 − q1 D =
ΔD/2^34` has magnitude below `2^54`. A signed interpretation of the low word
recovers it exactly. Multiplying `floor(R/2^23)` by `r` and shifting right by 27
corrects the estimate. The remaining error consists of `Δε` (magnitude below 16)
and two downward truncation errors smaller than 32 and 1. Hence `−49 < estimate
− Q < 16`. Even at the largest binary64 significand, `Q ≤ 2^64 − 2^11`, leaving
room for the positive error.

One unit in the 55-bit result is `u = 2^(9 − c)` units of `Q`. Rounding the
estimate to the nearest such unit gives a candidate `b` with `−0.57 < Q/u − b <
0.70`. The required floor is `b` or `b − 1`. The residual `A × 2^(54+c) − bD`
has magnitude below `2^53`. A negative residual selects `b − 1`. Any nonzero
residual sets the sticky bit. A zero residual means the quotient is exact.

## Extended first correction

The extended kernel needs 66 quotient bits. An unscaled first remainder can
require 99 bits. Using `floor(d/8) + 1` gives a signed word

```math
\begin{aligned}
R_1 &= \frac{N}{2^{37}}-q_1\left(\left\lfloor\frac{d}{8}\right\rfloor+1\right)
     = \frac{\Delta d}{2^{37}}+\xi, \\
\xi &= -q_1\frac{8-(d\bmod 8)}{8}, \qquad -2^{30}<\xi\le 0.
\end{aligned}
```

The bounds on `Δ` give `−2^60.01 < R1 < 2^62`, so the signed low word recovers
`R1`. The first correction uses two right shifts. Let `u` and `v` be the
fractional parts discarded by the inner and outer floors, respectively.

```math
\begin{aligned}
e_1 &= q_1\,2^{34}+
       \left\lfloor\frac{r}{2^{26}}\left\lfloor\frac{R_1}{2^{32}}\right\rfloor\right\rfloor, \\
e_1-Q &= \Delta\varepsilon+\frac{\xi r}{2^{58}}-\frac{ur}{2^{26}}-v.
\end{aligned}
```

| Source                               | Contribution to `e1 − Q` |
| ------------------------------------ | ------------------------ |
| Reciprocal estimate                  | `−16 < Δε < 16`          |
| Upward bias in the shortened divisor | `−16 < ξr/2^58 ≤ 0`      |
| Shift of the remainder               | `−64 < −ur/2^26 ≤ 0`     |
| Shift of the product                 | `−1 < −v ≤ 0`            |

Adding the four contributions gives `−97 < e1 − Q < 16`.

The upward bias in the divisor keeps `e1` within a word. For `d ≥ 2^63 + 16`,
`Q` is more than 16 below `2^64`. For smaller `d`, `h = 2^31` and `r = 2^32 − 1`
underestimate the reciprocal. Then `Δ` is positive and `Δε` is nonpositive, so
the correction cannot overshoot `Q`.

## Extended second correction

Dropping ten low bits of `e1` gives `q2` and `−16 < Δ2 = Q − q2 × 2^10 < 1121`.
The next remainder is

```math
\begin{aligned}
R_2 &= \frac{N}{2^{12}}-q_2\left\lfloor\frac{d}{4}\right\rfloor
       -\left\lfloor\frac{q_2(d\bmod 4)}{4}\right\rfloor \\
    &= \frac{\Delta_2 d}{2^{12}}+\theta, \qquad 0\le\theta<1.
\end{aligned}
```

The split product retains the two low bits of `d`. The resulting `R2` lies
between `−2^56` and `2^62.14`, so its signed low word is exact. The second
correction keeps 29 fractional bits. Again `u` and `v` are the fractions
discarded by its two floors.

```math
\begin{aligned}
C &= \left\lfloor\frac{r}{2^{22}}\left\lfloor\frac{R_2}{2^{32}}\right\rfloor\right\rfloor, \\
S &= q_2\,2^{10}+\frac{C}{2^{29}}, \\
S-Q &= \Delta_2\varepsilon+\frac{\theta r}{2^{83}}-\frac{ur}{2^{51}}-\frac{v}{2^{29}}.
\end{aligned}
```

| Source                 | Magnitude                  |
| ---------------------- | -------------------------- |
| Reciprocal estimate    | `abs(Δ2 ε) < 1121 × 2^-31` |
| Split remainder        | `0 ≤ θr/2^83 < 2^-51`      |
| Shift of the remainder | `0 ≤ ur/2^51 < 2^-19`      |
| Shift of the product   | `0 ≤ v/2^29 < 2^-29`       |

The sum of these magnitudes gives `|S − Q| < 2^-18.6`.

## Extended final remainder

Set `H = 2^(2+c)` and round `HS` to the nearest integer `B`, with half rounded
upward. The scaled estimate differs from `HQ` by less than `2^-15.6`. Thus
`floor(HQ)` is `B` or `B − 1`. The code keeps `b`, the low word of `B`, and `w`,
which represents `f = HS − B` as `(f + 1/2) × 2^27`.

- Outside `−1/4 ≤ f < 1/4` the sign of `f` gives the sign of `HQ − B`. The
  estimate error is smaller than the distance to zero.
- Inside that interval, `V = HN − Bd` satisfies `|V| < 2^64 × (1/4 + 2^-15.6) <
  2^63`. Since `HN` is divisible by `2^64`, interpreting `−bd` modulo `2^64` as
  signed recovers `V`. Its sign selects the candidate. Zero identifies an exact
  quotient.

Outside the near interval the available bound is `|V| < d × (1/2 + 2^-15.6)`,
which does not guarantee a signed-word fit. After any decrement, the upper 64
bits of the floor give the significand. Its low two bits and the inexact bit go
in the tail. A decrement borrows from the upper word only when the original low
two bits were zero. For `c = 0`, `Q ≤ 2^64 − 1`. For `c = 1`, `a ≤ d − 1` gives
`2Q ≤ 2^64 − 2^64/d < 2^64 − 1`. In either case the upper word fits before and
after the decrement.

## Partial remainders

The x87 remainder instructions reduce `a` by `b` exactly. Let `D` be the
normalized exponent of `a` minus that of `b`. For `D < −1`, `|a| < |b|/2` and
the remainder is `a`. For `−1 ≤ D < 64`, the significands are aligned in 128
bits as `ma × 2^(D+1)` and `2mb`, so one integer division gives the whole
quotient and the remainder. The extra bit keeps `D = −1` exact. The nearest form
then adds one to the quotient when twice the remainder exceeds the divisor, or
equals it with an odd quotient, and the remainder becomes `divisor − remainder`
with the opposite sign.

For `D ≥ 64` one step reduces only part of the difference. The divisor becomes
`b × 2^(D − N)` with `N = 32 + (D mod 32)`, and the quotient is truncated in
both forms. The result is exact and smaller than `b × 2^(D − N)`, so its
exponent falls by at least 32 per step. The caller repeats the instruction until
the reduction is complete. A zero remainder keeps the sign of `a`.
