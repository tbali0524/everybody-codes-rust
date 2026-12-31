//! [ec](https://everybody.codes/event/2025/quests/17)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 17,
        title: "Deadline-Driven Development",
        solution: ("1553", "66534", "46449"),
        example_solutions: vec![("1573", "1090", "592")],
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

type MapData<'a> = (Vec<&'a str>, (usize, usize), Option<(usize, usize)>);

fn parse_map(input: PuzzleInput<'_>) -> Result<MapData<'_>, String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("empty input".into());
    }
    let width = lines[0].chars().count();
    if width == 0 {
        return Err("empty row".into());
    }
    let mut volcano = None;
    let mut start = None;
    for (y, line) in lines.iter().enumerate() {
        if line.chars().count() != width {
            return Err("inconsistent row length".into());
        }
        for (x, ch) in line.chars().enumerate() {
            if ch == '@' {
                if volcano.is_some() {
                    return Err("multiple volcanoes".into());
                }
                volcano = Some((x, y));
            } else if ch == 'S' {
                if start.is_some() {
                    return Err("multiple starts".into());
                }
                start = Some((x, y));
            } else if !ch.is_ascii_digit() {
                return Err("invalid cell".into());
            }
        }
    }
    let volcano = volcano.ok_or("missing volcano")?;
    Ok((lines, volcano, start))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (grid, (vx, vy), _) = parse_map(input).map_err(|e| format!("invalid input: {e}"))?;
    let radius: i64 = 10;
    let r2 = radius * radius;
    let mut sum: i64 = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '@' || ch == 'S' {
                continue;
            }
            let dx = x as i64 - vx as i64;
            let dy = y as i64 - vy as i64;
            if dx * dx + dy * dy <= r2 {
                sum += ch.to_digit(10).ok_or("invalid digit")? as i64;
            }
        }
    }
    Ok(sum.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (grid, (vx, vy), _) = parse_map(input).map_err(|e| format!("invalid input: {e}"))?;
    let height = grid.len() as i64;
    let width = grid[0].chars().count() as i64;
    let vx = vx as i64;
    let vy = vy as i64;
    let max_radius = vx.min(width - 1 - vx).min(vy).min(height - 1 - vy);
    if max_radius <= 0 {
        return Err("volcano too close to edge".into());
    }
    let mut best_sum: i64 = -1;
    let mut best_radius: i64 = 1;
    for radius in 1..=max_radius {
        let inner = (radius - 1) * (radius - 1);
        let outer = radius * radius;
        let mut sum: i64 = 0;
        for (y, row) in grid.iter().enumerate() {
            let dy = y as i64 - vy;
            for (x, ch) in row.chars().enumerate() {
                if ch == '@' || ch == 'S' {
                    continue;
                }
                let dx = x as i64 - vx;
                let d2 = dx * dx + dy * dy;
                if d2 > inner && d2 <= outer {
                    sum += ch.to_digit(10).ok_or("invalid digit")? as i64;
                }
            }
        }
        if sum > best_sum {
            best_sum = sum;
            best_radius = radius;
        }
    }
    let ans = best_sum * best_radius;
    Ok(ans.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (grid, (vx, vy), start) = parse_map(input).map_err(|e| format!("invalid input: {e}"))?;
    let (sx, sy) = start.ok_or("missing start")?;
    let height = grid.len();
    let width = grid[0].chars().count();
    let n = height * width;
    let mut cost = vec![0i64; n];
    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            cost[y * width + x] = if ch == '@' || ch == 'S' {
                0
            } else {
                ch.to_digit(10).ok_or("invalid digit")? as i64
            };
        }
    }
    let volcano_idx = vy * width + vx;
    let start_idx = sy * width + sx;
    let sx_i = sx as i64;
    let sy_i = sy as i64;
    let vx_i = vx as i64;
    let vy_i = vy as i64;
    let ds2 = (sx_i - vx_i) * (sx_i - vx_i) + (sy_i - vy_i) * (sy_i - vy_i);
    let dirs: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut radius: i64 = 0;
    while radius * radius < ds2 {
        let limit = radius * radius;
        let mut allowed = vec![false; n];
        for y in 0..height {
            let dy = y as i64 - vy_i;
            for x in 0..width {
                let idx = y * width + x;
                if idx == volcano_idx {
                    continue;
                }
                let dx = x as i64 - vx_i;
                if dx * dx + dy * dy > limit {
                    allowed[idx] = true;
                }
            }
        }
        if !allowed[start_idx] {
            break;
        }
        let mut dist = vec![i64::MAX; 2 * n];
        let mut heap: BinaryHeap<(Reverse<i64>, usize)> = BinaryHeap::new();
        dist[start_idx * 2] = 0;
        heap.push((Reverse(0), start_idx * 2));
        let mut best: Option<i64> = None;
        while let Some((Reverse(d), state)) = heap.pop() {
            if d != dist[state] {
                continue;
            }
            let cell = state / 2;
            let parity = state % 2;
            if cell == start_idx && parity == 1 {
                best = Some(d);
                break;
            }
            let y = cell / width;
            let x = cell % width;
            for &(dy, dx) in &dirs {
                let ny = y as i64 + dy;
                let nx = x as i64 + dx;
                if ny < 0 || nx < 0 || ny as usize >= height || nx as usize >= width {
                    continue;
                }
                let (ny, nx) = (ny as usize, nx as usize);
                let next_cell = ny * width + nx;
                if !allowed[next_cell] {
                    continue;
                }
                let mut next_parity = parity;
                if dx == 0
                    && x as i64 > vx_i
                    && ((y as i64 == vy_i && ny as i64 == vy_i + 1)
                        || (y as i64 == vy_i + 1 && ny as i64 == vy_i))
                {
                    next_parity ^= 1;
                }
                let nd = d + cost[next_cell];
                let next_state = next_cell * 2 + next_parity;
                if nd < dist[next_state] {
                    dist[next_state] = nd;
                    heap.push((Reverse(nd), next_state));
                }
            }
        }
        if let Some(best_time) = best {
            let actual_radius = best_time / 30;
            if actual_radius <= radius {
                return Ok((best_time * actual_radius).to_string());
            }
        }
        radius += 1;
    }
    Err("no feasible loop".into())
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

    fn test_part3_example(file: &str, expected: &str) {
        let input_s = std::fs::read_to_string(file).unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 3).unwrap(), expected);
    }

    #[test]
    fn example2() {
        test_part3_example("input/2025/ec2025q17p3ex2.txt", "330");
    }

    #[test]
    fn example3() {
        test_part3_example("input/2025/ec2025q17p3ex3.txt", "3180");
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid(&[""], solve);
        test_invalid(&["12", "3x"], solve);
        test_invalid(&["123"], solve);
        test_invalid(&["@1@1"], solve);
    }
}
