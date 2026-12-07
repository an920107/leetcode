pub struct Solution;

impl Solution {
    pub fn minimum_buckets(mut hamsters: String) -> i32 {
        let mut result = 0;

        let mut pattern = if hamsters.as_bytes()[0] == b'H' {
            Pattern::ContinuousH(1)
        } else {
            Pattern::ContinuousEmpty
        };
        hamsters.push(hamsters.as_bytes()[hamsters.len() - 1] as char);

        for c in hamsters.bytes() {
            match pattern {
                Pattern::ContinuousEmpty => {
                    if c == b'H' {
                        pattern = Pattern::Interspersed(1, true);
                    } else {
                        pattern = Pattern::ContinuousEmpty;
                    }
                }
                Pattern::ContinuousH(n) => {
                    if c == b'H' {
                        if n == 2 {
                            return -1;
                        }
                        pattern = Pattern::ContinuousH(n + 1);
                    } else {
                        pattern = Pattern::Interspersed(1, false);
                    }
                }
                Pattern::Interspersed(n, true) => {
                    if c == b'H' {
                        result += (n + 1) / 2;
                        pattern = Pattern::ContinuousH(2);
                    } else {
                        pattern = Pattern::Interspersed(n, false);
                    }
                }
                Pattern::Interspersed(n, false) => {
                    if c == b'H' {
                        pattern = Pattern::Interspersed(n + 1, true);
                    } else {
                        result += (n + 1) / 2;
                        pattern = Pattern::ContinuousEmpty;
                    }
                }
            }
        }

        result
    }
}

enum Pattern {
    ContinuousH(i32),
    ContinuousEmpty,
    Interspersed(i32, bool),
}

#[test]
fn test_solution() {
    assert_eq!(Solution::minimum_buckets("H..H".to_string()), 2);
    assert_eq!(Solution::minimum_buckets(".H.H.".to_string()), 1);
    assert_eq!(Solution::minimum_buckets(".HH.H.H.H..".to_string()), 3);
}
