//! [ec](https://everybody.codes/event/2026/quests/12)

use std::collections::VecDeque;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 12,
        title: "The Castastrophe",
        solution: ("219", "1974", "2892"),
        example_solutions: vec![("7", "6", "8"), ("0", "23", "29"), ("0", "0", "16")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part")?,
    }
}

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<u8>>, crate::ec::PuzzleError> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("invalid input".into());
    }
    let width = lines[0].len();
    if width == 0 || lines.iter().any(|line| line.len() != width) {
        return Err("non-rectangular grid".into());
    }
    let mut grid = Vec::with_capacity(lines.len());
    for line in lines {
        let mut row = Vec::with_capacity(width);
        for ch in line.chars() {
            match ch {
                '.' => row.push(0u8),
                '#' => row.push(1u8),
                _ => return Err("invalid grid character".into()),
            }
        }
        grid.push(row);
    }
    Ok(grid)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut visited = vec![vec![false; width]; height];
    let mut spells = 0u128;
    let dr = [-1i64, 0, 1, 0];
    let dc = [0i64, 1, 0, -1];
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == 0 || visited[r][c] {
                continue;
            }
            let mut queue = VecDeque::new();
            visited[r][c] = true;
            queue.push_back((r, c));
            let mut min_r = r;
            let mut max_r = r;
            let mut min_c = c;
            let mut max_c = c;
            let mut count = 0usize;
            while let Some((cr, cc)) = queue.pop_front() {
                count += 1;
                min_r = min_r.min(cr);
                max_r = max_r.max(cr);
                min_c = min_c.min(cc);
                max_c = max_c.max(cc);
                for k in 0..4 {
                    let nr = cr as i64 + dr[k];
                    let nc = cc as i64 + dc[k];
                    if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
                        continue;
                    }
                    let (nr, nc) = (nr as usize, nc as usize);
                    if grid[nr][nc] == 1 && !visited[nr][nc] {
                        visited[nr][nc] = true;
                        queue.push_back((nr, nc));
                    }
                }
            }
            let h = max_r - min_r + 1;
            let w = max_c - min_c + 1;
            if count != h * w {
                return Err("magma stack is not a rectangle".into());
            }
            spells += h.min(w) as u128;
        }
    }
    Ok(spells.to_string())
}

fn hopcroft_karp(adj: &[Vec<usize>], right_count: usize) -> usize {
    let left_count = adj.len();
    let mut pair_u = vec![usize::MAX; left_count];
    let mut pair_v = vec![usize::MAX; right_count];
    let mut dist = vec![0usize; left_count];
    let mut matching = 0usize;
    loop {
        let mut queue = VecDeque::new();
        let mut found = false;
        for u in 0..left_count {
            if pair_u[u] == usize::MAX {
                dist[u] = 0;
                queue.push_back(u);
            } else {
                dist[u] = usize::MAX;
            }
        }
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                let next_u = pair_v[v];
                if next_u == usize::MAX {
                    found = true;
                } else if dist[next_u] == usize::MAX {
                    dist[next_u] = dist[u] + 1;
                    queue.push_back(next_u);
                }
            }
        }
        if !found {
            break;
        }
        fn dfs(
            u: usize,
            adj: &[Vec<usize>],
            pair_u: &mut [usize],
            pair_v: &mut [usize],
            dist: &mut [usize],
        ) -> bool {
            for &v in &adj[u] {
                let next_u = pair_v[v];
                if next_u == usize::MAX
                    || (dist[next_u] == dist[u] + 1 && dfs(next_u, adj, pair_u, pair_v, dist))
                {
                    pair_u[u] = v;
                    pair_v[v] = u;
                    return true;
                }
            }
            dist[u] = usize::MAX;
            false
        }
        for u in 0..left_count {
            if pair_u[u] == usize::MAX && dfs(u, adj, &mut pair_u, &mut pair_v, &mut dist) {
                matching += 1;
            }
        }
    }
    matching
}

fn minimum_spells(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut hid = vec![vec![usize::MAX; width]; height];
    let mut h_count = 0usize;
    for r in 0..height {
        let mut c = 0;
        while c < width {
            if grid[r][c] == 0 {
                c += 1;
                continue;
            }
            let id = h_count;
            h_count += 1;
            while c < width && grid[r][c] == 1 {
                hid[r][c] = id;
                c += 1;
            }
        }
    }
    let mut vid = vec![vec![usize::MAX; width]; height];
    let mut v_count = 0usize;
    for c in 0..width {
        let mut r = 0;
        while r < height {
            if grid[r][c] == 0 {
                r += 1;
                continue;
            }
            let id = v_count;
            v_count += 1;
            while r < height && grid[r][c] == 1 {
                vid[r][c] = id;
                r += 1;
            }
        }
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); h_count];
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == 1 {
                adj[hid[r][c]].push(vid[r][c]);
            }
        }
    }
    let ans = hopcroft_karp(&adj, v_count);
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    minimum_spells(input)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    minimum_spells(input)
}

// ------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ec::runner::tests::*;

    #[test]
    fn example1() {
        test_case(metadata, solve, 1);
    }

    #[test]
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["#x"], solve, "invalid grid character");
    }
}
