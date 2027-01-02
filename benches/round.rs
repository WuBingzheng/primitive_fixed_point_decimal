//! Rounding benchmarks for 32/64/128-bit integer types.
//!
//! Compare `ConstScaleFpdec::round` and `OobScaleFpdec::round_diff` across:
//! - i32/u32
//! - i64/u64
//! - i128/u128
//!
//! Run all benchmarks:
//!     cargo bench --bench round
//!
//! Run only one group, e.g. i64:
//!     cargo bench --bench round -- i64

use criterion::measurement::WallTime;
use criterion::{criterion_group, criterion_main, BenchmarkGroup, Criterion};
use primitive_fixed_point_decimal::{ConstScaleFpdec, FpdecInner, OobScaleFpdec};
use std::hint::black_box;
use std::time::Duration;

fn bench_const_round<I, const S: i32>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: &str,
    value: ConstScaleFpdec<I, S>,
    target_scale: i32,
) where
    I: FpdecInner,
{
    group.bench_function(id, |bench| {
        bench.iter(|| {
            let (value, target_scale) = black_box((value, target_scale));
            black_box(value.round(target_scale))
        });
    });
}

fn bench_oob_round<I>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: &str,
    value: OobScaleFpdec<I>,
    diff_scale: i32,
) where
    I: FpdecInner,
{
    group.bench_function(id, |bench| {
        bench.iter(|| {
            let (value, diff_scale) = black_box((value, diff_scale));
            black_box(value.round_diff(diff_scale))
        });
    });
}

macro_rules! bench_scenario {
    ($group:expr, $ty:ty, $scale:literal, $target_scale:literal, $value:expr) => {{
        let value = $value;
        let diff_scale = $scale - $target_scale;

        let c = ConstScaleFpdec::<$ty, $scale>::from_mantissa(value);
        bench_const_round::<$ty, $scale>($group, "ConstScaleFpdec", c, $target_scale);

        let o = OobScaleFpdec::<$ty>::from_mantissa(value);
        bench_oob_round($group, "OobScaleFpdec", o, diff_scale);
    }};
}

macro_rules! bench_integer {
    (
        $c:expr,
        $name:literal,
        $ty:ty,
        $scale:literal,
        $target_scale:literal,
        $value:expr
    ) => {{
        let mut group = $c.benchmark_group($name);
        bench_scenario!(&mut group, $ty, $scale, $target_scale, $value);
        group.finish();
    }};
}

fn bench_round(c: &mut Criterion) {
    bench_integer!(c, "round/i32", i32, 6, 2, 123_456_789_i32);
    bench_integer!(c, "round/u32", u32, 6, 2, 123_456_789_u32);

    bench_integer!(c, "round/i64", i64, 12, 3, 123_456_789_987_654_321_i64);
    bench_integer!(c, "round/u64", u64, 12, 3, 123_456_789_987_654_321_u64);

    bench_integer!(
        c,
        "round/i128",
        i128,
        24,
        6,
        123_456_789_901_234_567_890_123_456_i128
    );
    bench_integer!(
        c,
        "round/u128",
        u128,
        24,
        6,
        123_456_789_901_234_567_890_123_456_u128
    );
}

criterion_group! {
    name = round_benches;
    config = Criterion::default()
        .sample_size(50)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(1));
    targets = bench_round
}
criterion_main!(round_benches);
