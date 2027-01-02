pub struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut count = vec![false; 10];

        for c in s.bytes() {
            if c >= b'0' && c <= b'9' {
                let c_index = (c - b'0') as usize;
                count[c_index] = true;
            }
        }

        count
            .iter()
            .enumerate()
            .filter_map(|(index, v)| if *v { Some(index as i32) } else { None })
            .nth_back(1)
            .unwrap_or(-1)
    }
}
