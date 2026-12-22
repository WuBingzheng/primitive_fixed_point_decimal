macro_rules! define_none_scale_common {
    () => {
        /// The zero value.
        pub const ZERO: Self = Self(I::ZERO);

        /// The largest value, (2<sup>b</sup> - 1) / 10<sup>S</sup>, where `b`
        /// is the bits of `I`.
        pub const MAX: Self = Self(I::MAX);

        /// The smallest value, -(2<sup>b</sup> / 10<sup>S</sup>), where `b`
        /// is the bits of `I`.
        pub const MIN: Self = Self(I::MIN);

        /// The smallest difference value, 10<sup>-S</sup> .
        pub const EPSILON: Self = Self(I::ONE);

        /// The largest powers of 10.
        pub const MAX_POWERS: Self = Self(I::MAX_POWERS);

        /// Approximate number of significant digits in base 10.
        pub const DIGITS: u32 = I::DIGITS;

        /// Checked addition. Computes `self + rhs`, returning `None` if overflow occurred.
        ///
        /// If you make sure no overflow error, you can use `+` and `+=` instead
        /// for convenience.
        ///
        /// The right operand must have the same scale with self.
        #[must_use]
        pub fn checked_add(self, rhs: Self) -> Option<Self> {
            self.0.checked_add(&rhs.0).map(Self)
        }

        /// Checked subtraction. Computes `self - rhs`, returning `None` if overflow occurred.
        ///
        /// If you make sure no overflow error, you can use `-` and `-=` instead
        /// for convenience.
        ///
        /// The right operand must have the same scale with self.
        #[must_use]
        pub fn checked_sub(self, rhs: Self) -> Option<Self> {
            self.0.checked_sub(&rhs.0).map(Self)
        }

        /// Saturating addition. Computes `self + rhs`, saturating at the numeric bounds
        /// instead of overflowing.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        ///
        /// type Balance = ConstScaleFpdec<i64, 2>;
        /// assert_eq!(Balance::MAX.saturating_add(fpdec!(1)), Balance::MAX);
        /// assert_eq!(Balance::MIN.saturating_add(fpdec!(-1)), Balance::MIN);
        /// ```
        #[must_use]
        pub fn saturating_add(self, rhs: Self) -> Self {
            Self(self.0.saturating_add(rhs.0))
        }

        /// Saturating subtraction. Computes `self - rhs`, saturating at the numeric bounds
        /// instead of overflowing.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        ///
        /// type Balance = ConstScaleFpdec<u64, 2>; // unsigned
        /// let small: Balance = fpdec!(70);
        /// let big: Balance = fpdec!(100);
        /// assert_eq!(small.saturating_sub(big), Balance::ZERO);
        /// ```
        #[must_use]
        pub fn saturating_sub(self, rhs: Self) -> Self {
            Self(self.0.saturating_sub(rhs.0))
        }

        /// Checked multiplication with integer. Computes `self * n`, returning
        /// `None` if overflow occurred.
        ///
        /// If you make sure no overflow error, you can use `*` and `*=` instead
        /// for convenience.
        #[must_use]
        pub fn checked_mul_int(self, n: impl Into<I>) -> Option<Self> {
            self.0.checked_mul(&n.into()).map(Self)
        }

        /// Computes `self * a/b`, returning `None` if overflow occurred.
        ///
        /// Equivalent to [`Self::checked_mul_ratio_ext`] with `Rounding::Round`.
        #[must_use]
        pub fn checked_mul_ratio<R>(self, a: R, b: R) -> Option<Self>
        where
            R: IntoRatioInt<I>,
        {
            self.checked_mul_ratio_ext(a, b, Rounding::Round)
        }

        /// Computes `self * a/b`, returning `None` if overflow occurred.
        ///
        /// The arguments `a` and `b` could be primitive integers,
        /// `ConstScaleFpdec` or `OobScaleFpdec` with same scale.
        ///
        /// Compared to calculating `*` and `/` separately, this may avoid
        /// overflow and maybe faster.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        /// type Balance = ConstScaleFpdec<i64, 2>;
        /// type Quantity = ConstScaleFpdec<i32, 4>; // type for `a` and `b`
        ///
        /// let margin: Balance = fpdec!(30000);
        /// let deal: Quantity = fpdec!(0.2);
        /// let total: Quantity = fpdec!(0.3);
        /// assert_eq!(margin.checked_mul_ratio(deal, total).unwrap(), fpdec!(20000));
        ///
        /// // integer
        /// assert_eq!(margin.checked_mul_ratio(200, 300).unwrap(), fpdec!(20000));
        ///
        /// // this would overflow if calculating `*` and `/` separately
        /// assert!(Balance::MAX.checked_mul_ratio(200, 300).is_some());
        /// ```
        #[must_use]
        pub fn checked_mul_ratio_ext<R>(self, a: R, b: R, rounding: Rounding) -> Option<Self>
        where
            R: IntoRatioInt<I>,
        {
            self.0
                .calc_mul_div(a.to_int(), b.to_int(), rounding)
                .map(Self)
        }

        /// Checked division by integer, with `Rounding::Round`.
        ///
        /// Computes `self / n`, returning `None` if `n == 0` or overflow occurres.
        ///
        /// If you make sure no overflow or 0-division error, you can use
        /// `/` and `/=` instead for convenience.
        ///
        /// Equivalent to [`Self::checked_div_int_ext`] with `Rounding::Round`.
        #[must_use]
        pub fn checked_div_int(self, n: impl Into<I>) -> Option<Self> {
            self.checked_div_int_ext(n, Rounding::Round)
        }

        /// Checked division by integer with rounding.
        ///
        /// Computes `self / n`, returning `None` if `n == 0` or overflow occurres.
        #[must_use]
        pub fn checked_div_int_ext(self, n: impl Into<I>, rounding: Rounding) -> Option<Self> {
            self.0.rounding_div(n.into(), rounding).map(Self)
        }

        /// Saturating multiplication with integer. Computes `self * rhs`, saturating at
        /// the numeric bounds instead of overflowing.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        ///
        /// type Balance = ConstScaleFpdec<i64, 2>;
        /// assert_eq!(Balance::MAX.saturating_mul_int(2), Balance::MAX);
        /// assert_eq!(Balance::MAX.saturating_mul_int(-2), Balance::MIN);
        /// ```
        #[must_use]
        pub fn saturating_mul_int(self, n: impl Into<I>) -> Self {
            let n = n.into();
            match self.0.checked_mul(&n) {
                Some(p) => Self(p),
                None => {
                    if (self.0 < I::ZERO) == (n < I::ZERO) {
                        Self::MAX
                    } else {
                        Self::MIN
                    }
                }
            }
        }

        /// Computes `self * a/b`, saturating at the numeric bounds instead of overflowing.
        ///
        /// Equivalent to [`Self::saturating_mul_ratio_ext`] with `Rounding::Round`.
        ///
        /// # Panics
        ///
        /// Panic if `b` is zero.
        #[must_use]
        pub fn saturating_mul_ratio<R>(self, a: R, b: R) -> Self
        where
            R: IntoRatioInt<I>,
        {
            self.saturating_mul_ratio_ext(a, b, Rounding::Round)
        }

        /// Computes `self * a/b` with rounding, saturating at the numeric bounds instead of overflowing.
        ///
        /// # Panics
        ///
        /// Panic if `b` is zero.
        #[must_use]
        pub fn saturating_mul_ratio_ext<R>(self, a: R, b: R, rounding: Rounding) -> Self
        where
            R: IntoRatioInt<I>,
        {
            let a = a.to_int();
            let b = b.to_int();
            match self.0.calc_mul_div(a, b, rounding) {
                Some(x) => Self(x),
                None => {
                    if b == I::ZERO {
                        panic!("decimal division by 0");
                    }
                    if (self.0 < I::ZERO) ^ (a < I::ZERO) ^ (b < I::ZERO) {
                        Self::MIN
                    } else {
                        Self::MAX
                    }
                }
            }
        }

        /// Saturating division by integer. Computes `self / n`,
        /// saturating at the numeric bounds instead of overflowing.
        ///
        /// Equivalent to [`Self::saturating_div_int_ext`] with `Rounding::Round`.
        ///
        /// # Panics
        ///
        /// Panic if `n` is zero.
        #[must_use]
        pub fn saturating_div_int(self, n: impl Into<I>) -> Self {
            self.saturating_div_int_ext(n, Rounding::Round)
        }

        /// Saturating division by integer with rounding. Computes `self / n`,
        /// saturating at the numeric bounds instead of overflowing.
        ///
        /// # Panics
        ///
        /// Panic if `n` is zero.
        #[must_use]
        pub fn saturating_div_int_ext(self, n: impl Into<I>, rounding: Rounding) -> Self {
            let n = n.into();
            match self.0.rounding_div(n, rounding) {
                Some(p) => Self(p),
                None => {
                    if n == I::ZERO {
                        panic!("decimal division by 0");
                    }
                    if (self.0 < I::ZERO) == (n < I::ZERO) {
                        Self::MAX
                    } else {
                        Self::MIN
                    }
                }
            }
        }

        /// Return if zero.
        #[must_use]
        pub fn is_zero(&self) -> bool {
            self.0.is_zero()
        }

        /// Create a decimal from the underlying integer representation.
        ///
        /// You must take care of the scale yourself.
        ///
        /// This method is `const`, so it can be used to construct const values.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        /// type Dec = ConstScaleFpdec<i32, 4>; // scale is 4
        ///
        /// assert_eq!(Dec::from_mantissa(123400), fpdec!(12.34));
        ///
        /// // const values
        /// const ONE: Dec = Dec::from_mantissa(1 * 10000);
        /// const TEN: Dec = Dec::from_mantissa(10 * 10000);
        /// const PI: Dec = Dec::from_mantissa(31400);
        /// assert_eq!(ONE, fpdec!(1));
        /// assert_eq!(TEN, fpdec!(10));
        /// assert_eq!(PI, fpdec!(3.14));
        ///
        /// // you can use `Dec::SCALE` for better consistency
        /// const ONE_1: Dec = Dec::from_mantissa(10_i32.pow(Dec::SCALE as u32));
        /// const TEN_1: Dec = Dec::from_mantissa(10_i32.pow(Dec::SCALE as u32 + 1));
        /// const PI_1: Dec = Dec::from_mantissa(314 * 10_i32.pow(Dec::SCALE as u32 - 2));
        /// assert_eq!(ONE_1, fpdec!(1));
        /// assert_eq!(TEN_1, fpdec!(10));
        /// assert_eq!(PI_1, fpdec!(3.14));
        /// ```
        #[must_use]
        pub const fn from_mantissa(i: I) -> Self {
            Self(i)
        }

        /// Return the underlying integer representation.
        ///
        /// You must take care of the scale yourself.
        ///
        /// Examples:
        ///
        /// ```
        /// // Here we use `ConstScaleFpdec` as example. It's same for `OobScaleFpdec`.
        /// use primitive_fixed_point_decimal::{ConstScaleFpdec, fpdec};
        /// type Dec = ConstScaleFpdec<i32, 4>; // scale is 4
        ///
        /// let d: Dec = fpdec!(12.34);
        /// assert_eq!(d.mantissa(), 123400);
        /// ```
        #[must_use]
        pub const fn mantissa(self) -> I {
            self.0
        }
    };
}

macro_rules! define_none_scale_common_signed {
    () => {
        /// Computes the absolute value of self.
        ///
        /// # Overflow behavior
        ///
        /// The absolute value of `MIN` cannot be represented as this type,
        /// and attempting to calculate it will cause an overflow. This means that
        /// code in debug mode will trigger a panic on this case and optimized code
        /// will return `MIN` without a panic.
        #[must_use]
        pub fn abs(self) -> Self {
            Self(self.0.abs())
        }

        /// Checked absolute value. Computes `self.abs()`, returning `None` if `self == MIN`.
        #[must_use]
        pub fn checked_abs(self) -> Option<Self> {
            if self == Self::MIN {
                None
            } else {
                Some(self.abs())
            }
        }

        /// Saturating absolute value. Computes `self.abs()`, returning `MAX` if `self == MIN`
        /// instead of overflowing.
        #[must_use]
        pub fn saturating_abs(self) -> Self {
            if self == Self::MIN {
                Self::MAX
            } else {
                self.abs()
            }
        }

        /// Return if negative.
        #[must_use]
        pub fn is_neg(&self) -> bool {
            self.0.is_negative()
        }

        /// Return if positive.
        #[must_use]
        pub fn is_pos(&self) -> bool {
            self.0.is_positive()
        }
    };
}

pub(crate) use define_none_scale_common;
pub(crate) use define_none_scale_common_signed;
