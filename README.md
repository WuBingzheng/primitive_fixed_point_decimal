Primitive fixed-point decimal types.

*Fixed-point*: The scale is bound to type. All instances under one
type have the same fraction precision and won't change in their whole lifetime.

*Decimal*: It represents decimal fractions accurately by scaling
integers in base-10. So there is no round-off error like 0.1 + 0.2 != 0.3.

Therefore, it is especially suitable for financial use cases, along with
many others.


# Features

Important:

- The `+` and `-` operations only perform between same types in same scale.
  There is no implicitly type or scale conversion. This makes sense, for we
  do not want to add `Balance` type by `Price` type.

- The `*` and `/` operations accept operand with different types and scales,
  and allow the result's scale specified. Certainly we need to multiply
  between `Balance` type and `Price` type.

- Supports 2 ways to specify the scale: *const* and *out-of-band*. See
  the [Specify Scale](#specify-scale) section for details.

- Supports all primitive integers as the underlying types: short, long,
  signed and unsigned.

- Compact memory and high performance. See the
  [benchmark](https://wubingzheng.github.io/en/Decimal-Crates-Comparison.html)
  for details.

Less important, yet might also be what you need:

- Supports scale larger than the significant digits of the underlying integer
  type. For example `ConstScaleFpdec<i8, 4>` represents numbers in range
  [-0.0128, 0.0127].

- Supports negative scale. For example `ConstScaleFpdec<i8, -2>` represents
  numbers in range [-12800, 12700] with step 100.

- Supports serde traits integration (`Serialize`/`Deserialize`) by optional
  `serde` feature flag.

- Supports bytemuck traits integration (`Zeroable`/`Pod`/`TransparentWrapper`)
  by optional `bytemuck` feature flag. Note that byte casts use the native
  endianness, so they are not a portable serialization format.

- `no-std` and `no-alloc`.


# Usage

Here we take `ConstScaleFpdec` as example. The other type `OobScaleFpdec`
is similar. See the [Specify Scale](#specify-scale) section for details.

There are several ways to construct the decimal:

```rust
use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};

// We choose `i64` as the underlying integer, and keep `4` precision.
type Balance = ConstScaleFpdec<i64, 4>;

// From float or integer number.
let _b1 = Balance::try_from(12.34).unwrap();
let _b2 = Balance::try_from(1234).unwrap();

// The macro `fpdec` wraps above 2 TryFrom methods. It panics if fail in convert.
let _b1: Balance = fpdec!(12.34);
let _b2: Balance = fpdec!(1234);

// From string.
use std::str::FromStr;
let _b = Balance::from_str("12.34").unwrap();

// From mantissa, which is the underlying integer.
// This is low-level, but also the only `const` construction method.
const TWENTY: Balance = Balance::from_mantissa(20 * 10000);
```

Addition and substraction operations only perform between same types in
same scale. There is no implicitly type or scale conversion. This make
them super fast, roughly equivalent to one single CPU instruction.

```rust
use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
type Balance = ConstScaleFpdec<i64, 4>;

let b1: Balance = fpdec!(12.34);
let b2: Balance = fpdec!(8000);

assert_eq!(b1 + b2, fpdec!(8012.34));

// If you want to check the overflow, use `checked_add()`:
assert_eq!(b1.checked_add(b2), Some(fpdec!(8012.34)));
assert_eq!(b1.checked_add(Balance::MAX), None);
```

Multiplication and division operations accept operand with different types
and scales, and allow the result's scale specified.

```rust
use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec, Rounding};
type Balance = ConstScaleFpdec<i64, 4>;

// new type with different integer type and precision
type FeeRate = ConstScaleFpdec<u16, 6>;

let b: Balance = fpdec!(12.34);
let rate: FeeRate = fpdec!(0.001);

// `fee` inherits the type of `b`.
let fee = b * rate;
assert_eq!(fee, fpdec!(0.0123)); // loss precision

// If you want to check overflow, or want to specify new decimal type for
// the result, use `checked_mul()`:
type AnotherBalance = ConstScaleFpdec<i64, 8>; // longer precision
let fee: AnotherBalance = b.checked_mul(rate).unwrap();
assert_eq!(fee, fpdec!(0.01234));

// Multiplication operations can result in loss of precision. The default behavior
// is round, though custom rounding strategies are supported by `*_ext()` methods:
let fee: Balance = b.checked_mul_ext(rate, Rounding::Ceiling).unwrap();
assert_eq!(fee, fpdec!(0.0124));

// Also multiply by integer (but not float):
assert_eq!(b * 2, fpdec!(24.68));
```


# Specify Scale

There are 2 ways to specify the scale: *const* and *out-of-band*:

- For the *const* type [`ConstScaleFpdec`], we use Rust's *const generics*
  to specify the scale. For example, `ConstScaleFpdec<i64, 4>` means
  scale is 4.

- For the *out-of-band* type [`OobScaleFpdec`], we do NOT save the
  scale with decimal types, so it's your job to save it somewhere
  and apply it in the following operations later. For example,
  `OobScaleFpdec<i64>` takes no scale information.

> **Naming discussion:** See
> [issue #17](https://github.com/WuBingzheng/primitive_fixed_point_decimal/issues/17)
> for a possible rename of `ConstScaleFpdec` / `OobScaleFpdec`.

Generally, the *const* type is more convenient and suitable for most
scenarios. For example, in traditional currency exchange, you can use
`ConstScaleFpdec<i64, 2>` to represent balance, e.g. `1234.56` USD and
`8888800.00` JPY. And use `ConstScaleFpdec<u32, 6>` to represent all
market prices since 6-digit-scale is big enough for all currency
pairs, e.g. `146.4730` JPY/USD and `0.006802` USD/JPY:

```rust
use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
type Balance = ConstScaleFpdec<i64, 2>; // 2 is enough for all currencies
type Price = ConstScaleFpdec<u32, 6>; // 6 is enough for all markets

let usd: Balance = fpdec!(1234.56);
let price: Price = fpdec!(146.4730);

let jpy: Balance = usd * price;
assert_eq!(jpy, fpdec!(180829.71));
```

However in some scenarios, such as in cryptocurrency exchange, the
price differences across various markets are very significant. For
example `81234.0` in BTC/USDT and `0.000004658` in PEPE/USDT.
In this case, you either choose a larger numeric range like `i128`,
or a floating-point decimal like `rust_decimal`. However, both approaches
result in [higher memory consumption and slower computation](https://wubingzheng.github.io/en/Decimal-Crates-Comparison.html).
Another option is to specify a separate scale for each market. So it's
the *Out-of-band* type:

```rust
use primitive_fixed_point_decimal::{OobScaleFpdec, fpdec};
type Balance = OobScaleFpdec<i64>; // no global scale set
type Price = OobScaleFpdec<u32>; // no global scale set

// each market has its own scale configuration
struct Market {
    base_asset_scale: i32,
    quote_asset_scale: i32,
    price_scale: i32,
}

// let's take BTC/USDT market as example
let btc_usdt = Market {
    base_asset_scale: 8,
    quote_asset_scale: 6,
    price_scale: 1,
};

// we need tell the scale to `fpdec!`
let btc: Balance = fpdec!(0.34, btc_usdt.base_asset_scale);
let price: Price = fpdec!(81234.0, btc_usdt.price_scale);

// we need tell the scale difference to `checked_mul()` method
let diff = btc_usdt.base_asset_scale + btc_usdt.price_scale - btc_usdt.quote_asset_scale;
let usdt = btc.checked_mul(price, diff).unwrap();
assert_eq!(usdt, fpdec!(27619.56, btc_usdt.quote_asset_scale));
```

Obviously it's verbose to use, but offers greater flexibility.

In summary,

- if you know the scale (decimal precision) at compile time, choose [`ConstScaleFpdec`];
- if you know it at runtime, choose [`OobScaleFpdec`];
- if you have no idea about it (maybe because the scale is variable rather
  than fixed, e.g. in a general-purpose decimal math library), you need a
  *floating-point* decimal crate, such as `bigdecimal` or `rust_decimal`.

You can also use these two types in combination.
[For example](OobScaleFpdec::checked_mul_const_scale_ext),
use `OobScaleFpdec` as Balance and `ConstScaleFpdec` as FeeRate.


# Performance Tips

`+` and `-` in this crate only operate on operands with the same scale, so they
are very simple and fast. `*` and `/`, however, involve scale rescaling, and
different usage patterns can lead to different performance.
Taking `*` as an example, here are some tips.

Note: Actual performance depends on many factors, so always use actual benchmarks
as the final reference.

Note: This crate is already fast by default. You only need to consider these tips
when optimizing for nanosecond-level performance.


## Tip-1. Avoid 128-bit types

128-bit integer multiplication and division are slow. In decimal multiplication, the
intermediate product of the two mantissas may also require 256 bits, making it
even slower.

In most cases, 128-bit integers are unnecessary. For example, for prices, a `u32`
with about 9–10 significant digits is sufficient for most scenarios. For assets,
an `i64` with 19 significant digits is enough. For fee rates, interest rates, etc.,
even `u16` may be sufficient.

Using shorter types not only avoids the slow 128-bit arithmetic, but also reduces
memory usage and can improve CPU cache hit rates.

The downside of using shorter types is that you need to configure decimal precision
more carefully. For example, in stock trading, `Price` can have a fixed scale of 2,
i.e. `ConstScaleFpdec<u32, 2>`. In cryptocurrency spot trading, prices vary widely
between markets, so different markets need different decimal precisions; use
`OobScaleFpdec<u32>`. Because price fluctuations can be large, you may also need to
reserve one or two extra digits of precision.

With 128-bit integers, such fine-grained configuration is unnecessary: for example,
`ConstScaleFpdec<i128, 19>` covers almost all scenarios.


## Tip-2. Set the scale difference appropriately

Multiplication computes:

```text
mantissa_result = mantissa_left * mantissa_right / 10.pow(diff_scale)
```

where:

```text
diff_scale = scale_left + scale_right - scale_result
```

If `diff_scale > 0`, the last step requires the slower division; if `diff_scale < 0`,
it uses multiplication; if `diff_scale == 0`, the last step can be skipped entirely.

So, when the application allows, prefer `diff_scale = 0` to avoid scale rescaling.

For example, in stock trading:

```text
type Price = ConstScaleFpdec<u32, 2>;
type Stock = ConstScaleFpdec<i64, 2>;
type Money = ConstScaleFpdec<i64, 4>;

let money: Money = stock.checked_mul(price).unwrap();
```

Here, since `diff_scale = 2 + 2 - 4 = 0`, no scale rescaling is needed.


## Tip-3. Use constant scale difference with `OobScaleFpdec`

With `ConstScaleFpdec`, scale difference is a compile-time constant computed from
const generics, so the compiler can perform many optimizations, such as removing
branches and optimizing division by a constant. With `OobScaleFpdec`, however,
scale difference is supplied by the caller as an argument; if it is not a constant,
the compiler cannot apply constant optimizations.

Therefore, you should use a *constant* scale difference with `OobScaleFpdec`
whenever possible.

Use the `OobScaleFpdec` example from the [Specify Scale](#specify-scale) section above.
When each market is created, the corresponding `base_asset_scale` and `quote_asset_scale`
are already determined, then you can set:

```text
price_scale = DIFF_SCALE + quote_asset_scale - base_asset_scale
```

Then call `OobScaleFpdec::checked_mul()` with the constant `DIFF_SCALE`
and get constant optimizations from compiler.

In practice, `DIFF_SCALE` must be a compile-time constant or a literal visible at
the call site, not a value read from a runtime struct field.


# License

MIT
