//! [ec](https://everybody.codes/event/2026/quests/15)
//!
//! `@todo`: solve

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 15,
        title: "The Explavigation",
        solution: ("217", "12237", "307423845865"),
        example_solutions: vec![("184", "5448", "540320698784")],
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

fn parse_mine(input: PuzzleInput) -> Result<Vec<Vec<u8>>, crate::ec::PuzzleError> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("empty mine".into());
    }
    let width = lines[0].len();
    if width == 0 || lines.iter().any(|line| line.len() != width) {
        return Err("non-rectangular mine".into());
    }
    let mut grid = Vec::with_capacity(lines.len());
    for line in lines {
        for b in line.bytes() {
            if !matches!(b, b'#' | b'.' | b'@' | b'S' | b'E') {
                return Err("invalid mine character".into());
            }
        }
        grid.push(line.as_bytes().to_vec());
    }
    Ok(grid)
}

// Directions: up, right, down, left.
const DR: [i64; 4] = [-1, 0, 1, 0];
const DC: [i64; 4] = [0, 1, 0, -1];

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_mine(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut start = None;
    let mut end = None;
    let mut deposits = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            match cell {
                b'S' => {
                    if start.is_some() {
                        return Err("multiple starts".into());
                    }
                    start = Some((r, c));
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple ends".into());
                    }
                    end = Some((r, c));
                }
                b'@' => deposits.push((r, c)),
                _ => {}
            }
        }
    }
    let start = start.ok_or("missing start")?;
    let end = end.ok_or("missing end")?;
    if deposits.len() >= 63 {
        return Err("too many deposits for part 1".into());
    }

    let mut cell_id = vec![usize::MAX; height * width];
    let mut cells = Vec::new();
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                cell_id[r * width + c] = cells.len();
                cells.push((r, c));
            }
        }
    }
    let mut deposit_bits = vec![0u64; cells.len()];
    for (i, &(r, c)) in deposits.iter().enumerate() {
        let id = cell_id[r * width + c];
        deposit_bits[id] |= 1u64 << i;
    }
    let full_mask = (1u64 << deposits.len()) - 1;
    let start_id = cell_id[start.0 * width + start.1];
    let end_id = cell_id[end.0 * width + end.1];
    let base_mask = deposit_bits[start_id];

    let mask_count = 1usize << deposits.len();
    let state_count = cells.len() * 4 * mask_count;
    let mut visited = vec![0u64; state_count.div_ceil(64)];
    let mut queue = VecDeque::new();

    let encode =
        |cell: usize, dir: usize, mask: usize| -> usize { ((cell * 4 + dir) * mask_count) + mask };

    // Initially the wagon may face any direction that has an open neighbour.
    for dir in 0..4 {
        let (r, c) = cells[start_id];
        let nr = r as i64 + DR[dir];
        let nc = c as i64 + DC[dir];
        if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
            continue;
        }
        if grid[nr as usize][nc as usize] == b'#' {
            continue;
        }
        let state = encode(start_id, dir, base_mask as usize);
        if visited[state / 64] & (1u64 << (state % 64)) == 0 {
            visited[state / 64] |= 1u64 << (state % 64);
            queue.push_back(state);
        }
    }
    if queue.is_empty() {
        return Err("start has no exit".into());
    }

    let mut dist = 0usize;
    while !queue.is_empty() {
        for _ in 0..queue.len() {
            let state = queue.pop_front().unwrap();
            let mask = state % mask_count;
            let tmp = state / mask_count;
            let dir = tmp % 4;
            let cell = tmp / 4;
            if cell == end_id && mask == full_mask as usize {
                return Ok(dist.to_string());
            }
            let (r, c) = cells[cell];
            for turn in [0usize, 1, 3] {
                let ndir = (dir + turn) % 4;
                let nr = r as i64 + DR[ndir];
                let nc = c as i64 + DC[ndir];
                if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
                    continue;
                }
                let nc_idx = nc as usize;
                let nr_idx = nr as usize;
                if grid[nr_idx][nc_idx] == b'#' {
                    continue;
                }
                let ncell = cell_id[nr_idx * width + nc_idx];
                let nmask = mask | deposit_bits[ncell] as usize;
                let nstate = encode(ncell, ndir, nmask);
                if visited[nstate / 64] & (1u64 << (nstate % 64)) == 0 {
                    visited[nstate / 64] |= 1u64 << (nstate % 64);
                    queue.push_back(nstate);
                }
            }
        }
        dist += 1;
    }
    Err("no route found".into())
}

const TARGET_SULPHUR: usize = 2026;

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_mine(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut start = None;
    let mut end = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            match cell {
                b'S' => {
                    if start.is_some() {
                        return Err("multiple starts".into());
                    }
                    start = Some((r, c));
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple ends".into());
                    }
                    end = Some((r, c));
                }
                _ => {}
            }
        }
    }
    let start = start.ok_or("missing start")?;
    let end = end.ok_or("missing end")?;

    let mut cell_id = vec![usize::MAX; height * width];
    let mut cells = Vec::new();
    let mut is_deposit = Vec::new();
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                cell_id[r * width + c] = cells.len();
                cells.push((r, c));
                is_deposit.push(u8::from(grid[r][c] == b'@'));
            }
        }
    }
    let start_id = cell_id[start.0 * width + start.1];
    let end_id = cell_id[end.0 * width + end.1];
    let counts = TARGET_SULPHUR + 1;
    let state_count = cells.len() * 4 * counts;
    let mut visited = vec![0u64; state_count.div_ceil(64)];
    let mut queue: Vec<usize> = Vec::new();

    let encode =
        |cell: usize, dir: usize, count: usize| -> usize { ((cell * 4 + dir) * counts) + count };

    let initial_count = is_deposit[start_id] as usize;
    for dir in 0..4 {
        let (r, c) = cells[start_id];
        let nr = r as i64 + DR[dir];
        let nc = c as i64 + DC[dir];
        if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
            continue;
        }
        if grid[nr as usize][nc as usize] == b'#' {
            continue;
        }
        let state = encode(start_id, dir, initial_count);
        if visited[state / 64] & (1u64 << (state % 64)) == 0 {
            visited[state / 64] |= 1u64 << (state % 64);
            queue.push(state);
        }
    }
    if queue.is_empty() {
        return Err("start has no exit".into());
    }

    let mut head = 0usize;
    let mut dist = 0usize;
    while head < queue.len() {
        let level_end = queue.len();
        while head < level_end {
            let state = queue[head];
            head += 1;
            let count = state % counts;
            let tmp = state / counts;
            let dir = tmp % 4;
            let cell = tmp / 4;
            if cell == end_id && count == TARGET_SULPHUR {
                return Ok(dist.to_string());
            }
            let (r, c) = cells[cell];
            for turn in [0usize, 1, 3] {
                let ndir = (dir + turn) % 4;
                let nr = r as i64 + DR[ndir];
                let nc = c as i64 + DC[ndir];
                if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
                    continue;
                }
                let nr_idx = nr as usize;
                let nc_idx = nc as usize;
                if grid[nr_idx][nc_idx] == b'#' {
                    continue;
                }
                let ncell = cell_id[nr_idx * width + nc_idx];
                let ncount = (count + is_deposit[ncell] as usize).min(TARGET_SULPHUR);
                let nstate = encode(ncell, ndir, ncount);
                if visited[nstate / 64] & (1u64 << (nstate % 64)) == 0 {
                    visited[nstate / 64] |= 1u64 << (nstate % 64);
                    queue.push(nstate);
                }
            }
        }
        dist += 1;
    }
    Err("no route found".into())
}

const TARGET_EXACT_SULPHUR: i128 = 202_620_262_026;

#[derive(Clone, Copy)]
struct CorridorPath {
    start_dir: usize,
    to_special: usize,
    arrival_dir: usize,
    cost: i128,
    reward: i128,
}

#[derive(Clone, Copy)]
struct GraphEdge {
    from: usize,
    to: usize,
    cost: i128,
    reward: i128,
}

type CompressedGraph = (Vec<GraphEdge>, usize, Vec<usize>, Vec<usize>);

fn build_compressed_graph(input: PuzzleInput) -> Result<CompressedGraph, crate::ec::PuzzleError> {
    let grid = parse_mine(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let mut start = None;
    let mut end = None;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            match cell {
                b'S' => {
                    if start.is_some() {
                        return Err("multiple starts".into());
                    }
                    start = Some((r, c));
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple ends".into());
                    }
                    end = Some((r, c));
                }
                _ => {}
            }
        }
    }
    let start = start.ok_or("missing start")?;
    let end = end.ok_or("missing end")?;

    let mut degree = vec![0usize; height * width];
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == b'#' {
                continue;
            }
            let mut d = 0usize;
            for dir in 0..4 {
                let nr = r as i64 + DR[dir];
                let nc = c as i64 + DC[dir];
                if nr >= 0
                    && nr < height as i64
                    && nc >= 0
                    && nc < width as i64
                    && grid[nr as usize][nc as usize] != b'#'
                {
                    d += 1;
                }
            }
            degree[r * width + c] = d;
        }
    }

    let mut special_id = vec![usize::MAX; height * width];
    let mut special_cells = Vec::new();
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] == b'#' {
                continue;
            }
            let cell = grid[r][c];
            if cell == b'S' || cell == b'E' || degree[r * width + c] != 2 {
                special_id[r * width + c] = special_cells.len();
                special_cells.push((r, c));
            }
        }
    }
    let start_special = special_id[start.0 * width + start.1];
    let end_special = special_id[end.0 * width + end.1];
    if start_special == usize::MAX || end_special == usize::MAX {
        return Err("start or end is not a special cell".into());
    }

    let mut paths_at: Vec<Vec<CorridorPath>> = vec![Vec::new(); special_cells.len()];
    let max_steps = height * width + 5;
    for (uid, &(sr, sc)) in special_cells.iter().enumerate() {
        for start_dir in 0..4 {
            let nr = sr as i64 + DR[start_dir];
            let nc = sc as i64 + DC[start_dir];
            if nr < 0 || nr >= height as i64 || nc < 0 || nc >= width as i64 {
                continue;
            }
            if grid[nr as usize][nc as usize] == b'#' {
                continue;
            }
            let mut r = sr;
            let mut c = sc;
            let mut dir = start_dir;
            let mut cost = 0i128;
            let mut reward = 0i128;
            let mut arrived = None;
            for _ in 0..max_steps {
                let rr = r as i64 + DR[dir];
                let cc = c as i64 + DC[dir];
                if rr < 0 || rr >= height as i64 || cc < 0 || cc >= width as i64 {
                    return Err("corridor leaves the grid".into());
                }
                let nr = rr as usize;
                let nc = cc as usize;
                if grid[nr][nc] == b'#' {
                    return Err("corridor hits a wall".into());
                }
                cost += 1;
                if grid[nr][nc] == b'@' {
                    reward += 1;
                }
                r = nr;
                c = nc;
                let sid = special_id[r * width + c];
                if sid != usize::MAX {
                    arrived = Some((sid, dir));
                    break;
                }
                let opposite = (dir + 2) % 4;
                let mut next_dir = None;
                for nd in 0..4 {
                    if nd == opposite {
                        continue;
                    }
                    let tr = r as i64 + DR[nd];
                    let tc = c as i64 + DC[nd];
                    if tr >= 0
                        && tr < height as i64
                        && tc >= 0
                        && tc < width as i64
                        && grid[tr as usize][tc as usize] != b'#'
                    {
                        if next_dir.is_some() {
                            return Err("non-special cell is not degree two".into());
                        }
                        next_dir = Some(nd);
                    }
                }
                match next_dir {
                    Some(nd) => dir = nd,
                    None => return Err("dead end at non-special cell".into()),
                }
            }
            let (to_special, arrival_dir) = arrived.ok_or("path has no endpoint")?;
            paths_at[uid].push(CorridorPath {
                start_dir,
                to_special,
                arrival_dir,
                cost,
                reward,
            });
        }
    }

    let special_count = special_cells.len();
    let node_count = special_count * 4;
    let mut full_edges: Vec<GraphEdge> = Vec::new();
    let mut forward = vec![Vec::new(); node_count];
    let mut backward = vec![Vec::new(); node_count];
    for (uid, paths) in paths_at.iter().enumerate() {
        for prev_dir in 0..4 {
            let from = uid * 4 + prev_dir;
            let banned = (prev_dir + 2) % 4;
            for p in paths {
                if p.start_dir == banned {
                    continue;
                }
                let to = p.to_special * 4 + p.arrival_dir;
                let edge = GraphEdge {
                    from,
                    to,
                    cost: p.cost,
                    reward: p.reward,
                };
                full_edges.push(edge);
                forward[from].push(to);
                backward[to].push(from);
            }
        }
    }

    let mut reachable = vec![false; node_count];
    let mut stack: Vec<usize> = Vec::new();
    for d in 0..4 {
        let s = start_special * 4 + d;
        if !reachable[s] {
            reachable[s] = true;
            stack.push(s);
        }
    }
    while let Some(v) = stack.pop() {
        for &nxt in &forward[v] {
            if !reachable[nxt] {
                reachable[nxt] = true;
                stack.push(nxt);
            }
        }
    }
    let mut can_goal = vec![false; node_count];
    for d in 0..4 {
        let g = end_special * 4 + d;
        if !can_goal[g] {
            can_goal[g] = true;
            stack.push(g);
        }
    }
    while let Some(v) = stack.pop() {
        for &prv in &backward[v] {
            if !can_goal[prv] {
                can_goal[prv] = true;
                stack.push(prv);
            }
        }
    }

    let mut rel_id = vec![usize::MAX; node_count];
    let mut rel_count = 0usize;
    for v in 0..node_count {
        if reachable[v] && can_goal[v] {
            rel_id[v] = rel_count;
            rel_count += 1;
        }
    }
    let mut edges = Vec::new();
    for e in &full_edges {
        if rel_id[e.from] != usize::MAX && rel_id[e.to] != usize::MAX {
            edges.push(GraphEdge {
                from: rel_id[e.from],
                to: rel_id[e.to],
                cost: e.cost,
                reward: e.reward,
            });
        }
    }
    let mut initial = Vec::new();
    for d in 0..4 {
        let v = rel_id[start_special * 4 + d];
        if v != usize::MAX {
            initial.push(v);
        }
    }
    let mut goals = Vec::new();
    for d in 0..4 {
        let v = rel_id[end_special * 4 + d];
        if v != usize::MAX {
            goals.push(v);
        }
    }
    if initial.is_empty() || goals.is_empty() {
        return Err("no route from start to end".into());
    }
    Ok((edges, rel_count, initial, goals))
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn find_min_ratio_cycle(
    node_count: usize,
    edges: &[GraphEdge],
) -> Result<(i128, i128, usize), crate::ec::PuzzleError> {
    let max_cost = edges.iter().map(|e| e.cost).max().unwrap_or(1);
    let mut p = (node_count as i128 + 2) * max_cost + 1;
    let mut q = 1i128;
    let mut best: Option<(i128, i128, usize)> = None;
    for _iteration in 0..1000 {
        let mut dist = vec![0i128; node_count];
        let mut pred = vec![usize::MAX; node_count];
        let mut neg_vertex = None;
        for pass in 0..node_count {
            let mut updated = None;
            for (ei, e) in edges.iter().enumerate() {
                let w = q * e.cost - p * e.reward;
                let candidate = dist[e.from] + w;
                if dist[e.to] > candidate {
                    dist[e.to] = candidate;
                    pred[e.to] = ei;
                    updated = Some(e.to);
                }
            }
            if updated.is_none() {
                neg_vertex = None;
                break;
            }
            if pass == node_count - 1 {
                neg_vertex = updated;
            }
        }
        let Some(mut x) = neg_vertex else {
            break;
        };
        for _ in 0..node_count {
            let ei = pred[x];
            if ei == usize::MAX {
                return Err("failed to trace negative cycle".into());
            }
            x = edges[ei].from;
        }
        let base = x;
        let mut cost = 0i128;
        let mut reward = 0i128;
        let mut cur = base;
        loop {
            let ei = pred[cur];
            if ei == usize::MAX {
                return Err("failed to extract negative cycle".into());
            }
            let e = edges[ei];
            cost += e.cost;
            reward += e.reward;
            cur = e.from;
            if cur == base {
                break;
            }
        }
        if reward <= 0 || cost <= 0 {
            return Err("invalid ratio cycle".into());
        }
        best = Some((cost, reward, base));
        let g = gcd_i128(cost, reward);
        p = cost / g;
        q = reward / g;
    }
    best.ok_or_else(|| "no positive-reward cycle found".into())
}

fn expanded_dijkstra(
    node_count: usize,
    modulus: usize,
    adjacency: &[Vec<(usize, i128, i128)>],
    starts: &[(usize, i128)],
) -> (Vec<i128>, Vec<i128>) {
    const INF: i128 = i128::MAX / 4;
    let mut dist_red = vec![INF; node_count * modulus];
    let mut dist_rew = vec![INF; node_count * modulus];
    let mut heap = BinaryHeap::new();
    for &(node, initial_red) in starts {
        let idx = node * modulus;
        if initial_red < dist_red[idx] {
            dist_red[idx] = initial_red;
            dist_rew[idx] = 0;
            heap.push(Reverse((initial_red, 0i128, idx)));
        }
    }
    while let Some(Reverse((red, rew, idx))) = heap.pop() {
        if red != dist_red[idx] || rew != dist_rew[idx] {
            continue;
        }
        let node = idx / modulus;
        let residue = idx % modulus;
        for &(to, weight, reward) in &adjacency[node] {
            let nres = (residue + (reward as usize % modulus)) % modulus;
            let nidx = to * modulus + nres;
            let nred = red + weight;
            let nrew = rew + reward;
            if nred < dist_red[nidx] || (nred == dist_red[nidx] && nrew < dist_rew[nidx]) {
                dist_red[nidx] = nred;
                dist_rew[nidx] = nrew;
                heap.push(Reverse((nred, nrew, nidx)));
            }
        }
    }
    (dist_red, dist_rew)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (edges, node_count, initial, goals) = build_compressed_graph(input)?;
    let (cycle_cost, cycle_reward, base_state) = find_min_ratio_cycle(node_count, &edges)?;
    let modulus = usize::try_from(cycle_reward).map_err(|_| "cycle reward too large")?;
    if modulus == 0 {
        return Err("zero cycle reward".into());
    }

    // Reduced cost of edge = R * cost - L * reward, with (L, R) the best ratio.
    let mut reduced_edges: Vec<(usize, usize, i128, i128)> = Vec::with_capacity(edges.len());
    for e in &edges {
        let w = cycle_reward * e.cost - cycle_cost * e.reward;
        reduced_edges.push((e.from, e.to, w, e.reward));
    }

    // Johnson potentials: shortest distances from a virtual source with 0-edges
    // to every vertex (no negative cycles because the cycle ratio is optimal).
    let mut potential = vec![0i128; node_count];
    for _ in 0..node_count.saturating_sub(1) {
        let mut changed = false;
        for &(from, to, w, _) in &reduced_edges {
            let candidate = potential[from] + w;
            if potential[to] > candidate {
                potential[to] = candidate;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut adjacency: Vec<Vec<(usize, i128, i128)>> = vec![Vec::new(); node_count];
    for &(from, to, w, reward) in &reduced_edges {
        let reweighted = w + potential[from] - potential[to];
        if reweighted < 0 {
            return Err("negative reweighted edge".into());
        }
        adjacency[from].push((to, reweighted, reward));
    }

    let start_starts: Vec<(usize, i128)> = initial
        .iter()
        .map(|&state| (state, -potential[state]))
        .collect();
    let (start_red_rw, start_rew) =
        expanded_dijkstra(node_count, modulus, &adjacency, &start_starts);
    let base_starts = vec![(base_state, -potential[base_state])];
    let (end_red_rw, end_rew) = expanded_dijkstra(node_count, modulus, &adjacency, &base_starts);

    const INF: i128 = i128::MAX / 4;
    let mut start_red = vec![INF; modulus];
    let mut start_reward = vec![INF; modulus];
    for r in 0..modulus {
        let idx = base_state * modulus + r;
        if start_red_rw[idx] < INF {
            start_red[r] = start_red_rw[idx] + potential[base_state];
            start_reward[r] = start_rew[idx];
        }
    }
    let mut end_red = vec![INF; modulus];
    let mut end_reward = vec![INF; modulus];
    for &goal in &goals {
        for r in 0..modulus {
            let idx = goal * modulus + r;
            if end_red_rw[idx] >= INF {
                continue;
            }
            let red = end_red_rw[idx] + potential[goal];
            let rew = end_rew[idx];
            if red < end_red[r] || (red == end_red[r] && rew < end_reward[r]) {
                end_red[r] = red;
                end_reward[r] = rew;
            }
        }
    }

    let target = TARGET_EXACT_SULPHUR;
    let target_mod = target.rem_euclid(cycle_reward) as usize;
    let mut best_time: Option<i128> = None;
    for r1 in 0..modulus {
        let r2 = (target_mod + modulus - r1) % modulus;
        if start_red[r1] >= INF || end_red[r2] >= INF {
            continue;
        }
        let total_red = start_red[r1] + end_red[r2];
        let total_rew = start_reward[r1] + end_reward[r2];
        if total_rew > target || (target - total_rew) % cycle_reward != 0 {
            continue;
        }
        let numerator = total_red + cycle_cost * total_rew;
        if numerator % cycle_reward != 0 {
            continue;
        }
        let walk_time = numerator / cycle_reward;
        if walk_time < 0 {
            continue;
        }
        let loops = (target - total_rew) / cycle_reward;
        let total_time = walk_time + loops * cycle_cost;
        if best_time.is_none_or(|b| total_time < b) {
            best_time = Some(total_time);
        }
    }
    let answer = best_time.ok_or("no exact-sulphur route found")?;
    Ok(answer.to_string())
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
        test_invalid_msg(&[], solve, "empty mine");
        test_invalid_msg(&["#x#"], solve, "invalid mine character");
    }
}
