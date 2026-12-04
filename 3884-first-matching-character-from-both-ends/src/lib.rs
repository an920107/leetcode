pub struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        for (i, c1) in s.bytes().enumerate() {
            let c2 = s.as_bytes()[s.len() - i - 1];
            if c1 == c2 {
                return i as i32;
            }
        }
        -1
    }
}
