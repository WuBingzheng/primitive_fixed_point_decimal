//! Division benchmarks for 32/64/128-bit integer types.
//!
//! Compare `ConstScaleFpdec` and `OobScaleFpdec` across:
//! - pure division (no rescaling)
//! - rescaling with small operands
//! - rescaling with large operands
//! - scaling up (dividing after multiplying by a power of ten)
//!
//! `OobScaleFpdec` is benchmarked both with a runtime `diff_scale` and with a
//! constant `diff_scale`.
//!
//! Run all benchmarks:
//!     cargo bench --bench div
//!
//! Run only one group, e.g. i64:
//!     cargo bench --bench div -- i64

use criterion::measurement::WallTime;
use criterion::{criterion_group, criterion_main, BenchmarkGroup, Criterion};
use primitive_fixed_point_decimal::{ConstScaleFpdec, FpdecInner, OobScaleFpdec};
use std::hint::black_box;
use std::time::Duration;

fn bench_const_div<I, const S: i32, const SR: i32>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: &str,
    a: ConstScaleFpdec<I, S>,
    b: ConstScaleFpdec<I, S>,
) where
    I: FpdecInner,
{
    group.bench_function(id, |bench| {
        bench.iter(|| {
            let (a, b) = black_box((a, b));
            black_box(a.checked_div::<I, S, SR>(b))
        });
    });
}

fn bench_oob_div<I>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: &str,
    a: OobScaleFpdec<I>,
    b: OobScaleFpdec<I>,
    diff_scale: i32,
) where
    I: FpdecInner,
{
    group.bench_function(id, |bench| {
        bench.iter(|| {
            let (a, b, diff_scale) = black_box((a, b, diff_scale));
            black_box(a.checked_div(b, diff_scale))
        });
    });
}

fn bench_oob_div_const<I, const DIFF_SCALE: i32>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: &str,
    a: OobScaleFpdec<I>,
    b: OobScaleFpdec<I>,
) where
    I: FpdecInner,
{
    group.bench_function(id, |bench| {
        bench.iter(|| {
            let (a, b) = black_box((a, b));
            black_box(a.checked_div(b, DIFF_SCALE))
        });
    });
}

macro_rules! bench_scenario {
    ($group:expr, $ty:ty, $scale:literal, $result_scale:literal, $a:expr, $b:expr, $label:literal) => {{
        let a = $a;
        let b = $b;
        const DIFF_SCALE: i32 = -($result_scale);

        let ca = ConstScaleFpdec::<$ty, $scale>::from_mantissa(a);
        let cb = ConstScaleFpdec::<$ty, $scale>::from_mantissa(b);
        assert!(ca.checked_div::<$ty, $scale, $result_scale>(cb).is_some());
        bench_const_div::<$ty, $scale, $result_scale>(
            $group,
            concat!("ConstScaleFpdec/", $label),
            ca,
            cb,
        );

        let oa = OobScaleFpdec::<$ty>::from_mantissa(a);
        let ob = OobScaleFpdec::<$ty>::from_mantissa(b);
        assert!(oa.checked_div(ob, DIFF_SCALE).is_some());
        bench_oob_div(
            $group,
            concat!("OobScaleFpdec/", $label),
            oa,
            ob,
            DIFF_SCALE,
        );
        bench_oob_div_const::<$ty, DIFF_SCALE>(
            $group,
            concat!("OobScaleFpdec_const_diff/", $label),
            oa,
            ob,
        );
    }};
}

macro_rules! bench_integer {
    (
        $c:expr,
        $name:literal,
        $ty:ty,
        pure: ($pure_s:literal, $pure_sr:literal, $pure_a:expr, $pure_b:expr),
        rescale: ($rescale_s:literal, $rescale_sr:literal, $rescale_a:expr, $rescale_b:expr),
        rescale_big: ($big_s:literal, $big_sr:literal, $big_a:expr, $big_b:expr),
        scale_up: ($up_s:literal, $up_sr:literal, $up_a:expr, $up_b:expr)
    ) => {{
        let mut group = $c.benchmark_group($name);
        bench_scenario!(&mut group, $ty, $pure_s, $pure_sr, $pure_a, $pure_b, "pure");
        bench_scenario!(
            &mut group,
            $ty,
            $rescale_s,
            $rescale_sr,
            $rescale_a,
            $rescale_b,
            "rescale"
        );
        bench_scenario!(
            &mut group,
            $ty,
            $big_s,
            $big_sr,
            $big_a,
            $big_b,
            "rescale_big"
        );
        bench_scenario!(&mut group, $ty, $up_s, $up_sr, $up_a, $up_b, "scale_up");
        group.finish();
    }};
}

fn bench_div(c: &mut Criterion) {
    bench_integer!(
        c,
        "div/i32",
        i32,
        pure: (2, 0, -123_456, 5_678),
        rescale: (6, -2, -12_345_678, 3_456),
        rescale_big: (6, -2, -2_100_000_000, 21_500_000),
        scale_up: (2, 6, -1_234, 5_678)
    );
    bench_integer!(
        c,
        "div/u32",
        u32,
        pure: (2, 0, 123_456, 5_678),
        rescale: (6, -2, 12_345_678, 3_456),
        rescale_big: (6, -2, 4_000_000_000, 43_000_000),
        scale_up: (2, 6, 1_234, 5_678)
    );

    bench_integer!(
        c,
        "div/i64",
        i64,
        pure: (6, 0, -123_456_789, 234_567),
        rescale: (6, -2, -123_456_789_000, 234_567_891),
        rescale_big: (
            6,
            -2,
            -9_000_000_000_000_000_000,
            95_000_000_000_000_000
        ),
        scale_up: (6, 14, -12_345_678, 2_345_678)
    );
    bench_integer!(
        c,
        "div/u64",
        u64,
        pure: (6, 0, 123_456_789, 234_567),
        rescale: (6, -2, 123_456_789_000, 234_567_891),
        rescale_big: (
            6,
            -2,
            18_000_000_000_000_000_000,
            200_000_000_000_000_000
        ),
        scale_up: (6, 14, 12_345_678, 2_345_678)
    );

    bench_integer!(
        c,
        "div/i128",
        i128,
        pure: (12, 0, -123_456_789_012_345, 34_567_890_123_456),
        rescale: (
            12,
            -6,
            -123_456_789_012_345_678_901_234,
            123_456_789_012_345
        ),
        rescale_big: (12, -37, -10_i128.pow(38), 20),
        scale_up: (12, 30, -12_345_678_901_234, 34_567_890_123)
    );
    bench_integer!(
        c,
        "div/u128",
        u128,
        pure: (12, 0, 123_456_789_012_345, 34_567_890_123_456),
        rescale: (
            12,
            -6,
            123_456_789_012_345_678_901_234,
            123_456_789_012_345
        ),
        rescale_big: (12, -37, 2 * 10_u128.pow(38), 40),
        scale_up: (12, 30, 12_345_678_901_234, 34_567_890_123)
    );
}

criterion_group! {
    name = div_benches;
    config = Criterion::default()
        .sample_size(50)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(1));
    targets = bench_div
}
criterion_main!(div_benches);
