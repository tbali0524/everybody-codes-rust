//! [ec](https://everybody.codes/event/2024/quests/18)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 18,
        title: "The Ring",
        solution: ("101", "1879", "219409"),
        example_solutions: vec![("11", "21", "12")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part".into()),
    }
}

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<u8>>, String> {
    if input.is_empty() || input[0].is_empty() {
        return Err("empty input".into());
    }
    let width = input[0].len();
    let mut grid = Vec::with_capacity(input.len());
    for (r, line) in input.iter().enumerate() {
        if line.len() != width {
            return Err(format!("invalid row width at row {r}"));
        }
        for &b in line.as_bytes() {
            if !matches!(b, b'#' | b'.' | b'P') {
                return Err(format!("invalid character at row {r}"));
            }
        }
        grid.push(line.as_bytes().to_vec());
    }
    Ok(grid)
}

fn find_entry(grid: &[Vec<u8>]) -> Result<(usize, usize), String> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut entry = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'.' && (r == 0 || c == 0 || r + 1 == rows || c + 1 == cols) {
                if entry.is_some() {
                    return Err("multiple edge entries".into());
                }
                entry = Some((r, c));
            }
        }
    }
    entry.ok_or_else(|| "no edge entry".into())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let (sr, sc) = find_entry(&grid).map_err(crate::ec::PuzzleError)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut queue = VecDeque::new();
    dist[sr][sc] = 0;
    queue.push_back((sr, sc));
    let mut max_dist = 0usize;
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c];
        if grid[r][c] == b'P' {
            max_dist = max_dist.max(d);
        }
        let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] != b'#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    Ok(max_dist.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let mut sources = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'.' && (r == 0 || c == 0 || r + 1 == rows || c + 1 == cols) {
                sources.push((r, c));
            }
        }
    }
    if sources.is_empty() {
        return Err("no edge entries".into());
    }
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut queue = VecDeque::new();
    for &(r, c) in &sources {
        dist[r][c] = 0;
        queue.push_back((r, c));
    }
    let mut max_dist = 0usize;
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c];
        if grid[r][c] == b'P' {
            max_dist = max_dist.max(d);
        }
        let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] != b'#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    Ok(max_dist.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let cells = rows * cols;
    let mut palms = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'P' {
                palms.push(r * cols + c);
            }
        }
    }
    if palms.is_empty() {
        return Err("no palms".into());
    }
    let mut sum = vec![0u64; cells];
    let mut dist = vec![usize::MAX; cells];
    let mut queue = VecDeque::new();
    for &palm in &palms {
        dist.fill(usize::MAX);
        queue.clear();
        dist[palm] = 0;
        queue.push_back(palm);
        while let Some(pos) = queue.pop_front() {
            let d = dist[pos];
            sum[pos] += d as u64;
            let r = pos / cols;
            let c = pos % cols;
            let neighbors: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
            for (dr, dc) in neighbors {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                let np = nr * cols + nc;
                if grid[nr][nc] != b'#' && dist[np] == usize::MAX {
                    dist[np] = d + 1;
                    queue.push_back(np);
                }
            }
        }
    }
    let mut best = u64::MAX;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'.' {
                best = best.min(sum[r * cols + c]);
            }
        }
    }
    if best == u64::MAX {
        return Err("no channel segment for well".into());
    }
    Ok(best.to_string())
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
