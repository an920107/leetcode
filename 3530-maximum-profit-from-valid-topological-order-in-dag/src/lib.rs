pub struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, scores: Vec<i32>) -> i32 {
        let n = n as usize;

        let mut dependencies: Vec<u32> = vec![0; n];
        for edge in edges {
            let (u, v) = (edge[0] as usize, edge[1] as usize);
            dependencies[v] |= 1 << u;
        }

        let mut memo: Vec<Option<i32>> = vec![None; 1 << 23];
        Self::recursion(n, &mut memo, &scores, &dependencies, 0)
    }

    fn recursion(
        n: usize,
        memo: &mut Vec<Option<i32>>,
        scores: &[i32],
        dependencies: &[u32],
        visited_state: u32,
    ) -> i32 {
        if let Some(result) = memo[visited_state as usize] {
            return result;
        }

        let visited_count = visited_state.count_ones();
        if visited_count == n as u32 {
            return 0;
        }

        let mut best_profit = 0;

        for node in (0..n).filter(|&node| (visited_state & (1 << node)) == 0) {
            let new_visited_state = visited_state | (1 << node);
            if (dependencies[node] & visited_state) != dependencies[node] {
                continue;
            }
            let new_profit = scores[node] * (visited_count as i32 + 1)
                + Self::recursion(n, memo, scores, dependencies, new_visited_state);
            best_profit = best_profit.max(new_profit)
        }

        memo[visited_state as usize] = Some(best_profit);
        best_profit
    }
}
