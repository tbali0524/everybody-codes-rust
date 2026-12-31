//! [ec](https://everybody.codes/story/4/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashSet;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 4,
        day: 1,
        title: "The Recamán Drapery",
        solution: ("314", "32723", "39591"),
        example_solutions: vec![("66", "43", "27"), ("34", "0", "35")],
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

fn parse_sequences(input: PuzzleInput) -> Result<Vec<Vec<i128>>, String> {
    if input.is_empty() {
        return Err("input must contain at least one sequence".into());
    }
    input
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let line = line.trim();
            if line.is_empty() {
                return Err(format!("empty sequence at line {}", idx + 1));
            }
            line.split(',')
                .map(|token| {
                    let token = token.trim();
                    let jump = token
                        .parse::<i128>()
                        .map_err(|_| format!("invalid jump length: {token}"))?;
                    if jump <= 0 {
                        return Err(format!("jump length must be positive: {token}"));
                    }
                    Ok(jump)
                })
                .collect()
        })
        .collect()
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let sequences = parse_sequences(input)?;
    let mut total = 0i128;
    for sequence in sequences {
        let mut position = 0i128;
        let mut visited = HashSet::new();
        visited.insert(position);
        for jump in sequence {
            let candidate = position - jump;
            if candidate > 0 && !visited.contains(&candidate) {
                position = candidate;
            } else {
                position += jump;
            }
            visited.insert(position);
        }
        total += position;
    }
    Ok(total.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let sequences = parse_sequences(input)?;
    let mut total = 0i128;
    for sequence in sequences {
        let mut position = 0i128;
        let mut visited = HashSet::new();
        visited.insert(position);
        for jump in sequence {
            let candidate = position - jump;
            if candidate > 0 && !visited.contains(&candidate) {
                position = candidate;
            } else {
                let mut forward = position + jump;
                while visited.contains(&forward) {
                    forward += 1;
                }
                position = forward;
            }
            visited.insert(position);
        }
        total += position;
    }
    Ok(total.to_string())
}

fn crosses(a: i128, b: i128, c: i128, d: i128) -> bool {
    // Arcs on the same side of the number line cross iff their endpoints
    // strictly interleave. Nested arcs and arcs sharing an endpoint do not cross.
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    let (c, d) = if c <= d { (c, d) } else { (d, c) };
    (a < c && c < b && b < d) || (c < a && a < d && d < b)
}

fn arc_crosses_existing(side_arcs: &[(i128, i128)], from: i128, to: i128) -> bool {
    side_arcs.iter().any(|&(a, b)| crosses(a, b, from, to))
}

fn forward_upper_bound(side_arcs: &[(i128, i128)], from: i128) -> Option<i128> {
    // If `from` is strictly inside an existing arc on this side, a forward arc
    // starting at `from` crosses that existing arc as soon as it reaches or
    // exceeds the arc's far endpoint. Therefore only destinations below that
    // endpoint can be valid.
    side_arcs
        .iter()
        .filter_map(|&(a, b)| {
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            (lo < from && from < hi).then_some(hi)
        })
        .min()
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let sequences = parse_sequences(input)?;
    let mut total = 0i128;
    for sequence in sequences {
        let mut position = 0i128;
        let mut visited = HashSet::new();
        visited.insert(position);
        let mut arcs: [Vec<(i128, i128)>; 2] = [Vec::new(), Vec::new()];
        let mut arcs_drawn = 0usize;
        for jump in sequence {
            let side = arcs_drawn % 2;
            let backward = position - jump;
            if backward > 0
                && !visited.contains(&backward)
                && !arc_crosses_existing(&arcs[side], backward, position)
            {
                let from = position;
                position = backward;
                visited.insert(position);
                arcs[side].push((from, position));
                arcs_drawn += 1;
                continue;
            }
            let upper = forward_upper_bound(&arcs[side], position);
            let mut forward = position + jump;
            let destination = loop {
                if let Some(limit) = upper
                    && forward >= limit
                {
                    break None;
                }
                if !visited.contains(&forward)
                    && !arc_crosses_existing(&arcs[side], position, forward)
                {
                    break Some(forward);
                }
                forward += 1;
            };
            let Some(destination) = destination else {
                // No valid forward jump exists; skip this jump entirely.
                continue;
            };
            let from = position;
            position = destination;
            visited.insert(position);
            arcs[side].push((from, position));
            arcs_drawn += 1;
        }
        total += position;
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input must contain at least one sequence");
        test_invalid_msg(&[""], solve, "empty sequence");
        test_invalid_msg(&["1,x,3"], solve, "invalid jump length");
        test_invalid_msg(&["1,0,3"], solve, "jump length must be positive");
        test_invalid_msg(&["1,-2,3"], solve, "jump length must be positive");
    }
}
