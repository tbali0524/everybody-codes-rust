//! [ec](https://everybody.codes/event/2025/quests/6)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 6,
        title: "Mentorship Matrix",
        solution: ("169", "3751", "1667746639"),
        example_solutions: vec![("5", "11", "34")],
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

fn parse_notes(input: &[&str]) -> Result<String, String> {
    let notes: String = input.iter().flat_map(|line| line.chars()).collect();
    let notes: String = notes.chars().filter(|c| !c.is_whitespace()).collect();
    if notes.is_empty() || !notes.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("invalid notes".into());
    }
    Ok(notes)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut mentors = 0usize;
    let mut pairs = 0usize;
    for c in notes.chars() {
        match c {
            'A' => mentors += 1,
            'a' => pairs += mentors,
            _ => {}
        }
    }
    Ok(pairs.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut mentors = [0usize; 26];
    let mut pairs = 0usize;
    for c in notes.chars() {
        if c.is_ascii_uppercase() {
            mentors[(c as u8 - b'A') as usize] += 1;
        } else if c.is_ascii_lowercase() {
            pairs += mentors[(c as u8 - b'a') as usize];
        }
    }
    Ok(pairs.to_string())
}

fn parse_repeated_input<'a>(input: &[&'a str]) -> Result<(&'a str, u64, u64), String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() || lines.len() > 3 {
        return Err("invalid input".into());
    }
    let pattern = lines[0];
    if pattern.is_empty() || !pattern.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("invalid pattern".into());
    }
    let repeats = if lines.len() >= 2 {
        lines[1]
            .parse::<u64>()
            .map_err(|_| "invalid repeat count")?
    } else {
        1000
    };
    let limit = if lines.len() >= 3 {
        lines[2]
            .parse::<u64>()
            .map_err(|_| "invalid distance limit")?
    } else {
        1000
    };
    if repeats == 0 {
        return Err("repeat count must be positive".into());
    }
    Ok((pattern, repeats, limit))
}

fn count_repeated_pairs(pattern: &str, repeats: u64, limit: u64) -> Result<u128, String> {
    let bytes = pattern.as_bytes();
    let len = bytes.len() as u64;
    let total_len = len
        .checked_mul(repeats)
        .ok_or_else(|| "input too large".to_string())?;
    let mut window = [0u64; 26];
    let initial_hi = limit.min(total_len - 1);
    for pos in 0..=initial_hi {
        let c = bytes[(pos % len) as usize];
        if c.is_ascii_uppercase() {
            window[(c - b'A') as usize] += 1;
        }
    }
    let mut sum: u128 = 0;
    let mut pat_idx = 0usize;
    let mut rem_idx = 0usize;
    let mut add_idx = ((limit + 1) % len) as usize;
    for pos in 0..total_len {
        let c = bytes[pat_idx];
        if c.is_ascii_lowercase() {
            sum += window[(c - b'a') as usize] as u128;
        }
        pat_idx += 1;
        if pat_idx == bytes.len() {
            pat_idx = 0;
        }
        if pos >= limit {
            let rc = bytes[rem_idx];
            if rc.is_ascii_uppercase() {
                window[(rc - b'A') as usize] -= 1;
            }
            rem_idx += 1;
            if rem_idx == bytes.len() {
                rem_idx = 0;
            }
        }
        if pos + limit + 1 < total_len {
            let ac = bytes[add_idx];
            if ac.is_ascii_uppercase() {
                window[(ac - b'A') as usize] += 1;
            }
            add_idx += 1;
            if add_idx == bytes.len() {
                add_idx = 0;
            }
        }
    }
    Ok(sum)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (pattern, repeats, limit) = parse_repeated_input(input)?;
    let ans = count_repeated_pairs(pattern, repeats, limit)?;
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
    fn example2_part3() {
        let input = std::fs::read_to_string("./input/2025/ec2025q06p3ex2.txt").unwrap();
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(solve(&lines, 3).unwrap(), "72");
    }

    #[test]
    fn example3_part3() {
        let input = std::fs::read_to_string("./input/2025/ec2025q06p3ex3.txt").unwrap();
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(solve(&lines, 3).unwrap(), "3442321");
    }

    #[test]
    fn invalid() {
        test_invalid(&["ABC123"], solve);
        test_invalid(&["", "X", "1", "1"], solve);
        test_invalid(&["Ab", "0"], solve);
    }
}
