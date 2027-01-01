pub struct Solution;

impl Solution {
    fn is_bad_version(&self, _version: i32) -> bool {
        unimplemented!()
    }
}

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut left = 0;
        let mut right = n;
        while left < right {
            let mid = (right - left) / 2 + left;
            if self.is_bad_version(mid + 1) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left + 1
    }
}
