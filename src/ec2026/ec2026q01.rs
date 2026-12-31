//! [ec](https://everybody.codes/event/2026/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 1,
        title: "The Coneservation",
        solution: ("1424", "322", "701990"),
        example_solutions: vec![("11", "9", "61")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    // ---------- Check and Parse input
    // ---------- Part 1+2+3
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part")?,
    }
}

fn parse_notes(input: PuzzleInput) -> Result<Vec<u128>, crate::ec::PuzzleError> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut notes = Vec::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for token in line.split(',') {
            let token = token.trim();
            if token.is_empty() {
                return Err("empty note value".into());
            }
            notes.push(token.parse::<u128>().map_err(|_| "invalid note value")?);
        }
    }
    if notes.is_empty() {
        return Err("invalid input".into());
    }
    Ok(notes)
}

fn next_square(n: u128) -> u128 {
    let mut root = (n as f64).sqrt() as u128;
    while root * root < n {
        root += 1;
    }
    while root > 0 && (root - 1) * (root - 1) >= n {
        root -= 1;
    }
    root * root
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut total = 0u128;
    for n in notes {
        total += next_square(n) - n;
    }
    Ok(total.to_string())
}

fn next_frame(n: u128) -> u128 {
    let needed = n.div_ceil(4).max(2);
    needed * 4
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut total = 0u128;
    for n in notes {
        total += next_frame(n) - n;
    }
    Ok(total.to_string())
}

fn next_hollow_odd_square(n: u128) -> u128 {
    let target = n + 1;
    let mut root = (target as f64).sqrt() as u128;
    while root * root < target {
        root += 1;
    }
    while root > 0 && (root - 1) * (root - 1) >= target {
        root -= 1;
    }
    if root < 3 {
        root = 3;
    } else if root % 2 == 0 {
        root += 1;
    }
    root * root - 1
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut total = 0u128;
    for n in notes {
        total += next_hollow_odd_square(n) - n;
    }
    Ok(total.to_string())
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
        test_invalid_msg(&["a"], solve, "invalid note value");
    }
}
