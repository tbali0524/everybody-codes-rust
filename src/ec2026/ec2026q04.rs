//! [ec](https://everybody.codes/event/2026/quests/4)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::BTreeMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 4,
        title: "The Rankening",
        solution: ("197895", "600808485", "6504172"),
        example_solutions: vec![("27598", "6470", "2998")],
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

fn checksum_from_totals(totals: &BTreeMap<u64, u64>) -> u128 {
    let mut times: Vec<u64> = totals.values().copied().collect();
    times.sort_unstable();
    times
        .iter()
        .enumerate()
        .map(|(i, &t)| (i as u128 + 1) * (t as u128))
        .sum()
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut totals: BTreeMap<u64, u64> = BTreeMap::new();
    let mut parts_seen: BTreeMap<u64, Vec<u32>> = BTreeMap::new();
    let mut records = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        records += 1;
        let mut id = None;
        let mut part_num = None;
        let mut time = None;
        let mut quest_seen = false;
        for token in line.split_whitespace() {
            let (key, value) = token.split_once('=').ok_or("invalid field")?;
            match key {
                "id" => id = Some(value.parse::<u64>().map_err(|_| "invalid id")?),
                "quest" => {
                    value.parse::<u64>().map_err(|_| "invalid quest")?;
                    quest_seen = true;
                }
                "part" => {
                    let p = value.parse::<u32>().map_err(|_| "invalid part")?;
                    if !(1..=3).contains(&p) {
                        return Err("invalid part number".into());
                    }
                    part_num = Some(p);
                }
                "time" => time = Some(value.parse::<u64>().map_err(|_| "invalid time")?),
                _ => return Err("unknown field".into()),
            }
        }
        if !quest_seen {
            return Err("missing quest field".into());
        }
        let id = id.ok_or("missing id")?;
        let part_num = part_num.ok_or("missing part")?;
        let time = time.ok_or("missing time")?;
        let entries = parts_seen.entry(id).or_default();
        if entries.contains(&part_num) {
            return Err("duplicate part for participant".into());
        }
        entries.push(part_num);
        *totals.entry(id).or_default() += time;
    }
    if records == 0 {
        return Err("invalid input".into());
    }
    if parts_seen
        .values()
        .any(|p| p.len() != 3 || !(p.contains(&1) && p.contains(&2) && p.contains(&3)))
    {
        return Err("incomplete participant results".into());
    }
    let checksum = checksum_from_totals(&totals);
    Ok(checksum.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut stats: BTreeMap<u64, (u64, u64)> = BTreeMap::new();
    let mut records = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        records += 1;
        let mut id = None;
        let mut part_num = None;
        let mut time = None;
        let mut quest_seen = false;
        for token in line.split_whitespace() {
            let (key, value) = token.split_once('=').ok_or("invalid field")?;
            match key {
                "id" => id = Some(value.parse::<u64>().map_err(|_| "invalid id")?),
                "quest" => {
                    value.parse::<u64>().map_err(|_| "invalid quest")?;
                    quest_seen = true;
                }
                "part" => {
                    let p = value.parse::<u32>().map_err(|_| "invalid part")?;
                    if !(1..=3).contains(&p) {
                        return Err("invalid part number".into());
                    }
                    part_num = Some(p);
                }
                "time" => time = Some(value.parse::<u64>().map_err(|_| "invalid time")?),
                _ => return Err("unknown field".into()),
            }
        }
        if !quest_seen {
            return Err("missing quest field".into());
        }
        let id = id.ok_or("missing id")?;
        part_num.ok_or("missing part")?;
        let time = time.ok_or("missing time")?;
        let entry = stats.entry(id).or_default();
        entry.0 += 1;
        entry.1 += time;
    }
    if records == 0 {
        return Err("invalid input".into());
    }
    let mut ranking: Vec<(u64, u64)> = stats.values().copied().collect();
    ranking.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for pair in ranking.windows(2) {
        if pair[0] == pair[1] {
            return Err("tied ranking".into());
        }
    }
    let checksum: u128 = ranking
        .iter()
        .enumerate()
        .map(|(i, &(_, t))| (i as u128 + 1) * (t as u128))
        .sum();
    Ok(checksum.to_string())
}

fn parse_record(line: &str) -> Result<(u64, u64, usize, u64), crate::ec::PuzzleError> {
    let mut id = None;
    let mut quest = None;
    let mut part_num = None;
    let mut time = None;
    for token in line.split_whitespace() {
        let (key, value) = token.split_once('=').ok_or("invalid field")?;
        match key {
            "id" => id = Some(value.parse::<u64>().map_err(|_| "invalid id")?),
            "quest" => quest = Some(value.parse::<u64>().map_err(|_| "invalid quest")?),
            "part" => {
                let p = value.parse::<usize>().map_err(|_| "invalid part")?;
                if !(1..=3).contains(&p) {
                    return Err("invalid part number".into());
                }
                part_num = Some(p);
            }
            "time" => time = Some(value.parse::<u64>().map_err(|_| "invalid time")?),
            _ => return Err("unknown field".into()),
        }
    }
    Ok((
        id.ok_or("missing id")?,
        quest.ok_or("missing quest")?,
        part_num.ok_or("missing part")?,
        time.ok_or("missing time")?,
    ))
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    // (quest, id) -> times for parts 1, 2, 3
    let mut results: BTreeMap<(u64, u64), [Option<u64>; 3]> = BTreeMap::new();
    let mut records = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        records += 1;
        let (id, quest, part_num, time) = parse_record(line)?;
        let entry = results.entry((quest, id)).or_insert([None; 3]);
        if entry[part_num - 1].replace(time).is_some() {
            return Err("duplicate result".into());
        }
    }
    if records == 0 {
        return Err("invalid input".into());
    }
    let mut scores: BTreeMap<u64, u64> = BTreeMap::new();
    for &(_, id) in results.keys() {
        scores.entry(id).or_default();
    }
    // Group results by quest for ranking calculations.
    type ByQuest = BTreeMap<u64, Vec<(u64, [Option<u64>; 3])>>;
    let mut by_quest: ByQuest = BTreeMap::new();
    for (&(quest, id), &times) in &results {
        by_quest.entry(quest).or_default().push((id, times));
    }
    for participants in by_quest.values() {
        for part_idx in 0..3 {
            let mut ranked: Vec<(u64, u64)> = Vec::new();
            for &(id, times) in participants {
                let mut total = 0u64;
                let mut complete = true;
                for t in &times[..=part_idx] {
                    match t {
                        Some(v) => total += *v,
                        None => {
                            complete = false;
                            break;
                        }
                    }
                }
                if complete {
                    ranked.push((total, id));
                }
            }
            ranked.sort_unstable();
            let base = 50u64 * (part_idx as u64 + 1);
            let mut position = 1u64;
            let mut i = 0usize;
            while i < ranked.len() {
                let mut j = i + 1;
                while j < ranked.len() && ranked[j].0 == ranked[i].0 {
                    j += 1;
                }
                let group_len = (j - i) as u64;
                let points = base.saturating_sub(position - 1);
                if points > 0 {
                    for &(_, id) in &ranked[i..j] {
                        *scores.entry(id).or_default() += points;
                    }
                }
                position += group_len;
                i = j;
            }
        }
    }
    let mut final_scores: Vec<u64> = scores.values().copied().collect();
    final_scores.sort_unstable_by(|a, b| b.cmp(a));
    let mut checksum = 0u128;
    let mut position = 1u64;
    let mut i = 0usize;
    while i < final_scores.len() {
        let mut j = i + 1;
        while j < final_scores.len() && final_scores[j] == final_scores[i] {
            j += 1;
        }
        let group_len = (j - i) as u128;
        checksum += (position as u128) * (final_scores[i] as u128) * group_len;
        position += group_len as u64;
        i = j;
    }
    Ok(checksum.to_string())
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
    fn example2_part3() {
        let input = std::fs::read_to_string("./input/2026/ec2026q04p3ex2.txt").unwrap();
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(solve(&lines, 3).unwrap(), "3004");
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["bad"], solve, "invalid field");
    }
}
