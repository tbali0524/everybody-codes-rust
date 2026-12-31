//! [ec](https://everybody.codes/event/2026/quests/11)

use std::collections::VecDeque;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 11,
        title: "The Portalignment",
        solution: ("1442", "1964", "28590"),
        example_solutions: vec![("60", "6", "854"), ("0", "0", "9634")],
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

fn parse_ring(input: PuzzleInput) -> Result<(usize, Vec<(usize, usize)>), crate::ec::PuzzleError> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut lines = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty());
    let first = lines.next().ok_or("invalid input")?;
    let portals_str = first
        .strip_prefix("portals:")
        .ok_or("missing portals header")?
        .trim();
    let portals: usize = portals_str.parse().map_err(|_| "invalid portals count")?;
    if portals == 0 {
        return Err("portals must be positive".into());
    }
    let mut shortcuts = Vec::new();
    for line in lines {
        let mut parts = line.split_whitespace();
        let a: usize = parts
            .next()
            .ok_or("missing shortcut endpoint")?
            .parse()
            .map_err(|_| "invalid shortcut endpoint")?;
        let b: usize = parts
            .next()
            .ok_or("missing shortcut endpoint")?
            .parse()
            .map_err(|_| "invalid shortcut endpoint")?;
        if parts.next().is_some() {
            return Err("too many shortcut endpoints".into());
        }
        if a == 0 || a > portals || b == 0 || b > portals {
            return Err("shortcut endpoint out of range".into());
        }
        shortcuts.push((a - 1, b - 1));
    }
    Ok((portals, shortcuts))
}

fn all_pairs_sum_strain(n: usize, shortcuts: &[(usize, usize)]) -> u128 {
    let mut adj = vec![Vec::new(); n];
    for (i, neighbors) in adj.iter_mut().enumerate() {
        let prev = (i + n - 1) % n;
        let next = (i + 1) % n;
        neighbors.push(prev);
        neighbors.push(next);
    }
    for &(a, b) in shortcuts {
        if a != b {
            adj[a].push(b);
            adj[b].push(a);
        }
    }
    let mut total = 0u128;
    let mut dist = vec![usize::MAX; n];
    let mut queue = VecDeque::with_capacity(n);
    for start in 0..n {
        dist.fill(usize::MAX);
        dist[start] = 0;
        queue.clear();
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let nd = dist[u] + 1;
            for &v in &adj[u] {
                if dist[v] == usize::MAX {
                    dist[v] = nd;
                    queue.push_back(v);
                }
            }
        }
        for &d in &dist {
            if d != usize::MAX {
                total += d as u128;
            }
        }
    }
    total
}

fn base_ring_strain(n: usize) -> u128 {
    let mut per_portal = 0u128;
    for d in 1..n {
        per_portal += d.min(n - d) as u128;
    }
    per_portal * n as u128
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (portals, shortcuts) = parse_ring(input)?;
    let before = base_ring_strain(portals);
    let after = all_pairs_sum_strain(portals, &shortcuts);
    let ans = before.saturating_sub(after);
    Ok(ans.to_string())
}

fn build_adjacency(
    n: usize,
    ring_width: usize,
    shortcuts: &[(usize, usize)],
    extra: Option<(usize, usize)>,
) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for (i, neighbors) in adj.iter_mut().enumerate() {
        for delta in 1..=ring_width {
            let prev = (i + n - delta % n) % n;
            let next = (i + delta) % n;
            neighbors.push(prev);
            neighbors.push(next);
        }
    }
    for &(a, b) in shortcuts {
        if a != b {
            adj[a].push(b);
            adj[b].push(a);
        }
    }
    if let Some((a, b)) = extra
        && a != b
    {
        adj[a].push(b);
        adj[b].push(a);
    }
    adj
}

fn strain_from_adjacency(adj: &[Vec<usize>]) -> u128 {
    let n = adj.len();
    let mut total = 0u128;
    let mut dist = vec![usize::MAX; n];
    let mut queue = VecDeque::with_capacity(n);
    for start in 0..n {
        dist.fill(usize::MAX);
        dist[start] = 0;
        queue.clear();
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let nd = dist[u] + 1;
            for &v in &adj[u] {
                if dist[v] == usize::MAX {
                    dist[v] = nd;
                    queue.push_back(v);
                }
            }
        }
        for &d in &dist {
            if d != usize::MAX {
                total += d as u128;
            }
        }
    }
    total
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (portals, shortcuts) = parse_ring(input)?;
    let base_adj = build_adjacency(portals, 3, &[], None);
    let base_strain = strain_from_adjacency(&base_adj);
    let mut best_strain = u128::MAX;
    for a in 0..portals {
        for b in (a + 1)..portals {
            let adj = build_adjacency(portals, 3, &shortcuts, Some((a, b)));
            let strain = strain_from_adjacency(&adj);
            if strain < best_strain {
                best_strain = strain;
            }
        }
    }
    let ans = base_strain.saturating_sub(best_strain);
    Ok(ans.to_string())
}

fn generate_pairings(
    remaining: &mut Vec<usize>,
    current: &mut Vec<(usize, usize)>,
    out: &mut Vec<Vec<(usize, usize)>>,
) {
    if remaining.is_empty() {
        out.push(current.clone());
        return;
    }
    let first = remaining.remove(0);
    for i in 0..remaining.len() {
        let second = remaining.remove(i);
        current.push((first, second));
        generate_pairings(remaining, current, out);
        current.pop();
        remaining.insert(i, second);
    }
    remaining.insert(0, first);
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (portals, shortcuts) = parse_ring(input)?;
    if portals < 8 || portals % 8 != 0 {
        return Err("portals must be a positive multiple of 8".into());
    }
    let base_adj = build_adjacency(portals, 3, &[], None);
    let base_strain = strain_from_adjacency(&base_adj);
    let mut matchings = Vec::new();
    let mut remaining: Vec<usize> = (0..8).collect();
    let mut current = Vec::new();
    generate_pairings(&mut remaining, &mut current, &mut matchings);
    let step = portals / 8;
    let mut best_strain = u128::MAX;
    for offset in 0..step {
        let crystals: Vec<usize> = (0..8).map(|j| offset + j * step).collect();
        for matching in &matchings {
            let mut adj = build_adjacency(portals, 3, &shortcuts, None);
            for &(a, b) in matching {
                let u = crystals[a];
                let v = crystals[b];
                adj[u].push(v);
                adj[v].push(u);
            }
            let strain = strain_from_adjacency(&adj);
            if strain < best_strain {
                best_strain = strain;
            }
        }
    }
    let ans = base_strain.saturating_sub(best_strain);
    Ok(ans.to_string())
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
    fn invalid() {
        test_invalid_msg(&["portals: 3", "1 4"], solve, "out of range");
    }
}
