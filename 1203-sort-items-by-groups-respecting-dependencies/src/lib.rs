pub struct Solution;

use std::collections::HashSet;

impl Solution {
    pub fn sort_items(
        n: i32,
        m: i32,
        mut item_groups: Vec<i32>,
        item_dependencies: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let (n, m) = (n as usize, m as usize);

        let mut ungrouped_count = 0;
        for group in item_groups.iter_mut() {
            if *group == -1 {
                *group = (m + ungrouped_count) as i32;
                ungrouped_count += 1;
            }
        }
        let item_groups: Vec<usize> = item_groups.iter().map(|group| *group as usize).collect();

        let mut items_graph: Vec<Vec<usize>> = vec![vec![]; n];
        let mut groups_graph: Vec<HashSet<usize>> = vec![HashSet::new(); m + ungrouped_count];

        for (u, dependencies) in item_dependencies.iter().enumerate() {
            for &v in dependencies.iter() {
                items_graph[u].push(v as usize);
                if item_groups[u] != item_groups[v as usize] {
                    groups_graph[item_groups[u]].insert(item_groups[v as usize]);
                }
            }
        }

        let mut items_result: Vec<Vec<usize>> = vec![vec![]; m + ungrouped_count];
        let mut status: Vec<Status> = vec![Status::Unvisited; n];
        for source in 0..n {
            if !Self::items_dfs(
                &mut items_result,
                &mut status,
                &item_groups,
                &items_graph,
                source,
            ) {
                return vec![];
            }
        }
        let mut groups_result: Vec<usize> = vec![];
        let mut status: Vec<Status> = vec![Status::Unvisited; m + ungrouped_count];
        for source in 0..(m + ungrouped_count) {
            if !Self::groups_dfs(&mut groups_result, &mut status, &groups_graph, source) {
                return vec![];
            }
        }

        let mut result: Vec<i32> = vec![];
        for &group in groups_result.iter() {
            result.extend(items_result[group].iter().map(|item| *item as i32));
        }

        result
    }

    fn items_dfs(
        result: &mut Vec<Vec<usize>>,
        status: &mut Vec<Status>,
        item_groups: &[usize],
        graph: &[Vec<usize>],
        u: usize,
    ) -> bool {
        match status[u] {
            Status::Visiting => {
                return false;
            }
            Status::Visited => {
                return true;
            }
            Status::Unvisited => {}
        }
        status[u] = Status::Visiting;

        for &v in graph[u].iter() {
            if !Self::items_dfs(result, status, item_groups, graph, v) {
                return false;
            }
        }

        result[item_groups[u]].push(u);
        status[u] = Status::Visited;
        true
    }

    fn groups_dfs(
        result: &mut Vec<usize>,
        status: &mut Vec<Status>,
        graph: &[HashSet<usize>],
        u: usize,
    ) -> bool {
        match status[u] {
            Status::Visiting => {
                return false;
            }
            Status::Visited => {
                return true;
            }
            Status::Unvisited => {}
        }
        status[u] = Status::Visiting;

        for &v in graph[u].iter() {
            if !Self::groups_dfs(result, status, graph, v) {
                return false;
            }
        }

        result.push(u);
        status[u] = Status::Visited;
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Unvisited,
    Visiting,
    Visited,
}
