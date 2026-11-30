// FSIN, FCOS, FSINCOS and FPTAN kernels (doc/transcendentals.md#sine-cosine-and-tangent).

use super::dyadic::{Dyadic, Jammed, constant, nearest64, truncate64, truncate67};
use super::polynomial::{horner, split};

// π/2 in units of 2^-66, to 67 bits.
const HALF_PI: u128 = 0x6_487ed511_0b4611a6;

// Coefficients of (sin(r) − r) / r in r², lowest degree first.
const SINE: [Dyadic; 6] = [
    constant(true, 0x5_55555555_55555555, -3),
    constant(false, 0x4_44444444_44443e35, -7),
    constant(true, 0x6_80680680_6773c774, -13),
    constant(false, 0x5_c778e94f_50956d70, -19),
    constant(true, 0x6_b991122e_fa0532f0, -26),
    constant(false, 0x5_8303f026_14d5e4d8, -33),
];

// Coefficients of (cos(r) − 1) / r² in r², lowest degree first.
const COSINE: [Dyadic; 6] = [
    constant(true, 0x7_ffffffff_fffffffe, -2),
    constant(false, 0x5_55555555_55554277, -5),
    constant(true, 0x5_b05b05b0_5a18a1ba, -10),
    constant(false, 0x6_80680675_b559f2cf, -16),
    constant(true, 0x4_9f93af61_f5349300, -22),
    constant(false, 0x4_7a4f2483_514c1af8, -29),
];

// The same two series for the distance d to a table point, with four
// coefficients each.
const SINE_NEAR: [Dyadic; 4] = [
    constant(true, 0x5_55555555_55555445, -3),
    constant(false, 0x4_44444444_43a3fdb6, -7),
    constant(true, 0x6_8068060b_2044e9ae, -13),
    constant(false, 0x5_c75716e6_0f321240, -19),
];
const COSINE_NEAR: [Dyadic; 4] = [
    constant(true, 0x7_ffffffff_fffffa28, -2),
    constant(false, 0x5_55555555_539cfae6, -5),
    constant(true, 0x5_b05b050f_31b2e713, -10),
    constant(false, 0x6_803988d5_6e3bff10, -16),
];

// Sines and cosines at the midpoints in units of 1/64. The upper binade comes first.
const SINE_POINTS: [Dyadic; 8] = [
    constant(false, 0x4_4434312d_a70edd92, -1),
    constant(false, 0x5_13ace073_ce1aac13, -1),
    constant(false, 0x5_cedda037_a95df6ee, -1),
    constant(false, 0x6_72daa6ef_3992b586, -1),
    constant(false, 0x4_70df5931_ae1d9460, -2),
    constant(false, 0x5_646f27e8_bd65cbe4, -2),
    constant(false, 0x6_529afa7d_51b12963, -2),
    constant(false, 0x7_3a74b8f5_2947b682, -2),
];
const COSINE_POINTS: [Dyadic; 8] = [
    constant(false, 0x6_c4741058_a93188ef, -1),
    constant(false, 0x6_2ec41697_72401864, -1),
    constant(false, 0x5_806149bd_58f7d46d, -1),
    constant(false, 0x4_bc044c99_08390c72, -1),
    constant(false, 0x7_af8853dd_bbe9efd0, -1),
    constant(false, 0x7_882fd26b_35b03d34, -1),
    constant(false, 0x7_594fc1cf_900fe89e, -1),
    constant(false, 0x7_2316fe33_86a10d5a, -1),
];

// Returns sin(x) for FSIN, or cos(x) for FCOS when `cosine` is set. x is a
// nonzero operand with 2^-68 ≤ |x| < 2^63.
pub(super) fn component(x: Dyadic, cosine: bool) -> Jammed {
    let (quadrant, r) = reduce(x.magnitude());
    let a = r.magnitude();
    // With S = sin(r) and C = cos(r), sin|x| is S, C, −S or −C by quadrant.
    // cos|x| is the next in that order.
    let selected = (quadrant + u32::from(cosine)) & 3;
    let (value, negative) = match (selected & 1 == 0, a.exponent >= -2) {
        (true, true) => (Near::new(a).sine(), r.negative),
        (false, true) => (Near::new(a).cosine(), false),
        (true, false) => (split_sine(a), r.negative),
        (false, false) => (split_cosine(a), false),
    };
    let odd = !cosine && x.negative;
    value.signed(negative ^ (selected & 2 != 0) ^ odd)
}

// Returns sin(x) and cos(x) for FSINCOS and FPTAN. x is a nonzero operand
// with 2^-68 ≤ |x| < 2^63.
pub(super) fn pair(x: Dyadic) -> (Jammed, Jammed) {
    let (quadrant, r) = reduce(x.magnitude());
    let a = r.magnitude();
    let (s, c) = if a.exponent >= -2 {
        let near = Near::new(a);
        (near.sine(), near.cosine())
    } else {
        chained(a)
    };
    let s = s.signed(r.negative);
    let (sine, cosine) = match quadrant {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    };
    (if x.negative { -sine } else { sine }, cosine)
}

// Returns tan(x) for FPTAN. It divides the sine by the cosine from `pair`,
// each truncated to 67 bits.
pub(super) fn tangent(x: Dyadic) -> Jammed {
    let (sine, cosine) = pair(x);
    truncate67(sine) / truncate67(cosine)
}

// Returns N mod 4 and the exact signed remainder after subtracting N times
// the stored π/2. The nearest integer N is unique (doc/transcendentals.md#angle-reduction).
fn reduce(x: Dyadic) -> (u32, Dyadic) {
    if x.exponent < -1 {
        return (0, x);
    }
    assert!(x.significand << 64 == 0 && x.exponent < 63);
    // Divide in shifts of at most 60 bits. Only two quotient bits survive.
    let mut remainder = x.significand >> 64;
    let mut quotient = 0u64;
    let mut shift = (x.exponent + 3) as u32;
    while shift > 0 {
        let step = shift.min(60);
        remainder <<= step;
        quotient = (quotient << step).wrapping_add((remainder / HALF_PI) as u64);
        remainder %= HALF_PI;
        shift -= step;
    }
    // Reduction can reach neither a multiple nor a halfway point (doc/transcendentals.md#angle-reduction).
    assert!(remainder != 0 && remainder << 1 != HALF_PI);
    let quadrant = (quotient & 3) as u32;
    if remainder << 1 < HALF_PI {
        (quadrant, Dyadic::new(false, remainder, -66))
    } else {
        (
            (quadrant + 1) & 3,
            Dyadic::new(true, HALF_PI - remainder, -66),
        )
    }
}

// For the split schedule, computes q = truncate67(a²) and returns
// (q, truncate67(q × truncate64(q))).
fn squares(a: Dyadic) -> (Dyadic, Dyadic) {
    let q = truncate67(a * a);
    (q, truncate67(q * truncate64(q)))
}

// Returns sin(a) for 0 < a < 1/4 by the split schedule of FSIN and FCOS.
fn split_sine(a: Dyadic) -> Jammed {
    let (q, q2) = squares(a);
    a + truncate67(nearest64(split(&SINE, q, q2)) * a)
}

// Returns cos(a) for 0 < a < 1/4 by the split schedule of FSIN and FCOS.
fn split_cosine(a: Dyadic) -> Jammed {
    let (q, q2) = squares(a);
    Dyadic::ONE + truncate67(split(&COSINE, q, q2))
}

// Returns sin(a) and cos(a) for 0 < a < 1/4 by the schedule of FSINCOS and
// FPTAN. That schedule evaluates each series in one Horner pass.
fn chained(a: Dyadic) -> (Jammed, Jammed) {
    let q = truncate67(a * a);
    let sine = a + truncate67(nearest64(horner(&SINE, q) * q) * a);
    let cosine = Dyadic::ONE + truncate67(horner(&COSINE, q) * q);
    (sine, cosine)
}

// Table values at the midpoint and the corrections sin(d) and cos(d) − 1.
struct Near {
    sine_point: Dyadic,
    cosine_point: Dyadic,
    cosine_delta_minus_one: Dyadic,
    sine_delta: Dyadic,
}

impl Near {
    fn new(a: Dyadic) -> Near {
        // The interval width doubles at 1/2.
        let (index, point) = if a.exponent < -1 {
            let interval = a.floor(4);
            (interval as usize, 4 * interval + 2)
        } else {
            let interval = a.floor(3);
            (interval as usize - 4, 8 * interval + 4)
        };
        // a and the point share a binade, so the difference is exact.
        let d = (a - Dyadic::new(false, u128::from(point), -6)).exact();
        let distance = d.magnitude();
        let q = truncate67(distance * distance);
        let cosine_delta_minus_one = nearest64(horner(&COSINE_NEAR, q) * q);
        let tail = truncate67(truncate67(horner(&SINE_NEAR, q) * q) * distance);
        Near {
            sine_point: SINE_POINTS[index],
            cosine_point: COSINE_POINTS[index],
            cosine_delta_minus_one,
            sine_delta: nearest64(distance + tail).signed(d.negative),
        }
    }

    // sin(b + d) = sin(b) + sin(b)·(cos(d) − 1) + cos(b)·sin(d).
    fn sine(&self) -> Jammed {
        self.sum(self.sine_point, self.cosine_point, self.sine_delta)
    }

    // cos(b + d) = cos(b) + cos(b)·(cos(d) − 1) − sin(b)·sin(d).
    fn cosine(&self) -> Jammed {
        self.sum(self.cosine_point, self.sine_point, -self.sine_delta)
    }

    // Returns p + p·(cos(d) − 1) + q·s. The two products are truncated to
    // 67 bits, and so is their sum.
    fn sum(&self, p: Dyadic, q: Dyadic, s: Dyadic) -> Jammed {
        p + truncate67(truncate67(p * self.cosine_delta_minus_one) + truncate67(q * s))
    }
}
