//! [ec](https://everybody.codes/event/2025/quests/3)

use crate::ec::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 3,
        title: "The Deepest Fit",
        solution: ("2889", "233", "4458"),
        example_solutions: vec![("29", "781", "3")],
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

fn parse_sizes(input: PuzzleInput) -> Result<Vec<i64>, PuzzleError> {
    if input.len() != 1 {
        return Err("invalid input: expected a single line".into());
    }
    let line = input[0].trim();
    if line.is_empty() {
        return Err("invalid input: empty line".into());
    }
    let mut sizes = Vec::new();
    for raw in line.split(',') {
        let s = raw.trim();
        if s.is_empty() {
            return Err("invalid input: empty value".into());
        }
        let v = s
            .parse::<i64>()
            .map_err(|_| "invalid input: bad crate size")?;
        if v <= 0 {
            return Err("invalid input: crate size must be positive".into());
        }
        sizes.push(v);
    }
    Ok(sizes)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let sizes = parse_sizes(input)?;
    let unique: HashSet<i64> = sizes.into_iter().collect();
    let sum: i64 = unique.iter().sum();
    Ok(sum.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let sizes = parse_sizes(input)?;
    let mut unique: Vec<i64> = sizes
        .into_iter()
        .collect::<HashSet<i64>>()
        .into_iter()
        .collect();
    if unique.len() < 20 {
        return Err("invalid input: not enough distinct crate sizes".into());
    }
    unique.sort_unstable();
    let sum: i64 = unique.iter().take(20).sum();
    Ok(sum.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let sizes = parse_sizes(input)?;
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for s in sizes {
        *counts.entry(s).or_insert(0) += 1;
    }
    let max_count = counts.values().copied().max().unwrap_or(0);
    Ok(max_count.to_string())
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
        test_invalid_msg(&[""], solve, "invalid input");
        test_invalid_msg(&["1,abc"], solve, "invalid input");
        test_invalid_msg(&["1,,2"], solve, "invalid input");
    }
}
