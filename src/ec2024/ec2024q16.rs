//! [ec](https://everybody.codes/event/2024/quests/16)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 16,
        title: "Cat Grin of Fortune",
        solution: ("<.* -:< >.< <,*", "129430320325", "565 63"),
        example_solutions: vec![(">.- -.- ^,-", "280014668134", "627 128")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part".into()),
    }
}

fn parse_wheels(input: PuzzleInput) -> Result<(Vec<usize>, Vec<Vec<String>>), String> {
    let mut lines = input.iter().map(|l| l.trim_end());
    let first = lines
        .by_ref()
        .find(|l| !l.trim().is_empty())
        .ok_or("empty input")?;
    let steps: Vec<usize> = first
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<usize>()
                .map_err(|_| "invalid wheel step".to_owned())
        })
        .collect::<Result<_, _>>()?;
    if steps.is_empty() {
        return Err("no wheels".into());
    }
    let rows: Vec<&str> = lines.collect();
    let first_row = rows
        .iter()
        .copied()
        .find(|l| !l.trim().is_empty())
        .ok_or("missing wheel data")?;
    let mut spans = Vec::new();
    let mut pos = 0;
    while pos < first_row.len() {
        if first_row.as_bytes()[pos] == b' ' {
            pos += 1;
            continue;
        }
        let start = pos;
        while pos < first_row.len() && first_row.as_bytes()[pos] != b' ' {
            pos += 1;
        }
        spans.push((start, pos));
    }
    if spans.len() != steps.len() {
        return Err("wheel count mismatch".into());
    }
    let mut wheels = vec![Vec::new(); steps.len()];
    for line in rows {
        if line.trim().is_empty() {
            continue;
        }
        if !line.is_ascii() {
            return Err("non-ascii data".into());
        }
        for (c, &(start, end)) in spans.iter().enumerate() {
            if start < line.len() {
                let stop = (end.min(line.len())).max(start);
                let token = line[start..stop].trim();
                if !token.is_empty() {
                    if token.contains(' ') {
                        return Err("token too wide for column".into());
                    }
                    wheels[c].push(token.to_owned());
                }
            }
        }
    }
    if wheels.iter().any(|w| w.is_empty()) {
        return Err("empty wheel".into());
    }
    Ok((steps, wheels))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (steps, wheels) = parse_wheels(input).map_err(crate::ec::PuzzleError)?;
    let pull = 100usize;
    let result = steps
        .iter()
        .zip(wheels.iter())
        .map(|(&step, wheel)| {
            let idx = (pull * step) % wheel.len();
            wheel[idx].as_str()
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(result)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (steps, wheels) = parse_wheels(input).map_err(crate::ec::PuzzleError)?;
    let mut period = 1usize;
    for (&step, wheel) in steps.iter().zip(wheels.iter()) {
        let cycle = wheel.len() / gcd(wheel.len(), step);
        period = lcm(period, cycle);
    }
    let mut coins = Vec::with_capacity(period);
    for pull in 0..period {
        let mut counts = [0u64; 256];
        for (&step, wheel) in steps.iter().zip(wheels.iter()) {
            let token = &wheel[(pull * step) % wheel.len()];
            let bytes = token.as_bytes();
            if bytes.len() < 2 {
                return Err("invalid cat symbol".into());
            }
            counts[bytes[0] as usize] += 1;
            counts[bytes[bytes.len() - 1] as usize] += 1;
        }
        let won: u64 = counts.iter().filter(|&&c| c >= 3).map(|&c| c - 2).sum();
        coins.push(won);
    }
    let cycle_sum: u64 = coins.iter().sum();
    let total_pulls: u64 = 202_420_242_024;
    let full_cycles = total_pulls / period as u64;
    let rem = (total_pulls % period as u64) as usize;
    let mut prefix_sum: u64 = coins[..=rem].iter().sum();
    prefix_sum -= coins[0];
    let total = full_cycles * cycle_sum + prefix_sum;
    Ok(total.to_string())
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}

fn coins_at(steps: &[usize], wheels: &[Vec<String>], pull: usize, shift: i64) -> i64 {
    let mut counts = [0i64; 256];
    for (&step, wheel) in steps.iter().zip(wheels.iter()) {
        let len = wheel.len() as i64;
        let pos = ((pull as i64 * step as i64 + shift).rem_euclid(len)) as usize;
        let token = &wheel[pos];
        let bytes = token.as_bytes();
        if bytes.len() < 2 {
            continue;
        }
        counts[bytes[0] as usize] += 1;
        counts[bytes[bytes.len() - 1] as usize] += 1;
    }
    counts.iter().filter(|&&c| c >= 3).map(|&c| c - 2).sum()
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (steps, wheels) = parse_wheels(input).map_err(crate::ec::PuzzleError)?;
    let pulls = 256usize;
    let width = 2 * pulls + 1;
    let offset = pulls as i64;
    const NEG: i64 = i64::MIN / 4;
    const INF: i64 = i64::MAX / 4;
    let mut best = vec![NEG; width];
    let mut worst = vec![INF; width];
    best[pulls] = 0;
    worst[pulls] = 0;
    for pull in 1..=pulls {
        let mut next_best = vec![NEG; width];
        let mut next_worst = vec![INF; width];
        let max_abs = pull as i64;
        for shift in -max_abs..=max_abs {
            let idx = (shift + offset) as usize;
            if best[idx] == NEG && worst[idx] == INF {
                continue;
            }
            for delta in -1i64..=1 {
                let nshift = shift + delta;
                if nshift.abs() > pull as i64 {
                    continue;
                }
                let nidx = (nshift + offset) as usize;
                let gain = coins_at(&steps, &wheels, pull, nshift);
                if best[idx] != NEG {
                    next_best[nidx] = next_best[nidx].max(best[idx] + gain);
                }
                if worst[idx] != INF {
                    next_worst[nidx] = next_worst[nidx].min(worst[idx] + gain);
                }
            }
        }
        best = next_best;
        worst = next_worst;
    }
    let max_coins = best.into_iter().max().unwrap_or(NEG);
    let min_coins = worst.into_iter().min().unwrap_or(INF);
    if max_coins == NEG || min_coins == INF {
        return Err("no valid sequence".into());
    }
    Ok(format!("{max_coins} {min_coins}"))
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
}
