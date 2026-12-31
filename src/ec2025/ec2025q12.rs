//! [ec](https://everybody.codes/event/2025/quests/12)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 12,
        title: "One Spark to Burn Them All",
        solution: ("243", "5741", "4109"),
        example_solutions: vec![("16", "58", "14")],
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

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<u8>>, String> {
    let rows: Vec<&str> = input
        .iter()
        .filter(|line| !line.trim().is_empty())
        .copied()
        .collect();
    if rows.is_empty() {
        return Err("invalid input: empty".into());
    }
    let width = rows[0].len();
    if width == 0 {
        return Err("invalid input: empty row".into());
    }
    let mut grid = Vec::with_capacity(rows.len());
    for line in rows {
        if line.len() != width {
            return Err("invalid input: inconsistent row lengths".into());
        }
        let mut row = Vec::with_capacity(width);
        for ch in line.chars() {
            if !ch.is_ascii_digit() {
                return Err("invalid input: expected digit".into());
            }
            row.push(ch as u8 - b'0');
        }
        grid.push(row);
    }
    Ok(grid)
}

fn burn_count(grid: &[Vec<u8>]) -> usize {
    let h = grid.len();
    let w = grid[0].len();
    let mut visited = vec![vec![false; w]; h];
    let mut queue = VecDeque::new();
    visited[0][0] = true;
    queue.push_back((0usize, 0usize));
    let mut count = 0;
    let dirs = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];
    while let Some((r, c)) = queue.pop_front() {
        count += 1;
        let cur = grid[r][c];
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if !visited[nr][nc] && grid[nr][nc] <= cur {
                visited[nr][nc] = true;
                queue.push_back((nr, nc));
            }
        }
    }
    count
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    Ok(burn_count(&grid).to_string())
}

fn burn_count_two(grid: &[Vec<u8>]) -> usize {
    let h = grid.len();
    let w = grid[0].len();
    let mut visited = vec![vec![false; w]; h];
    let mut queue = VecDeque::new();
    for &(r, c) in &[(0usize, 0usize), (h - 1, w - 1)] {
        if !visited[r][c] {
            visited[r][c] = true;
            queue.push_back((r, c));
        }
    }
    let mut count = 0;
    let dirs = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];
    while let Some((r, c)) = queue.pop_front() {
        count += 1;
        let cur = grid[r][c];
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if !visited[nr][nc] && grid[nr][nc] <= cur {
                visited[nr][nc] = true;
                queue.push_back((nr, nc));
            }
        }
    }
    count
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    Ok(burn_count_two(&grid).to_string())
}

fn pick_greedy_seed(grid: &[Vec<u8>], active: &mut [bool]) -> usize {
    let h = grid.len();
    let w = grid[0].len();
    let n = h * w;
    let mut comp_id = vec![usize::MAX; n];
    let mut comp_values: Vec<u8> = Vec::new();
    let mut comp_cells: Vec<Vec<usize>> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..n {
        if !active[start] || comp_id[start] != usize::MAX {
            continue;
        }
        let cid = comp_values.len();
        let val = grid[start / w][start % w];
        comp_values.push(val);
        comp_cells.push(Vec::new());
        comp_id[start] = cid;
        stack.push(start);
        while let Some(idx) = stack.pop() {
            comp_cells[cid].push(idx);
            let r = idx / w;
            let c = idx % w;
            let neighbors = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];
            for (nr, nc) in neighbors {
                if nr >= h || nc >= w {
                    continue;
                }
                let nidx = nr * w + nc;
                if active[nidx] && comp_id[nidx] == usize::MAX && grid[nr][nc] == val {
                    comp_id[nidx] = cid;
                    stack.push(nidx);
                }
            }
        }
    }
    let comps = comp_values.len();
    let words = n.div_ceil(64);
    let mut reach = vec![0u64; comps * words];
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); 10];
    for (cid, &v) in comp_values.iter().enumerate() {
        buckets[v as usize].push(cid);
    }
    let mut best_count = 0usize;
    let mut best_comp = 0usize;
    let mut lower_neighbors: Vec<usize> = Vec::new();
    for value in 0u8..=9 {
        for &cid in &buckets[value as usize] {
            {
                let slice = &mut reach[cid * words..(cid + 1) * words];
                for &idx in &comp_cells[cid] {
                    slice[idx / 64] |= 1u64 << (idx % 64);
                }
            }
            lower_neighbors.clear();
            for &idx in &comp_cells[cid] {
                let r = idx / w;
                let c = idx % w;
                let neighbors = [
                    (r.wrapping_sub(1), c),
                    (r + 1, c),
                    (r, c.wrapping_sub(1)),
                    (r, c + 1),
                ];
                for (nr, nc) in neighbors {
                    if nr >= h || nc >= w {
                        continue;
                    }
                    let nidx = nr * w + nc;
                    if !active[nidx] {
                        continue;
                    }
                    let ncid = comp_id[nidx];
                    if ncid != cid && comp_values[ncid] < value && !lower_neighbors.contains(&ncid)
                    {
                        lower_neighbors.push(ncid);
                    }
                }
            }
            for &ncid in &lower_neighbors {
                let (dst, src) = if ncid < cid {
                    let (left, right) = reach.split_at_mut(cid * words);
                    (&mut right[..words], &left[ncid * words..(ncid + 1) * words])
                } else {
                    let (left, right) = reach.split_at_mut(ncid * words);
                    (&mut left[cid * words..(cid + 1) * words], &right[..words])
                };
                for (d, &s) in dst.iter_mut().zip(src.iter()) {
                    *d |= s;
                }
            }
            let count: u32 = reach[cid * words..(cid + 1) * words]
                .iter()
                .map(|x| x.count_ones())
                .sum();
            if count as usize > best_count {
                best_count = count as usize;
                best_comp = cid;
            }
        }
    }
    let seed = comp_cells[best_comp][0];
    // Recompute the destruction set on the current active grid from the chosen seed.
    let mut mark = vec![false; n];
    let mut queue = VecDeque::new();
    mark[seed] = true;
    queue.push_back(seed);
    while let Some(idx) = queue.pop_front() {
        active[idx] = false;
        let r = idx / w;
        let c = idx % w;
        let cur = grid[r][c];
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            if nr >= h || nc >= w {
                continue;
            }
            let nidx = nr * w + nc;
            if !mark[nidx] && grid[nr][nc] <= cur {
                mark[nidx] = true;
                queue.push_back(nidx);
            }
        }
    }
    seed
}

fn union_burn_count(grid: &[Vec<u8>], seeds: &[usize]) -> usize {
    let h = grid.len();
    let w = grid[0].len();
    let mut visited = vec![false; h * w];
    let mut queue = VecDeque::new();
    for &seed in seeds {
        if !visited[seed] {
            visited[seed] = true;
            queue.push_back(seed);
        }
    }
    let mut count = 0usize;
    while let Some(idx) = queue.pop_front() {
        count += 1;
        let r = idx / w;
        let c = idx % w;
        let cur = grid[r][c];
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            if nr >= h || nc >= w {
                continue;
            }
            let nidx = nr * w + nc;
            if !visited[nidx] && grid[nr][nc] <= cur {
                visited[nidx] = true;
                queue.push_back(nidx);
            }
        }
    }
    count
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let n = grid.len() * grid[0].len();
    let mut active = vec![true; n];
    let mut seeds = Vec::with_capacity(3);
    for _ in 0..3 {
        seeds.push(pick_greedy_seed(&grid, &mut active));
    }
    let ans = union_burn_count(&grid, &seeds);
    Ok(ans.to_string())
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
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn example2_part3() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q12p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "136");
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["abc"], solve, "expected digit");
    }
}
