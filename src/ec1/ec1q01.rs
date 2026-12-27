//! [ec](https://everybody.codes/story/1/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 1,
        day: 1,
        title: "EniCode",
        solution: ("0", "0", "0"),
        example_solutions: vec![("0", "0", "0")],
        solve_method: SolveMethod::NotSolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    // ---------- Check input
    if input.len() != 1 {
        Err("input must have a single line")?;
    }
    // ---------- Part 1+2+3
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part")?,
    }
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let ans = 0;
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let ans = 0;
    Ok(ans.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let ans = 0;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["Z"], solve, "input must contain only ABC");
    }
}
