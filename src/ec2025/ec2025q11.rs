//! [ec](https://everybody.codes/event/2025/quests/11)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const REAL_ROUNDS: usize = 10;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 11,
        title: "The Scout Duck Protocol",
        solution: ("213", "5036254", "129230276433902"),
        example_solutions: vec![("109", "11", "0")],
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

fn parse_columns(input: PuzzleInput) -> Result<Vec<i128>, String> {
    let mut cols = Vec::new();
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: i128 = trimmed.parse().map_err(|_| "invalid input: not a number")?;
        if value < 0 {
            return Err("invalid input: negative count".into());
        }
        cols.push(value);
    }
    if cols.is_empty() {
        return Err("invalid input: empty".into());
    }
    Ok(cols)
}

fn checksum(cols: &[i128]) -> i128 {
    cols.iter()
        .enumerate()
        .map(|(i, &v)| v * (i as i128 + 1))
        .sum()
}

fn simulate(cols: &mut [i128], rounds: usize) -> i128 {
    let n = cols.len();
    let mut done_rounds = 0;
    let mut phase1 = true;
    while done_rounds < rounds && n > 1 {
        let mut moved = false;
        if phase1 {
            for i in 0..n - 1 {
                if cols[i] > cols[i + 1] {
                    cols[i] -= 1;
                    cols[i + 1] += 1;
                    moved = true;
                }
            }
            if !moved {
                phase1 = false;
            }
        } else {
            for i in 0..n - 1 {
                if cols[i] < cols[i + 1] {
                    cols[i] += 1;
                    cols[i + 1] -= 1;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        if moved {
            done_rounds += 1;
        }
        // Avoid an infinite loop in case of malformed state.
        if !moved && phase1 {
            continue;
        }
    }
    checksum(cols)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let mut cols = parse_columns(input)?;
    let ans = simulate(&mut cols, REAL_ROUNDS);
    Ok(ans.to_string())
}

fn count_rounds_to_balance(a: &mut [i128]) -> usize {
    let n = a.len();
    let mut rounds = 0usize;
    loop {
        let mut moved = false;
        for i in 0..n.saturating_sub(1) {
            if a[i] > a[i + 1] {
                a[i] -= 1;
                a[i + 1] += 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
        rounds += 1;
    }
    loop {
        let mut moved = false;
        for i in 0..n.saturating_sub(1) {
            if a[i] < a[i + 1] {
                a[i] += 1;
                a[i + 1] -= 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
        rounds += 1;
    }
    rounds
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut cols = parse_columns(input)?;
    let ans = count_rounds_to_balance(&mut cols);
    Ok(ans.to_string())
}

fn rounds_for_sorted(cols: &[i128]) -> Result<i128, String> {
    let n = cols.len() as i128;
    let total: i128 = cols.iter().sum();
    if total % n != 0 {
        return Err("invalid input: total not divisible by column count".into());
    }
    let mean = total / n;
    let mut prefix = 0i128;
    let mut rounds = 0i128;
    for k in 1..cols.len() {
        prefix += cols[k - 1];
        let needed = k as i128 * mean - prefix;
        if needed > rounds {
            rounds = needed;
        }
    }
    Ok(rounds)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut cols = parse_columns(input)?;
    let sorted = cols.windows(2).all(|w| w[0] <= w[1]);
    let ans = if sorted {
        rounds_for_sorted(&cols)?
    } else {
        count_rounds_to_balance(&mut cols) as i128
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
    fn example2() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q11p2ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "1579");
    }

    #[test]
    fn sorted_fast_formula() {
        for cols in [
            vec![1i128, 2, 3, 6],
            vec![0i128, 2, 4, 6, 8],
            vec![1i128, 1, 1, 5],
        ] {
            let mut sim = cols.clone();
            assert_eq!(
                rounds_for_sorted(&cols).unwrap(),
                count_rounds_to_balance(&mut sim) as i128
            );
        }
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["abc"], solve, "not a number");
    }
}
