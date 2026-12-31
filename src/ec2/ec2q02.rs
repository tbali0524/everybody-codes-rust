//! [ec](https://everybody.codes/story/2/quests/2)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2,
        day: 2,
        title: "The Pocket-Money Popper",
        solution: ("128", "21459", "21610729"),
        example_solutions: vec![("7", "300", "0")],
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

fn parse_balloons(input: PuzzleInput) -> Result<Vec<u8>, String> {
    if input.len() != 1 {
        return Err("input must contain exactly one line".into());
    }
    let line = input[0].trim();
    if line.is_empty() {
        return Err("input line must not be empty".into());
    }
    let balloons = line.as_bytes();
    for &b in balloons {
        if !matches!(b, b'R' | b'G' | b'B') {
            return Err(format!("invalid balloon colour: {}", b as char));
        }
    }
    Ok(balloons.to_vec())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let balloons = parse_balloons(input)?;
    let mut popped = 0usize;
    let mut shots = 0usize;
    while popped < balloons.len() {
        let colour = b"RGB"[shots % 3];
        while popped < balloons.len() && balloons[popped] == colour {
            popped += 1;
        }
        if popped < balloons.len() {
            popped += 1;
        }
        shots += 1;
    }
    Ok(shots.to_string())
}

fn simulate_circle(fragment: &[u8], repeat: usize) -> Result<usize, String> {
    let length = fragment.len();
    let total = length
        .checked_mul(repeat)
        .ok_or_else(|| "balloon count overflow".to_string())?;
    if total == 0 {
        return Err("fragment must not be empty".into());
    }
    // Only balloons removed as opposites leave holes ahead of the front pointer.
    let mut removed = Vec::new();
    removed
        .try_reserve_exact(total)
        .map_err(|_| "cannot allocate balloon state".to_string())?;
    removed.resize(total, false);

    let mut front = 0usize;
    let mut opposite = total / 2;
    let mut remaining = total;
    let mut shots = 0usize;
    while remaining > 0 {
        let colour = b"RGB"[shots % 3];
        if remaining % 2 == 0 && fragment[front % length] == colour {
            removed[opposite] = true;
            opposite += 1;
            remaining -= 2;
        } else {
            if remaining % 2 == 1 {
                opposite += 1;
            }
            remaining -= 1;
        }
        shots += 1;
        front += 1;
        while remaining > 0 && removed[front] {
            front += 1;
        }
    }
    Ok(shots)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let fragment = parse_balloons(input)?;
    let ans = simulate_circle(&fragment, 100)?;
    Ok(ans.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let fragment = parse_balloons(input)?;
    let ans = simulate_circle(&fragment, 100_000)?;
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
    fn part2_example2() {
        let input_s = std::fs::read_to_string("input/2/ec2q02p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "2955");
    }

    #[test]
    fn part2_simulation_references() {
        assert_eq!(simulate_circle(b"GGBR", 5).unwrap(), 14);
        let fragment = b"BBRGGRRGBBRGGBRGBBRRBRRRBGGRRRBGBGG";
        assert_eq!(simulate_circle(fragment, 10).unwrap(), 304);
        assert_eq!(simulate_circle(fragment, 50).unwrap(), 1464);
        assert_eq!(simulate_circle(fragment, 100).unwrap(), 2955);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "exactly one line");
        test_invalid_msg(&["R", "G"], solve, "exactly one line");
        test_invalid_msg(&[""], solve, "must not be empty");
        test_invalid_msg(&["RGX"], solve, "invalid balloon colour");
        assert!(solve_part2(&["RGX"]).is_err());
        assert!(solve_part3(&["RGX"]).is_err());
        assert!(simulate_circle(b"", 100).is_err());
    }
}
