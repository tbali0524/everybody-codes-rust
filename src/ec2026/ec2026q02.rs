//! [ec](https://everybody.codes/event/2026/quests/2)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{BTreeMap, BTreeSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 2,
        title: "The Axeperiment",
        solution: ("311172", "64147112712", "601761640932"),
        example_solutions: vec![("122157", "122157", "122157")],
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

fn parse_ordering(line: &str) -> Result<String, crate::ec::PuzzleError> {
    let mut above: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut degree: BTreeMap<u32, usize> = BTreeMap::new();
    let mut tokens = 0usize;
    for token in line.split_whitespace() {
        tokens += 1;
        let (left, right) = if let Some((a, b)) = token.split_once('>') {
            (a, b)
        } else if let Some((a, b)) = token.split_once('<') {
            (b, a)
        } else {
            return Err("invalid comparison".into());
        };
        let harder: u32 = left.parse().map_err(|_| "invalid alloy id")?;
        let softer: u32 = right.parse().map_err(|_| "invalid alloy id")?;
        if harder == softer {
            return Err("self comparison".into());
        }
        above.entry(harder).or_default();
        degree.entry(harder).or_default();
        above.entry(softer).or_default();
        let e = degree.entry(softer).or_default();
        if above.get_mut(&harder).unwrap().insert(softer) {
            *e += 1;
        }
    }
    if tokens == 0 {
        return Err("empty group".into());
    }
    let total = degree.len();
    let mut ready: BTreeSet<u32> = degree
        .iter()
        .filter(|&(_, &d)| d == 0)
        .map(|(&id, _)| id)
        .collect();
    let mut order = String::new();
    let mut visited = 0usize;
    while !ready.is_empty() {
        if ready.len() > 1 {
            return Err("ambiguous ordering".into());
        }
        let id = *ready.iter().next().unwrap();
        ready.remove(&id);
        visited += 1;
        order.push_str(&id.to_string());
        if let Some(softer_ids) = above.get(&id) {
            for &softer in softer_ids {
                let d = degree.get_mut(&softer).unwrap();
                *d -= 1;
                if *d == 0 {
                    ready.insert(softer);
                }
            }
        }
    }
    if visited != total {
        return Err("inconsistent comparisons".into());
    }
    Ok(order)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut checksum = 0u128;
    let mut groups = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        groups += 1;
        let order = parse_ordering(line)?;
        checksum += order
            .parse::<u128>()
            .map_err(|_| "invalid ordering number")?;
    }
    if groups == 0 {
        return Err("invalid input".into());
    }
    Ok(checksum.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    solve_part1(input)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    solve_part1(input)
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
}
