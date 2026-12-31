//! [ec](https://everybody.codes/event/2025/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 1,
        title: "Whispers in the Shell",
        solution: ("Brivzyph", "Brylnor", "Zaradir"),
        example_solutions: vec![("Fyrryn", "Elarzris", "Drakzyph")],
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

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.len() < 3 || input[1].trim() != "" {
        return Err("invalid input".into());
    }
    let names: Vec<&str> = input[0].split(',').collect();
    if names.is_empty() || names.iter().any(|s| s.is_empty()) {
        return Err("invalid names".into());
    }
    let mut pos = 0usize;
    for instr in input[2].split(',') {
        let dir = instr.chars().next().ok_or("empty instruction")?;
        let steps: usize = instr[1..].parse().map_err(|_| "invalid step count")?;
        match dir {
            'R' => {
                pos = (pos + steps).min(names.len() - 1);
            }
            'L' => {
                pos = pos.saturating_sub(steps);
            }
            _ => return Err("invalid direction".into()),
        }
    }
    Ok(names[pos].to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    if input.len() < 3 || input[1].trim() != "" {
        return Err("invalid input".into());
    }
    let names: Vec<&str> = input[0].split(',').collect();
    if names.is_empty() || names.iter().any(|s| s.is_empty()) {
        return Err("invalid names".into());
    }
    let n = names.len() as i64;
    let mut pos = 0i64;
    for instr in input[2].split(',') {
        let dir = instr.chars().next().ok_or("empty instruction")?;
        let steps: i64 = instr[1..].parse().map_err(|_| "invalid step count")?;
        match dir {
            'R' => pos = (pos + steps).rem_euclid(n),
            'L' => pos = (pos - steps).rem_euclid(n),
            _ => return Err("invalid direction".into()),
        }
    }
    Ok(names[pos as usize].to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    if input.len() < 3 || input[1].trim() != "" {
        return Err("invalid input".into());
    }
    let mut names: Vec<&str> = input[0].split(',').collect();
    if names.is_empty() || names.iter().any(|s| s.is_empty()) {
        return Err("invalid names".into());
    }
    let n = names.len() as i64;
    for instr in input[2].split(',') {
        let dir = instr.chars().next().ok_or("empty instruction")?;
        let steps: i64 = instr[1..].parse().map_err(|_| "invalid step count")?;
        let target = match dir {
            'R' => steps.rem_euclid(n),
            'L' => (-steps).rem_euclid(n),
            _ => return Err("invalid direction".into()),
        };
        names.swap(0, target as usize);
    }
    Ok(names[0].to_string())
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
        test_invalid_msg(&["a"], solve, "invalid input");
    }
}
