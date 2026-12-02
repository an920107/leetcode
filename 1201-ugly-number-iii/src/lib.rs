pub struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let n = n as i64;
        let a = a as i64;
        let b = b as i64;
        let c = c as i64;

        let ab_lcm = Self::lcm(a, b);
        let bc_lcm = Self::lcm(b, c);
        let ac_lcm = Self::lcm(a, c);
        let abc_lcm = Self::lcm(ab_lcm, c);
        let lcm = (ab_lcm, bc_lcm, ac_lcm, abc_lcm);

        let mut left = 1i64;
        let mut right = 2_000_000_001i64;
        while left < right {
            let mid = (left + right) / 2;
            let count = Self::ugly_number_count(mid, a, b, c, lcm);
            if count > n {
                right = mid;
            } else if count < n {
                left = mid + 1;
            } else {
                if mid % a != 0 && mid % b != 0 && mid % c != 0 {
                    right = mid;
                } else {
                    break;
                }
            }
        }
        ((left + right) / 2) as i32
    }

    fn ugly_number_count(n: i64, a: i64, b: i64, c: i64, lcm: (i64, i64, i64, i64)) -> i64 {
        let (ab_lcm, bc_lcm, ac_lcm, abc_lcm) = lcm;

        let a_count = n / a;
        let b_count = n / b;
        let c_count = n / c;
        let ab_count = n / ab_lcm;
        let bc_count = n / bc_lcm;
        let ac_count = n / ac_lcm;
        let abc_count = n / abc_lcm;

        a_count + b_count + c_count - ab_count - bc_count - ac_count + abc_count
    }

    fn gcd(a: i64, b: i64) -> i64 {
        if a == 0 { b } else { Self::gcd(b % a, a) }
    }

    fn lcm(a: i64, b: i64) -> i64 {
        a * b / Self::gcd(a, b)
    }
}
