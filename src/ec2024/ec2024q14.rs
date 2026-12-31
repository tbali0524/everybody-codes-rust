//! [ec](https://everybody.codes/event/2024/quests/14)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 14,
        title: "The House of Palms",
        solution: ("146", "4898", "1640"),
        example_solutions: vec![("7", "32", "5")],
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

fn parse_steps(input: PuzzleInput) -> Result<Vec<(char, i64)>, String> {
    let mut steps = Vec::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for token in line.split(',') {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            let mut chars = token.chars();
            let dir = chars.next().ok_or("empty step")?;
            if !matches!(dir, 'U' | 'D' | 'R' | 'L' | 'F' | 'B') {
                return Err(format!("invalid direction: {dir}"));
            }
            let n: i64 = chars
                .as_str()
                .parse()
                .map_err(|_| format!("invalid distance in step: {token}"))?;
            if n < 0 {
                return Err(format!("negative distance in step: {token}"));
            }
            steps.push((dir, n));
        }
    }
    if steps.is_empty() {
        return Err("no steps in input".to_owned());
    }
    Ok(steps)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let steps = parse_steps(input)?;
    let mut y: i64 = 0;
    let mut max_y: i64 = 0;
    for (dir, n) in steps {
        match dir {
            'U' => y += n,
            'D' => y -= n,
            _ => {}
        }
        max_y = max_y.max(y);
    }
    Ok(max_y.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut segments: HashSet<(i64, i64, i64)> = HashSet::new();
    let mut branch_count = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        branch_count += 1;
        let mut x = 0i64;
        let mut y = 0i64;
        let mut z = 0i64;
        for token in line.split(',') {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            let mut chars = token.chars();
            let dir = chars.next().ok_or("empty step")?;
            let n: i64 = chars
                .as_str()
                .parse()
                .map_err(|_| format!("invalid distance in step: {token}"))?;
            if n < 0 {
                return Err(format!("negative distance in step: {token}").into());
            }
            let (dx, dy, dz) = match dir {
                'U' => (0, 1, 0),
                'D' => (0, -1, 0),
                'R' => (1, 0, 0),
                'L' => (-1, 0, 0),
                'F' => (0, 0, 1),
                'B' => (0, 0, -1),
                _ => return Err(format!("invalid direction: {dir}").into()),
            };
            for _ in 0..n {
                x += dx;
                y += dy;
                z += dz;
                segments.insert((x, y, z));
            }
        }
    }
    if branch_count == 0 {
        return Err("no branches in input".into());
    }
    Ok(segments.len().to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut segments: HashSet<(i64, i64, i64)> = HashSet::new();
    let mut leaves: Vec<(i64, i64, i64)> = Vec::new();
    let mut branch_count = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        branch_count += 1;
        let mut x = 0i64;
        let mut y = 0i64;
        let mut z = 0i64;
        let mut had_step = false;
        for token in line.split(',') {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            had_step = true;
            let mut chars = token.chars();
            let dir = chars.next().ok_or("empty step")?;
            let n: i64 = chars
                .as_str()
                .parse()
                .map_err(|_| format!("invalid distance in step: {token}"))?;
            if n < 0 {
                return Err(format!("negative distance in step: {token}").into());
            }
            let (dx, dy, dz) = match dir {
                'U' => (0, 1, 0),
                'D' => (0, -1, 0),
                'R' => (1, 0, 0),
                'L' => (-1, 0, 0),
                'F' => (0, 0, 1),
                'B' => (0, 0, -1),
                _ => return Err(format!("invalid direction: {dir}").into()),
            };
            for _ in 0..n {
                x += dx;
                y += dy;
                z += dz;
                segments.insert((x, y, z));
            }
        }
        if had_step {
            leaves.push((x, y, z));
        }
    }
    if branch_count == 0 || leaves.is_empty() {
        return Err("no branches in input".into());
    }

    let trunk: Vec<(i64, i64, i64)> = segments
        .iter()
        .copied()
        .filter(|&(x, y, z)| x == 0 && z == 0 && y > 0)
        .collect();
    if trunk.is_empty() {
        return Err("no trunk segments in plant".into());
    }

    let dirs: [(i64, i64, i64); 6] = [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ];
    let mut total: HashMap<(i64, i64, i64), i64> = HashMap::new();
    for &leaf in &leaves {
        let mut dist: HashMap<(i64, i64, i64), i64> = HashMap::new();
        let mut queue: VecDeque<(i64, i64, i64)> = VecDeque::new();
        dist.insert(leaf, 0);
        queue.push_back(leaf);
        while let Some(p) = queue.pop_front() {
            let d = dist[&p];
            for (dx, dy, dz) in dirs {
                let q = (p.0 + dx, p.1 + dy, p.2 + dz);
                if segments.contains(&q) && !dist.contains_key(&q) {
                    dist.insert(q, d + 1);
                    queue.push_back(q);
                }
            }
        }
        for &t in &trunk {
            let d = dist
                .get(&t)
                .copied()
                .ok_or("leaf is not connected to the trunk")?;
            *total.entry(t).or_insert(0) += d;
        }
    }
    let min_murkiness = total
        .values()
        .copied()
        .min()
        .ok_or("no reachable trunk segment")?;
    Ok(min_murkiness.to_string())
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
        let input_s = std::fs::read_to_string("input/2024/ec2024q14p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "46");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
