//! [ec](https://everybody.codes/event/2026/quests/7)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 7,
        title: "The Explouding",
        solution: ("273", "137692839", "38940827"),
        example_solutions: vec![("102", "1316", "0"), ("0", "1214633", "0")],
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

struct Cloud {
    id: i64,
    energy: u128,
    connections: Vec<i64>,
}

fn parse_clouds(input: PuzzleInput) -> Result<Vec<Cloud>, String> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut clouds = Vec::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let rest = line.strip_prefix("id=").ok_or("invalid cloud record")?;
        let (id_s, rest) = rest.split_once(", energy=").ok_or("invalid cloud record")?;
        let (energy_s, conns_s) = rest
            .split_once(", connections=")
            .ok_or("invalid cloud record")?;
        let id = id_s.trim().parse::<i64>().map_err(|_| "invalid cloud id")?;
        let energy = energy_s
            .trim()
            .parse::<u128>()
            .map_err(|_| "invalid energy")?;
        let mut connections = Vec::new();
        if !conns_s.trim().is_empty() {
            for conn in conns_s.split(',') {
                connections.push(
                    conn.trim()
                        .parse::<i64>()
                        .map_err(|_| "invalid connection id")?,
                );
            }
        }
        clouds.push(Cloud {
            id,
            energy,
            connections,
        });
    }
    if clouds.is_empty() {
        return Err("no clouds".into());
    }
    for cloud in &clouds {
        for &conn in &cloud.connections {
            if !clouds.iter().any(|c| c.id == conn) {
                return Err("unknown connection target".into());
            }
        }
    }
    Ok(clouds)
}

fn total_energy(clouds: &[Cloud], initial_strength: u128) -> Result<u128, String> {
    let index: HashMap<i64, usize> = clouds.iter().enumerate().map(|(i, c)| (c.id, i)).collect();
    let start = clouds
        .iter()
        .enumerate()
        .max_by_key(|(_, c)| c.connections.len())
        .map(|(i, _)| i)
        .ok_or("no clouds")?;
    let n = clouds.len();
    let mut current = vec![0u128; n];
    current[start] = 1;
    let mut added = vec![0u128; n];
    for strength in (1..=initial_strength).rev() {
        let mut next = vec![0u128; n];
        for i in 0..n {
            let impulses = current[i];
            if impulses == 0 {
                continue;
            }
            added[i] += impulses * strength;
            if strength > 1 {
                for &conn in &clouds[i].connections {
                    let j = index[&conn];
                    next[j] += impulses;
                }
            }
        }
        current = next;
    }
    let total: u128 = clouds
        .iter()
        .enumerate()
        .map(|(i, c)| c.energy + added[i])
        .sum();
    Ok(total)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let clouds = parse_clouds(input)?;
    Ok(total_energy(&clouds, 5)?.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let clouds = parse_clouds(input)?;
    Ok(total_energy(&clouds, 10)?.to_string())
}

fn adjacency(clouds: &[Cloud]) -> Result<Vec<Vec<usize>>, String> {
    let index: HashMap<i64, usize> = clouds.iter().enumerate().map(|(i, c)| (c.id, i)).collect();
    let mut adj = Vec::with_capacity(clouds.len());
    for cloud in clouds {
        let mut edges = Vec::with_capacity(cloud.connections.len());
        for &conn in &cloud.connections {
            edges.push(
                *index
                    .get(&conn)
                    .ok_or_else(|| "unknown connection target".to_string())?,
            );
        }
        adj.push(edges);
    }
    Ok(adj)
}

fn simulate_remaining_total(
    energies: &[u128],
    adj: &[Vec<usize>],
    start: usize,
    limit: u128,
) -> u128 {
    let n = energies.len();
    let mut energy = energies.to_vec();
    let mut exploded = vec![false; n];
    let mut current = vec![[0u128; 11]; n];
    current[start][10] = 1;
    loop {
        let mut any = false;
        for i in 0..n {
            if !exploded[i] && current[i].iter().any(|&v| v > 0) {
                any = true;
                break;
            }
        }
        if !any {
            break;
        }
        let mut next = vec![[0u128; 11]; n];
        for i in 0..n {
            if exploded[i] {
                continue;
            }
            for strength in 1..=10usize {
                let count = current[i][strength];
                if count == 0 {
                    continue;
                }
                energy[i] += count * strength as u128;
                if strength > 1 {
                    for &j in &adj[i] {
                        if !exploded[j] {
                            next[j][strength - 1] += count;
                        }
                    }
                }
            }
        }
        let mut exploded_now = Vec::new();
        for i in 0..n {
            if !exploded[i] && energy[i] >= limit {
                exploded_now.push(i);
            }
        }
        for &i in &exploded_now {
            exploded[i] = true;
        }
        for i in exploded_now {
            for &j in &adj[i] {
                if !exploded[j] {
                    next[j][10] += 1;
                }
            }
        }
        current = next;
    }
    energy
        .iter()
        .enumerate()
        .filter(|(i, _)| !exploded[*i])
        .map(|(_, &e)| e)
        .sum()
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let clouds = parse_clouds(input)?;
    let adj = adjacency(&clouds)?;
    let energies: Vec<u128> = clouds.iter().map(|c| c.energy).collect();
    let mut best = 0u128;
    for start in 0..clouds.len() {
        let total = simulate_remaining_total(&energies, &adj, start, 1_000_000);
        if total > best {
            best = total;
        }
    }
    Ok(best.to_string())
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
    fn invalid() {
        test_invalid_msg(&["id=1, energy=x, connections="], solve, "invalid energy");
    }

    #[test]
    fn example2() {
        test_case(metadata, solve, 2);
    }

    #[test]
    fn example_part3_reduced_limit() {
        let input_s = std::fs::read_to_string("./input/2026/ec2026q07p3ex1.txt").unwrap();
        let lines: Vec<&str> = input_s.lines().collect();
        let clouds = parse_clouds(&lines).unwrap();
        let adj = adjacency(&clouds).unwrap();
        let energies: Vec<u128> = clouds.iter().map(|c| c.energy).collect();
        let best = (0..clouds.len())
            .map(|start| simulate_remaining_total(&energies, &adj, start, 100))
            .max()
            .unwrap();
        assert_eq!(best, 187);
    }
}
