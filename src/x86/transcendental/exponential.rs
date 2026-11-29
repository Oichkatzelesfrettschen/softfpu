// F2XM1 direct and table kernels (doc/transcendentals.md#exponential-minus-one).

use super::dyadic::{Dyadic, Jammed, constant, nearest64, truncate67};
use super::polynomial::horner;

const LN2: Dyadic = constant(false, 0x5_8b90bfbe_8e7bcd5e, -1);

// Even and odd coefficients of the table correction to the linear term.
const NEAR_EVEN: [Dyadic; 3] = [
    constant(false, 0x4_00000000_00000000, -1),
    constant(false, 0x5_55555555_397fffd4, -5),
    constant(false, 0x5_b05c3dd3_901cea50, -10),
];
const NEAR_ODD: [Dyadic; 3] = [
    constant(false, 0x5_55555555_5555584f, -3),
    constant(false, 0x4_44444444_250ced0c, -7),
    constant(false, 0x6_80698893_8f4f2318, -13),
];

// Even and odd coefficients of the direct correction to the quadratic and linear terms.
const EVEN: [Dyadic; 5] = [
    constant(false, 0x5_55555555_5555558b, -5),
    constant(false, 0x5_b05b05b0_5afd42f4, -10),
    constant(false, 0x6_80680681_5d1b6d8a, -16),
    constant(false, 0x4_9f93e0ef_41d6086b, -22),
    constant(false, 0x4_7c5b695d_0d1289a8, -29),
];
const ODD: [Dyadic; 5] = [
    constant(false, 0x5_55555555_5555558e, -3),
    constant(false, 0x4_44444444_443db621, -7),
    constant(false, 0x6_80680681_63b44194, -13),
    constant(false, 0x5_c778d8e0_384c73ab, -19),
    constant(false, 0x6_ba8b65b4_0f9c0ce8, -26),
];

// 2^c − 1 for c = 66/128, 70/128, ..., 126/128, then c = 33/128, 35/128,
// ..., 63/128.
const POSITIVE: [Dyadic; 32] = [
    constant(false, 0x6_dfb23c65_1a2ef221, -2),
    constant(false, 0x7_5feb5642_67c8bf6f, -2),
    constant(false, 0x7_e2f336cf_4e62105d, -2),
    constant(false, 0x4_346ccda2_49764072, -1),
    constant(false, 0x4_78d74c8a_bb9b15cc, -1),
    constant(false, 0x4_bec14fef_2727c5cf, -1),
    constant(false, 0x5_06333dae_f2b2594d, -1),
    constant(false, 0x5_4f35aabc_fedfa1f6, -1),
    constant(false, 0x5_99d15c27_8afd7b60, -1),
    constant(false, 0x5_e60f4825_e0e9123e, -1),
    constant(false, 0x6_33f8972b_e8a5a511, -1),
    constant(false, 0x6_8396a503_c4bdc688, -1),
    constant(false, 0x6_d4f301ed_9942b846, -1),
    constant(false, 0x7_281773c5_9ffb139f, -1),
    constant(false, 0x7_7d0df730_ad13bb90, -1),
    constant(false, 0x7_d3e0c0cf_486c1748, -1),
    constant(false, 0x6_42e1f899_b0626a74, -3),
    constant(false, 0x6_ad8abf25_3fe1928c, -3),
    constant(false, 0x7_195cda0b_b0cb0b54, -3),
    constant(false, 0x7_865b8627_51c90800, -3),
    constant(false, 0x7_f48a0959_0037417f, -3),
    constant(false, 0x4_31f5d950_a896dc70, -2),
    constant(false, 0x4_6a41ed1d_00577251, -2),
    constant(false, 0x4_a32af0d7_d3de672e, -2),
    constant(false, 0x4_dcb299fd_dd0d63b3, -2),
    constant(false, 0x5_16daa2cf_6641c113, -2),
    constant(false, 0x5_51a4ca5d_920ec52f, -2),
    constant(false, 0x5_8d12d497_c7fd252c, -2),
    constant(false, 0x5_c9268a59_46b701c5, -2),
    constant(false, 0x6_05e1b976_dc08b077, -2),
    constant(false, 0x6_434634cc_c31fc770, -2),
    constant(false, 0x6_8155d44c_a973081c, -2),
];

// 2^-c − 1 for the same c in the same order.
const NEGATIVE: [Dyadic; 32] = [
    constant(true, 0x4_cee3bed5_6eedb76c, -2),
    constant(true, 0x5_0c487529_6f5bc8b2, -2),
    constant(true, 0x5_485c64a5_6c12cc8a, -2),
    constant(true, 0x5_8326c4b1_69aca966, -2),
    constant(true, 0x5_bcaea51f_6197f61f, -2),
    constant(true, 0x5_f4faef04_68eb03de, -2),
    constant(true, 0x6_2c12658d_30048af2, -2),
    constant(true, 0x6_61fba6cd_f48059b2, -2),
    constant(true, 0x6_96bd2c8d_fe7a5ffb, -2),
    constant(true, 0x6_ca5d4d0e_c1916d43, -2),
    constant(true, 0x6_fce23bce_b994e239, -2),
    constant(true, 0x7_2e520a48_1a4561a5, -2),
    constant(true, 0x7_5eb2a8ab_6910265f, -2),
    constant(true, 0x7_8e09e696_172efefc, -2),
    constant(true, 0x7_bc5d73c5_321bfb9e, -2),
    constant(true, 0x7_e9b2e0c4_3fcf88c8, -2),
    constant(true, 0x5_3c94402c_0c863f24, -3),
    constant(true, 0x5_8661eccf_4ca790d2, -3),
    constant(true, 0x5_cf6413b5_d2cca73f, -3),
    constant(true, 0x6_179ce61c_dcdce7db, -3),
    constant(true, 0x6_5f0e8f35_f84645cf, -3),
    constant(true, 0x6_a5bb3437_adf1164b, -3),
    constant(true, 0x6_eba4f46e_003a775a, -3),
    constant(true, 0x7_30cde94a_bb7410d5, -3),
    constant(true, 0x7_75382675_996699ad, -3),
    constant(true, 0x7_b8e5b9dc_385331ad, -3),
    constant(true, 0x7_fbd8abc1_e5ee49f2, -3),
    constant(true, 0x4_1f097f67_9f66c1db, -2),
    constant(true, 0x4_3fcb5810_d1604f33, -2),
    constant(true, 0x4_6032dbad_3f462152, -2),
    constant(true, 0x4_80410357_35be183c, -2),
    constant(true, 0x4_9ff6c57a_12a08945, -2),
];

// Returns the leading bits and sticky bit of x × ln(2) for |x| < 2^-68.
pub(super) fn tiny(x: Dyadic) -> Jammed {
    x * LN2
}

// Returns 2^x − 1 for 2^-68 ≤ |x| < 1.
pub(super) fn evaluate(x: Dyadic) -> Jammed {
    if x.exponent < -2 { direct(x) } else { table(x) }
}

// Evaluates the direct series. Both roundings use the same product x × ln(2).
fn direct(x: Dyadic) -> Jammed {
    let product = x * LN2;
    let (s, rounded) = (truncate67(product), nearest64(product));
    let q = truncate67(s * rounded);
    let even = truncate67(nearest64(horner(&EVEN, q) * q) * q);
    let odd = truncate67(nearest64(horner(&ODD, q) * q) * s);
    let tail = nearest64(q.scaled(-1) + nearest64(even + odd));
    s + tail
}

// Returns 2^x − 1 for 1/4 ≤ |x| < 1.
fn table(x: Dyadic) -> Jammed {
    let a = x.magnitude();
    // The interval width doubles at |x| = 1/2.
    let (index, numerator) = if a.exponent < -1 {
        let interval = a.floor(6) - 16;
        (16 + interval as usize, 33 + 2 * interval)
    } else {
        let interval = a.floor(5) - 16;
        (interval as usize, 66 + 4 * interval)
    };
    let c = Dyadic::new(x.negative, u128::from(numerator), -7);
    let base = if x.negative {
        NEGATIVE[index]
    } else {
        POSITIVE[index]
    };
    // Subtract the signed midpoint. The difference fits in 58 significant bits.
    let d = (x - c).exact();
    let scale = nearest64(Dyadic::ONE + base);
    let s = nearest64(d * LN2);
    let q = truncate67(s * s);
    let even = nearest64(s + truncate67(horner(&NEAR_EVEN, q) * q));
    let e = nearest64(even + truncate67(truncate67(horner(&NEAR_ODD, q) * q) * s));
    base + truncate67(scale * e)
}
