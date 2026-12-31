//! [ec](https://everybody.codes/story/1/quests/2)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 1,
        day: 2,
        title: "Tangled Trees",
        solution: (
            "QUACK!YBYHTBNY",
            "QUACK!VTFLLZLFHRGMWL",
            "QUACK!STJJJTBBFZFXNGGTNJGFWSNHHZNH",
        ),
        example_solutions: vec![
            ("CFGNLK", "MGFLNK", "DJMGL"),
            ("EVERYBODYCODES", "0", "DJCGL"),
        ],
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

struct Node {
    rank: i64,
    symbol: String,
    left: Option<usize>,
    right: Option<usize>,
}

struct Tree {
    nodes: Vec<Node>,
    root: Option<usize>,
}

impl Tree {
    fn new() -> Self {
        Tree {
            nodes: Vec::new(),
            root: None,
        }
    }

    fn insert(&mut self, rank: i64, symbol: String) {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            rank,
            symbol,
            left: None,
            right: None,
        });
        let Some(mut cur) = self.root else {
            self.root = Some(idx);
            return;
        };
        loop {
            if rank < self.nodes[cur].rank {
                if let Some(l) = self.nodes[cur].left {
                    cur = l;
                } else {
                    self.nodes[cur].left = Some(idx);
                    break;
                }
            } else {
                if let Some(r) = self.nodes[cur].right {
                    cur = r;
                } else {
                    self.nodes[cur].right = Some(idx);
                    break;
                }
            }
        }
    }

    fn widest_level_message(&self) -> String {
        let mut best: Vec<usize> = Vec::new();
        let mut current: Vec<usize> = self.root.into_iter().collect();
        while !current.is_empty() {
            if current.len() > best.len() {
                best = current.clone();
            }
            let mut next = Vec::new();
            for &idx in &current {
                if let Some(l) = self.nodes[idx].left {
                    next.push(l);
                }
                if let Some(r) = self.nodes[idx].right {
                    next.push(r);
                }
            }
            current = next;
        }
        best.into_iter()
            .map(|i| self.nodes[i].symbol.as_str())
            .collect::<String>()
    }
}

fn parse_node(text: &str) -> Result<(i64, String), String> {
    let inner = text
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("invalid node: {text}"))?;
    let (rank, symbol) = inner
        .split_once(',')
        .ok_or_else(|| format!("invalid node: {text}"))?;
    if symbol.is_empty() {
        return Err(format!("missing symbol: {text}"));
    }
    let rank = rank
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("invalid rank: {text}"))?;
    Ok((rank, symbol.to_string()))
}

fn parse_trees(input: PuzzleInput, allow_swap: bool) -> Result<(Tree, Tree), String> {
    if input.is_empty() {
        return Err("input must contain at least one command".into());
    }
    let mut left = Tree::new();
    let mut right = Tree::new();
    let mut ids: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (idx, line) in input.iter().enumerate() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.first() == Some(&"SWAP") {
            if !allow_swap {
                return Err(format!("unexpected SWAP at line {}", idx + 1));
            }
            if tokens.len() != 2 {
                return Err(format!("invalid SWAP command at line {}", idx + 1));
            }
            let node_idx = *ids
                .get(tokens[1])
                .ok_or_else(|| format!("unknown id at line {}", idx + 1))?;
            let left_node = &mut left.nodes[node_idx];
            let right_node = &mut right.nodes[node_idx];
            std::mem::swap(&mut left_node.rank, &mut right_node.rank);
            std::mem::swap(&mut left_node.symbol, &mut right_node.symbol);
            continue;
        }
        if tokens.len() != 4 || tokens[0] != "ADD" || !tokens[1].starts_with("id=") {
            return Err(format!("invalid command at line {}", idx + 1));
        }
        let id = tokens[1]["id=".len()..].to_string();
        if ids.contains_key(&id) {
            return Err(format!("duplicate id at line {}", idx + 1));
        }
        let left_node = tokens[2]
            .strip_prefix("left=")
            .ok_or_else(|| format!("missing left node at line {}", idx + 1))?;
        let right_node = tokens[3]
            .strip_prefix("right=")
            .ok_or_else(|| format!("missing right node at line {}", idx + 1))?;
        let (lr, ls) = parse_node(left_node)?;
        let (rr, rs) = parse_node(right_node)?;
        let node_idx = left.nodes.len();
        if right.nodes.len() != node_idx {
            return Err(format!("tree size mismatch at line {}", idx + 1));
        }
        left.insert(lr, ls);
        right.insert(rr, rs);
        ids.insert(id, node_idx);
    }
    Ok((left, right))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (left, right) = parse_trees(input, false)?;
    Ok(format!(
        "{}{}",
        left.widest_level_message(),
        right.widest_level_message()
    ))
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (left, right) = parse_trees(input, true)?;
    Ok(format!(
        "{}{}",
        left.widest_level_message(),
        right.widest_level_message()
    ))
}

struct Forest {
    nodes: Vec<Node>,
    roots: [Option<usize>; 2],
}

#[derive(Clone, Copy)]
struct Position {
    tree: usize,
    parent: Option<usize>,
    is_right: bool,
}

impl Forest {
    fn new() -> Self {
        Forest {
            nodes: Vec::new(),
            roots: [None, None],
        }
    }

    fn insert(&mut self, tree: usize, rank: i64, symbol: String) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(Node {
            rank,
            symbol,
            left: None,
            right: None,
        });
        let Some(mut cur) = self.roots[tree] else {
            self.roots[tree] = Some(idx);
            return idx;
        };
        loop {
            if rank < self.nodes[cur].rank {
                if let Some(l) = self.nodes[cur].left {
                    cur = l;
                } else {
                    self.nodes[cur].left = Some(idx);
                    break;
                }
            } else if let Some(r) = self.nodes[cur].right {
                cur = r;
            } else {
                self.nodes[cur].right = Some(idx);
                break;
            }
        }
        idx
    }

    fn find_position(&self, target: usize) -> Option<Position> {
        fn dfs(
            nodes: &[Node],
            cur: usize,
            parent: Option<usize>,
            is_right: bool,
            tree: usize,
            target: usize,
        ) -> Option<Position> {
            if cur == target {
                return Some(Position {
                    tree,
                    parent,
                    is_right,
                });
            }
            if let Some(l) = nodes[cur].left
                && let Some(p) = dfs(nodes, l, Some(cur), false, tree, target)
            {
                return Some(p);
            }
            if let Some(r) = nodes[cur].right
                && let Some(p) = dfs(nodes, r, Some(cur), true, tree, target)
            {
                return Some(p);
            }
            None
        }
        for tree in 0..2 {
            if let Some(root) = self.roots[tree]
                && let Some(p) = dfs(&self.nodes, root, None, false, tree, target)
            {
                return Some(p);
            }
        }
        None
    }

    fn set_child(&mut self, pos: Position, node: Option<usize>) {
        match pos.parent {
            None => self.roots[pos.tree] = node,
            Some(parent) => {
                if pos.is_right {
                    self.nodes[parent].right = node;
                } else {
                    self.nodes[parent].left = node;
                }
            }
        }
    }

    fn subtree_contains(&self, root: usize, target: usize) -> bool {
        let mut stack = vec![root];
        while let Some(cur) = stack.pop() {
            if cur == target {
                return true;
            }
            if let Some(l) = self.nodes[cur].left {
                stack.push(l);
            }
            if let Some(r) = self.nodes[cur].right {
                stack.push(r);
            }
        }
        false
    }

    fn swap_nodes(&mut self, a: usize, b: usize) -> Result<(), String> {
        if a == b {
            return Ok(());
        }
        let pa = self
            .find_position(a)
            .ok_or_else(|| "swap node not found".to_string())?;
        let pb = self
            .find_position(b)
            .ok_or_else(|| "swap node not found".to_string())?;
        if self.subtree_contains(a, b) || self.subtree_contains(b, a) {
            return Err("cannot swap ancestor and descendant nodes".into());
        }
        self.set_child(pa, Some(b));
        self.set_child(pb, Some(a));
        Ok(())
    }

    fn widest_level_message(&self, tree: usize) -> String {
        let mut best: Vec<usize> = Vec::new();
        let mut current: Vec<usize> = self.roots[tree].into_iter().collect();
        while !current.is_empty() {
            if current.len() > best.len() {
                best = current.clone();
            }
            let mut next = Vec::new();
            for &idx in &current {
                if let Some(l) = self.nodes[idx].left {
                    next.push(l);
                }
                if let Some(r) = self.nodes[idx].right {
                    next.push(r);
                }
            }
            current = next;
        }
        best.into_iter()
            .map(|i| self.nodes[i].symbol.as_str())
            .collect::<String>()
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    fn inner(input: PuzzleInput) -> Result<String, String> {
        if input.is_empty() {
            return Err("input must contain at least one command".into());
        }
        let mut forest = Forest::new();
        let mut ids: std::collections::HashMap<String, (usize, usize)> =
            std::collections::HashMap::new();
        for (idx, line) in input.iter().enumerate() {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            if tokens.first() == Some(&"SWAP") {
                if tokens.len() != 2 {
                    return Err(format!("invalid SWAP command at line {}", idx + 1));
                }
                let &(a, b) = ids
                    .get(tokens[1])
                    .ok_or_else(|| format!("unknown id at line {}", idx + 1))?;
                forest.swap_nodes(a, b)?;
                continue;
            }
            if tokens.len() != 4 || tokens[0] != "ADD" || !tokens[1].starts_with("id=") {
                return Err(format!("invalid command at line {}", idx + 1));
            }
            let id = tokens[1]["id=".len()..].to_string();
            if ids.contains_key(&id) {
                return Err(format!("duplicate id at line {}", idx + 1));
            }
            let left_node = tokens[2]
                .strip_prefix("left=")
                .ok_or_else(|| format!("missing left node at line {}", idx + 1))?;
            let right_node = tokens[3]
                .strip_prefix("right=")
                .ok_or_else(|| format!("missing right node at line {}", idx + 1))?;
            let (lr, ls) = parse_node(left_node)?;
            let (rr, rs) = parse_node(right_node)?;
            let left_idx = forest.insert(0, lr, ls);
            let right_idx = forest.insert(1, rr, rs);
            ids.insert(id, (left_idx, right_idx));
        }
        Ok(format!(
            "{}{}",
            forest.widest_level_message(0),
            forest.widest_level_message(1)
        ))
    }
    inner(input).map_err(|e| e.into())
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
        let input_s = std::fs::read_to_string("input/1/ec1q02p1ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part1(&input).unwrap(), "EVERYBODYCODES");
    }

    #[test]
    fn part3_example2() {
        let input_s = std::fs::read_to_string("input/1/ec1q02p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "DJCGL");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input must contain at least one command");
        test_invalid_msg(
            &["ADD id=1 left=[1,A] right=[2,B] extra"],
            solve,
            "invalid command",
        );
        test_invalid_msg(&["ADD id=1 left=[1,A] right=[2]"], solve, "invalid node");
    }
}
