//! [ec](https://everybody.codes/event/2024/quests/12)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 12,
        title: "Desert Shower",
        solution: ("238", "21047", "714570"),
        example_solutions: vec![("13", "22", "11")],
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

fn parse_launcher_grid(input: PuzzleInput) -> Result<(Vec<Vec<char>>, usize, usize), String> {
    if input.len() < 2 {
        return Err("input must contain at least one grid row and ground".to_owned());
    }
    let width = input[0].chars().count();
    if width == 0 {
        return Err("input width cannot be zero".to_owned());
    }
    let mut grid = Vec::with_capacity(input.len());
    for line in input {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() != width {
            return Err(format!(
                "all rows must have the same width ({width}), found {}",
                chars.len()
            ));
        }
        for &c in &chars {
            if !(c.is_ascii_uppercase() || c == '.' || c == '=') {
                return Err(format!("invalid grid cell `{c}`"));
            }
        }
        grid.push(chars);
    }
    let ground = grid.len() - 1;
    if grid[ground].iter().any(|&c| c != '=') {
        return Err("last row must be the ground line of `=`".to_owned());
    }
    let height = ground;
    if height < 3 {
        return Err("grid must have rows for segments A, B and C".to_owned());
    }
    let mut launcher_x = None;
    for (r, expected) in [(height - 1, 'A'), (height - 2, 'B'), (height - 3, 'C')] {
        let positions: Vec<usize> = grid[r]
            .iter()
            .enumerate()
            .filter_map(|(c, &ch)| (ch == expected).then_some(c))
            .collect();
        if positions.len() != 1 {
            return Err(format!(
                "expected exactly one `{expected}` segment, found {}",
                positions.len()
            ));
        }
        match launcher_x {
            None => launcher_x = Some(positions[0]),
            Some(x) if x != positions[0] => {
                return Err("segments A, B and C must be aligned in one column".to_owned());
            }
            _ => {}
        }
    }
    for row in grid.iter().take(height) {
        for &ch in row {
            if ch.is_ascii_uppercase() && !matches!(ch, 'A' | 'B' | 'C' | 'T' | 'H') {
                return Err(format!("unexpected uppercase cell `{ch}` in grid"));
            }
        }
    }
    Ok((grid, height, launcher_x.unwrap_or(0)))
}

fn shot_info(
    grid: &[Vec<char>],
    height: usize,
    launcher_x: usize,
) -> Result<Vec<(usize, usize, usize)>, String> {
    let mut targets = Vec::new();
    for (r, row) in grid.iter().enumerate().take(height) {
        let y = height - r;
        for (c, &ch) in row.iter().enumerate() {
            let hits = match ch {
                'T' => 1,
                'H' => 2,
                _ => continue,
            };
            let dx = c as isize - launcher_x as isize;
            if dx <= 0 {
                return Err("target must be in front of the catapult".into());
            }
            let mut shot = None;
            for h in 1..=3isize {
                let num = dx + y as isize - h;
                if num > 0 && num % 3 == 0 {
                    shot = Some((h, num / 3));
                    break;
                }
            }
            let (h, p) = shot.ok_or("target cannot be hit by any projectile")?;
            targets.push((h as usize * p as usize, hits, 1));
        }
    }
    Ok(targets)
}

fn solve_targets(input: PuzzleInput) -> PuzzleResult {
    let (grid, height, launcher_x) = parse_launcher_grid(input)?;
    let targets = shot_info(&grid, height, launcher_x)?;
    let total: usize = targets
        .iter()
        .map(|&(ranking, hits, _)| ranking * hits)
        .sum();
    Ok(total.to_string())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    solve_targets(input)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    solve_targets(input)
}

fn parse_meteor(x_str: &str, y_str: &str) -> Result<(i64, i64), String> {
    let x: i64 = x_str
        .parse()
        .map_err(|_| format!("invalid meteor x coordinate `{x_str}`"))?;
    let y: i64 = y_str
        .parse()
        .map_err(|_| format!("invalid meteor y coordinate `{y_str}`"))?;
    if x < 0 || y < 0 {
        return Err("meteor coordinates must be non-negative".to_owned());
    }
    Ok((x, y))
}

fn best_shot_for_meteor(x: i64, y: i64) -> Result<Option<i64>, String> {
    let first_t = (x + 1) / 2;
    let last_t = x.min(y);
    if first_t > last_t {
        return Ok(None);
    }
    for t in first_t..=last_t {
        let tau = x - t;
        let altitude = y - t;
        if tau < 0 || altitude < 0 {
            continue;
        }
        let mut best: Option<i64> = None;
        let mut consider = |ranking: i64| {
            best = Some(match best {
                Some(curr) => curr.min(ranking),
                None => ranking,
            });
        };
        for s in 0..=2i64 {
            // Rising phase: y = s + tau for 0 <= tau <= p.
            if altitude == s + tau {
                let p = tau.max(1);
                consider((s + 1) * p);
            }
            // Horizontal phase: y = s + p for p <= tau <= 2p.
            let p = altitude - s;
            if p >= 1 && p <= tau && tau <= 2 * p {
                consider((s + 1) * p);
            }
            // Descending phase: y = s + 3p - tau for tau >= 2p.
            let num = altitude + tau - s;
            if num > 0 && num % 3 == 0 {
                let p = num / 3;
                if p >= 1 && tau >= 2 * p {
                    consider((s + 1) * p);
                }
            }
        }
        if let Some(ranking) = best {
            return Ok(Some(ranking));
        }
    }
    Ok(None)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut total = 0i64;
    let mut count = 0usize;
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let x_str = parts.next().ok_or("missing meteor x coordinate")?;
        let y_str = parts.next().ok_or("missing meteor y coordinate")?;
        if parts.next().is_some() {
            return Err("meteor line must contain exactly two coordinates".into());
        }
        let (x, y) = parse_meteor(x_str, y_str)?;
        let ranking = best_shot_for_meteor(x, y)?
            .ok_or_else(|| format!("meteor at ({x}, {y}) cannot be destroyed"))?;
        total += ranking;
        count += 1;
    }
    if count == 0 {
        return Err("input must contain at least one meteor".into());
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
        let input_s = std::fs::read_to_string("input/2024/ec2024q12p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "2");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
