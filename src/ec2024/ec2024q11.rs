//! [ec](https://everybody.codes/event/2024/quests/11)

use std::collections::HashMap;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 11,
        title: "Biological Warfare",
        solution: ("49", "204561", "739054616824"),
        example_solutions: vec![("8", "0", "268815")],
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

type Notes = HashMap<String, Vec<String>>;

fn parse_notes(input: &[&str]) -> Result<Notes, String> {
    if input.is_empty() {
        return Err("empty input".to_owned());
    }
    let mut notes = HashMap::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            return Err("empty line in input".to_owned());
        }
        let (source, targets) = line
            .split_once(':')
            .ok_or_else(|| format!("invalid conversion line: {line}"))?;
        if source.is_empty() {
            return Err(format!("missing category in line: {line}"));
        }
        if targets.is_empty() {
            return Err(format!("empty target list: {line}"));
        }
        let mut parsed_targets = Vec::new();
        for target in targets.split(',') {
            if target.is_empty() {
                return Err(format!("empty target in line: {line}"));
            }
            parsed_targets.push(target.to_owned());
        }
        if notes.insert(source.to_owned(), parsed_targets).is_some() {
            return Err(format!("duplicate category: {source}"));
        }
    }
    Ok(notes)
}

fn population_after(notes: &Notes, start: &str, days: usize) -> Result<u64, String> {
    let mut counts: HashMap<&str, u64> = HashMap::new();
    counts.insert(start, 1);
    for _ in 0..days {
        let mut next: HashMap<&str, u64> = HashMap::new();
        for (category, count) in counts {
            if count == 0 {
                continue;
            }
            let targets = notes
                .get(category)
                .ok_or_else(|| format!("no conversion notes for category {category}"))?;
            for target in targets {
                *next.entry(target.as_str()).or_insert(0) += count;
            }
        }
        counts = next;
    }
    counts
        .values()
        .try_fold(0u64, |acc, &v| acc.checked_add(v))
        .ok_or_else(|| "population overflow".to_owned())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let total = population_after(&notes, "A", 4)?;
    Ok(total.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let total = population_after(&notes, "Z", 10)?;
    Ok(total.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    if notes.is_empty() {
        Err("empty input".to_owned())?;
    }
    let mut min_population = u64::MAX;
    let mut max_population = 0u64;
    for category in notes.keys() {
        let population = population_after(&notes, category, 20)?;
        min_population = min_population.min(population);
        max_population = max_population.max(population);
    }
    let difference = max_population
        .checked_sub(min_population)
        .ok_or_else(|| "population difference underflow".to_owned())?;
    Ok(difference.to_string())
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
}
