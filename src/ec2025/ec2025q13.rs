//! [ec](https://everybody.codes/event/2025/quests/13)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const REAL_TURNS: u128 = 2025;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 13,
        title: "Unlocking the Mountain",
        solution: ("325", "3846", "203465"),
        example_solutions: vec![("67", "30", "0")],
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

fn parse_numbers(input: PuzzleInput) -> Result<Vec<u128>, String> {
    let mut numbers = Vec::new();
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: u128 = trimmed.parse().map_err(|_| "invalid input: not a number")?;
        numbers.push(value);
    }
    if numbers.is_empty() {
        return Err("invalid input: empty".into());
    }
    Ok(numbers)
}

const REAL_TURNS2: u128 = 20252025;

fn parse_ranges(input: PuzzleInput) -> Result<Vec<(u64, u64)>, String> {
    let mut ranges = Vec::new();
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (a, b) = trimmed
            .split_once('-')
            .ok_or("invalid input: expected range")?;
        let start: u64 = a.trim().parse().map_err(|_| "invalid input: bad range")?;
        let end: u64 = b.trim().parse().map_err(|_| "invalid input: bad range")?;
        if start > end {
            return Err("invalid input: decreasing range".into());
        }
        ranges.push((start, end));
    }
    if ranges.is_empty() {
        return Err("invalid input: empty".into());
    }
    Ok(ranges)
}

fn wheel_value(ranges: &[(u64, u64)], turns: u128) -> Result<u64, String> {
    let total: u128 = 1 + ranges
        .iter()
        .map(|&(a, b)| (b - a + 1) as u128)
        .sum::<u128>();
    if total == 0 {
        return Err("invalid input: empty wheel".into());
    }
    let pos = turns % total;
    if pos == 0 {
        return Ok(1);
    }
    let split: u128 = ranges
        .iter()
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, &(a, b))| (b - a + 1) as u128)
        .sum();
    if pos <= split {
        let mut start = 1u128;
        for (i, &(lo, hi)) in ranges.iter().enumerate() {
            if i % 2 != 0 {
                continue;
            }
            let len = (hi - lo + 1) as u128;
            if pos < start + len {
                return Ok(lo + (pos - start) as u64);
            }
            start += len;
        }
    } else {
        let offset = total - 1 - pos;
        let mut start = 0u128;
        for (i, &(lo, hi)) in ranges.iter().enumerate() {
            if i % 2 == 0 {
                continue;
            }
            let len = (hi - lo + 1) as u128;
            if offset < start + len {
                return Ok(lo + (offset - start) as u64);
            }
            start += len;
        }
    }
    Err("invalid input: position outside wheel".into())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let ranges = parse_ranges(input)?;
    let ans = wheel_value(&ranges, REAL_TURNS2)?;
    Ok(ans.to_string())
}

fn build_wheel(numbers: &[u128]) -> Vec<u128> {
    let n = numbers.len() + 1;
    let mut wheel = vec![0u128; n];
    wheel[0] = 1;
    let mut clockwise = 1usize;
    let mut counterclockwise = n - 1;
    for (idx, &value) in numbers.iter().enumerate() {
        if idx % 2 == 0 {
            wheel[clockwise] = value;
            clockwise += 1;
        } else {
            wheel[counterclockwise] = value;
            counterclockwise -= 1;
        }
    }
    wheel
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let numbers = parse_numbers(input)?;
    let wheel = build_wheel(&numbers);
    let n = wheel.len() as u128;
    let pos = (REAL_TURNS % n) as usize;
    Ok(wheel[pos].to_string())
}

const REAL_TURNS3: u128 = 202520252025;

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let ranges = parse_ranges(input)?;
    let ans = wheel_value(&ranges, REAL_TURNS3)?;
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
        test_invalid_msg(&["x"], solve, "not a number");
    }
}
