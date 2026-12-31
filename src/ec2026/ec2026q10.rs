//! [ec](https://everybody.codes/event/2026/quests/10)

use std::collections::HashMap;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 10,
        title: "The Phantasmagorithm",
        solution: ("61", "137366", "14176470564368"),
        example_solutions: vec![("29", "53", "13314695352588")],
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

fn dir_index(ch: char) -> Option<usize> {
    match ch {
        '^' => Some(0),
        '>' => Some(1),
        'v' => Some(2),
        '<' => Some(3),
        _ => None,
    }
}

type GhostTuple = (i64, i64, usize);
type CaveData = (Vec<Vec<u8>>, Vec<GhostTuple>);
type CaveWithLimit = (Vec<Vec<u8>>, Vec<GhostTuple>, u128);

fn parse_cave(input: PuzzleInput) -> Result<CaveData, crate::ec::PuzzleError> {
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
        return Err("non-rectangular map".into());
    }
    let mut grid = Vec::with_capacity(lines.len());
    let mut ghosts = Vec::new();
    for (r, line) in lines.iter().enumerate() {
        let mut row = Vec::with_capacity(width);
        for (c, ch) in line.chars().enumerate() {
            if let Some(d) = dir_index(ch) {
                ghosts.push((r as i64, c as i64, d));
                row.push(b'.');
            } else if ch == '#' || ch == '.' {
                row.push(ch as u8);
            } else {
                return Err("invalid map character".into());
            }
        }
        grid.push(row);
    }
    Ok((grid, ghosts))
}

fn simulate_cave(
    grid: &[Vec<u8>],
    mut ghosts: Vec<(i64, i64, usize)>,
    rounds: usize,
) -> Result<u128, crate::ec::PuzzleError> {
    let height = grid.len() as i64;
    let width = grid[0].len() as i64;
    let dr = [-1i64, 0, 1, 0];
    let dc = [0i64, 1, 0, -1];
    let mut collisions = 0u128;
    for _round in 0..rounds {
        for ghost in &mut ghosts {
            let (r, c, d) = *ghost;
            let nr = r + dr[d];
            let nc = c + dc[d];
            if nr < 0 || nr >= height || nc < 0 || nc >= width {
                return Err("ghost left the map".into());
            }
            if grid[nr as usize][nc as usize] == b'#' {
                collisions += 1;
                ghost.2 = (d + 1) % 4;
            } else {
                ghost.0 = nr;
                ghost.1 = nc;
            }
        }
        let mut positions: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (idx, &(r, c, _)) in ghosts.iter().enumerate() {
            positions.entry((r, c)).or_default().push(idx);
        }
        for group in positions.values() {
            if group.len() >= 2 {
                collisions += group.len() as u128;
                for &idx in group {
                    ghosts[idx].2 = (ghosts[idx].2 + 2) % 4;
                }
            }
        }
    }
    Ok(collisions)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (grid, ghosts) = parse_cave(input)?;
    let ans = simulate_cave(&grid, ghosts, 10)?;
    Ok(ans.to_string())
}

struct Ghost {
    r: i64,
    c: i64,
    dir: usize,
    collisions: u128,
}

fn parse_cave_with_limit(
    input: PuzzleInput,
    default_limit: u128,
) -> Result<CaveWithLimit, crate::ec::PuzzleError> {
    let mut lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.trim().is_empty())
        .collect();
    if lines.is_empty() {
        return Err("invalid input".into());
    }
    let mut limit = default_limit;
    if let Some(last) = lines.last() {
        let trimmed = last.trim();
        if !trimmed.is_empty() && trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            limit = trimmed.parse().map_err(|_| "invalid collision limit")?;
            if limit == 0 {
                return Err("collision limit must be positive".into());
            }
            lines.pop();
        }
    }
    let width = lines.first().ok_or("invalid input")?.len();
    if width == 0 || lines.iter().any(|line| line.len() != width) {
        return Err("non-rectangular map".into());
    }
    let mut grid = Vec::with_capacity(lines.len());
    let mut ghosts = Vec::new();
    for (r, line) in lines.iter().enumerate() {
        let mut row = Vec::with_capacity(width);
        for (c, ch) in line.chars().enumerate() {
            if let Some(d) = dir_index(ch) {
                ghosts.push((r as i64, c as i64, d));
                row.push(b'.');
            } else if ch == '#' || ch == '.' {
                row.push(ch as u8);
            } else {
                return Err("invalid map character".into());
            }
        }
        grid.push(row);
    }
    Ok((grid, ghosts, limit))
}

fn simulate_until_gone(
    grid: &[Vec<u8>],
    initial: Vec<(i64, i64, usize)>,
    limit: u128,
) -> Result<u128, crate::ec::PuzzleError> {
    let height = grid.len() as i64;
    let width = grid[0].len() as i64;
    let dr = [-1i64, 0, 1, 0];
    let dc = [0i64, 1, 0, -1];
    let mut ghosts: Vec<Ghost> = initial
        .into_iter()
        .map(|(r, c, dir)| Ghost {
            r,
            c,
            dir,
            collisions: 0,
        })
        .collect();
    let mut round = 0u128;
    while !ghosts.is_empty() {
        round += 1;
        let mut alive = Vec::with_capacity(ghosts.len());
        for mut g in ghosts.drain(..) {
            let nr = g.r + dr[g.dir];
            let nc = g.c + dc[g.dir];
            if nr < 0 || nr >= height || nc < 0 || nc >= width {
                return Err("ghost left the map".into());
            }
            if grid[nr as usize][nc as usize] == b'#' {
                g.collisions += 1;
                if g.collisions >= limit {
                    continue;
                }
                g.dir = (g.dir + 1) % 4;
            } else {
                g.r = nr;
                g.c = nc;
            }
            alive.push(g);
        }
        alive.sort_by_key(|g| (g.r, g.c));
        let mut i = 0;
        while i < alive.len() {
            let mut j = i + 1;
            while j < alive.len() && alive[j].r == alive[i].r && alive[j].c == alive[i].c {
                j += 1;
            }
            if j - i >= 2 {
                for g in &mut alive[i..j] {
                    g.collisions += 1;
                    if g.collisions < limit {
                        g.dir = (g.dir + 2) % 4;
                    }
                }
            }
            i = j;
        }
        ghosts = alive.into_iter().filter(|g| g.collisions < limit).collect();
    }
    Ok(round)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (grid, ghosts, limit) = parse_cave_with_limit(input, 10000)?;
    let ans = simulate_until_gone(&grid, ghosts, limit)?;
    Ok(ans.to_string())
}

fn simulate_until_gone_fast(
    grid: &[Vec<u8>],
    initial: Vec<(i64, i64, usize)>,
    limit: u128,
) -> Result<u128, crate::ec::PuzzleError> {
    let height = grid.len() as i64;
    let width = grid[0].len() as i64;
    let dr = [-1i64, 0, 1, 0];
    let dc = [0i64, 1, 0, -1];
    let mut ghosts: Vec<Ghost> = initial
        .into_iter()
        .map(|(r, c, dir)| Ghost {
            r,
            c,
            dir,
            collisions: 0,
        })
        .collect();
    let mut round = 0u128;
    let mut history: HashMap<Vec<u32>, (u128, Vec<u128>)> = HashMap::new();
    let mut accelerate = true;
    while !ghosts.is_empty() {
        if accelerate {
            let mut key = Vec::with_capacity(ghosts.len() * 3);
            for g in &ghosts {
                key.push(g.r as u32);
                key.push(g.c as u32);
                key.push(g.dir as u32);
            }
            if let Some((prev_round, prev_collisions)) = history.get(&key) {
                let cycle_len = round - prev_round;
                let mut deltas = Vec::with_capacity(ghosts.len());
                let mut any_delta = false;
                for (g, &prev) in ghosts.iter().zip(prev_collisions.iter()) {
                    let delta = g.collisions - prev;
                    if delta > 0 {
                        any_delta = true;
                    }
                    deltas.push(delta);
                }
                if !any_delta {
                    return Err("ghosts never collide".into());
                }
                let mut cycles_to_skip = u128::MAX;
                for (g, &delta) in ghosts.iter().zip(deltas.iter()) {
                    if delta > 0 {
                        let remaining = limit - g.collisions;
                        if let Some(cycles) = (remaining - 1).checked_div(delta) {
                            cycles_to_skip = cycles_to_skip.min(cycles);
                        }
                    }
                }
                if cycles_to_skip > 0 && cycles_to_skip != u128::MAX {
                    round += cycles_to_skip * cycle_len;
                    for (g, &delta) in ghosts.iter_mut().zip(deltas.iter()) {
                        g.collisions += cycles_to_skip * delta;
                    }
                    history.clear();
                    continue;
                }
                accelerate = false;
                history.clear();
            } else {
                history.insert(
                    key,
                    (
                        round,
                        ghosts.iter().map(|g| g.collisions).collect::<Vec<_>>(),
                    ),
                );
            }
        }
        round += 1;
        let mut disappeared = false;
        let mut alive = Vec::with_capacity(ghosts.len());
        for mut g in ghosts.drain(..) {
            let nr = g.r + dr[g.dir];
            let nc = g.c + dc[g.dir];
            if nr < 0 || nr >= height || nc < 0 || nc >= width {
                return Err("ghost left the map".into());
            }
            if grid[nr as usize][nc as usize] == b'#' {
                g.collisions += 1;
                if g.collisions >= limit {
                    disappeared = true;
                    continue;
                }
                g.dir = (g.dir + 1) % 4;
            } else {
                g.r = nr;
                g.c = nc;
            }
            alive.push(g);
        }
        let mut order: Vec<usize> = (0..alive.len()).collect();
        order.sort_by_key(|&i| (alive[i].r, alive[i].c));
        let mut i = 0;
        while i < order.len() {
            let mut j = i + 1;
            while j < order.len()
                && alive[order[j]].r == alive[order[i]].r
                && alive[order[j]].c == alive[order[i]].c
            {
                j += 1;
            }
            if j - i >= 2 {
                for &idx in &order[i..j] {
                    alive[idx].collisions += 1;
                    if alive[idx].collisions < limit {
                        alive[idx].dir = (alive[idx].dir + 2) % 4;
                    }
                }
            }
            i = j;
        }
        let before = alive.len();
        let mut remaining = Vec::with_capacity(before);
        for g in alive {
            if g.collisions < limit {
                remaining.push(g);
            } else {
                disappeared = true;
            }
        }
        ghosts = remaining;
        if disappeared {
            history.clear();
            accelerate = true;
        }
    }
    Ok(round)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (grid, ghosts, limit) = parse_cave_with_limit(input, 1_000_000_000_000)?;
    let ans = simulate_until_gone_fast(&grid, ghosts, limit)?;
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
        test_invalid_msg(&["##", "#x", "##"], solve, "invalid map character");
    }
}
