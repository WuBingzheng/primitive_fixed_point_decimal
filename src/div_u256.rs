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
        return Some(div_rem_u64(hi as u64, lo, d as u64));
    }

    // Normalize both operands so the top bit of d is set. Since d > u64::MAX,
    // shift is strictly below 64, and hi < d guarantees no bits are lost.
    let shift = ((d >> 64) as u64).leading_zeros();
    let (d, hi, lo) = if shift == 0 {
        (d, hi, lo)
    } else {
        let hi_carry = (((lo >> 64) as u64) >> (64 - shift)) as u128;
        (d << shift, (hi << shift) | hi_carry, lo << shift)
    };

    let d_high = (d >> 64) as u64;
    let div = Div2By1::new(d_high);
    let (q1, r) = div_digit(hi, (lo >> 64) as u64, d, &div);
    let (q0, r) = div_digit(r, lo as u64, d, &div);
    Some(((q1 << 64) | q0, r >> shift))
}

// Divide a 192-bit dividend (hi < d) by a 64-bit divisor.
#[inline]
fn div_rem_u64(hi: u64, lo: u128, d: u64) -> (u128, u128) {
    #[cfg(target_arch = "x86_64")]
    {
        let d = d as u128;
        let top = ((hi as u128) << 64) | (lo >> 64);
        let q1 = top / d;
        let bottom = ((top - q1 * d) << 64) | (lo & MASK);
        let q0 = bottom / d;
        ((q1 << 64) | q0, bottom - q0 * d)
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        let shift = d.leading_zeros();
        let dn = d << shift;
        let (n2, n1, n0) = if shift == 0 {
            (hi, (lo >> 64) as u64, lo as u64)
        } else {
            let hi_carry = ((lo >> 64) as u64) >> (64 - shift);
            let nlo = lo << shift;
            ((hi << shift) | hi_carry, (nlo >> 64) as u64, nlo as u64)
        };
        let div = Div2By1::new(dn);
        let (q1, r1) = div.div_rem(n2, n1);
        let (q0, r0) = div.div_rem(r1, n0);
        (((q1 as u128) << 64) | (q0 as u128), (r0 >> shift) as u128)
    }
}

// One base-2^64 digit of long division (Knuth's Algorithm D).
#[inline]
fn div_digit(hi: u128, lo: u64, d: u128, div: &Div2By1) -> (u128, u128) {
    debug_assert!(hi < d && d >> 127 == 1);
    let d_high = d >> 64;
    if hi < d_high {
        return (0, (hi << 64) | lo as u128);
    }

    // With d normalized, the estimate exceeds the true digit by at most two.
    let u2 = (hi >> 64) as u64;
    let (mut q, rem) = if u2 == d_high as u64 {
        (MASK, hi - MASK * d_high)
    } else {
        let (q, r) = div.div_rem(u2, hi as u64);
        (q as u128, r as u128)
    };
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

// Normalized 128-by-64 division helper (d >= 2^63, u1 < d).
// x86_64 has a hardware 128-by-64 divide instruction used by __udivti3;
// other targets avoid two software __udivti3 calls via a 2-by-1 reciprocal
// (Möller & Granlund 2011, Algorithms 3 & 4).
struct Div2By1 {
    d: u64,
    #[cfg(not(target_arch = "x86_64"))]
    v: u64,
}

impl Div2By1 {
    #[inline]
    fn new(d: u64) -> Self {
        debug_assert!(d >= 1 << 63);
        Self {
            d,
            #[cfg(not(target_arch = "x86_64"))]
            v: reciprocal_2by1(d),
        }
    }

    #[inline(always)]
    fn div_rem(&self, u1: u64, u0: u64) -> (u64, u64) {
        debug_assert!(u1 < self.d);

        #[cfg(target_arch = "x86_64")]
        {
            let u = ((u1 as u128) << 64) | (u0 as u128);
            let d = self.d as u128;
            let q = u / d;
            (q as u64, (u - q * d) as u64)
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            let q = (self.v as u128) * (u1 as u128) + (((u1 as u128) << 64) | (u0 as u128));
            let mut q1 = ((q >> 64) as u64).wrapping_add(1);
            let q0 = q as u64;
            let mut r = u0.wrapping_sub(q1.wrapping_mul(self.d));
            if r > q0 {
                q1 = q1.wrapping_sub(1);
                r = r.wrapping_add(self.d);
            }
            if r >= self.d {
                q1 = q1.wrapping_add(1);
                r = r.wrapping_sub(self.d);
            }
            (q1, r)
        }
    }
}

#[cfg(not(target_arch = "x86_64"))]
const RECIPROCAL_V0_TAB: [u16; 256] = {
    let mut tab = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let d9 = (256 + i) as u32;
        tab[i] = (((1u32 << 19) - 3 * (1u32 << 8)) / d9) as u16;
        i += 1;
    }
    tab
};

// Möller & Granlund (2011) Algorithm 3:
// Given d >= 2^63, return floor((2^128 - 1) / d) - 2^64.
#[cfg(not(target_arch = "x86_64"))]
#[inline]
fn reciprocal_2by1(d: u64) -> u64 {
    let d0 = d & 1;
    let d9 = ((d >> 55) as usize) & 0xff;
    let d40 = (d >> 24) + 1;
    let d63 = (d >> 1) + d0;
    let v0 = RECIPROCAL_V0_TAB[d9] as u64;
    let v1 = (v0 << 11) - ((v0 * v0 * d40) >> 40) - 1;
    let v2 = (v1 << 13) + ((v1 * ((1u64 << 60) - v1 * d40)) >> 47);
    let e = 0u64
        .wrapping_sub(v2.wrapping_mul(d63))
        .wrapping_add((v2 >> 1) * d0);
    let v3 = (((v2 as u128) << 31) + (((v2 as u128) * (e as u128)) >> 65)) as u64;
    let p = ((d as u128) << 64).wrapping_add((v3 as u128) * (d as u128));
    v3 + ((!p >= d as u128) as u64)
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
        let div = Div2By1::new((d >> 64) as u64);
        assert_eq!(div_digit(hi, 0, d, &div), (base - 3, 4 * base - 3));
    }
}
