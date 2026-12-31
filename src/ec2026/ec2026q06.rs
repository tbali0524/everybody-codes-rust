//! [ec](https://everybody.codes/event/2026/quests/6)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 6,
        title: "The Nullspiracy",
        solution: ("45", "800", "1650"),
        example_solutions: vec![("7", "6", "3")],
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

type StrInput<'a> = &'a [&'a str];

fn valid_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn parse_records<'a>(input: StrInput<'a>) -> Result<HashMap<&'a str, Vec<&'a str>>, String> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut map: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (item, rest) = line
            .split_once(':')
            .ok_or_else(|| "invalid record format".to_string())?;
        if !valid_identifier(item) {
            return Err("invalid identifier".into());
        }
        let mut deps = Vec::new();
        if !rest.is_empty() {
            for dep in rest.split(',') {
                if !valid_identifier(dep) {
                    return Err("invalid identifier".into());
                }
                deps.push(dep);
            }
        }
        map.insert(item, deps);
    }
    if map.is_empty() {
        return Err("no records".into());
    }
    Ok(map)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let map = parse_records(input)?;
    let mut visited: HashSet<&str> = HashSet::new();
    visited.insert("NULL");
    let mut stack = vec!["NULL"];
    let mut count = 0usize;
    while let Some(item) = stack.pop() {
        if let Some(deps) = map.get(item) {
            for &dep in deps {
                if visited.insert(dep) {
                    count += 1;
                    stack.push(dep);
                }
            }
        }
    }
    Ok(count.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let map = parse_records(input)?;
    let mut rev: HashMap<&str, Vec<&str>> = HashMap::new();
    for (&item, deps) in &map {
        for &dep in deps {
            rev.entry(dep).or_default().push(item);
        }
    }
    let mut visited: HashSet<&str> = HashSet::new();
    visited.insert("NULL");
    let mut stack = vec!["NULL"];
    let mut count = 0usize;
    while let Some(item) = stack.pop() {
        if let Some(users) = rev.get(item) {
            for &user in users {
                if visited.insert(user) {
                    count += 1;
                    stack.push(user);
                }
            }
        }
    }
    Ok(count.to_string())
}

fn version_bit(name: &str) -> u8 {
    match name {
        "NULLv1" => 1,
        "NULLv2" => 2,
        "NULLv3" => 4,
        _ => 0,
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let map = parse_records(input)?;
    let mut rev: HashMap<&str, Vec<&str>> = HashMap::new();
    for (&item, deps) in &map {
        for &dep in deps {
            rev.entry(dep).or_default().push(item);
        }
    }
    let mut masks: HashMap<&str, u8> = map.keys().map(|&k| (k, 0u8)).collect();
    let mut queue: VecDeque<&str> = VecDeque::new();
    for (&item, deps) in &map {
        let mut mask = 0u8;
        for &dep in deps {
            mask |= version_bit(dep);
        }
        if mask != 0 {
            masks.insert(item, mask);
            queue.push_back(item);
        }
    }
    while let Some(item) = queue.pop_front() {
        let mask = masks[item];
        if let Some(users) = rev.get(item) {
            for &user in users {
                let entry = masks.get_mut(user).expect("item in map");
                let new_mask = *entry | mask;
                if new_mask != *entry {
                    *entry = new_mask;
                    queue.push_back(user);
                }
            }
        }
    }
    let count = masks
        .values()
        .filter(|&&mask| mask.count_ones() >= 2)
        .count();
    Ok(count.to_string())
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
    fn invalid() {
        test_invalid_msg(&["BAD"], solve, "invalid record");
    }
}
