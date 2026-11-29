// Polynomial evaluation for the x87 kernels (doc/transcendentals.md#polynomial-evaluation).

use super::dyadic::{Dyadic, Jammed, nearest64, truncate67};

// Evaluates the coefficients from highest to lowest degree. Each Horner
// step truncates the product to 67 bits and rounds the sum to nearest at 64 bits.
pub(super) fn horner<'a, I>(coefficients: I, q: Dyadic) -> Dyadic
where
    I: IntoIterator<Item = &'a Dyadic>,
    I::IntoIter: DoubleEndedIterator,
{
    let mut descending = coefficients.into_iter().rev();
    let highest = *descending.next().expect("a polynomial has a coefficient");
    descending.fold(highest, |p, &c| nearest64(truncate67(p * q) + c))
}

// Evaluates the even and odd coefficient chains in q2. The caller rounds
// the sum of their two truncated products.
pub(super) fn split(coefficients: &[Dyadic], q: Dyadic, q2: Dyadic) -> Jammed {
    let even = horner(coefficients.iter().step_by(2), q2);
    let odd = horner(coefficients.iter().skip(1).step_by(2), q2);
    truncate67(even * q) + truncate67(odd * q2)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Returns integer × 2^exponent.
    fn d(integer: u128, exponent: i32) -> Dyadic {
        Dyadic::new(false, integer, exponent)
    }

    #[test]
    fn a_horner_step_truncates_its_product_and_rounds_its_sum() {
        let coefficients = [
            d(0x7_5ab3_4a68_6038_f93f, -66),
            d(0x5_4a30_78a2_3c2a_31ef, -68),
        ];
        let q = d(0x6_9d1f_33f5_ee37_deaf, -70);
        assert_eq!(horner(&coefficients, q), d(0xefb5_f240_9c8a_21bf, -63));
    }
}
