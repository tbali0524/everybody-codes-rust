//! [ec](https://everybody.codes/event/2024/quests/7)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const TRACK_LENGTH: usize = 10;
const RACE_LOOPS: usize = 10;
const RACE_LOOPS_PART3: usize = 2024;
const FINAL_PLAN_LEN: usize = 11;
const FINAL_PLUS: usize = 5;
const FINAL_MINUS: usize = 3;
const FINAL_EQUAL: usize = 3;
const INITIAL_POWER: i64 = 10;

type Plan<'a> = (&'a str, Vec<char>);

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 7,
        title: "Not Fast but Furious",
        solution: ("DFAJBGCKE", "EHCGDIJAF", "3702"),
        example_solutions: vec![("BDCA", "DCBA", "0")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    // ---------- Check and Parse input
    match part {
        1 => solve_part1(&parse_plans(input)?),
        2 => {
            let (plans, track) = parse_plans_with_track(input)?;
            let segments = track_loop(&track)?;
            solve_part2(&plans, &segments)
        }
        3 => {
            let (plans, track) = parse_plans_with_track(input)?;
            if plans.len() != 1 {
                return Err(format!(
                    "part 3 input must contain exactly one rival plan, found {}",
                    plans.len()
                ))?;
            }
            let segments = track_loop(&track)?;
            solve_part3(&plans[0], &segments)
        }
        _ => Err("invalid part")?,
    }
}

fn parse_plan_line(line: &str) -> Result<Plan<'_>, String> {
    let (name, actions_str) = line
        .split_once(':')
        .ok_or_else(|| format!("each line must contain a plan name and actions: `{line}`"))?;
    if name.is_empty() {
        return Err(format!("plan name cannot be empty: `{line}`"));
    }
    if actions_str.is_empty() {
        return Err(format!("plan actions cannot be empty: `{line}`"));
    }
    let mut actions = Vec::new();
    for action in actions_str.split(',') {
        let mut chars = action.chars();
        let c = chars
            .next()
            .filter(|_| chars.next().is_none())
            .ok_or_else(|| format!("invalid action `{action}` in plan `{name}`"))?;
        if !matches!(c, '+' | '-' | '=') {
            return Err(format!("invalid action `{action}` in plan `{name}`"));
        }
        actions.push(c);
    }
    Ok((name, actions))
}

fn parse_plans<'a>(input: PuzzleInput<'a>) -> Result<Vec<Plan<'a>>, String> {
    if input.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    input.iter().map(|&line| parse_plan_line(line)).collect()
}

fn parse_plans_with_track<'a>(
    input: PuzzleInput<'a>,
) -> Result<(Vec<Plan<'a>>, Vec<Vec<char>>), String> {
    if input.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    let blank_idx = input
        .iter()
        .position(|line| line.is_empty())
        .ok_or_else(|| "missing blank line before the track".to_owned())?;
    let plans = parse_plans(&input[..blank_idx])?;
    let track_lines = &input[blank_idx + 1..];
    if track_lines.is_empty() {
        return Err("track cannot be empty".to_owned());
    }
    let track = track_lines
        .iter()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    for &c in track.iter().flatten() {
        if !matches!(c, '+' | '-' | '=' | 'S' | ' ') {
            return Err(format!("invalid track cell `{c}`"));
        }
    }
    Ok((plans, track))
}

fn is_track_cell(c: char) -> bool {
    matches!(c, '+' | '-' | '=' | 'S')
}

fn track_loop(track: &[Vec<char>]) -> Result<Vec<char>, String> {
    let height = track.len();
    let width = track.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut start = None;
    let mut start_count = 0;
    for (r, row) in track.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == 'S' {
                start = Some((r, c));
                start_count += 1;
            }
        }
    }
    if start_count != 1 {
        return Err(format!(
            "track must contain exactly one S, found {start_count}"
        ));
    }
    let start = start.unwrap();
    let is_track = |r: isize, c: isize| -> bool {
        r >= 0
            && r < height as isize
            && c >= 0
            && c < width as isize
            && track[r as usize]
                .get(c as usize)
                .is_some_and(|&cell| is_track_cell(cell))
    };
    let neighbors = |pos: (usize, usize)| -> Vec<(usize, usize)> {
        let (r, c) = pos;
        [(-1isize, 0isize), (0, 1), (1, 0), (0, -1)]
            .into_iter()
            .filter_map(|(dr, dc)| {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                is_track(nr, nc).then_some((nr as usize, nc as usize))
            })
            .collect()
    };
    let start_neighbors = neighbors(start);
    if start_neighbors.is_empty() {
        return Err("S has no adjacent track segment".to_owned());
    }
    let mut candidates = Vec::new();
    for first in start_neighbors {
        let mut path = Vec::new();
        let mut prev = start;
        let mut current = first;
        let mut valid = true;
        for _ in 0..=(height * width) {
            if current == start {
                break;
            }
            path.push(current);
            let next_steps = neighbors(current)
                .into_iter()
                .filter(|&pos| pos != prev)
                .collect::<Vec<_>>();
            if next_steps.len() != 1 {
                valid = false;
                break;
            }
            prev = current;
            current = next_steps[0];
        }
        if valid && current == start {
            candidates.push(path);
        }
    }
    if candidates.is_empty() {
        return Err("track does not form a single closed loop".to_owned());
    }
    // Pick the clockwise traversal (positive signed area in screen coordinates).
    let mut chosen = None;
    for path in candidates {
        let mut points = Vec::with_capacity(path.len() + 1);
        points.push(start);
        points.extend(path.iter().copied());
        let mut area2 = 0i64;
        for i in 0..points.len() {
            let (r1, c1) = points[i];
            let (r2, c2) = points[(i + 1) % points.len()];
            area2 += c1 as i64 * r2 as i64 - c2 as i64 * r1 as i64;
        }
        if chosen.is_none() || area2 > 0 {
            chosen = Some(path);
        }
        if area2 > 0 {
            break;
        }
    }
    let chosen = chosen.unwrap();
    let mut segments = Vec::with_capacity(chosen.len() + 1);
    for &(r, c) in &chosen {
        segments.push(track[r][c]);
    }
    segments.push('S');
    Ok(segments)
}

fn apply_action(power: i64, action: char) -> i64 {
    match action {
        '+' => power + 1,
        '-' => (power - 1).max(0),
        '=' => power,
        _ => unreachable!(),
    }
}

fn rank_plans(mut totals: Vec<(&str, i64)>) -> String {
    totals.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    totals.iter().map(|(name, _)| *name).collect()
}

fn solve_part1(plans: &[Plan]) -> PuzzleResult {
    let totals = plans
        .iter()
        .map(|(name, actions)| {
            let mut power = INITIAL_POWER;
            let mut total = 0;
            for segment in 0..TRACK_LENGTH {
                power = apply_action(power, actions[segment % actions.len()]);
                total += power;
            }
            (*name, total)
        })
        .collect();
    Ok(rank_plans(totals))
}

fn solve_part2(plans: &[Plan], segments: &[char]) -> PuzzleResult {
    let totals = plans
        .iter()
        .map(|(name, actions)| {
            let mut power = INITIAL_POWER;
            let mut total = 0;
            let mut action_idx = 0;
            for _ in 0..RACE_LOOPS {
                for &terrain in segments {
                    let action = actions[action_idx % actions.len()];
                    action_idx += 1;
                    power = match terrain {
                        '+' => power + 1,
                        '-' => (power - 1).max(0),
                        '=' | 'S' => apply_action(power, action),
                        _ => unreachable!(),
                    };
                    total += power;
                }
            }
            (*name, total)
        })
        .collect();
    Ok(rank_plans(totals))
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

fn total_essence(actions: &[char], segments: &[char], loops: usize) -> i64 {
    let action_len = actions.len();
    let loop_len = segments.len();
    let period = action_len / gcd(action_len, loop_len % action_len);

    let mut power = INITIAL_POWER;
    let mut action_idx = 0;
    let mut cycle_total = 0;
    let mut min_power = power;
    for _ in 0..period {
        for &terrain in segments {
            let action = actions[action_idx % action_len];
            action_idx += 1;
            power = match terrain {
                '+' => power + 1,
                '-' => (power - 1).max(0),
                '=' | 'S' => apply_action(power, action),
                _ => unreachable!(),
            };
            min_power = min_power.min(power);
            cycle_total += power;
        }
    }
    let delta = power - INITIAL_POWER;
    let full_cycles = loops / period;
    let remainder = loops % period;
    if min_power > 0 && delta >= 0 {
        let steps_per_cycle = (period * loop_len) as i64;
        let cycle_count = full_cycles as i64;
        let mut total = cycle_count * cycle_total
            + steps_per_cycle * delta * cycle_count * (cycle_count - 1) / 2;
        let mut power = INITIAL_POWER + cycle_count * delta;
        let mut action_idx = 0;
        for _ in 0..remainder {
            for &terrain in segments {
                let action = actions[action_idx % action_len];
                action_idx += 1;
                power = match terrain {
                    '+' => power + 1,
                    '-' => (power - 1).max(0),
                    '=' | 'S' => apply_action(power, action),
                    _ => unreachable!(),
                };
                total += power;
            }
        }
        return total;
    }

    // Fallback when clamping at zero could affect extrapolation.
    let mut power = INITIAL_POWER;
    let mut action_idx = 0;
    let mut total = 0;
    for _ in 0..loops {
        for &terrain in segments {
            let action = actions[action_idx % action_len];
            action_idx += 1;
            power = match terrain {
                '+' => power + 1,
                '-' => (power - 1).max(0),
                '=' | 'S' => apply_action(power, action),
                _ => unreachable!(),
            };
            total += power;
        }
    }
    total
}

fn validate_final_plan(actions: &[char]) -> Result<(), String> {
    if actions.len() != FINAL_PLAN_LEN {
        return Err(format!(
            "part 3 plan must contain exactly {FINAL_PLAN_LEN} actions"
        ));
    }
    let plus = actions.iter().filter(|&&action| action == '+').count();
    let minus = actions.iter().filter(|&&action| action == '-').count();
    let equal = actions.iter().filter(|&&action| action == '=').count();
    if (plus, minus, equal) != (FINAL_PLUS, FINAL_MINUS, FINAL_EQUAL) {
        return Err(format!(
            "part 3 plan must contain exactly {FINAL_PLUS} '+', {FINAL_MINUS} '-', and {FINAL_EQUAL} '=' actions"
        ));
    }
    Ok(())
}

fn solve_part3(rival: &Plan, segments: &[char]) -> PuzzleResult {
    validate_final_plan(&rival.1)?;
    let rival_total = total_essence(&rival.1, segments, RACE_LOOPS_PART3);
    let mut wins = 0usize;
    let mut current = Vec::with_capacity(FINAL_PLAN_LEN);
    generate_final_plans(
        FINAL_PLUS,
        FINAL_MINUS,
        FINAL_EQUAL,
        &mut current,
        segments,
        rival_total,
        &mut wins,
    );
    Ok(wins.to_string())
}

fn generate_final_plans(
    plus: usize,
    minus: usize,
    equal: usize,
    current: &mut Vec<char>,
    segments: &[char],
    rival_total: i64,
    wins: &mut usize,
) {
    if plus == 0 && minus == 0 && equal == 0 {
        if total_essence(current, segments, RACE_LOOPS_PART3) > rival_total {
            *wins += 1;
        }
        return;
    }
    if plus > 0 {
        current.push('+');
        generate_final_plans(plus - 1, minus, equal, current, segments, rival_total, wins);
        current.pop();
    }
    if minus > 0 {
        current.push('-');
        generate_final_plans(plus, minus - 1, equal, current, segments, rival_total, wins);
        current.pop();
    }
    if equal > 0 {
        current.push('=');
        generate_final_plans(plus, minus, equal - 1, current, segments, rival_total, wins);
        current.pop();
    }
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
    fn invalid_format() {
        test_invalid_msg(&["a"], solve, "each line must contain");
        test_invalid_msg(&[":+"], solve, "plan name cannot be empty");
        test_invalid_msg(&["A:"], solve, "plan actions cannot be empty");
        test_invalid_msg(&["A:+,x"], solve, "invalid action");
        test_invalid_msg(&["A:++"], solve, "invalid action");
    }

    #[test]
    fn invalid_part2_input() {
        assert!(solve(&["A:+"], 2).is_err());
        assert!(solve(&["A:+", "", "S+"], 2).is_err());
        assert!(solve(&["A:+", "", "S#"], 2).is_err());
        assert!(solve(&["A:+", "", "=+"], 2).is_err());
    }

    #[test]
    fn invalid_part3_input() {
        assert!(solve(&["A:+", "", "S+"], 3).is_err());
        assert!(solve(&["A:+,-", "", "S+"], 3).is_err());
    }
}
