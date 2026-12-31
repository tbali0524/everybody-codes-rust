//! [ec](https://everybody.codes/event/2025/quests/19)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 19,
        title: "Flappy Quack",
        solution: ("65", "681", "4346212"),
        example_solutions: vec![("24", "22", "0")],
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

fn parse_passages(input: PuzzleInput) -> Result<Vec<(i64, i64, i64)>, String> {
    let mut passages = Vec::new();
    for raw in input {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() != 3 {
            return Err("invalid passage".into());
        }
        let x: i64 = parts[0].trim().parse().map_err(|_| "invalid passage x")?;
        let start: i64 = parts[1]
            .trim()
            .parse()
            .map_err(|_| "invalid passage start")?;
        let size: i64 = parts[2]
            .trim()
            .parse()
            .map_err(|_| "invalid passage size")?;
        if x <= 0 || start < 0 || size <= 0 {
            return Err("invalid passage values".into());
        }
        if let Some(&(prev_x, _, _)) = passages.last()
            && x < prev_x
        {
            return Err("passages not ordered".into());
        }
        passages.push((x, start, size));
    }
    if passages.is_empty() {
        return Err("empty input".into());
    }
    Ok(passages)
}

fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    intervals.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(intervals.len());
    for (lo, hi) in intervals {
        if let Some(last) = merged.last_mut()
            && lo <= last.1 + 2
        {
            last.1 = last.1.max(hi);
            continue;
        }
        merged.push((lo, hi));
    }
    merged
}

fn solve_min_flaps(input: PuzzleInput) -> Result<i64, String> {
    let passages = parse_passages(input)?;
    let mut intervals: Vec<(i64, i64)> = vec![(0, 0)];
    let mut prev_x: i64 = 0;
    let mut last_x: i64 = 0;
    let mut idx = 0;
    while idx < passages.len() {
        let x = passages[idx].0;
        let mut openings: Vec<(i64, i64)> = Vec::new();
        while idx < passages.len() && passages[idx].0 == x {
            let (_, start, size) = passages[idx];
            openings.push((start, start + size - 1));
            idx += 1;
        }
        let delta = x - prev_x;
        let expanded: Vec<(i64, i64)> = intervals
            .iter()
            .map(|&(lo, hi)| (lo - delta, hi + delta))
            .collect();
        let expanded = merge_intervals(expanded);
        let parity = x.rem_euclid(2);
        let mut next_intervals = Vec::new();
        for &(elo, ehi) in &expanded {
            for &(olo, ohi) in &openings {
                let mut lo = elo.max(olo);
                let mut hi = ehi.min(ohi);
                if lo.rem_euclid(2) != parity {
                    lo += 1;
                }
                if hi.rem_euclid(2) != parity {
                    hi -= 1;
                }
                if lo <= hi {
                    next_intervals.push((lo, hi));
                }
            }
        }
        if next_intervals.is_empty() {
            return Err("no valid path".into());
        }
        intervals = merge_intervals(next_intervals);
        prev_x = x;
        last_x = x;
    }
    let min_y = intervals
        .iter()
        .map(|&(lo, _)| lo)
        .min()
        .ok_or("empty input")?;
    Ok((last_x + min_y) / 2)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let ans = solve_min_flaps(input)?;
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let ans = solve_min_flaps(input)?;
    Ok(ans.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let ans = solve_min_flaps(input)?;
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
    fn invalid() {
        test_invalid(&["1,2"], solve);
    }
}
