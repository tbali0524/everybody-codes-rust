//! [ec](https://everybody.codes/story/3/quests/3)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 3,
        day: 3,
        title: "Plug and Play",
        solution: ("6463", "320046", "389240"),
        example_solutions: vec![("43", "50", "38"), ("0", "0", "60")],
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Attribute {
    color: String,
    shape: String,
}

impl Attribute {
    fn parse(text: &str, line_idx: usize, field: &str) -> Result<Self, String> {
        let mut parts = text.split_whitespace();
        let color = parts
            .next()
            .ok_or_else(|| format!("missing color in {field} at line {}", line_idx + 1))?;
        let shape = parts
            .next()
            .ok_or_else(|| format!("missing shape in {field} at line {}", line_idx + 1))?;
        if parts.next().is_some() {
            return Err(format!("invalid {field} at line {}", line_idx + 1));
        }
        Ok(Self {
            color: color.to_string(),
            shape: shape.to_string(),
        })
    }

    fn matches_strong(&self, other: &Attribute) -> bool {
        self.color == other.color && self.shape == other.shape
    }

    fn matches_weak(&self, other: &Attribute) -> bool {
        self.color == other.color || self.shape == other.shape
    }
}

#[derive(Debug, Clone)]
struct Node {
    id: u64,
    plug: Attribute,
    left_socket: Attribute,
    right_socket: Attribute,
    #[allow(dead_code)]
    data: String,
}

#[derive(Debug, Clone)]
struct FreeSocket {
    node: usize,
    is_left: bool,
    attribute: Attribute,
}

fn parse_nodes(input: PuzzleInput) -> Result<Vec<Node>, String> {
    if input.is_empty() {
        return Err("empty input".into());
    }
    let mut nodes = Vec::with_capacity(input.len());
    for (line_idx, raw) in input.iter().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            return Err(format!("empty line {}", line_idx + 1));
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() < 4 {
            return Err(format!("invalid node definition at line {}", line_idx + 1));
        }
        let id = fields[0]
            .strip_prefix("id=")
            .ok_or_else(|| format!("missing id at line {}", line_idx + 1))?
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid id at line {}", line_idx + 1))?;
        let plug_text = fields[1]
            .strip_prefix("plug=")
            .ok_or_else(|| format!("missing plug at line {}", line_idx + 1))?
            .trim();
        let left_text = fields[2]
            .strip_prefix("leftSocket=")
            .ok_or_else(|| format!("missing leftSocket at line {}", line_idx + 1))?
            .trim();
        let right_text = fields[3]
            .strip_prefix("rightSocket=")
            .ok_or_else(|| format!("missing rightSocket at line {}", line_idx + 1))?
            .trim();
        let plug = Attribute::parse(plug_text, line_idx, "plug")?;
        let left_socket = Attribute::parse(left_text, line_idx, "leftSocket")?;
        let right_socket = Attribute::parse(right_text, line_idx, "rightSocket")?;
        let data = line
            .split_once(", data=")
            .map(|(_, d)| d.trim().to_string())
            .unwrap_or_default();
        nodes.push(Node {
            id,
            plug,
            left_socket,
            right_socket,
            data,
        });
    }
    Ok(nodes)
}

type TreeLinks = (Vec<Option<usize>>, Vec<Option<usize>>);

fn build_tree(nodes: &[Node], weak: bool) -> Result<TreeLinks, String> {
    if nodes.is_empty() {
        return Err("no nodes".into());
    }
    let n = nodes.len();
    let mut left = vec![None; n];
    let mut right = vec![None; n];
    let mut free: Vec<FreeSocket> = Vec::with_capacity(n + 1);
    free.push(FreeSocket {
        node: 0,
        is_left: true,
        attribute: nodes[0].left_socket.clone(),
    });
    free.push(FreeSocket {
        node: 0,
        is_left: false,
        attribute: nodes[0].right_socket.clone(),
    });
    for (idx, node) in nodes.iter().enumerate().skip(1) {
        let pos = free
            .iter()
            .position(|s| {
                if weak {
                    node.plug.matches_weak(&s.attribute)
                } else {
                    node.plug.matches_strong(&s.attribute)
                }
            })
            .ok_or_else(|| format!("no matching socket for node {}", node.id))?;
        let matched = free.remove(pos);
        if matched.is_left {
            left[matched.node] = Some(idx);
        } else {
            right[matched.node] = Some(idx);
        }
        free.insert(
            pos,
            FreeSocket {
                node: idx,
                is_left: true,
                attribute: node.left_socket.clone(),
            },
        );
        free.insert(
            pos + 1,
            FreeSocket {
                node: idx,
                is_left: false,
                attribute: node.right_socket.clone(),
            },
        );
    }
    Ok((left, right))
}

fn inorder_ids(nodes: &[Node], left: &[Option<usize>], right: &[Option<usize>]) -> Vec<u64> {
    let mut result = Vec::with_capacity(nodes.len());
    let mut stack: Vec<(usize, bool)> = Vec::new();
    if !nodes.is_empty() {
        stack.push((0, false));
    }
    while let Some((idx, visited)) = stack.pop() {
        if visited {
            result.push(nodes[idx].id);
        } else {
            if let Some(r) = right[idx] {
                stack.push((r, false));
            }
            stack.push((idx, true));
            if let Some(l) = left[idx] {
                stack.push((l, false));
            }
        }
    }
    result
}

fn checksum(ids: &[u64]) -> u128 {
    ids.iter()
        .enumerate()
        .map(|(i, id)| (i as u128 + 1) * (*id as u128))
        .sum()
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let nodes = parse_nodes(input)?;
    let (left, right) = build_tree(&nodes, false)?;
    let ids = inorder_ids(&nodes, &left, &right);
    Ok(checksum(&ids).to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let nodes = parse_nodes(input)?;
    let (left, right) = build_tree(&nodes, true)?;
    let ids = inorder_ids(&nodes, &left, &right);
    Ok(checksum(&ids).to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bond {
    Weak,
    Strong,
}

/// Returns all socket slots in clockwise contour order:
/// for a node u: u.left, then left subtree, then u.right, then right subtree.
fn contour_events(left: &[Option<usize>], right: &[Option<usize>]) -> Vec<(usize, bool)> {
    enum Task {
        Node(usize),
        Socket(usize, bool),
    }
    let mut events = Vec::with_capacity(left.len() * 2);
    let mut stack = vec![Task::Node(0)];
    while let Some(task) = stack.pop() {
        match task {
            Task::Node(u) => {
                if let Some(r) = right[u] {
                    stack.push(Task::Node(r));
                }
                stack.push(Task::Socket(u, false));
                if let Some(l) = left[u] {
                    stack.push(Task::Node(l));
                }
                stack.push(Task::Socket(u, true));
            }
            Task::Socket(u, is_left) => events.push((u, is_left)),
        }
    }
    events
}

fn build_tree_with_breaking(nodes: &[Node]) -> Result<TreeLinks, String> {
    let n = nodes.len();
    let mut left = vec![None; n];
    let mut right = vec![None; n];
    let mut bond_left: Vec<Option<Bond>> = vec![None; n];
    let mut bond_right: Vec<Option<Bond>> = vec![None; n];
    let max_steps = n.saturating_mul(n).saturating_mul(16).max(10_000);
    for idx in 1..n {
        let mut events = contour_events(&left, &right);
        let mut pos = 0usize;
        let mut moving = idx;
        let mut steps = 0usize;
        loop {
            steps += 1;
            if steps > max_steps {
                return Err("tree construction did not terminate".into());
            }
            let (u, is_left) = events[pos];
            let socket = if is_left {
                &nodes[u].left_socket
            } else {
                &nodes[u].right_socket
            };
            let child = if is_left { left[u] } else { right[u] };
            match child {
                None => {
                    if nodes[moving].plug.matches_weak(socket) {
                        let bond = if nodes[moving].plug.matches_strong(socket) {
                            Bond::Strong
                        } else {
                            Bond::Weak
                        };
                        if is_left {
                            left[u] = Some(moving);
                            bond_left[u] = Some(bond);
                        } else {
                            right[u] = Some(moving);
                            bond_right[u] = Some(bond);
                        }
                        break;
                    }
                }
                Some(c) => {
                    let bond = if is_left {
                        bond_left[u].ok_or_else(|| "missing bond".to_string())?
                    } else {
                        bond_right[u].ok_or_else(|| "missing bond".to_string())?
                    };
                    if bond == Bond::Weak && nodes[moving].plug.matches_strong(socket) {
                        if is_left {
                            left[u] = Some(moving);
                            bond_left[u] = Some(Bond::Strong);
                        } else {
                            right[u] = Some(moving);
                            bond_right[u] = Some(Bond::Strong);
                        }
                        let displaced = c;
                        events = contour_events(&left, &right);
                        let mut rightmost = moving;
                        while let Some(r) = right[rightmost] {
                            rightmost = r;
                        }
                        let last_pos = events
                            .iter()
                            .position(|&(node, side)| node == rightmost && !side)
                            .ok_or_else(|| "missing slot event".to_string())?;
                        pos = (last_pos + 1) % events.len();
                        moving = displaced;
                        continue;
                    }
                }
            }
            pos += 1;
            if pos == events.len() {
                pos = 0;
            }
        }
    }
    Ok((left, right))
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let nodes = parse_nodes(input)?;
    let (left, right) = build_tree_with_breaking(&nodes)?;
    let ids = inorder_ids(&nodes, &left, &right);
    Ok(checksum(&ids).to_string())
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
    fn invalid_input() {
        test_invalid_msg(&[], solve, "empty input");
        test_invalid_msg(&[""], solve, "empty line");
        test_invalid_msg(
            &["id=1, plug=RED TRIANGLE"],
            solve,
            "invalid node definition",
        );
        test_invalid_msg(
            &["id=x, plug=RED TRIANGLE, leftSocket=BLUE CIRCLE, rightSocket=GREEN CIRCLE"],
            solve,
            "invalid id",
        );
        test_invalid_msg(
            &["id=1, plug=RED, leftSocket=BLUE CIRCLE, rightSocket=GREEN CIRCLE"],
            solve,
            "missing shape in plug",
        );
        test_invalid_msg(
            &[
                "id=1, plug=RED TRIANGLE, leftSocket=BLUE CIRCLE, rightSocket=GREEN CIRCLE",
                "id=2, plug=YELLOW STAR, leftSocket=BLUE CIRCLE, rightSocket=GREEN CIRCLE",
            ],
            solve,
            "no matching socket",
        );
    }
}
