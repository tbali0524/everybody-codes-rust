//! [ec](https://everybody.codes/event/2026/quests/5)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 5,
        title: "The Cartograffity",
        solution: ("1033", "1442", "8971"),
        example_solutions: vec![("137", "69", "14")],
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

type StrInput<'a> = &'a [&'a str];

fn parse_grid<'a>(input: StrInput<'a>) -> Result<Vec<&'a [u8]>, String> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let rows = input.len();
    let cols = input[0].len();
    if rows % 2 == 0 || cols % 2 == 0 {
        return Err("grid dimensions must be odd".into());
    }
    if input
        .iter()
        .any(|line| line.len() != cols || line.bytes().any(|b| b != b'0' && b != b'1'))
    {
        return Err("invalid grid row".into());
    }
    Ok(input.iter().map(|line| line.as_bytes()).collect())
}

fn reconstruct_land(grid: &[&[u8]]) -> Vec<bool> {
    let rows = grid.len();
    let cols = grid[0].len();
    let idx = |r: usize, c: usize| r * cols + c;
    let mut cnt = vec![0u8; rows * cols];
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == b'1' {
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        if dr == 0 && dc == 0 {
                            continue;
                        }
                        let nr = r as i32 + dr;
                        let nc = c as i32 + dc;
                        if nr >= 0 && nr < rows as i32 && nc >= 0 && nc < cols as i32 {
                            cnt[idx(nr as usize, nc as usize)] += 1;
                        }
                    }
                }
            }
        }
    }
    let mut land = vec![false; rows * cols];
    let mut queue = VecDeque::new();
    let center_r = rows / 2;
    let center_c = cols / 2;
    let center = idx(center_r, center_c);
    land[center] = true;
    queue.push_back((center_r, center_c));

    let trigger = |r: usize,
                   c: usize,
                   land: &mut [bool],
                   cnt: &mut [u8],
                   queue: &mut VecDeque<(usize, usize)>| {
        let is_dark = grid[r][c] == b'1';
        for dr in -1i32..=1 {
            for dc in -1i32..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                    continue;
                }
                let n = idx(nr as usize, nc as usize);
                if !is_dark {
                    cnt[n] += 1;
                }
                if !land[n] && cnt[n] >= 5 {
                    land[n] = true;
                    queue.push_back((nr as usize, nc as usize));
                }
            }
        }
    };

    trigger(center_r, center_c, &mut land, &mut cnt, &mut queue);
    while let Some((r, c)) = queue.pop_front() {
        trigger(r, c, &mut land, &mut cnt, &mut queue);
    }
    land
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let land = reconstruct_land(&grid);
    let count = land.iter().filter(|&&v| v).count();
    Ok(count.to_string())
}

fn build_sand(grid: &[&[u8]], land: &[bool]) -> Vec<bool> {
    let rows = grid.len();
    let cols = grid[0].len();
    let idx = |r: usize, c: usize| r * cols + c;
    let mut sand = vec![false; rows * cols];
    // Initial coastline: any land cell adjacent (8-neighbourhood) to water.
    for r in 0..rows {
        for c in 0..cols {
            let pos = idx(r, c);
            if !land[pos] {
                continue;
            }
            let mut touches_water = false;
            'outer: for dr in -1i32..=1 {
                for dc in -1i32..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nr = r as i32 + dr;
                    let nc = c as i32 + dc;
                    if nr < 0
                        || nr >= rows as i32
                        || nc < 0
                        || nc >= cols as i32
                        || !land[idx(nr as usize, nc as usize)]
                    {
                        touches_water = true;
                        break 'outer;
                    }
                }
            }
            if touches_water {
                sand[pos] = true;
            }
        }
    }
    let mut cnt = vec![0u8; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            let pos = idx(r, c);
            if !land[pos] || sand[pos] {
                continue;
            }
            let mut n = 0u8;
            for dr in -1i32..=1 {
                for dc in -1i32..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nr = r as i32 + dr;
                    let nc = c as i32 + dc;
                    if nr >= 0
                        && nr < rows as i32
                        && nc >= 0
                        && nc < cols as i32
                        && sand[idx(nr as usize, nc as usize)]
                    {
                        n += 1;
                    }
                }
            }
            cnt[pos] = n;
        }
    }
    let mut queue = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            let pos = idx(r, c);
            if land[pos] && !sand[pos] && cnt[pos] >= 5 {
                sand[pos] = true;
                queue.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        for dr in -1i32..=1 {
            for dc in -1i32..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                    continue;
                }
                let nr = nr as usize;
                let nc = nc as usize;
                let n = idx(nr, nc);
                if land[n] && !sand[n] {
                    cnt[n] += 1;
                    if cnt[n] >= 5 {
                        sand[n] = true;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
    }
    sand
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let land = reconstruct_land(&grid);
    let sand = build_sand(&grid, &land);
    let count = sand.iter().filter(|&&v| v).count();
    Ok(count.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let idx = |r: usize, c: usize| r * cols + c;
    let land = reconstruct_land(&grid);
    let sand = build_sand(&grid, &land);
    let remaining: Vec<bool> = land
        .iter()
        .enumerate()
        .map(|(i, &is_land)| is_land && !sand[i])
        .collect();
    let mut tree = vec![false; rows * cols];
    let stamp_offsets: Vec<(i32, i32)> = {
        let pattern = [".+++.", "+++++", "++X++", "+++++", ".+++."];
        let mut offsets = Vec::new();
        for (dr, row) in pattern.iter().enumerate() {
            for (dc, ch) in row.bytes().enumerate() {
                if ch == b'+' {
                    offsets.push((dr as i32 - 2, dc as i32 - 2));
                }
            }
        }
        offsets
    };
    for r in 0..rows {
        for c in 0..cols {
            let pos = idx(r, c);
            if !remaining[pos] || tree[pos] {
                continue;
            }
            let mut fits = true;
            for &(dr, dc) in &stamp_offsets {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                    fits = false;
                    break;
                }
                let n = idx(nr as usize, nc as usize);
                if !remaining[n] && !tree[n] {
                    fits = false;
                    break;
                }
            }
            if fits {
                tree[pos] = true;
            }
        }
    }
    for _ in 0..2 {
        let mut to_add = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let pos = idx(r, c);
                if !remaining[pos] || tree[pos] {
                    continue;
                }
                let mut tree_neighbours = 0;
                let mut has_sand_neighbour = false;
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        if dr == 0 && dc == 0 {
                            continue;
                        }
                        let nr = r as i32 + dr;
                        let nc = c as i32 + dc;
                        if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                            continue;
                        }
                        let n = idx(nr as usize, nc as usize);
                        if sand[n] {
                            has_sand_neighbour = true;
                        }
                        if tree[n] {
                            tree_neighbours += 1;
                        }
                    }
                }
                if tree_neighbours >= 4 && !has_sand_neighbour {
                    to_add.push(pos);
                }
            }
        }
        for pos in to_add {
            tree[pos] = true;
        }
    }
    let count = tree.iter().filter(|&&v| v).count();
    Ok(count.to_string())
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

    #[test]
    fn invalid() {
        test_invalid_msg(&["01", "10"], solve, "odd");
    }
}
