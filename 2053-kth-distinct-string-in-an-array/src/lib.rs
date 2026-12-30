pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut strings: HashMap<&str, usize> = HashMap::new();

        for s in arr.iter() {
            strings
                .entry(s)
                .and_modify(|count| *count += 1)
                .or_insert_with(|| 1);
        }

        arr.iter()
            .filter(|s| strings.get(s.as_str()) == Some(&1))
            .nth(k as usize - 1)
            .map(|s| s.to_string())
            .unwrap_or("".to_string())
    }
}
