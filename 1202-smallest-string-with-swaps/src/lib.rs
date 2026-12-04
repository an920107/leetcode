pub struct Solution;

use std::collections::BTreeSet;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut graph: Vec<Vec<usize>> = vec![vec![]; s.len()];

        for pair in pairs.iter() {
            let (u, v) = (pair[0] as usize, pair[1] as usize);
            graph[u].push(v);
            graph[v].push(u);
        }

        let mut groups: Vec<Vec<i32>> = vec![];
        let mut groups_indices: Vec<BTreeSet<usize>> = vec![];
        let mut visited = vec![false; s.len()];
        for source in 0..s.len() {
            if visited[source] || graph[source].is_empty() {
                continue;
            }
            visited[source] = true;

            let mut group = vec![0; 26];
            let mut group_indices = BTreeSet::new();
            let mut stack = vec![source];
            while let Some(u) = stack.pop() {
                group[(s.as_bytes()[u] - b'a') as usize] += 1;
                group_indices.insert(u);

                for &v in graph[u].iter() {
                    if visited[v] {
                        continue;
                    }
                    visited[v] = true;
                    stack.push(v);
                }
            }
            groups.push(group);
            groups_indices.push(group_indices);
        }

        let mut result: Vec<char> = vec!['\0'; s.len()];
        for (group, group_indices) in groups.iter_mut().zip(groups_indices.iter()) {
            let mut current = 0;
            for &index in group_indices.iter() {
                while group[current] == 0 {
                    current += 1;
                }
                result[index] = (current as u8 + b'a') as char;
                group[current] -= 1;
            }
        }
        for (index, c) in result.iter_mut().enumerate() {
            if *c != '\0' {
                continue;
            }
            *c = s.as_bytes()[index] as char;
        }
        result.iter().collect()
    }
}
