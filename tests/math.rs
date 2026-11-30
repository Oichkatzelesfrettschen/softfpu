use softfpu::math;
use softfpu::x86::X86;
use softfpu::{Double, Rounding, Single, Tininess, Unrounded};

macro_rules! check_math {
    ($test:ident, $format:ident, $native:ty) => {
        #[test]
        fn $test() {
            let encode = |value: $native| $format(value.to_bits());
            let one = encode(1.0);
            let ten = encode(10.0);
            let min_normal = encode(<$native>::MIN_POSITIVE);
            let max = encode(<$native>::MAX);
            let signalling = $format(<$native>::INFINITY.to_bits() | 1);
            let zero = encode(0.0);
            let minus_zero = encode(-0.0);
            let nearest =
                |v: Unrounded<$format>| v.round(Rounding::Nearest, Tininess::AfterRounding);

            for (a, b) in [
                (one, ten),
                (minus_zero, zero),
                (signalling, one),
                (max, max),
                (min_normal, ten),
                ($format(1), ten),
                (one, zero),
            ] {
                assert_eq!(
                    math::add(a, b),
                    a.add::<X86>(b, Rounding::Nearest).settle(nearest)
                );
                assert_eq!(
                    math::subtract(a, b),
                    a.subtract::<X86>(b, Rounding::Nearest).settle(nearest)
                );
                assert_eq!(math::multiply(a, b), a.multiply::<X86>(b).settle(nearest));
                assert_eq!(math::divide(a, b), a.divide::<X86>(b).settle(nearest));
                assert_eq!(math::sqrt(a), a.sqrt::<X86>().settle(nearest));
            }
        }
    };
}

check_math!(single_arithmetic, Single, f32);
check_math!(double_arithmetic, Double, f64);
