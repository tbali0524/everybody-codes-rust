//! [ec](https://everybody.codes/event/2024/quests/9)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const PART2_STAMPS: [usize; 10] = [1, 3, 5, 10, 15, 16, 20, 24, 25, 30];
const PART3_STAMPS: [usize; 18] = [
    1, 3, 5, 10, 15, 16, 20, 24, 25, 30, 37, 38, 49, 50, 74, 75, 100, 101,
];

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 9,
        title: "Sparkling Bugs",
        solution: ("13435", "5022", "154469"),
        example_solutions: vec![("10", "10", "10449")],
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

fn parse_numbers(input: PuzzleInput) -> Result<Vec<usize>, String> {
    if input.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    input
        .iter()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("invalid brightness value: `{line}`"));
            }
            trimmed
                .parse::<usize>()
                .map_err(|_| format!("invalid brightness value: `{line}`"))
        })
        .collect()
}

fn min_beetles_part1(value: usize) -> usize {
    let tens = value / 10;
    let remainder = value % 10;
    let extra = match remainder {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 1,
        4 => 2,
        5 => 1,
        6 => 2,
        7 => 3,
        8 => 2,
        9 => 3,
        _ => unreachable!(),
    };
    tens + extra
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let values = parse_numbers(input)?;
    let mut total = 0usize;
    for value in values {
        if value == 0 {
            return Err("brightness value must be positive".into());
        }
        total += min_beetles_part1(value);
    }
    Ok(total.to_string())
}

fn min_beetles_dp(values: &[usize], stamps: &[usize]) -> Result<Vec<usize>, String> {
    if values.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    if values.contains(&0) {
        return Err("brightness value must be positive".to_owned());
    }
    let max_value = *values.iter().max().unwrap();
    let mut dp = vec![usize::MAX / 4; max_value + 1];
    dp[0] = 0;
    for value in 1..=max_value {
        for &stamp in stamps {
            if stamp <= value {
                dp[value] = dp[value].min(dp[value - stamp] + 1);
            }
        }
    }
    Ok(values.iter().map(|&v| dp[v]).collect())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let values = parse_numbers(input)?;
    let counts = min_beetles_dp(&values, &PART2_STAMPS)?;
    let total: usize = counts.into_iter().sum();
    Ok(total.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let values = parse_numbers(input)?;
    if values.is_empty() {
        return Err("input cannot be empty".into());
    }
    if values.contains(&0) {
        return Err("brightness value must be positive".into());
    }
    let max_value = *values.iter().max().unwrap();
    let mut dp = vec![usize::MAX / 4; max_value + 1];
    dp[0] = 0;
    for value in 1..=max_value {
        for &stamp in &PART3_STAMPS {
            if stamp <= value {
                dp[value] = dp[value].min(dp[value - stamp] + 1);
            }
        }
    }
    let mut total = 0usize;
    for target in values {
        let low = if target > 100 { (target - 99) / 2 } else { 1 };
        let high = ((target + 100) / 2).min(target - 1);
        let mut best = usize::MAX / 4;
        for a in low..=high {
            let b = target - a;
            if b == 0 {
                continue;
            }
            best = best.min(dp[a] + dp[b]);
        }
        if best >= usize::MAX / 8 {
            return Err("no valid split found".into());
        }
        total += best;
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input cannot be empty");
        test_invalid_msg(&["abc"], solve, "invalid brightness value");
        test_invalid_msg(&["0"], solve, "brightness value must be positive");
    }
}
