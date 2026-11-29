// FYL2X and FYL2XP1 logarithms (doc/transcendentals.md#logarithms).

use super::dyadic::{Dyadic, constant, nearest64, truncate64, truncate67};
use super::polynomial::{horner, split};

// 1/ln 2 and 2/ln 2.
const LOG2_E: Dyadic = constant(false, 0x5_c551d94a_e0bf85de, 0);
const TWICE_LOG2_E: Dyadic = constant(false, 0x5_c551d94a_e0bf85de, 1);

// Coefficients of the table path's series in v², lowest degree first.
const NEAR: [Dyadic; 3] = [
    constant(false, 0x7_b1c2770e_81287c11, -4),
    constant(false, 0x4_9ddb1406_4a5d30bd, -6),
    constant(false, 0x6_98879b87_934f12e0, -9),
];

// Coefficients of the direct path's series in z², lowest degree first.
const DIRECT: [Dyadic; 6] = [
    constant(false, 0x5_1ff4ffeb_20ed1749, -5),
    constant(false, 0x5_e8cd07eb_1827434a, -9),
    constant(false, 0x4_0e54061b_26dd6dc2, -12),
    constant(false, 0x6_1008a696_27c92fb9, -16),
    constant(false, 0x4_c41e6ced_287a2468, -19),
    constant(false, 0x7_dadd4ea3_c3fee620, -23),
];

// log2(c) rounded to 40 significant bits, for c = 65/64, 67/64, ..., 127/64.
const LEADING: [Dyadic; 32] = [
    constant(false, 0x5_b9e5a170_b8000000, -6),
    constant(false, 0x4_3ace27e8_a8000000, -4),
    constant(false, 0x6_f210902b_68000000, -4),
    constant(false, 0x4_caba789e_28000000, -3),
    constant(false, 0x6_130af40b_c0000000, -3),
    constant(false, 0x7_527b930c_98000000, -3),
    constant(false, 0x4_44c1f6b4_c0000000, -2),
    constant(false, 0x4_dc4933a9_30000000, -2),
    constant(false, 0x5_70068e7e_f8000000, -2),
    constant(false, 0x6_002958c5_88000000, -2),
    constant(false, 0x6_8cdd829f_d8000000, -2),
    constant(false, 0x7_164beb4a_58000000, -2),
    constant(false, 0x7_9c9aa879_d8000000, -2),
    constant(false, 0x4_0ff6a2e5_e8000000, -1),
    constant(false, 0x4_50327ea8_78000000, -1),
    constant(false, 0x4_8f107509_c8000000, -1),
    constant(false, 0x4_cc9f1aad_28000000, -1),
    constant(false, 0x5_08ec1fa6_18000000, -1),
    constant(false, 0x5_440461c2_28000000, -1),
    constant(false, 0x5_7df3fd07_80000000, -1),
    constant(false, 0x5_b6c65a9d_88000000, -1),
    constant(false, 0x5_ee863e4d_40000000, -1),
    constant(false, 0x6_253dd2c1_b8000000, -1),
    constant(false, 0x6_5af6b4ab_30000000, -1),
    constant(false, 0x6_8fb9fce3_88000000, -1),
    constant(false, 0x6_c39049af_30000000, -1),
    constant(false, 0x6_f681c731_a0000000, -1),
    constant(false, 0x7_2896372a_50000000, -1),
    constant(false, 0x7_59d4f80c_b8000000, -1),
    constant(false, 0x7_8a450b83_80000000, -1),
    constant(false, 0x7_b9ed1c6c_e8000000, -1),
    constant(false, 0x7_e8d3845d_f0000000, -1),
];

// log2(c) less its LEADING entry, for the same c.
const TRAILING: [Dyadic; 32] = [
    constant(true, 0x6_eb3ac8ec_0ef73f7b, -47),
    constant(true, 0x6_54c308b4_54666de9, -50),
    constant(false, 0x5_dd31d962_d3728cbd, -45),
    constant(false, 0x7_0d0fa8f9_603ad3a6, -44),
    constant(false, 0x7_65fba449_1dcec753, -46),
    constant(true, 0x6_90370b4a_9afdc5fb, -45),
    constant(false, 0x5_bae584b8_2d3cad27, -43),
    constant(false, 0x6_f66cc899_b64b03f7, -43),
    constant(true, 0x4_bc302ffa_76fafcba, -43),
    constant(true, 0x7_579aa293_ec16410a, -45),
    constant(false, 0x5_09d7c40d_7979ec5b, -48),
    constant(true, 0x4_a981811a_b5110ccf, -44),
    constant(true, 0x5_96f9d730_f685c776, -43),
    constant(true, 0x6_80cc6bcb_9bfa9853, -43),
    constant(false, 0x5_439e15a5_2a31604a, -43),
    constant(false, 0x7_c8080ecc_61a98814, -43),
    constant(true, 0x6_b26f28db_f40b7bc0, -44),
    constant(false, 0x5_54b383b0_e8a55627, -42),
    constant(false, 0x4_7c6ef4a4_9bc59135, -42),
    constant(false, 0x4_d75c658d_602e66b0, -42),
    constant(true, 0x6_b626820f_81ca95da, -43),
    constant(false, 0x5_c813d56e_fe4338fe, -44),
    constant(false, 0x7_c5a03751_63ec8d56, -42),
    constant(true, 0x5_050809db_75675c90, -42),
    constant(true, 0x7_e12f8672_e55de96c, -43),
    constant(false, 0x4_35ebd376_a70d849b, -42),
    constant(true, 0x6_492ba487_dfb264b3, -45),
    constant(true, 0x6_74e5008e_379faa7c, -42),
    constant(false, 0x5_077f1f5f_0cc82aab, -42),
    constant(false, 0x5_007eeaa9_9f8ef14d, -45),
    constant(false, 0x4_a83eb6e0_f93f7a44, -42),
    constant(false, 0x4_66c52517_3dae9cf5, -44),
];

const TWO: Dyadic = Dyadic::new(false, 2, 0);

// Returns L for log2(x). x is positive, finite and not 1.
pub(super) fn log2(x: Dyadic) -> Dyadic {
    let seven_eighths = Dyadic::new(false, 7, -3);
    let nine_eighths = Dyadic::new(false, 9, -3);
    if x.exceeds(seven_eighths) && nine_eighths.exceeds(x) {
        direct((x - Dyadic::ONE).exact(), truncate67(x + Dyadic::ONE))
    } else {
        table(x)
    }
}

// Returns L for log2(1 + x). x is nonzero and finite, with x > −1.
pub(super) fn log2p1(x: Dyadic) -> Dyadic {
    if x.exponent < -3 {
        direct(x, truncate67(x + TWO))
    } else {
        table(truncate67(x + Dyadic::ONE))
    }
}

// Evaluates the direct series from the numerator and denominator of (a − 1)/(a + 1).
fn direct(numerator: Dyadic, denominator: Dyadic) -> Dyadic {
    let z = truncate67(truncate67(TWICE_LOG2_E * numerator) / denominator);
    let q = nearest64(z * truncate64(z));
    let q2 = truncate67(q * q);
    let series = nearest64(split(&DIRECT, q, q2));
    // Keep the product's sticky bit until the sum is truncated.
    truncate67(z + series * z)
}

// Returns L for log2(a). a is positive.
fn table(a: Dyadic) -> Dyadic {
    let exponent = a.exponent;
    let m = a.scaled(-exponent);
    // m is in [1, 2). Intervals are 1/32 wide with midpoints c.
    let index = m.floor(5) as usize - 32;
    let c = Dyadic::new(false, 65 + 2 * index as u128, -6);
    // The midpoint difference fits in 60 significant bits.
    let v = nearest64((m - c).exact().scaled(1) / nearest64(m + c));
    let lead = truncate67(v * LOG2_E);
    let s = truncate67(v * v);
    let series = nearest64(lead + truncate67(truncate67(horner(&NEAR, s) * s) * v));
    let low = truncate67(TRAILING[index] + series);
    // The exponent and the leading table part sum exactly in at most 60 bits.
    let high = (integer(exponent) + LEADING[index]).exact();
    truncate67(high + low)
}

fn integer(value: i32) -> Dyadic {
    Dyadic::new(value < 0, u128::from(value.unsigned_abs()), 0)
}
