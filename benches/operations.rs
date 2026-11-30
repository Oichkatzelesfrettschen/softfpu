// Times the x86 layer's operations. Each case runs in its own loop over
// generated operands and prints the best of 7 passes in nanoseconds per
// operation, with a checksum of the results. Throughput cases run independent
// operations; latency cases feed each result into the next operation.
//
//   cargo bench [FILTER]    runs the cases whose names contain FILTER

use std::hint::black_box;
use std::time::Instant;

use softfpu::x86::{self, Double, Extended, Precision, Real, Rounding, Single, transcendental};

const N: usize = 1 << 20;
// Transcendental cases take far longer per operation.
const SLOW: usize = 1 << 16;
const PASSES: usize = 7;
const NEAREST: Rounding = Rounding::Nearest;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    // A value within 30 binades of 1 with a random significand and sign.
    fn double(&mut self) -> Double {
        let exponent = 1023 + self.next() % 61 - 30;
        Double(self.next() & 1 << 63 | exponent << 52 | self.next() >> 12)
    }

    fn extended(&mut self) -> Extended {
        let exponent = (16383 + self.next() % 61 - 30) as u16;
        let sign = (self.next() >> 63) as u16;
        Extended {
            sign_exponent: sign << 15 | exponent,
            significand: self.next() | 1 << 63,
        }
    }
}

fn doubles(seed: u64, count: usize) -> Vec<Double> {
    let mut rng = Rng(seed);
    (0..count).map(|_| rng.double()).collect()
}

fn extendeds(seed: u64, count: usize) -> Vec<Extended> {
    let mut rng = Rng(seed);
    (0..count).map(|_| rng.extended()).collect()
}

fn bits(x: Extended) -> u64 {
    x.significand ^ u64::from(x.sign_exponent)
}

fn magnitude(x: Double) -> Double {
    Double(x.0 & !(1 << 63))
}

fn positive(x: Extended) -> Extended {
    Extended {
        sign_exponent: x.sign_exponent & 0x7FFF,
        ..x
    }
}

// Applies `f` to each pair and combines the results.
fn pairs<T: Copy>(a: &[T], b: &[T], f: impl Fn(T, T) -> u64) -> u64 {
    let (a, b) = (black_box(a), black_box(b));
    a.iter().zip(b).fold(0, |sum, (&x, &y)| sum ^ f(x, y))
}

fn round32(u: x86::Unrounded<Single>) -> x86::Rounded<Single> {
    <Single as Real>::round(u, NEAREST)
}

fn round64(u: x86::Unrounded<Double>) -> x86::Rounded<Double> {
    <Double as Real>::round(u, NEAREST)
}

fn round80(u: x86::Unrounded<Extended>) -> x86::Rounded<Extended> {
    x86::extended::round(u, NEAREST, Precision::Extended)
}

// Factors in [1, 2) times a power of two that keeps their running product
// within [1, 2), so a chain of multiplications neither overflows nor
// underflows.
fn factors(seed: u64, count: usize) -> Vec<f64> {
    let mut rng = Rng(seed);
    let mut log = 0.0_f64;
    (0..count)
        .map(|_| {
            let significand = 1.0 + (rng.next() >> 11) as f64 / (1u64 << 53) as f64;
            let shift = -(log + significand.log2()).floor();
            log += significand.log2() + shift;
            significand * shift.exp2()
        })
        .collect()
}

struct Bench {
    filter: Option<String>,
}

impl Bench {
    fn case(&self, name: &str, count: usize, mut pass: impl FnMut() -> u64) {
        if self
            .filter
            .as_ref()
            .is_some_and(|f| !name.contains(f.as_str()))
        {
            return;
        }
        let mut best = f64::MAX;
        let mut checksum = 0;
        for _ in 0..PASSES {
            let start = Instant::now();
            checksum = black_box(pass());
            best = best.min(start.elapsed().as_secs_f64() * 1e9 / count as f64);
        }
        println!("{name:28} {best:7.2} ns/op  {checksum:016x}");
    }
}

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with("--"));
    let bench = Bench { filter };

    let (da, db) = (doubles(1, N), doubles(2, N));
    let (sa, sb): (Vec<Single>, Vec<Single>) = (
        da.iter()
            .map(|&d| x86::double::to_single(d).settle(round32).value)
            .collect(),
        db.iter()
            .map(|&d| x86::double::to_single(d).settle(round32).value)
            .collect(),
    );
    let (xa, xb) = (extendeds(3, N), extendeds(4, N));

    // Arithmetic on random operands.
    bench.case("f32 add", N, || {
        pairs(&sa, &sb, |a, b| {
            u64::from(<Single as Real>::add(a, b, NEAREST).settle(round32).value.0)
        })
    });
    bench.case("f32 multiply", N, || {
        pairs(&sa, &sb, |a, b| {
            u64::from(<Single as Real>::multiply(a, b).settle(round32).value.0)
        })
    });
    bench.case("f32 divide", N, || {
        pairs(&sa, &sb, |a, b| {
            u64::from(<Single as Real>::divide(a, b).settle(round32).value.0)
        })
    });
    bench.case("f32 square root", N, || {
        pairs(&sa, &sb, |a, _| {
            let a = Single(a.0 & !(1 << 31));
            u64::from(<Single as Real>::sqrt(a).settle(round32).value.0)
        })
    });
    bench.case("f64 add", N, || {
        pairs(&da, &db, |a, b| {
            <Double as Real>::add(a, b, NEAREST).settle(round64).value.0
        })
    });
    let multiply64 = |a, b| <Double as Real>::multiply(a, b).settle(round64).value.0;
    bench.case("f64 multiply", N, || pairs(&da, &db, multiply64));
    let mut rng = Rng(7);
    let mixed_zeros: Vec<Double> = db
        .iter()
        .map(|&b| if rng.next() & 1 == 0 { Double(0) } else { b })
        .collect();
    bench.case("f64 multiply, mixed zeros", N, || {
        pairs(&da, &mixed_zeros, multiply64)
    });
    bench.case("f64 divide", N, || {
        pairs(&da, &db, |a, b| {
            <Double as Real>::divide(a, b).settle(round64).value.0
        })
    });
    bench.case("f64 square root", N, || {
        pairs(&da, &db, |a, _| {
            <Double as Real>::sqrt(magnitude(a)).settle(round64).value.0
        })
    });
    bench.case("80-bit add", N, || {
        pairs(&xa, &xb, |a, b| {
            bits(x86::extended::add(a, b, NEAREST).settle(round80).value)
        })
    });
    bench.case("80-bit multiply", N, || {
        pairs(&xa, &xb, |a, b| {
            bits(x86::extended::multiply(a, b).settle(round80).value)
        })
    });
    bench.case("80-bit divide", N, || {
        pairs(&xa, &xb, |a, b| {
            bits(x86::extended::divide(a, b).settle(round80).value)
        })
    });
    bench.case("80-bit square root", N, || {
        pairs(&xa, &xb, |a, _| {
            bits(x86::extended::sqrt(positive(a)).settle(round80).value)
        })
    });

    // Addition on operands that select other paths.
    let (ordered_a, ordered_b): (Vec<Double>, Vec<Double>) = da
        .iter()
        .zip(&db)
        .map(|(&a, &b)| {
            let (a, b) = (magnitude(a), magnitude(b));
            if a.0 >= b.0 { (a, b) } else { (b, a) }
        })
        .unzip();
    bench.case("f64 add, ordered", N, || {
        pairs(&ordered_a, &ordered_b, |a, b| {
            <Double as Real>::add(a, b, NEAREST).settle(round64).value.0
        })
    });
    let denormals: Vec<Double> = db
        .iter()
        .map(|&d| Double(d.0 & ((1 << 63) | ((1 << 52) - 1))))
        .collect();
    bench.case("f64 add, denormal", N, || {
        pairs(&da, &denormals, |a, b| {
            <Double as Real>::add(a, b, NEAREST).settle(round64).value.0
        })
    });
    // Each pair differs in its low bits only, so the difference cancels.
    let near: Vec<Double> = da
        .iter()
        .zip(&db)
        .map(|(&a, &b)| Double(a.0 ^ (b.0 & 0xFFFF)))
        .collect();
    bench.case("f64 add, cancelling", N, || {
        pairs(&da, &near, |a, b| {
            <Double as Real>::subtract(a, b, NEAREST)
                .settle(round64)
                .value
                .0
        })
    });
    let near: Vec<Extended> = xa
        .iter()
        .zip(&xb)
        .map(|(&a, &b)| Extended {
            significand: a.significand ^ (b.significand & 0xFFFF),
            ..a
        })
        .collect();
    bench.case("80-bit add, cancelling", N, || {
        pairs(&xa, &near, |a, b| {
            bits(x86::extended::subtract(a, b, NEAREST).settle(round80).value)
        })
    });
    bench.case("80-bit add, 53-bit precision", N, || {
        pairs(&xa, &xb, |a, b| {
            let r = x86::extended::add(a, b, NEAREST)
                .settle(|u| x86::extended::round(u, NEAREST, Precision::Double));
            bits(r.value)
        })
    });

    // Chains: each result is an operand of the next operation.
    bench.case("f64 add, latency", N, || {
        let mut sum = Double(0);
        for &a in black_box(&da) {
            sum = <Double as Real>::add(sum, a, NEAREST).settle(round64).value;
        }
        sum.0
    });
    bench.case("80-bit add, latency", N, || {
        let mut sum = Extended::zero(false);
        for &a in black_box(&xa) {
            sum = x86::extended::add(sum, a, NEAREST).settle(round80).value;
        }
        bits(sum)
    });
    let doubled: Vec<Double> = factors(5, N)
        .into_iter()
        .map(|f| Double(f.to_bits()))
        .collect();
    bench.case("f64 multiply, latency", N, || {
        let mut product = Double(1.0_f64.to_bits());
        for &f in black_box(&doubled) {
            product = <Double as Real>::multiply(product, f).settle(round64).value;
        }
        product.0
    });
    let extended: Vec<Extended> = doubled
        .iter()
        .map(|&d| x86::extended::from_double(d).0)
        .collect();
    bench.case("80-bit multiply, latency", N, || {
        let mut product = Extended::from_i64(1);
        for &f in black_box(&extended) {
            product = x86::extended::multiply(product, f).settle(round80).value;
        }
        bits(product)
    });

    // Conversions.
    let integers: Vec<i64> = {
        let mut rng = Rng(6);
        (0..N)
            .map(|_| (rng.next() as i64) >> (rng.next() % 64))
            .collect()
    };
    bench.case("f64 to i32", N, || {
        pairs(&da, &da, |a, _| {
            u64::from(<Double as Real>::to_i32(a, NEAREST).value as u32)
        })
    });
    bench.case("f64 to i64", N, || {
        pairs(&da, &da, |a, _| {
            <Double as Real>::to_i64(a, NEAREST).value as u64
        })
    });
    bench.case("i64 to f64", N, || {
        pairs(&integers, &integers, |i, _| {
            <Double as Real>::from_i64(i).settle(round64).value.0
        })
    });
    bench.case("f32 to f64", N, || {
        pairs(&sa, &sa, |a, _| x86::double::from_single(a).0.0)
    });
    bench.case("f64 to f32", N, || {
        pairs(&da, &da, |a, _| {
            u64::from(x86::double::to_single(a).settle(round32).value.0)
        })
    });
    bench.case("80-bit to f64", N, || {
        pairs(&xa, &xa, |a, _| {
            x86::extended::to_double(a).settle(round64).value.0
        })
    });
    bench.case("f64 to 80-bit", N, || {
        pairs(&da, &da, |a, _| bits(x86::extended::from_double(a).0))
    });

    // Transcendentals. The arguments lie inside each function's usual domain.
    let round = |u| transcendental::round(u, NEAREST);
    let angles: Vec<Extended> = xa[..SLOW].to_vec();
    let small: Vec<Extended> = xa[..SLOW]
        .iter()
        .map(|&x| Extended {
            sign_exponent: x.sign_exponent & 0x8000 | 16382,
            ..x
        })
        .collect();
    let positives: Vec<Extended> = xa[..SLOW].iter().map(|&x| positive(x)).collect();
    let others = &xb[..SLOW];
    bench.case("sin", SLOW, || {
        pairs(&angles, &angles, |x, _| {
            transcendental::sin(x).map_or(0, |r| bits(r.settle(round).value))
        })
    });
    bench.case("cos", SLOW, || {
        pairs(&angles, &angles, |x, _| {
            transcendental::cos(x).map_or(0, |r| bits(r.settle(round).value))
        })
    });
    bench.case("tan", SLOW, || {
        pairs(&angles, &angles, |x, _| {
            transcendental::tan(x).map_or(0, |r| bits(r.settle(round).value))
        })
    });
    bench.case("atan2", SLOW, || {
        pairs(&angles, others, |y, x| {
            bits(transcendental::atan2(y, x).settle(round).value)
        })
    });
    bench.case("exp2m1", SLOW, || {
        pairs(&small, &small, |x, _| {
            bits(transcendental::exp2m1(x).settle(round).value)
        })
    });
    bench.case("y_log2", SLOW, || {
        pairs(&positives, others, |x, y| {
            bits(transcendental::y_log2(x, y).settle(round).value)
        })
    });
}
