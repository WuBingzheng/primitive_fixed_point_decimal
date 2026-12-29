//! Divide a 256-bit product by a 128-bit divisor for `calc_mul_div`.

use crate::Rounding;

const MASK: u128 = u64::MAX as u128;

// Round the magnitude before the caller applies the sign.
pub(super) fn rounded(
    hi: u128,
    lo: u128,
    d: u128,
    negative: bool,
    rounding: Rounding,
) -> Option<u128> {
    let (q, r) = div_rem(hi, lo, d)?;
    if r == 0 {
        return Some(q);
    }
    let increment = match rounding {
        Rounding::TowardsZero => false,
        Rounding::AwayFromZero => true,
        Rounding::Floor => negative,
        Rounding::Ceiling => !negative,
        Rounding::Round => r >= d - r,
    };
    q.checked_add(increment as u128)
}

// Return the quotient and remainder of (hi, lo) / d.
fn div_rem(hi: u128, lo: u128, d: u128) -> Option<(u128, u128)> {
    if hi >= d {
        return None; // division by zero or quotient overflow
    }
    if hi == 0 {
        let q = lo / d;
        return Some((q, lo - q * d));
    }

    // A single-digit divisor needs no estimate or correction.
    if d <= MASK {
        let top = (hi << 64) | (lo >> 64);
        let q1 = top / d;
        let bottom = ((top - q1 * d) << 64) | (lo & MASK);
        let q0 = bottom / d;
        return Some(((q1 << 64) | q0, bottom - q0 * d));
    }

    // Normalize both operands so the top bit of d is set. Since hi < d,
    // the shift cannot lose any bits of the dividend.
    let shift = d.leading_zeros();
    let d = d << shift;
    let hi = (hi << shift) | lo.unbounded_shr(128 - shift);
    let lo = lo << shift;

    let (q1, r) = div_digit(hi, (lo >> 64) as u64, d);
    let (q0, r) = div_digit(r, lo as u64, d);
    Some(((q1 << 64) | q0, r >> shift))
}

// One base-2^64 digit of long division (Knuth's Algorithm D).
#[inline]
fn div_digit(hi: u128, lo: u64, d: u128) -> (u128, u128) {
    debug_assert!(hi < d && d >> 127 == 1);
    let d_high = d >> 64;
    if hi < d_high {
        return (0, (hi << 64) | lo as u128);
    }

    // With d normalized, the estimate exceeds the true digit by at most two.
    let mut q = (hi / d_high).min(MASK);
    let rem = hi - q * d_high;
    let (mut r, borrow) = ((rem << 64) | lo as u128).overflowing_sub(q * (d & MASK));

    // After clamping q, rem can have a 65th bit that covers the borrow.
    // Otherwise a carry from adding d back cancels the borrow.
    if borrow && rem <= MASK {
        q -= 1;
        let (sum, carry) = r.overflowing_add(d);
        r = sum;
        if !carry {
            q -= 1;
            r = r.wrapping_add(d);
        }
    }
    (q, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quotient_limits() {
        assert_eq!(div_rem(0, 1, 0), None);
        for d in [3, 1 << 64, (1 << 96) + 1, 1 << 127, u128::MAX] {
            assert_eq!(div_rem(d, 0, d), None);
            // d * 2^128 - 1 gives the largest quotient and remainder.
            assert_eq!(div_rem(d - 1, u128::MAX, d), Some((u128::MAX, d - 1)));
            assert_eq!(rounded(d - 1, u128::MAX, d, false, Rounding::Ceiling), None);
        }
    }

    #[test]
    fn test_two_corrections() {
        let base = 1_u128 << 64;
        let d = (1 << 127) + base - 1;
        let hi = (base / 2) * (base - 1);
        assert_eq!(div_digit(hi, 0, d), (base - 3, 4 * base - 3));
    }
}
