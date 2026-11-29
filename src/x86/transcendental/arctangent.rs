// FPATAN argument reduction and octant reconstruction (doc/transcendentals.md#arctangent).

use super::dyadic::{Dyadic, Jammed, constant, nearest64, truncate64, truncate67};
use super::polynomial::horner;

// Stored π in units of 2^-66. The quarter multiples use the same integer.
const PI_INTEGER: u128 = 0xc_90fdaa22_168c234c;
pub(super) const PI: Dyadic = Dyadic::new(false, PI_INTEGER, -66);
pub(super) const HALF_PI: Dyadic = Dyadic::new(false, PI_INTEGER, -67);
pub(super) const QUARTER_PI: Dyadic = Dyadic::new(false, PI_INTEGER, -68);
pub(super) const THREE_QUARTERS_PI: Dyadic = Dyadic::new(false, 3 * PI_INTEGER, -68);

// Coefficients of (atan(u) − u) / u³ in u², lowest degree first, for the
// table path.
const NEAR: [Dyadic; 4] = [
    constant(true, 0x5_55555555_555535f0, -2),
    constant(false, 0x6_66666666_4208b016, -3),
    constant(true, 0x4_92491e06_53ac37b8, -3),
    constant(false, 0x7_1b83f413_3889b2f0, -4),
];

// The same series with six coefficients for the direct path.
const DIRECT: [Dyadic; 6] = [
    constant(true, 0x5_55555555_55555543, -2),
    constant(false, 0x6_66666666_66616b73, -3),
    constant(true, 0x4_92492492_0fca4493, -3),
    constant(false, 0x7_1c71c4be_6f662c91, -4),
    constant(true, 0x5_d16e0bde_0b12eee8, -4),
    constant(false, 0x4_e403be3e_3c725aa0, -4),
];

// atan(k/32) for k = 2, 3, ..., 32.
const ANGLES: [Dyadic; 31] = [
    constant(false, 0x7_fd56edcb_3f7a71b6, -5),
    constant(false, 0x5_fb860980_bc43a305, -4),
    constant(false, 0x7_f56ea6ab_0bdb7196, -4),
    constant(false, 0x4_f5bbba31_989b161a, -3),
    constant(false, 0x5_ee5ed2f3_96c089a4, -3),
    constant(false, 0x6_e435d4a4_98288118, -3),
    constant(false, 0x7_d6dd7e4b_203758ab, -3),
    constant(false, 0x4_62fd68c2_fc5e0986, -2),
    constant(false, 0x4_d89dcdc1_faf2f34e, -2),
    constant(false, 0x5_4c2b6654_735276d5, -2),
    constant(false, 0x5_bd865079_37bc239c, -2),
    constant(false, 0x6_2c934e52_86c95b6d, -2),
    constant(false, 0x6_993bb0f3_08ff2db2, -2),
    constant(false, 0x7_036d3253_b27be33e, -2),
    constant(false, 0x7_6b19c158_6ed3da2b, -2),
    constant(false, 0x7_d03742d5_0505f2e3, -2),
    constant(false, 0x4_195fa536_cc33f152, -1),
    constant(false, 0x4_495766fe_f4aa3da8, -1),
    constant(false, 0x4_7802eaf7_bfacfcdb, -1),
    constant(false, 0x4_a563964c_238c37b1, -1),
    constant(false, 0x4_d17c0733_8deed102, -1),
    constant(false, 0x4_fc4fee27_a5bd0f68, -1),
    constant(false, 0x5_25e3e8c9_a7b84921, -1),
    constant(false, 0x5_4e3d5ee2_4187ae45, -1),
    constant(false, 0x5_756261c5_a6c60401, -1),
    constant(false, 0x5_9b598e48_f821b48b, -1),
    constant(false, 0x5_c029f15e_118cf39e, -1),
    constant(false, 0x5_e3daef57_4c579407, -1),
    constant(false, 0x6_06742dc5_62933204, -1),
    constant(false, 0x6_27fd7fd5_fc7deaa4, -1),
    constant(false, 0x6_487ed511_0b4611a6, -1),
];

// Returns the magnitude of the angle of (x, y), from 0 to π. x and y are
// nonzero and finite.
pub(super) fn angle(x: Dyadic, y: Dyadic) -> Jammed {
    let (ax, ay) = (x.magnitude(), y.magnitude());
    let steep = ay.exceeds(ax);
    let (numerator, denominator) = if steep { (ax, ay) } else { (ay, ax) };
    let k = nearest_point(numerator, denominator);
    let a = if k == 1 {
        direct(numerator, denominator)
    } else {
        table(numerator, denominator, k)
    };
    match (steep, x.negative) {
        (false, false) => a,
        (false, true) => PI - truncate67(a),
        (true, false) => HALF_PI - truncate67(a),
        (true, true) => HALF_PI + truncate67(a),
    }
}

// Selects the direct path for a ratio at most 3/64. Otherwise returns the
// nearest table index, with ties going to the lower index.
fn nearest_point(numerator: Dyadic, denominator: Dyadic) -> u32 {
    assert!(numerator.significand << 64 == 0 && denominator.significand << 64 == 0);
    // Below 2^-7 the ratio is under 3/64.
    let gap = denominator.exponent - numerator.exponent;
    if gap > 7 {
        return 1;
    }
    // Round 64n/d up to an integer, then take its integer half.
    let scaled = numerator.significand >> 58;
    let divisor = denominator.significand >> 64 << gap;
    let inexact = u128::from(!scaled.is_multiple_of(divisor));
    (((scaled / divisor + inexact) / 2) as u32).clamp(1, 32)
}

// Evaluates the coefficients of one parity as a polynomial in q², up to the
// last sum. The caller rounds that sum.
fn half(coefficients: &[Dyadic], parity: usize, q2: Dyadic) -> Jammed {
    let higher = horner(coefficients.iter().skip(parity + 2).step_by(2), q2);
    truncate67(higher * q2) + coefficients[parity]
}

// Returns atan(a) − a for a positive 67-bit a from four or six coefficients.
fn tail(a: Dyadic, coefficients: &[Dyadic]) -> Dyadic {
    let q = nearest64(a * truncate64(a));
    let w = truncate67(q * a);
    let q2 = truncate67(q * q);
    let even = truncate67(half(coefficients, 0, q2));
    // The odd half keeps 67 bits with six coefficients and 64 with four.
    let odd = half(coefficients, 1, q2);
    let odd = if coefficients.len() == 6 {
        truncate67(odd)
    } else {
        nearest64(odd)
    };
    truncate67(nearest64(even + truncate67(odd * q)) * w)
}

// Returns atan(numerator / denominator) for a ratio up to 3/64.
fn direct(numerator: Dyadic, denominator: Dyadic) -> Jammed {
    let t = truncate67(numerator / denominator);
    // The schedule applies no series to a ratio below 2^-40.
    if t.exponent <= -41 {
        return t.into();
    }
    t + tail(t, &DIRECT)
}

// Returns atan(numerator / denominator) from the table point b = k/32.
fn table(numerator: Dyadic, denominator: Dyadic, k: u32) -> Jammed {
    let b = Dyadic::new(false, u128::from(k), -5);
    let base = ANGLES[k as usize - 2];
    // The reduced numerator fits in 63 significant bits (doc/transcendentals.md#arctangent).
    let n = (numerator - (b * denominator).exact()).exact();
    let u = truncate67(n.magnitude() / truncate67(denominator + (b * numerator).exact()));
    let correction = truncate67(u + tail(u, &NEAR));
    base + correction.signed(n.negative)
}
