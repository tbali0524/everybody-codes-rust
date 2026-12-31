//! [ec](https://everybody.codes/event/2025/quests/7)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 7,
        title: "Namegraph",
        solution: ("Nymirath", "2446", "2659883"),
        example_solutions: vec![("Oroneth", "23", "25")],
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

fn parse_puzzle<'a>(input: &[&'a str]) -> Result<(Vec<&'a str>, [u128; 128]), String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("invalid input".into());
    }
    let names: Vec<&str> = lines[0].split(',').map(str::trim).collect();
    if names.is_empty() || names.iter().any(|s| s.is_empty()) {
        return Err("invalid names".into());
    }
    let mut allowed = [0u128; 128];
    for line in &lines[1..] {
        let (left, right) = line.split_once('>').ok_or("invalid rule")?;
        let left = left.trim();
        let mut left_chars = left.chars();
        let from = left_chars.next().ok_or("invalid rule")?;
        if left_chars.next().is_some() || !from.is_ascii() {
            return Err("invalid rule".into());
        }
        for to in right.split(',') {
            let to = to.trim();
            let mut to_chars = to.chars();
            let ch = to_chars.next().ok_or("invalid rule")?;
            if to_chars.next().is_some() || !ch.is_ascii() {
                return Err("invalid rule".into());
            }
            allowed[from as usize] |= 1u128 << (ch as u8);
        }
    }
    Ok((names, allowed))
}

fn name_is_valid(name: &str, allowed: &[u128; 128]) -> bool {
    if !name.bytes().all(|b| b < 128) {
        return false;
    }
    name.as_bytes().windows(2).all(|pair| {
        let mask = allowed[pair[0] as usize];
        mask & (1u128 << pair[1]) != 0
    })
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (names, allowed) = parse_puzzle(input)?;
    let mut found: Option<&str> = None;
    for &name in &names {
        if name_is_valid(name, &allowed) {
            if found.is_some() {
                return Err("multiple valid names".into());
            }
            found = Some(name);
        }
    }
    found
        .map(str::to_string)
        .ok_or_else(|| "no valid name".to_string().into())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (names, allowed) = parse_puzzle(input)?;
    let mut sum: u64 = 0;
    for (idx, &name) in names.iter().enumerate() {
        if name_is_valid(name, &allowed) {
            sum += (idx as u64) + 1;
        }
    }
    Ok(sum.to_string())
}

fn count_names_for_prefix(prefix: &str, allowed: &[u128; 128]) -> u128 {
    let bytes = prefix.as_bytes();
    let plen = bytes.len();
    if plen == 0 || plen > 11 || !name_is_valid(prefix, allowed) {
        return 0;
    }
    let mut dp = [0u128; 128];
    dp[bytes[plen - 1] as usize] = 1;
    let mut total = if plen >= 7 { 1 } else { 0 };
    let max_steps = 11 - plen;
    for step in 1..=max_steps {
        let mut next = [0u128; 128];
        for (from, &count) in dp.iter().enumerate() {
            if count == 0 {
                continue;
            }
            let mut mask = allowed[from];
            while mask != 0 {
                let to = mask.trailing_zeros() as usize;
                next[to] += count;
                mask &= mask - 1;
            }
        }
        dp = next;
        if plen + step >= 7 {
            total += dp.iter().sum::<u128>();
        }
    }
    total
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (prefixes, allowed) = parse_puzzle(input)?;
    let mut unique: Vec<&str> = Vec::new();
    for &prefix in &prefixes {
        if !prefix.bytes().all(|b| b < 128) {
            return Err("invalid prefix".into());
        }
        if !unique.contains(&prefix) {
            unique.push(prefix);
        }
    }
    let mut total = 0u128;
    for &prefix in &unique {
        let redundant = unique
            .iter()
            .any(|&other| other.len() < prefix.len() && prefix.starts_with(other));
        if redundant {
            continue;
        }
        total += count_names_for_prefix(prefix, &allowed);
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
    fn example2_part3() {
        let input = std::fs::read_to_string("./input/2025/ec2025q07p3ex2.txt").unwrap();
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(solve(&lines, 3).unwrap(), "1154");
    }

    #[test]
    fn invalid() {
        test_invalid(&["A,B", "A -> B"], solve);
    }
}
