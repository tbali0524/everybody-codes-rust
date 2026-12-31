//! [ec](https://everybody.codes/event/2026/quests/17)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 17,
        title: "The Lavairynth",
        solution: ("158", "6216", "2608"),
        example_solutions: vec![("21", "94", "31")],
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

fn parse_grid<'a>(input: PuzzleInput<'a>) -> Result<Vec<&'a [u8]>, String> {
    let rows: Vec<&[u8]> = input
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|&line| line.trim().as_bytes())
        .collect();
    if rows.is_empty() {
        return Err("empty grid".into());
    }
    let width = rows[0].len();
    if width == 0 {
        return Err("empty row".into());
    }
    for (r, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err(format!("row {r} has inconsistent width"));
        }
        for &cell in row.iter() {
            if cell != b'#' && cell != b'.' {
                return Err(format!("invalid cell in row {r}"));
            }
        }
    }
    Ok(rows)
}

fn shortest_path(grid: &[&[u8]]) -> Result<usize, String> {
    let height = grid.len();
    let width = grid[0].len();
    if grid[0][0] != b'#' || grid[height - 1][width - 1] != b'#' {
        return Err("start or target is not passable".into());
    }
    let mut dist = vec![usize::MAX; height * width];
    let mut queue = VecDeque::new();
    dist[0] = 0;
    queue.push_back((0usize, 0usize));
    while let Some((r, c)) = queue.pop_front() {
        if r == height - 1 && c == width - 1 {
            return Ok(dist[r * width + c]);
        }
        let d = dist[r * width + c];
        for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= height as isize || nc >= width as isize {
                continue;
            }
            let nr = nr as usize;
            let nc = nc as usize;
            let idx = nr * width + nc;
            if grid[nr][nc] == b'#' && dist[idx] == usize::MAX {
                dist[idx] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    Err("no path from start to target".into())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let ans = shortest_path(&grid)?;
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut ans = 0usize;
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                continue;
            }
            for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0
                    || nc < 0
                    || nr >= height as isize
                    || nc >= width as isize
                    || grid[nr as usize][nc as usize] == b'.'
                {
                    ans += 1;
                }
            }
        }
    }
    Ok(ans.to_string())
}

#[derive(Clone, Copy)]
struct BoundaryEdge {
    to: (usize, usize),
    cell: (usize, usize),
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();
    if grid[0][0] != b'#' || grid[height - 1][width - 1] != b'#' {
        return Err("start or target cell is not part of the crust".into());
    }
    let mut edges: Vec<BoundaryEdge> = Vec::new();
    let vertex_id = |x: usize, y: usize| y * (width + 1) + x;
    let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); (height + 1) * (width + 1)];
    let add_edge = |from: (usize, usize),
                    to: (usize, usize),
                    cell: (usize, usize),
                    edges: &mut Vec<BoundaryEdge>,
                    outgoing: &mut Vec<Vec<usize>>| {
        let idx = edges.len();
        edges.push(BoundaryEdge { to, cell });
        outgoing[vertex_id(from.0, from.1)].push(idx);
    };
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                continue;
            }
            // Directed clockwise boundary edges, keeping the crust on the right.
            if r == 0 || grid[r - 1][c] != b'#' {
                add_edge((c, r), (c + 1, r), (r, c), &mut edges, &mut outgoing);
            }
            if c + 1 == width || grid[r][c + 1] != b'#' {
                add_edge(
                    (c + 1, r),
                    (c + 1, r + 1),
                    (r, c),
                    &mut edges,
                    &mut outgoing,
                );
            }
            if r + 1 == height || grid[r + 1][c] != b'#' {
                add_edge(
                    (c + 1, r + 1),
                    (c, r + 1),
                    (r, c),
                    &mut edges,
                    &mut outgoing,
                );
            }
            if c == 0 || grid[r][c - 1] != b'#' {
                add_edge((c, r + 1), (c, r), (r, c), &mut edges, &mut outgoing);
            }
        }
    }
    if edges.is_empty() {
        return Err("no exposed edges".into());
    }
    let mut succ = vec![usize::MAX; edges.len()];
    for (i, edge) in edges.iter().enumerate() {
        let candidates = &outgoing[vertex_id(edge.to.0, edge.to.1)];
        // At a diagonal touch, stay on the boundary of the same square.
        if let Some(&next) = candidates.iter().find(|&&j| edges[j].cell == edge.cell) {
            succ[i] = next;
        } else if candidates.len() == 1 {
            succ[i] = candidates[0];
        } else {
            return Err("ambiguous boundary continuation".into());
        }
    }
    let start_edges = &outgoing[vertex_id(0, 0)];
    if start_edges.len() != 1 {
        return Err("start corner is not on a single boundary edge".into());
    }
    let start_edge = start_edges[0];
    let target = (width, height);
    let mut cur = start_edge;
    let mut steps = 0usize;
    let mut target_dist: Option<usize> = None;
    loop {
        steps += 1;
        if edges[cur].to == target && target_dist.is_none() {
            target_dist = Some(steps);
        }
        cur = succ[cur];
        if cur == start_edge {
            break;
        }
        if steps > edges.len() {
            return Err("boundary does not close".into());
        }
    }
    let loop_len = steps;
    if loop_len != edges.len() {
        return Err("exposed edges do not form a single loop".into());
    }
    let d = target_dist.ok_or("target corner is not on the boundary loop")?;
    let ans = d.min(loop_len - d);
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
    fn invalid() {
        test_invalid(&["bad"], solve);
    }
}
