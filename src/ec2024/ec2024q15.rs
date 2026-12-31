//! [ec](https://everybody.codes/event/2024/quests/15)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 15,
        title: "From the Herbalist's Diary",
        solution: ("188", "506", "1516"),
        example_solutions: vec![("26", "38", "0")],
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
    if input.is_empty() {
        return Err("empty input".to_owned());
    }
    let width = input[0].len();
    if width == 0 {
        return Err("empty row".to_owned());
    }
    let mut grid = Vec::with_capacity(input.len());
    for (r, line) in input.iter().enumerate() {
        let bytes = line.as_bytes();
        if bytes.len() != width {
            return Err(format!("row {r} has invalid width"));
        }
        for &b in bytes {
            if !(b == b'.' || b == b'#' || b == b'~' || b.is_ascii_uppercase()) {
                return Err(format!("invalid character in row {r}"));
            }
        }
        grid.push(bytes.to_vec());
    }
    Ok(grid)
}

fn find_start(grid: &[Vec<u8>]) -> Result<(usize, usize), String> {
    let mut starts = Vec::new();
    for (c, &b) in grid[0].iter().enumerate() {
        if b == b'.' {
            starts.push(c);
        }
    }
    if starts.len() != 1 {
        return Err("expected exactly one entry point on the top edge".to_owned());
    }
    Ok((0, starts[0]))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let (sr, sc) = find_start(&grid).map_err(crate::ec::PuzzleError)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut queue = VecDeque::new();
    dist[sr][sc] = 0;
    queue.push_back((sr, sc));
    let mut best = None;
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c];
        if grid[r][c] == b'H' {
            best = Some(d);
            break;
        }
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            if nr < rows && nc < cols && grid[nr][nc] != b'#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    match best {
        Some(d) => Ok((d * 2).to_string()),
        None => Err("herb H not reachable".into()),
    }
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let (sr, sc) = find_start(&grid).map_err(crate::ec::PuzzleError)?;
    let rows = grid.len();
    let cols = grid[0].len();

    // Assign one bit to every distinct herb type present on the map.
    let mut type_bit = [0u32; 256];
    let mut types = 0usize;
    for row in &grid {
        for &b in row {
            if b.is_ascii_uppercase() && type_bit[b as usize] == 0 {
                types += 1;
                if types > 31 {
                    return Err("too many herb types".into());
                }
                type_bit[b as usize] = 1 << (types - 1);
            }
        }
    }
    let full_mask = (1u32 << types) - 1;
    let masks = 1usize << types;

    let start_idx = sr * cols + sc;
    let mut dist = vec![-1i32; rows * cols * masks];
    let mut queue = VecDeque::new();
    dist[start_idx * masks] = 0;
    queue.push_back((start_idx, 0u32));
    while let Some((idx, mask)) = queue.pop_front() {
        if idx == start_idx && mask == full_mask {
            return Ok(dist[idx * masks + mask as usize].to_string());
        }
        let d = dist[idx * masks + mask as usize];
        let r = idx / cols;
        let c = idx % cols;
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            if nr >= rows || nc >= cols {
                continue;
            }
            let cell = grid[nr][nc];
            if cell == b'#' || cell == b'~' {
                continue;
            }
            let nidx = nr * cols + nc;
            let nmask = if cell.is_ascii_uppercase() {
                mask | type_bit[cell as usize]
            } else {
                mask
            };
            let slot = nidx * masks + nmask as usize;
            if dist[slot] == -1 {
                dist[slot] = d + 1;
                queue.push_back((nidx, nmask));
            }
        }
    }
    Err("cannot collect all herbs and return to start".into())
}

fn bfs_distances(grid: &[Vec<u8>], sr: usize, sc: usize) -> Vec<u32> {
    let rows = grid.len();
    let cols = grid[0].len();
    let cell_count = rows * cols;
    let mut dist = vec![u32::MAX; cell_count];
    let mut queue = vec![0usize; cell_count];
    let mut head = 0usize;
    let mut tail = 0usize;
    let start = sr * cols + sc;
    dist[start] = 0;
    queue[tail] = start;
    tail += 1;
    while head < tail {
        let cur = queue[head];
        head += 1;
        let r = cur / cols;
        let c = cur % cols;
        let nd = dist[cur] + 1;
        let mut try_push = |nr: usize, nc: usize| {
            let nidx = nr * cols + nc;
            let cell = grid[nr][nc];
            if dist[nidx] == u32::MAX && cell != b'#' && cell != b'~' {
                dist[nidx] = nd;
                queue[tail] = nidx;
                tail += 1;
            }
        };
        if r > 0 {
            try_push(r - 1, c);
        }
        if r + 1 < rows {
            try_push(r + 1, c);
        }
        if c > 0 {
            try_push(r, c - 1);
        }
        if c + 1 < cols {
            try_push(r, c + 1);
        }
    }
    dist
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input).map_err(crate::ec::PuzzleError)?;
    let (sr, sc) = find_start(&grid).map_err(crate::ec::PuzzleError)?;
    let cols = grid[0].len();

    // Assign a type index to every distinct herb type.
    let mut type_idx = [usize::MAX; 256];
    let mut type_count = 0usize;
    let mut nodes: Vec<(usize, usize)> = vec![(sr, sc)];
    let mut node_type: Vec<usize> = vec![usize::MAX];
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell.is_ascii_uppercase() {
                if type_idx[cell as usize] == usize::MAX {
                    type_idx[cell as usize] = type_count;
                    type_count += 1;
                }
                nodes.push((r, c));
                node_type.push(type_idx[cell as usize]);
            }
        }
    }
    if type_count == 0 {
        return Ok("0".to_owned());
    }
    if type_count > 20 {
        return Err("too many herb types".into());
    }

    // All-pairs shortest distances between the start and every herb cell.
    let node_count = nodes.len();
    let mut dist = vec![vec![0u32; node_count]; node_count];
    for (i, &(r, c)) in nodes.iter().enumerate() {
        let d = bfs_distances(&grid, r, c);
        for (j, &(nr, nc)) in nodes.iter().enumerate() {
            dist[i][j] = d[nr * cols + nc];
        }
    }

    // Group herb nodes by type and prune dominated locations.
    // A location b of type t is useless if another location a of the same type
    // is at least as close to every other-type terminal (and the start).
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); type_count];
    for i in 1..node_count {
        groups[node_type[i]].push(i);
    }
    let mut kept_nodes: Vec<usize> = Vec::new();
    let mut kept_type: Vec<usize> = Vec::new();
    let mut kept_groups: Vec<Vec<usize>> = vec![Vec::new(); type_count];
    for t in 0..type_count {
        let others: Vec<usize> = (0..node_count)
            .filter(|&i| i == 0 || node_type[i] != t)
            .collect();
        for &b in &groups[t] {
            let mut dominated = false;
            for &a in &groups[t] {
                if a == b {
                    continue;
                }
                let mut ok = true;
                let mut strict = false;
                for &x in &others {
                    let da = dist[a][x];
                    let db = dist[b][x];
                    if da > db {
                        ok = false;
                        break;
                    }
                    if da < db {
                        strict = true;
                    }
                }
                if ok && (strict || a < b) {
                    dominated = true;
                    break;
                }
            }
            if !dominated {
                let local = kept_nodes.len();
                kept_nodes.push(b);
                kept_type.push(t);
                kept_groups[t].push(local);
            }
        }
    }

    let kept_count = kept_nodes.len();
    let masks = 1usize << type_count;
    let full_mask = masks - 1;
    let inf = u32::MAX / 4;
    let mut dp = vec![inf; masks * kept_count];
    let mut dist_start = vec![inf; kept_count];
    let mut dist_kept = vec![vec![0u32; kept_count]; kept_count];
    for i in 0..kept_count {
        let oi = kept_nodes[i];
        dist_start[i] = dist[0][oi];
        for j in 0..kept_count {
            dist_kept[i][j] = dist[oi][kept_nodes[j]];
        }
    }
    for i in 0..kept_count {
        let bit = 1usize << kept_type[i];
        if dist_start[i] != u32::MAX {
            dp[bit * kept_count + i] = dist_start[i];
        }
    }

    for mask in 1..=full_mask {
        let base = mask * kept_count;
        let remaining = full_mask ^ mask;
        for i in 0..kept_count {
            let val = dp[base + i];
            if val == inf {
                continue;
            }
            let mut rem = remaining;
            while rem != 0 {
                let bit = rem.isolate_lowest_one();
                let t = bit.trailing_zeros() as usize;
                let next_base = (mask | bit) * kept_count;
                for &j in &kept_groups[t] {
                    let d = dist_kept[i][j];
                    if d == u32::MAX {
                        continue;
                    }
                    let cand = val + d;
                    if cand < dp[next_base + j] {
                        dp[next_base + j] = cand;
                    }
                }
                rem ^= bit;
            }
        }
    }

    let full_base = full_mask * kept_count;
    let mut best = inf;
    for i in 0..kept_count {
        if dp[full_base + i] != inf && dist_start[i] != u32::MAX {
            best = best.min(dp[full_base + i] + dist_start[i]);
        }
    }
    if best == inf {
        Err("cannot collect all herbs and return to start".into())
    } else {
        Ok(best.to_string())
    }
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
    fn example1_part3() {
        let input = [
            "##########.##########",
            "#...................#",
            "#.###.##.###.##.#.#.#",
            "#..A#.#..~~~....#A#.#",
            "#.#...#.~~~~~...#.#.#",
            "#.#.#.#.~~~~~.#.#.#.#",
            "#...#.#.B~~~B.#.#...#",
            "#...#....BBB..#....##",
            "#C............#....C#",
            "#####################",
        ];
        assert_eq!(solve(&input, 3).unwrap(), "38");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
