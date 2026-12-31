//! [ec](https://everybody.codes/event/2025/quests/14)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 14,
        title: "The Game of Light",
        solution: ("505", "1171035", "1272772716"),
        example_solutions: vec![("200", "39349", "278388552")],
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
        return Err("empty input".into());
    }
    let width = input[0].len();
    if width == 0 {
        return Err("empty row".into());
    }
    let mut grid = Vec::with_capacity(input.len());
    for line in input {
        if line.len() != width {
            return Err("inconsistent row length".into());
        }
        let mut row = Vec::with_capacity(width);
        for ch in line.chars() {
            match ch {
                '#' => row.push(1),
                '.' => row.push(0),
                _ => return Err("invalid cell".into()),
            }
        }
        grid.push(row);
    }
    Ok(grid)
}

fn next_round(grid: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let height = grid.len();
    let width = grid[0].len();
    let mut next = vec![vec![0u8; width]; height];
    for (y, row) in grid.iter().enumerate() {
        for (x, &state) in row.iter().enumerate() {
            let mut odd = 0u8;
            for dy in [-1i32, 1] {
                for dx in [-1i32, 1] {
                    let ny = y as i32 + dy;
                    let nx = x as i32 + dx;
                    if ny >= 0 && nx >= 0 && (ny as usize) < height && (nx as usize) < width {
                        odd ^= grid[ny as usize][nx as usize];
                    }
                }
            }
            next[y][x] = 1 ^ state ^ odd;
        }
    }
    next
}

fn simulate(input: PuzzleInput, rounds: usize) -> Result<usize, String> {
    let mut grid = parse_grid(input)?;
    let mut total: usize = 0;
    for _ in 0..rounds {
        grid = next_round(&grid);
        total += grid.iter().flatten().map(|&v| v as usize).sum::<usize>();
    }
    Ok(total)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let total = simulate(input, 10).map_err(|e| format!("invalid grid: {e}"))?;
    Ok(total.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let total = simulate(input, 2025).map_err(|e| format!("invalid grid: {e}"))?;
    Ok(total.to_string())
}

const PART3_GRID: usize = 34;
const PART3_ROUNDS: usize = 1_000_000_000;

fn parse_pattern(input: PuzzleInput<'_>) -> Result<Vec<Vec<bool>>, String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("empty pattern".into());
    }
    let width = lines[0].len();
    if width == 0 {
        return Err("empty pattern row".into());
    }
    let mut pattern = Vec::with_capacity(lines.len());
    for line in lines {
        if line.len() != width {
            return Err("inconsistent pattern row length".into());
        }
        let mut row = Vec::with_capacity(width);
        for ch in line.chars() {
            match ch {
                '#' => row.push(true),
                '.' => row.push(false),
                _ => return Err("invalid pattern cell".into()),
            }
        }
        pattern.push(row);
    }
    Ok(pattern)
}

fn step_bits(state: &[u64], width: usize) -> Vec<u64> {
    let height = state.len();
    let mask = (1u64 << width) - 1;
    let mut next = vec![0u64; height];
    for y in 0..height {
        let up = if y > 0 { state[y - 1] } else { 0 };
        let down = if y + 1 < height { state[y + 1] } else { 0 };
        let side = up ^ down;
        let diag = ((side << 1) ^ (side >> 1)) & mask;
        next[y] = mask ^ state[y] ^ diag;
    }
    next
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let pattern = parse_pattern(input).map_err(|e| format!("invalid pattern: {e}"))?;
    let ph = pattern.len();
    let pw = pattern[0].len();
    if ph > PART3_GRID || pw > PART3_GRID {
        return Err("pattern larger than grid".into());
    }
    let off_y = (PART3_GRID - ph) / 2;
    let off_x = (PART3_GRID - pw) / 2;
    let mut pmasks = vec![0u64; ph];
    let mut pvals = vec![0u64; ph];
    for (y, row) in pattern.iter().enumerate() {
        for (x, &active) in row.iter().enumerate() {
            let bit = 1u64 << (off_x + x);
            pmasks[y] |= bit;
            if active {
                pvals[y] |= bit;
            }
        }
    }
    let mut state = vec![0u64; PART3_GRID];
    let mut seen: HashMap<Vec<u64>, usize> = HashMap::new();
    seen.insert(state.clone(), 0);
    let mut sums: Vec<u128> = vec![0];
    let mut matched: Vec<bool> = vec![false];
    let mut round = 0usize;
    let (cycle_start, cycle_len);
    loop {
        state = step_bits(&state, PART3_GRID);
        round += 1;
        let active: u128 = state.iter().map(|r| r.count_ones() as u128).sum();
        let matches = (0..ph).all(|y| (state[off_y + y] & pmasks[y]) == pvals[y]);
        sums.push(active);
        matched.push(matches);
        if let Some(&prev) = seen.get(&state) {
            if prev == 0 {
                cycle_start = 1;
                cycle_len = round;
            } else {
                cycle_start = prev;
                cycle_len = round - prev;
            }
            break;
        }
        seen.insert(state.clone(), round);
    }
    let mut pre_sum: u128 = 0;
    for r in 1..cycle_start {
        if matched[r] {
            pre_sum += sums[r];
        }
    }
    let mut cycle_match_sums: Vec<u128> = Vec::with_capacity(cycle_len);
    for r in cycle_start..cycle_start + cycle_len {
        cycle_match_sums.push(if matched[r] { sums[r] } else { 0 });
    }
    let cycle_match_sum: u128 = cycle_match_sums.iter().sum();
    let total_rounds = PART3_ROUNDS;
    let ans: u128 = if total_rounds < cycle_start {
        (1..=total_rounds)
            .filter(|&r| matched[r])
            .map(|r| sums[r])
            .sum()
    } else {
        let remaining = total_rounds - (cycle_start - 1);
        let full_cycles = remaining / cycle_len;
        let extra = remaining % cycle_len;
        pre_sum
            + full_cycles as u128 * cycle_match_sum
            + cycle_match_sums[..extra].iter().sum::<u128>()
    };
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
        test_invalid(&[""], solve);
        test_invalid(&["#.#", "##"], solve);
        test_invalid(&["#x", "##"], solve);
    }
}
