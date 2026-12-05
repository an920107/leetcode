pub struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());

        for c1 in s.bytes() {
            if let Some(c2) = stack.last().copied() {
                let (a, b) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
                if a + 1 == b || (a == b'a' && b == b'z') {
                    stack.pop();
                } else {
                    stack.push(c1);
                }
            } else {
                stack.push(c1);
            }
        }

        stack.into_iter().map(|c| c as char).collect()
    }
}
