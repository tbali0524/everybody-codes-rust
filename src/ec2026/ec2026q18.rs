//! [ec](https://everybody.codes/event/2026/quests/18)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 18,
        title: "The Keyometry",
        solution: ("919", "2268789", "938336931306183"),
        example_solutions: vec![("96", "205", "0")],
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

fn parse_stacks(input: PuzzleInput) -> Result<Vec<(usize, usize)>, String> {
    let mut stacks = Vec::new();
    for &line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let x_part = parts.next().ok_or("missing x")?;
        let y_part = parts.next().ok_or("missing y")?;
        if parts.next().is_some() {
            return Err(format!("unexpected tokens in line: {line}"));
        }
        let x = x_part
            .strip_prefix("x=")
            .ok_or("missing x=")?
            .parse::<usize>()
            .map_err(|_| "invalid x")?;
        let y = y_part
            .strip_prefix("y=")
            .ok_or("missing y=")?
            .parse::<usize>()
            .map_err(|_| "invalid y")?;
        if y == 0 {
            return Err("stack height must be positive".into());
        }
        stacks.push((x, y));
    }
    if stacks.is_empty() {
        return Err("no stacks".into());
    }
    Ok(stacks)
}

fn mould_units(stacks: &[(usize, usize)]) -> usize {
    let max_y = stacks.iter().map(|&(_, y)| y).max().unwrap_or(0);
    let mut total = 0usize;
    for row in 0..max_y {
        let mut min_x = usize::MAX;
        let mut max_x = 0usize;
        for &(x, y) in stacks {
            if y > row {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
        }
        if min_x <= max_x {
            total += max_x - min_x + 1;
        }
    }
    total
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let stacks = parse_stacks(input)?;
    let ans = mould_units(&stacks);
    Ok(ans.to_string())
}

fn parse_stacks_with_width(input: PuzzleInput) -> Result<Vec<(usize, usize, usize)>, String> {
    let mut stacks = Vec::new();
    for &line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let x_part = parts.next().ok_or("missing x")?;
        let y_part = parts.next().ok_or("missing y")?;
        let w_part = parts.next().ok_or("missing width")?;
        if parts.next().is_some() {
            return Err(format!("unexpected tokens in line: {line}"));
        }
        let x = x_part
            .strip_prefix("x=")
            .ok_or("missing x=")?
            .parse::<usize>()
            .map_err(|_| "invalid x")?;
        let y = y_part
            .strip_prefix("y=")
            .ok_or("missing y=")?
            .parse::<usize>()
            .map_err(|_| "invalid y")?;
        let w = w_part
            .strip_prefix("width=")
            .ok_or("missing width=")?
            .parse::<usize>()
            .map_err(|_| "invalid width")?;
        if y == 0 || w == 0 {
            return Err("stack height and width must be positive".into());
        }
        stacks.push((x, y, w));
    }
    if stacks.is_empty() {
        return Err("no stacks".into());
    }
    Ok(stacks)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let stacks = parse_stacks_with_width(input)?;
    // Process heights from top to bottom, maintaining the covered x-range.
    let mut sorted = stacks;
    sorted.sort_unstable_by_key(|stack| std::cmp::Reverse(stack.1));
    let mut ans = 0usize;
    let mut prev_y = sorted[0].1;
    let mut min_left = usize::MAX;
    let mut max_right = 0usize;
    let mut idx = 0usize;
    while idx < sorted.len() {
        let y = sorted[idx].1;
        if min_left <= max_right {
            ans += (prev_y - y) * (max_right - min_left + 1);
        }
        while idx < sorted.len() && sorted[idx].1 == y {
            let (x, _, w) = sorted[idx];
            min_left = min_left.min(x);
            max_right = max_right.max(x + w - 1);
            idx += 1;
        }
        prev_y = y;
    }
    if min_left <= max_right {
        ans += prev_y * (max_right - min_left + 1);
    }
    Ok(ans.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    // Same rectangle format and row-filling rule as part 2, using a height sweep.
    solve_part2(input)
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
        test_invalid(&["bad"], solve);
    }
}
