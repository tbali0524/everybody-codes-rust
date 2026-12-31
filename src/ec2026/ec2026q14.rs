//! [ec](https://everybody.codes/event/2026/quests/14)
//!
//! `@todo`: solve

use std::collections::HashMap;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 14,
        title: "The Shardorithm",
        solution: ("274", "504", "1740"),
        example_solutions: vec![("67", "12", "0")],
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

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<u8>>, crate::ec::PuzzleError> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("empty grid".into());
    }
    let width = lines[0].len();
    if width == 0 || lines.iter().any(|line| line.len() != width) {
        return Err("non-rectangular grid".into());
    }
    let mut grid = Vec::with_capacity(lines.len());
    for line in lines {
        if line.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err("invalid grid character".into());
        }
        grid.push(line.as_bytes().to_vec());
    }
    Ok(grid)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut bindings = 0u64;
    for r in 0..height {
        for c in 0..width {
            let cell = grid[r][c];
            if r == 0 {
                bindings += 1;
            }
            if c == 0 {
                bindings += 1;
            }
            if r + 1 == height || grid[r + 1][c] != cell {
                bindings += 1;
            }
            if c + 1 == width || grid[r][c + 1] != cell {
                bindings += 1;
            }
        }
    }
    Ok(bindings.to_string())
}

struct PieceGraph {
    piece_count: usize,
    edges: Vec<(u64, usize, usize)>,
    neighbors: Vec<Vec<usize>>,
}

fn build_piece_graph(input: PuzzleInput) -> Result<PieceGraph, crate::ec::PuzzleError> {
    let grid = parse_grid(input)?;
    let height = grid.len();
    let width = grid[0].len();

    // Label each connected piece of equal symbols.
    let mut piece_id = vec![vec![usize::MAX; width]; height];
    let mut piece_count = 0usize;
    let mut queue = Vec::new();
    for r in 0..height {
        for c in 0..width {
            if piece_id[r][c] != usize::MAX {
                continue;
            }
            let symbol = grid[r][c];
            let id = piece_count;
            piece_count += 1;
            piece_id[r][c] = id;
            queue.clear();
            queue.push((r, c));
            while let Some((cr, cc)) = queue.pop() {
                let neighbours = [
                    (cr.wrapping_sub(1), cc),
                    (cr + 1, cc),
                    (cr, cc.wrapping_sub(1)),
                    (cr, cc + 1),
                ];
                for (nr, nc) in neighbours {
                    if nr < height
                        && nc < width
                        && piece_id[nr][nc] == usize::MAX
                        && grid[nr][nc] == symbol
                    {
                        piece_id[nr][nc] = id;
                        queue.push((nr, nc));
                    }
                }
            }
        }
    }

    let mut boundary = vec![0u64; piece_count];
    let mut edge_weights: HashMap<(usize, usize), u64> = HashMap::new();
    for r in 0..height {
        for c in 0..width {
            let p = piece_id[r][c];
            if r == 0 {
                boundary[p] += 1;
            }
            if c == 0 {
                boundary[p] += 1;
            }
            if r + 1 == height {
                boundary[p] += 1;
            } else {
                let q = piece_id[r + 1][c];
                if p != q {
                    let key = if p < q { (p, q) } else { (q, p) };
                    *edge_weights.entry(key).or_insert(0) += 1;
                }
            }
            if c + 1 == width {
                boundary[p] += 1;
            } else {
                let q = piece_id[r][c + 1];
                if p != q {
                    let key = if p < q { (p, q) } else { (q, p) };
                    *edge_weights.entry(key).or_insert(0) += 1;
                }
            }
        }
    }

    let frame = piece_count;
    let mut edges = Vec::with_capacity(piece_count + edge_weights.len());
    let mut neighbors = vec![Vec::new(); piece_count + 1];
    for (p, &w) in boundary.iter().enumerate() {
        if w > 0 {
            edges.push((w, p, frame));
            neighbors[p].push(frame);
            neighbors[frame].push(p);
        }
    }
    for ((p, q), w) in edge_weights {
        edges.push((w, p, q));
        neighbors[p].push(q);
        neighbors[q].push(p);
    }
    edges.sort_unstable_by_key(|&(w, _, _)| w);
    Ok(PieceGraph {
        piece_count,
        edges,
        neighbors,
    })
}

fn dsu_find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn dsu_union(parent: &mut [usize], rank: &mut [u8], a: usize, b: usize) -> bool {
    let ra = dsu_find(parent, a);
    let rb = dsu_find(parent, b);
    if ra == rb {
        return false;
    }
    if rank[ra] < rank[rb] {
        parent[ra] = rb;
    } else if rank[ra] > rank[rb] {
        parent[rb] = ra;
    } else {
        parent[rb] = ra;
        rank[ra] += 1;
    }
    true
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let graph = build_piece_graph(input)?;
    let nodes = graph.piece_count + 1;
    let mut parent: Vec<usize> = (0..nodes).collect();
    let mut rank = vec![0u8; nodes];
    let mut components = nodes;
    let mut total = 0u64;
    for &(w, a, b) in &graph.edges {
        if dsu_union(&mut parent, &mut rank, a, b) {
            total += w;
            components -= 1;
            if components == 1 {
                break;
            }
        }
    }
    if components != 1 {
        return Err("pieces cannot all be connected".into());
    }
    Ok(total.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let graph = build_piece_graph(input)?;
    let piece_count = graph.piece_count;
    if piece_count < 2 {
        return Err("need at least two pieces for two charges".into());
    }
    let nodes = piece_count + 1;
    let mut best = u64::MAX;
    let mut parent = vec![0usize; nodes];
    let mut rank = vec![0u8; nodes];
    for u in 0..piece_count {
        for v in (u + 1)..piece_count {
            for (i, slot) in parent.iter_mut().enumerate() {
                *slot = i;
            }
            rank.fill(0);
            let mut components = nodes;
            for &neighbor in &graph.neighbors[u] {
                if dsu_union(&mut parent, &mut rank, u, neighbor) {
                    components -= 1;
                }
            }
            for &neighbor in &graph.neighbors[v] {
                if dsu_union(&mut parent, &mut rank, v, neighbor) {
                    components -= 1;
                }
            }
            let mut total = 0u64;
            for &(w, a, b) in &graph.edges {
                if components == 1 {
                    break;
                }
                if dsu_union(&mut parent, &mut rank, a, b) {
                    total += w;
                    components -= 1;
                }
            }
            if components != 1 {
                return Err("pieces cannot all be connected".into());
            }
            best = best.min(total);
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
    fn part2_example2() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q14p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "63");
    }

    #[test]
    fn part3_examples() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q14p3ex1.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "0");
        let input_s = std::fs::read_to_string("input/2026/ec2026q14p3ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "21");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&[], solve, "empty grid");
        test_invalid_msg(&["AB", "C"], solve, "non-rectangular grid");
    }
}
