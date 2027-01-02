# v1.7.1 (2027-01-02)

- Fix edge case in calling `div-pow10`.
- Saturate result in round() if overflow.
- Add compile-time const assert for `diff_scale` in mul and div operations.

# v1.7.0 (2026-12-22)

- Add `saturating_*` operations.

# v1.6.0 (2026-10-31)

- Add `bytemuck` feature.

# v1.5.0 (2026-08-08)

- Use div-pow10 crate.
- Fix rounding bug for negative quotient.
- Rewrite fuzz.

# v1.4.2 (2026-04-18)

- Fix bug in division for i128 type.

# v1.4.1 (2026-04-17)

- Optimize multiplication of 64-bit and 128-bit for small numbers.
- Fix Display if the fraction part rounding up to exceed exp.
- Add fuzz tests.

# v1.4.0 (2026-03-14)

- Optimize multiplication of 64-bit and 128-bit.

# v1.3.1 (2026-03-05)

- Update the module document only.

# v1.3.0 (2026-02-05)

- Implement `core::iter::Sum`.
- Fix and optimize `rounding_div()`.
- Add benchmark.

# v1.2.1 (2026-01-29)

- Optimize Display.

# v1.2.0 (2026-01-18)

- Add formatting options supporting, such as width and precision.

# v1.1.0 (2026-01-01)

- Add `OobScaleFpdec::checked_mul_const_scale` and more.

# v1.0.1 (2025-12-31)

- Add `#[must_use]` for many APIs.
- Add `#[repr(transparent)]` for the type.
- Add `TryFrom` for unsigned integers.

# v1.0.0 (2025-12-01)

- Just update to v1.0.0!

# v0.11.0 (2025-10-20)

- Remove the *Cumulative Error*.
- Remove the `CumErr` argument for all `*_ext` methods.
- Rename `round_with_rounding` method to `round_ext`.
- Add CHANGELOG.md.

# v0.10.1 (2025-10-18)

- Add `no-std::no-alloc` category in Cargo.toml.

# v0.10.0 (2025-10-13)

- Add `checked_mul_ratio` method.
- Remove deprecated `to_float` method.

# v0.9.1 (2025-09-22)

- Update README.

# v0.9.0 (2025-09-12)

- Add unsigned support.

# v0.8.1 (2025-07-08)

- Implement `Mul` and `Div` traits.
- Add `to_f32` and `to_f64` to replace `to_float`.
- Fix division without rounding.

# v0.8.0 (2025-06-30)

- Fix division !!!
- Export `FpdecInner` if some one want to implement trait for Decimal.
- Some other optimization.

# v0.7.2 (2025-06-19)

- Add more test.

# v0.7.1 (2025-06-17)

- Fix serde.
 
# v0.7.0 (2025-06-16)

- Rename to `ConstScaleFpdec` and `OobScaleFpdec`.
- Make into `no-std`.
