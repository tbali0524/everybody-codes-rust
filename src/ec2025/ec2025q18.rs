//! [ec](https://everybody.codes/event/2025/quests/18)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 18,
        title: "When Roots Remember",
        solution: ("2464816", "12666529271", "296469"),
        example_solutions: vec![("774", "324", "946")],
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

struct Branch {
    target: Option<usize>,
    thickness: i128,
}

struct Plant {
    thickness: i128,
    branches: Vec<Branch>,
}

struct Parsed {
    plants: HashMap<usize, Plant>,
    tests: Vec<Vec<bool>>,
}

fn parse_data(input: PuzzleInput) -> Result<Parsed, String> {
    let mut plants: HashMap<usize, Plant> = HashMap::new();
    let mut tests: Vec<Vec<bool>> = Vec::new();
    let mut current: Option<usize> = None;
    for raw in input {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Plant ") {
            let (id_str, rest) = rest
                .split_once(" with thickness ")
                .ok_or("invalid plant header")?;
            let thickness_str = rest.strip_suffix(':').ok_or("invalid plant header")?;
            let id: usize = id_str.parse().map_err(|_| "invalid plant id")?;
            let thickness: i128 = thickness_str
                .parse()
                .map_err(|_| "invalid plant thickness")?;
            if id == 0 || thickness <= 0 {
                return Err("invalid plant values".into());
            }
            if plants.contains_key(&id) {
                return Err("duplicate plant id".into());
            }
            plants.insert(
                id,
                Plant {
                    thickness,
                    branches: Vec::new(),
                },
            );
            current = Some(id);
        } else if let Some(rest) = line.strip_prefix("- ") {
            let plant_id = current.ok_or("branch without plant")?;
            let branch =
                if let Some(thickness_str) = rest.strip_prefix("free branch with thickness ") {
                    let thickness: i128 = thickness_str
                        .parse()
                        .map_err(|_| "invalid branch thickness")?;
                    if thickness <= 0 {
                        return Err("invalid free branch thickness".into());
                    }
                    Branch {
                        target: None,
                        thickness,
                    }
                } else if let Some(rest) = rest.strip_prefix("branch to Plant ") {
                    let (target_str, thickness_str) = rest
                        .split_once(" with thickness ")
                        .ok_or("invalid branch line")?;
                    let target: usize = target_str.parse().map_err(|_| "invalid branch target")?;
                    let thickness: i128 = thickness_str
                        .parse()
                        .map_err(|_| "invalid branch thickness")?;
                    if target == 0 {
                        return Err("invalid branch target".into());
                    }
                    Branch {
                        target: Some(target),
                        thickness,
                    }
                } else {
                    return Err("invalid branch line".into());
                };
            plants
                .get_mut(&plant_id)
                .ok_or("unknown plant")?
                .branches
                .push(branch);
        } else {
            let bits: Result<Vec<bool>, String> = line
                .split_whitespace()
                .map(|token| match token {
                    "0" => Ok(false),
                    "1" => Ok(true),
                    _ => Err("invalid test case".into()),
                })
                .collect();
            tests.push(bits?);
            current = None;
        }
    }
    if plants.is_empty() {
        return Err("empty input".into());
    }
    if plants.values().any(|p| p.branches.is_empty()) {
        return Err("plant without branches".into());
    }
    let mut referenced: HashSet<usize> = HashSet::new();
    for plant in plants.values() {
        for branch in &plant.branches {
            if let Some(target) = branch.target {
                if !plants.contains_key(&target) {
                    return Err("unknown plant reference".into());
                }
                referenced.insert(target);
            }
        }
    }
    let roots: Vec<usize> = plants
        .iter()
        .filter(|(id, plant)| {
            !referenced.contains(id) && plant.branches.iter().any(|branch| branch.target.is_some())
        })
        .map(|(&id, _)| id)
        .collect();
    if roots.len() != 1 {
        return Err("expected exactly one last plant".into());
    }
    Ok(Parsed { plants, tests })
}

fn plant_energy(
    id: usize,
    parsed: &Parsed,
    free_bit: &HashMap<usize, usize>,
    active: Option<&[bool]>,
    memo: &mut HashMap<usize, i128>,
    visiting: &mut HashSet<usize>,
) -> Result<i128, String> {
    if let Some(&energy) = memo.get(&id) {
        return Ok(energy);
    }
    if !visiting.insert(id) {
        return Err("cycle in plant graph".into());
    }
    let plant = parsed.plants.get(&id).ok_or("unknown plant reference")?;
    let mut incoming: i128 = 0;
    for branch in &plant.branches {
        let contribution = match branch.target {
            None => {
                let bit = *free_bit.get(&id).ok_or("missing free branch bit")?;
                let is_active = active.is_none_or(|bits| bits[bit]);
                if is_active { branch.thickness } else { 0 }
            }
            Some(target) => {
                let source = plant_energy(target, parsed, free_bit, active, memo, visiting)?;
                branch
                    .thickness
                    .checked_mul(source)
                    .ok_or("energy overflow")?
            }
        };
        incoming = incoming
            .checked_add(contribution)
            .ok_or("energy overflow")?;
    }
    visiting.remove(&id);
    let energy = if incoming >= plant.thickness {
        incoming
    } else {
        0
    };
    memo.insert(id, energy);
    Ok(energy)
}

fn free_branch_map(plants: &HashMap<usize, Plant>) -> Result<HashMap<usize, usize>, String> {
    let mut free_ids: Vec<usize> = plants
        .iter()
        .filter(|(_, plant)| plant.branches.iter().any(|b| b.target.is_none()))
        .map(|(&id, _)| id)
        .collect();
    free_ids.sort_unstable();
    let mut free_bit = HashMap::new();
    for (idx, id) in free_ids.into_iter().enumerate() {
        free_bit.insert(id, idx);
    }
    Ok(free_bit)
}

fn find_last_plant(plants: &HashMap<usize, Plant>) -> Result<usize, String> {
    let mut referenced: HashSet<usize> = HashSet::new();
    for plant in plants.values() {
        for branch in &plant.branches {
            if let Some(target) = branch.target {
                referenced.insert(target);
            }
        }
    }
    let roots: Vec<usize> = plants
        .iter()
        .filter(|(id, plant)| {
            !referenced.contains(id) && plant.branches.iter().any(|branch| branch.target.is_some())
        })
        .map(|(&id, _)| id)
        .collect();
    if roots.len() != 1 {
        return Err("expected exactly one last plant".into());
    }
    Ok(roots[0])
}

fn evaluate(
    parsed: &Parsed,
    free_bit: &HashMap<usize, usize>,
    active: Option<&[bool]>,
) -> Result<i128, String> {
    let last = find_last_plant(&parsed.plants)?;
    let mut memo = HashMap::new();
    let mut visiting = HashSet::new();
    plant_energy(last, parsed, free_bit, active, &mut memo, &mut visiting)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let parsed = parse_data(input)?;
    let free_bit = free_branch_map(&parsed.plants)?;
    let ans = evaluate(&parsed, &free_bit, None)?;
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let parsed = parse_data(input)?;
    if parsed.tests.is_empty() {
        return Err("no test cases".into());
    }
    let free_bit = free_branch_map(&parsed.plants)?;
    let expected_bits = free_bit.len();
    let mut total: i128 = 0;
    for bits in &parsed.tests {
        if bits.len() != expected_bits {
            return Err("invalid test case length".into());
        }
        let energy = evaluate(&parsed, &free_bit, Some(bits))?;
        total = total.checked_add(energy).ok_or("total overflow")?;
    }
    Ok(total.to_string())
}

struct TopoBranch {
    thickness: i128,
    target: Option<usize>,
}

struct TopoNode {
    thickness: i128,
    free_bit: Option<usize>,
    branches: Vec<TopoBranch>,
}

struct Graph {
    nodes: Vec<TopoNode>,
    last: usize,
    bits: usize,
}

fn topo_visit(
    id: usize,
    parsed: &Parsed,
    visited: &mut HashSet<usize>,
    visiting: &mut HashSet<usize>,
    order: &mut Vec<usize>,
) -> Result<(), String> {
    if visited.contains(&id) {
        return Ok(());
    }
    if !visiting.insert(id) {
        return Err("cycle in plant graph".into());
    }
    let plant = parsed.plants.get(&id).ok_or("unknown plant reference")?;
    for branch in &plant.branches {
        if let Some(target) = branch.target {
            if !parsed.plants.contains_key(&target) {
                return Err("unknown plant reference".into());
            }
            topo_visit(target, parsed, visited, visiting, order)?;
        }
    }
    visiting.remove(&id);
    visited.insert(id);
    order.push(id);
    Ok(())
}

fn build_graph(parsed: &Parsed, free_bit: &HashMap<usize, usize>) -> Result<Graph, String> {
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    let mut order = Vec::new();
    let mut ids: Vec<usize> = parsed.plants.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        topo_visit(id, parsed, &mut visited, &mut visiting, &mut order)?;
    }
    let last_id = find_last_plant(&parsed.plants)?;
    let mut pos = HashMap::new();
    for (i, &id) in order.iter().enumerate() {
        pos.insert(id, i);
    }
    let mut nodes = Vec::with_capacity(order.len());
    for &id in &order {
        let plant = parsed.plants.get(&id).ok_or("unknown plant")?;
        let has_free = plant.branches.iter().any(|b| b.target.is_none());
        let free_bit_idx = if has_free {
            Some(*free_bit.get(&id).ok_or("missing free branch bit")?)
        } else {
            None
        };
        let mut branches = Vec::with_capacity(plant.branches.len());
        for branch in &plant.branches {
            let target = match branch.target {
                Some(t) => Some(*pos.get(&t).ok_or("unknown plant reference")?),
                None => None,
            };
            branches.push(TopoBranch {
                thickness: branch.thickness,
                target,
            });
        }
        nodes.push(TopoNode {
            thickness: plant.thickness,
            free_bit: free_bit_idx,
            branches,
        });
    }
    let last = *pos.get(&last_id).ok_or("missing last plant")?;
    Ok(Graph {
        nodes,
        last,
        bits: free_bit.len(),
    })
}

fn eval_graph(graph: &Graph, bits: &[bool]) -> Result<i128, String> {
    let mut energies = vec![0i128; graph.nodes.len()];
    for (idx, node) in graph.nodes.iter().enumerate() {
        let mut incoming: i128 = 0;
        for branch in &node.branches {
            let contribution = match branch.target {
                None => {
                    let bit = node.free_bit.ok_or("missing free branch bit")?;
                    if bits[bit] { branch.thickness } else { 0 }
                }
                Some(target) => branch
                    .thickness
                    .checked_mul(energies[target])
                    .ok_or("energy overflow")?,
            };
            incoming = incoming
                .checked_add(contribution)
                .ok_or("energy overflow")?;
        }
        energies[idx] = if incoming >= node.thickness {
            incoming
        } else {
            0
        };
    }
    Ok(energies[graph.last])
}

fn compute_bounds(graph: &Graph, assignment: &[Option<bool>]) -> (Vec<i128>, Vec<i128>) {
    let n = graph.nodes.len();
    let mut lo = vec![0i128; n];
    let mut hi = vec![0i128; n];
    for (idx, node) in graph.nodes.iter().enumerate() {
        let mut in_lo: i128 = 0;
        let mut in_hi: i128 = 0;
        for branch in &node.branches {
            let (b_lo, b_hi) = match branch.target {
                None => {
                    if let Some(bit) = node.free_bit {
                        match assignment[bit] {
                            Some(true) => (branch.thickness, branch.thickness),
                            Some(false) => (0, 0),
                            None => {
                                if branch.thickness >= 0 {
                                    (0, branch.thickness)
                                } else {
                                    (branch.thickness, 0)
                                }
                            }
                        }
                    } else {
                        (0, 0)
                    }
                }
                Some(target) => {
                    let (t_lo, t_hi) = (lo[target], hi[target]);
                    if branch.thickness >= 0 {
                        (branch.thickness * t_lo, branch.thickness * t_hi)
                    } else {
                        (branch.thickness * t_hi, branch.thickness * t_lo)
                    }
                }
            };
            in_lo += b_lo;
            in_hi += b_hi;
        }
        lo[idx] = if in_lo >= node.thickness { in_lo } else { 0 };
        hi[idx] = if in_hi >= node.thickness { in_hi } else { 0 };
    }
    (lo, hi)
}

fn graph_upper_bound(graph: &Graph, assignment: &[Option<bool>]) -> i128 {
    let (_, hi) = compute_bounds(graph, assignment);
    hi[graph.last]
}

fn search_max_energy(
    pos: usize,
    graph: &Graph,
    bit_order: &[usize],
    preferred: &[bool],
    assignment: &mut [Option<bool>],
    best: &mut i128,
) {
    let ub = graph_upper_bound(graph, assignment);
    if ub <= *best {
        return;
    }
    if pos == bit_order.len() {
        let bits: Vec<bool> = assignment.iter().map(|v| v.unwrap_or(false)).collect();
        if let Ok(value) = eval_graph(graph, &bits)
            && value > *best
        {
            *best = value;
        }
        return;
    }
    let bit = bit_order[pos];
    let first = preferred[bit];
    assignment[bit] = Some(first);
    search_max_energy(pos + 1, graph, bit_order, preferred, assignment, best);
    assignment[bit] = Some(!first);
    search_max_energy(pos + 1, graph, bit_order, preferred, assignment, best);
    assignment[bit] = None;
}

fn maximum_energy(graph: &Graph) -> Result<i128, String> {
    let unassigned = vec![None; graph.bits];
    let (_, hi_all) = compute_bounds(graph, &unassigned);
    let n = graph.nodes.len();
    let mut relevant_plants = vec![false; n];
    let mut stack = vec![graph.last];
    while let Some(idx) = stack.pop() {
        if relevant_plants[idx] {
            continue;
        }
        if hi_all[idx] <= 0 && idx != graph.last {
            continue;
        }
        relevant_plants[idx] = true;
        for branch in &graph.nodes[idx].branches {
            if let Some(target) = branch.target
                && branch.thickness != 0
                && hi_all[target] > 0
            {
                stack.push(target);
            }
        }
    }
    let mut relevant_bits = vec![false; graph.bits];
    let mut uses = vec![0usize; graph.bits];
    let mut score = vec![0i128; graph.bits];
    for idx in 0..n {
        if !relevant_plants[idx] || hi_all[idx] <= 0 {
            continue;
        }
        let node = &graph.nodes[idx];
        if let Some(bit) = node.free_bit {
            relevant_bits[bit] = true;
        }
        for branch in &node.branches {
            if branch.thickness == 0 {
                continue;
            }
            if let Some(target) = branch.target {
                if hi_all[target] <= 0 {
                    continue;
                }
                if let Some(bit) = graph.nodes[target].free_bit {
                    uses[bit] += 1;
                    score[bit] += branch.thickness;
                }
            }
        }
    }
    let mut bit_order: Vec<usize> = (0..graph.bits).filter(|&b| relevant_bits[b]).collect();
    let mut preferred = vec![true; graph.bits];
    for (bit, &value) in score.iter().enumerate() {
        if value < 0 {
            preferred[bit] = false;
        }
    }
    bit_order.sort_by_key(|&b| {
        (
            std::cmp::Reverse(uses[b]),
            std::cmp::Reverse(score[b].abs()),
        )
    });
    let mut assignment = vec![None; graph.bits];
    let mut best: i128 = -1;
    search_max_energy(0, graph, &bit_order, &preferred, &mut assignment, &mut best);
    if best < 0 {
        best = 0;
    }
    Ok(best)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let parsed = parse_data(input)?;
    if parsed.tests.is_empty() {
        return Err("no test cases".into());
    }
    let free_bit = free_branch_map(&parsed.plants)?;
    let expected_bits = free_bit.len();
    let graph = build_graph(&parsed, &free_bit)?;
    if graph.bits != expected_bits {
        return Err("invalid free branch mapping".into());
    }
    let max_energy = maximum_energy(&graph)?;
    let mut total_diff: i128 = 0;
    for bits in &parsed.tests {
        if bits.len() != expected_bits {
            return Err("invalid test case length".into());
        }
        let energy = eval_graph(&graph, bits)?;
        if energy > 0 {
            total_diff = total_diff
                .checked_add(max_energy - energy)
                .ok_or("total overflow")?;
        }
    }
    Ok(total_diff.to_string())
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
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid(&["not a plant"], solve);
    }
}
