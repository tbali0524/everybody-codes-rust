//! [ec](https://everybody.codes/event/2024/quests/20)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 20,
        title: "Gliding Finale",
        solution: ("1034", "560", "768792"),
        example_solutions: vec![("1045", "24", "768790")],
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
            if !matches!(b, b'#' | b'.' | b'+' | b'-' | b'S' | b'A' | b'B' | b'C') {
                return Err(format!("invalid character at row {r}"));
            }
        }
        grid.push(line.as_bytes().to_vec());
    }
    Ok(grid)
}

fn cell_gain(b: u8) -> i64 {
    match b {
        b'+' => 1,
        b'-' => -2,
        _ => -1,
    }
}

fn best_gain(grid: &[Vec<u8>], steps: usize) -> Result<i64, String> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut start = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                if start.is_some() {
                    return Err("multiple starts".into());
                }
                start = Some((r, c));
            }
        }
    }
    let (sr, sc) = start.ok_or("no start")?;
    const NEG: i64 = i64::MIN / 4;
    let dirs: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
    let state_count = rows * cols * 4;
    let idx = |r: usize, c: usize, d: usize| (r * cols + c) * 4 + d;
    let mut dp = vec![NEG; state_count];
    let mut next = vec![NEG; state_count];
    for d in 0..4 {
        let nr = sr as isize + dirs[d].0;
        let nc = sc as isize + dirs[d].1;
        if nr >= 0 && nc >= 0 && nr < rows as isize && nc < cols as isize {
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] != b'#' {
                dp[idx(nr, nc, d)] = cell_gain(grid[nr][nc]);
            }
        }
    }
    for _ in 1..steps {
        next.fill(NEG);
        for r in 0..rows {
            for c in 0..cols {
                for d in 0..4 {
                    let val = dp[idx(r, c, d)];
                    if val == NEG {
                        continue;
                    }
                    for nd in 0..4 {
                        if nd == (d + 2) % 4 {
                            continue;
                        }
                        let nr = r as isize + dirs[nd].0;
                        let nc = c as isize + dirs[nd].1;
                        if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                            continue;
                        }
                        let (nr, nc) = (nr as usize, nc as usize);
                        if grid[nr][nc] == b'#' {
                            continue;
                        }
                        let cand = val + cell_gain(grid[nr][nc]);
                        let target = &mut next[idx(nr, nc, nd)];
                        if cand > *target {
                            *target = cand;
                        }
                    }
                }
            }
        }
        std::mem::swap(&mut dp, &mut next);
    }
    dp.into_iter()
        .max()
        .filter(|&v| v != NEG)
        .ok_or_else(|| "no route".into())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let gain = best_gain(&grid, 100).map_err(crate::ec::PuzzleError)?;
    Ok((1000 + gain).to_string())
}

fn next_progress(cell: u8, progress: usize) -> usize {
    match (cell, progress) {
        (b'A', 0) => 1,
        (b'B', 1) => 2,
        (b'C', 2) => 3,
        _ => progress,
    }
}

fn min_checkpoint_time(grid: &[Vec<u8>]) -> Result<usize, String> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut start = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                if start.is_some() {
                    return Err("multiple starts".into());
                }
                start = Some((r, c));
            }
        }
    }
    let (sr, sc) = start.ok_or("no start")?;
    const NEG: i32 = i32::MIN / 4;
    let dirs: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
    let cell_index = |r: usize, c: usize, d: usize, p: usize| (((p * rows + r) * cols + c) * 4) + d;
    let state_count = 4 * rows * cols * 4;
    let mut dp = vec![NEG; state_count];
    let mut next = vec![NEG; state_count];
    for d in 0..4 {
        let nr = sr as isize + dirs[d].0;
        let nc = sc as isize + dirs[d].1;
        if nr >= 0 && nc >= 0 && nr < rows as isize && nc < cols as isize {
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] != b'#' {
                let p = next_progress(grid[nr][nc], 0);
                dp[cell_index(nr, nc, d, p)] = cell_gain(grid[nr][nc]) as i32;
            }
        }
    }
    let mut time = 1usize;
    loop {
        for d in 0..4 {
            if dp[cell_index(sr, sc, d, 3)] >= 0 {
                return Ok(time);
            }
        }
        next.fill(NEG);
        let mut any = false;
        for p in 0..4 {
            for r in 0..rows {
                for c in 0..cols {
                    let base = ((p * rows + r) * cols + c) * 4;
                    for d in 0..4 {
                        let val = dp[base + d];
                        if val == NEG {
                            continue;
                        }
                        for nd in 0..4 {
                            if nd == (d + 2) % 4 {
                                continue;
                            }
                            let nr = r as isize + dirs[nd].0;
                            let nc = c as isize + dirs[nd].1;
                            if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                                continue;
                            }
                            let (nr, nc) = (nr as usize, nc as usize);
                            let cell = grid[nr][nc];
                            if cell == b'#' {
                                continue;
                            }
                            let np = next_progress(cell, p);
                            let cand = val + cell_gain(cell) as i32;
                            let target = &mut next[cell_index(nr, nc, nd, np)];
                            if cand > *target {
                                *target = cand;
                                any = true;
                            }
                        }
                    }
                }
            }
        }
        if !any {
            return Err("no route visiting all checkpoints".into());
        }
        std::mem::swap(&mut dp, &mut next);
        time += 1;
        if time > 2_000_000 {
            return Err("no route visiting all checkpoints".into());
        }
    }
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let t = min_checkpoint_time(&grid).map_err(crate::ec::PuzzleError)?;
    Ok(t.to_string())
}

fn max_south_distance(grid: &[Vec<u8>], start_altitude: i64) -> Result<i64, String> {
    let period = grid.len();
    let cols = grid[0].len();
    let mut start_c = None;
    for (c, &ch) in grid[0].iter().enumerate() {
        if ch == b'S' {
            start_c = Some(c);
        }
    }
    let start_c = start_c.ok_or("no start in first row")?;
    const INF: i64 = i64::MAX / 4;
    let cell_cost = |r: usize, c: usize| -> Option<i64> {
        let ch = grid[r % period][c];
        if ch == b'#' {
            None
        } else {
            Some(-cell_gain(ch))
        }
    };
    let mut cur_s = vec![INF; cols];
    let mut cur_e = vec![INF; cols];
    let mut cur_w = vec![INF; cols];
    cur_s[start_c] = 0;
    let mut acc = 0i64;
    for (c, slot) in cur_e.iter_mut().enumerate().skip(start_c + 1) {
        match cell_cost(0, c) {
            Some(k) => {
                acc += k;
                *slot = acc;
            }
            None => break,
        }
    }
    acc = 0;
    for c in (0..start_c).rev() {
        match cell_cost(0, c) {
            Some(k) => {
                acc += k;
                cur_w[c] = acc;
            }
            None => break,
        }
    }
    let target_altitude = start_altitude;
    let mut best: i64 = 0;
    let mut next_s = vec![INF; cols];
    let mut next_e = vec![INF; cols];
    let mut next_w = vec![INF; cols];
    let mut r = 1usize;
    loop {
        next_s.fill(INF);
        next_e.fill(INF);
        next_w.fill(INF);
        let mut any = false;
        for c in 0..cols {
            let k = match cell_cost(r, c) {
                Some(k) => k,
                None => continue,
            };
            let prev = cur_s[c].min(cur_e[c]).min(cur_w[c]);
            if prev < INF {
                let nv = prev + k;
                if nv == target_altitude {
                    best = best.max(r as i64);
                } else if nv < target_altitude {
                    next_s[c] = nv;
                    any = true;
                }
            }
        }
        for c in 1..cols {
            let k = match cell_cost(r, c) {
                Some(k) => k,
                None => continue,
            };
            let src = next_s[c - 1].min(next_e[c - 1]);
            if src < INF {
                let nv = src + k;
                if nv == target_altitude {
                    best = best.max(r as i64);
                } else if nv < target_altitude && nv < next_e[c] {
                    next_e[c] = nv;
                    any = true;
                }
            }
        }
        for c in (0..cols - 1).rev() {
            let k = match cell_cost(r, c) {
                Some(k) => k,
                None => continue,
            };
            let src = next_s[c + 1].min(next_w[c + 1]);
            if src < INF {
                let nv = src + k;
                if nv == target_altitude {
                    best = best.max(r as i64);
                } else if nv < target_altitude && nv < next_w[c] {
                    next_w[c] = nv;
                    any = true;
                }
            }
        }
        if !any {
            break;
        }
        std::mem::swap(&mut cur_s, &mut next_s);
        std::mem::swap(&mut cur_e, &mut next_e);
        std::mem::swap(&mut cur_w, &mut next_w);
        r += 1;
    }
    Ok(best)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let best = max_south_distance(&grid, 384_400).map_err(crate::ec::PuzzleError)?;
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
    fn example2_part2() {
        let input_s = std::fs::read_to_string("input/2024/ec2024q20p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 2).unwrap(), "78");
    }

    #[test]
    fn example3_part2() {
        let input_s = std::fs::read_to_string("input/2024/ec2024q20p2ex3.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 2).unwrap(), "206");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
