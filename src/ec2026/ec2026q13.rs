//! [ec](https://everybody.codes/event/2026/quests/13)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 13,
        title: "The Tickursion",
        solution: ("30", "129217", "1275718054562"),
        example_solutions: vec![
            ("5", "21", "984329851511"),
            ("7", "135370", "0"),
            ("9", "0", "0"),
        ],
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

#[derive(Clone, Copy)]
struct Hand {
    positions: i128,
    direction: i128,
    current: i128,
    moves: i128,
}

fn parse_key<'a>(line: &'a str, key: &str) -> Result<&'a str, crate::ec::PuzzleError> {
    line.strip_prefix(key)
        .and_then(|rest| rest.strip_prefix(' '))
        .ok_or_else(|| format!("missing {key} line").into())
}

fn parse_hands(input: PuzzleInput) -> Result<[Hand; 3], crate::ec::PuzzleError> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() != 4 {
        return Err("expected four lines".into());
    }
    let hands_str = parse_key(lines[0], "hands")?;
    let dir_str = parse_key(lines[1], "direction")?;
    let current_str = parse_key(lines[2], "current")?;
    let move_str = parse_key(lines[3], "move")?;
    let parse_nums = |s: &str, name: &str| -> Result<[i128; 3], crate::ec::PuzzleError> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 3 {
            return Err(format!("invalid {name} line").into());
        }
        let mut vals = [0i128; 3];
        for (i, part) in parts.iter().enumerate() {
            vals[i] = part
                .parse::<i128>()
                .map_err(|_| crate::ec::PuzzleError(format!("invalid {name} value")))?;
        }
        Ok(vals)
    };
    let positions = parse_nums(hands_str, "hands")?;
    let currents = parse_nums(current_str, "current")?;
    let moves = parse_nums(move_str, "move")?;
    let dir_parts: Vec<&str> = dir_str.split(':').collect();
    if dir_parts.len() != 3 {
        return Err("invalid direction line".into());
    }
    let mut result = [Hand {
        positions: 0,
        direction: 0,
        current: 0,
        moves: 0,
    }; 3];
    for i in 0..3 {
        if positions[i] <= 0 || moves[i] < 0 || currents[i] < 0 || currents[i] >= positions[i] {
            return Err("invalid hand parameters".into());
        }
        let direction = match dir_parts[i] {
            "CW" => 1,
            "CCW" => -1,
            _ => return Err("invalid direction".into()),
        };
        result[i] = Hand {
            positions: positions[i],
            direction,
            current: currents[i],
            moves: moves[i],
        };
    }
    Ok(result)
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn floor_div(a: i128, b: i128) -> i128 {
    a.div_euclid(b)
}

fn ceil_div(a: i128, b: i128) -> i128 {
    -floor_div(-a, b)
}

/// Number of meetings for one pair of hands from time 0 until both stopped.
fn pair_meetings(a: Hand, b: Hand) -> i128 {
    let lcm = a.positions / gcd(a.positions, b.positions) * b.positions;
    let fa = lcm / a.positions;
    let fb = lcm / b.positions;

    let g = |t: i128| -> i128 {
        let ta = t.min(a.moves);
        let tb = t.min(b.moves);
        fa * (a.current + a.direction * ta) - fb * (b.current + b.direction * tb)
    };

    let mut breakpoints = vec![0i128, a.moves, b.moves];
    breakpoints.sort_unstable();
    breakpoints.dedup();

    let mut components = 0i128;
    for pair in breakpoints.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        if start == end {
            continue;
        }
        let g0 = g(start);
        let g1 = g(end);
        if g0 == g1 {
            if g0.rem_euclid(lcm) == 0 {
                components += 1;
            }
        } else {
            let lo = g0.min(g1);
            let hi = g0.max(g1);
            let k_min = ceil_div(lo, lcm);
            let k_max = floor_div(hi, lcm);
            if k_max >= k_min {
                components += k_max - k_min + 1;
            }
        }
    }
    // Shared endpoints of consecutive linear segments belong to one component.
    if breakpoints.len() > 2 {
        for &t in &breakpoints[1..breakpoints.len() - 1] {
            if g(t).rem_euclid(lcm) == 0 {
                components -= 1;
            }
        }
    }
    // Being aligned at time 0 is not a meeting.
    if g(0).rem_euclid(lcm) == 0 {
        components -= 1;
    }
    components.max(0)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let hands = parse_hands(input)?;
    Ok(sum_meetings(&hands).to_string())
}

fn sum_meetings(hands: &[Hand; 3]) -> i128 {
    pair_meetings(hands[0], hands[1])
        + pair_meetings(hands[0], hands[2])
        + pair_meetings(hands[1], hands[2])
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in input {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(current);
                current = Vec::new();
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    if blocks.is_empty() {
        return Err("no clocks found".into());
    }
    let mut total = 0i128;
    for block in blocks {
        let hands = parse_hands(&block)?;
        total += sum_meetings(&hands);
    }
    Ok(total.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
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
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn part2_example2() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q13p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "135370");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&[], solve, "expected four lines");
        test_invalid_msg(
            &[
                "hands 6:8:12",
                "direction CW:XX:CW",
                "current 1:2:2",
                "move 1:2:3",
            ],
            solve,
            "invalid direction",
        );
    }
}
