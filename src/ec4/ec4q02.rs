//! [ec](https://everybody.codes/story/4/quests/2)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

struct LaunchPlan {
    start: (i64, i64),
    beacons: [(i64, i64); 3],
    moves: Vec<u8>,
}

fn parse_point(text: &str) -> Result<(i64, i64), String> {
    let inner = text
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("invalid point: {text}"))?;
    let mut parts = inner.split(',');
    let x = parts
        .next()
        .ok_or_else(|| format!("invalid point: {text}"))?
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("invalid x coordinate in point: {text}"))?;
    let y = parts
        .next()
        .ok_or_else(|| format!("invalid point: {text}"))?
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("invalid y coordinate in point: {text}"))?;
    if parts.next().is_some() {
        return Err(format!("invalid point: {text}"));
    }
    Ok((x, y))
}

fn parse_launch_plan(input: PuzzleInput) -> Result<LaunchPlan, String> {
    if input.len() < 5 {
        return Err("input must contain START, A, B, C and MOVES lines".into());
    }
    let mut start = None;
    let mut beacons = [(0i64, 0i64); 3];
    let mut seen = [false; 3];
    let mut moves = None;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("invalid line: {line}"))?;
        match key.trim() {
            "START" => start = Some(parse_point(value)?),
            "A" => {
                beacons[0] = parse_point(value)?;
                seen[0] = true;
            }
            "B" => {
                beacons[1] = parse_point(value)?;
                seen[1] = true;
            }
            "C" => {
                beacons[2] = parse_point(value)?;
                seen[2] = true;
            }
            "MOVES" => {
                let bytes = value.trim().as_bytes();
                if bytes.iter().any(|b| !matches!(b, b'A'..=b'C')) {
                    return Err("MOVES contains invalid beacon letter".into());
                }
                moves = Some(bytes.to_vec());
            }
            other => return Err(format!("unknown key: {other}")),
        }
    }
    let start = start.ok_or("missing START")?;
    if !seen.iter().all(|&s| s) {
        return Err("missing beacon position".into());
    }
    let moves = moves.ok_or("missing MOVES")?;
    if moves.is_empty() {
        return Err("MOVES must not be empty".into());
    }
    Ok(LaunchPlan {
        start,
        beacons,
        moves,
    })
}

type Setup = ((i64, i64), [(i64, i64); 3]);

fn parse_setup(input: PuzzleInput) -> Result<Setup, String> {
    if input.len() < 4 {
        return Err("input must contain START, A, B and C lines".into());
    }
    let mut start = None;
    let mut beacons = [(0i64, 0i64); 3];
    let mut seen = [false; 3];
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("invalid line: {line}"))?;
        match key.trim() {
            "START" => start = Some(parse_point(value)?),
            "A" => {
                beacons[0] = parse_point(value)?;
                seen[0] = true;
            }
            "B" => {
                beacons[1] = parse_point(value)?;
                seen[1] = true;
            }
            "C" => {
                beacons[2] = parse_point(value)?;
                seen[2] = true;
            }
            other => return Err(format!("unknown key: {other}")),
        }
    }
    let start = start.ok_or("missing START")?;
    if !seen.iter().all(|&s| s) {
        return Err("missing beacon position".into());
    }
    Ok((start, beacons))
}

fn halfway(from: (i64, i64), to: (i64, i64)) -> (i64, i64) {
    ((from.0 + to.0).div_euclid(2), (from.1 + to.1).div_euclid(2))
}

fn firefly_count(visited: &HashSet<(i64, i64)>) -> usize {
    let mut fireflies = HashSet::new();
    for &(x, y) in visited {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let neighbor = (x + dx, y + dy);
            if !visited.contains(&neighbor) {
                fireflies.insert(neighbor);
            }
        }
    }
    fireflies.len()
}

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 4,
        day: 2,
        title: "Sir Sierpinski's Sparkballs",
        solution: ("63", "1717", "15193"),
        example_solutions: vec![("8", "25", "42")],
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

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let plan = parse_launch_plan(input)?;
    let visited = simulate(&plan);
    Ok(visited.len().to_string())
}

fn simulate(plan: &LaunchPlan) -> HashSet<(i64, i64)> {
    let mut pos = plan.start;
    let mut visited = HashSet::new();
    visited.insert(pos);
    for &move_letter in &plan.moves {
        let beacon = plan.beacons[(move_letter - b'A') as usize];
        pos = halfway(pos, beacon);
        visited.insert(pos);
    }
    visited
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let plan = parse_launch_plan(input)?;
    let visited = simulate(&plan);
    Ok(firefly_count(&visited).to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (start, beacons) = parse_setup(input)?;
    let mut reachable = HashSet::new();
    let mut queue = VecDeque::new();
    reachable.insert(start);
    queue.push_back(start);
    while let Some(pos) = queue.pop_front() {
        for &beacon in &beacons {
            let next = halfway(pos, beacon);
            if reachable.insert(next) {
                queue.push_back(next);
            }
        }
    }
    Ok(firefly_count(&reachable).to_string())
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
        let input_s = std::fs::read_to_string("input/4/ec4q02p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "46");
    }

    #[test]
    fn part3_example2() {
        let input_s = std::fs::read_to_string("input/4/ec4q02p3ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "432");
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input must contain START, A, B, C and MOVES");
        test_invalid_msg(
            &["START=[0,0]", "A=[0,0]", "B=[1,1]", "C=[2,2]", "MOVES=ABX"],
            solve,
            "invalid beacon letter",
        );
        test_invalid_msg(
            &["START=[0,0]", "A=[0,0]", "B=[1,1]", "C=[2,2]", "MOVES="],
            solve,
            "must not be empty",
        );
        test_invalid_msg(
            &[
                "START=[0,0]",
                "A=[0,0]",
                "B=[1,1]",
                "C=[2,2]",
                "MOVES=ABC",
                "D=[1,1]",
            ],
            solve,
            "unknown key",
        );
        test_invalid_msg(
            &["START=[x,0]", "A=[0,0]", "B=[1,1]", "C=[2,2]", "MOVES=ABC"],
            solve,
            "invalid x coordinate",
        );
        test_invalid_msg(
            &["START=[0,x]", "A=[0,0]", "B=[1,1]", "C=[2,2]", "MOVES=ABC"],
            solve,
            "invalid y coordinate",
        );
        let setup = ["START=[0,0]", "A=[0,0]", "B=[1,1]", "C=[2,2]"];
        assert!(solve_part3(&setup).is_ok());
        assert!(solve(&setup, 2).is_err());
        assert!(solve_part3(&["START=[0,0]"]).is_err());
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
