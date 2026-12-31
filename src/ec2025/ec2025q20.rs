//! [ec](https://everybody.codes/event/2025/quests/20)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 20,
        title: "Dream in Triangles",
        solution: ("120", "575", "474"),
        example_solutions: vec![("7", "32", "23"), ("0", "0", "0"), ("0", "0", "0")],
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
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if rows.is_empty() {
        return Err("empty input".into());
    }
    let width = 2 * rows.len() - 1;
    let mut grid = Vec::with_capacity(rows.len());
    for (r, row) in rows.iter().enumerate() {
        if row.len() != width || !row.is_ascii() {
            return Err("invalid row width".into());
        }
        if !row
            .bytes()
            .all(|b| matches!(b, b'T' | b'#' | b'.' | b'S' | b'E'))
        {
            return Err("invalid character".into());
        }
        for c in 0..r {
            if row.as_bytes()[c] != b'.' {
                return Err("invalid outer area".into());
            }
        }
        for c in width - r..width {
            if row.as_bytes()[c] != b'.' {
                return Err("invalid outer area".into());
            }
        }
        grid.push(row.bytes().collect());
    }
    Ok(grid)
}

fn is_traversable(cell: u8) -> bool {
    matches!(cell, b'T' | b'S' | b'E')
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let rcount = grid.len();
    let width = 2 * rcount - 1;
    let mut pairs: u64 = 0;
    for r in 0..rcount {
        let start = r;
        let end = width - 1 - r;
        for c in start..end {
            if grid[r][c] == b'T' && grid[r][c + 1] == b'T' {
                pairs += 1;
            }
        }
        if r + 1 < rcount {
            let mut c = start + 1;
            while c < end {
                if grid[r][c] == b'T' && grid[r + 1][c] == b'T' {
                    pairs += 1;
                }
                c += 2;
            }
        }
    }
    Ok(pairs.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let rcount = grid.len();
    let width = 2 * rcount - 1;
    let mut start: Option<(usize, usize)> = None;
    let mut end: Option<(usize, usize)> = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate().skip(r).take(width - 2 * r) {
            match cell {
                b'S' => {
                    if start.is_some() {
                        return Err("multiple start cells".into());
                    }
                    start = Some((r, c));
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple end cells".into());
                    }
                    end = Some((r, c));
                }
                _ => {}
            }
        }
    }
    let (sr, sc) = start.ok_or("missing start cell")?;
    let (er, ec) = end.ok_or("missing end cell")?;
    let mut dist = vec![vec![-1i32; width]; rcount];
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    dist[sr][sc] = 0;
    queue.push_back((sr, sc));
    while let Some((r, c)) = queue.pop_front() {
        if r == er && c == ec {
            return Ok(dist[r][c].to_string());
        }
        let next_dist = dist[r][c] + 1;
        let mut neighbors: [(isize, isize); 3] = [(-1, -1), (-1, -1), (-1, -1)];
        let mut ncount = 0;
        if c > r {
            neighbors[ncount] = (r as isize, c as isize - 1);
            ncount += 1;
        }
        if c + 1 < width - r {
            neighbors[ncount] = (r as isize, c as isize + 1);
            ncount += 1;
        }
        if (c - r) % 2 == 0 {
            if r > 0 {
                neighbors[ncount] = (r as isize - 1, c as isize);
                ncount += 1;
            }
        } else if r + 1 < rcount && c + 1 + r < width {
            neighbors[ncount] = (r as isize + 1, c as isize);
            ncount += 1;
        }
        for &(nr, nc) in &neighbors[..ncount] {
            let (nr, nc) = (nr as usize, nc as usize);
            if dist[nr][nc] == -1 && is_traversable(grid[nr][nc]) {
                dist[nr][nc] = next_dist;
                queue.push_back((nr, nc));
            }
        }
    }
    Err("no path".into())
}

fn rotate_cw(r: usize, c: usize, n: usize) -> (usize, usize) {
    let j = c - r;
    let r2 = j / 2;
    let c2 = if j % 2 == 0 {
        2 * n - 2 * r - j / 2 - 2
    } else {
        2 * n - 2 * r - j / 2 - 3
    };
    (r2, c2)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let n = grid.len();
    let width = 2 * n - 1;
    let mut start: Option<(usize, usize)> = None;
    let mut end: Option<(usize, usize)> = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate().skip(r).take(width - 2 * r) {
            match cell {
                b'S' => {
                    if start.is_some() {
                        return Err("multiple start cells".into());
                    }
                    start = Some((r, c));
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple end cells".into());
                    }
                    end = Some((r, c));
                }
                _ => {}
            }
        }
    }
    let (sr, sc) = start.ok_or("missing start cell")?;
    let (er, ec) = end.ok_or("missing end cell")?;
    let mut inverse = vec![vec![(0usize, 0usize); width]; n];
    for r in 0..n {
        for c in r..width - r {
            let (rr, cc) = rotate_cw(r, c, n);
            inverse[rr][cc] = (r, c);
        }
    }
    let mut dist = vec![vec![-1i32; width]; n];
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    dist[sr][sc] = 0;
    queue.push_back((sr, sc));
    while let Some((r, c)) = queue.pop_front() {
        if r == er && c == ec {
            return Ok(dist[r][c].to_string());
        }
        let next_dist = dist[r][c] + 1;
        let mut candidates: [(usize, usize); 4] = [(r, c); 4];
        let mut count = 0;
        candidates[count] = (r, c);
        count += 1;
        if c > r {
            candidates[count] = (r, c - 1);
            count += 1;
        }
        if c + 1 < width - r {
            candidates[count] = (r, c + 1);
            count += 1;
        }
        if (c - r) % 2 == 0 {
            if r > 0 {
                candidates[count] = (r - 1, c);
                count += 1;
            }
        } else if r + 1 < n && c + 1 + r < width {
            candidates[count] = (r + 1, c);
            count += 1;
        }
        for &(tr, tc) in &candidates[..count] {
            let (nr, nc) = inverse[tr][tc];
            if dist[nr][nc] == -1 && is_traversable(grid[nr][nc]) {
                dist[nr][nc] = next_dist;
                queue.push_back((nr, nc));
            }
        }
    }
    Err("no path".into())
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
        test_invalid(&["bad"], solve);
    }
}
