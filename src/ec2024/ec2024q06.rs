//! [ec](https://everybody.codes/event/2024/quests/6)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::HashMap;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 6,
        title: "The Tree of Titans",
        solution: ("RRXCPGPLWFQZ@", "RRKNHKFQJD@", "RRMLCGFDHFWH@"),
        example_solutions: vec![("RRB@", "0", "0")],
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

type Graph = HashMap<String, Vec<String>>;

fn parse_tree(input: PuzzleInput) -> Result<Graph, String> {
    if input.is_empty() {
        return Err("input must not be empty".to_string());
    }
    let mut graph = HashMap::new();
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err("input must not contain empty lines".to_string());
        }
        let (name, rest) = trimmed
            .split_once(':')
            .ok_or_else(|| format!("line must contain `:`, found `{trimmed}`"))?;
        let name = name.trim();
        if name.is_empty() {
            return Err(format!("branch name must not be empty in `{trimmed}`"));
        }
        if name == "@" {
            return Err("`@` cannot be used as a branch name".to_string());
        }
        let children = rest
            .split(',')
            .map(|child| {
                let child = child.trim();
                if child.is_empty() {
                    return Err(format!("empty child in `{trimmed}`"));
                }
                Ok(child.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        if graph.insert(name.to_string(), children).is_some() {
            return Err(format!("duplicate branch name `{name}`"));
        }
    }
    if !graph.contains_key("RR") {
        return Err("root `RR` is missing".to_string());
    }
    Ok(graph)
}

fn find_unique_fruit_path(
    input: PuzzleInput,
    initials_only: bool,
    ignore_pests: bool,
) -> Result<String, String> {
    let graph = parse_tree(input)?;
    let root_label = if initials_only { "R" } else { "RR" };
    let branch_label = |name: &str| -> String {
        if initials_only {
            name.chars().next().map(String::from).unwrap_or_default()
        } else {
            name.to_string()
        }
    };
    let mut fruits_by_depth: HashMap<usize, Vec<String>> = HashMap::new();
    let mut stack = vec![("RR".to_string(), root_label.to_string(), 0usize)];
    while let Some((name, path, depth)) = stack.pop() {
        let children = graph
            .get(&name)
            .ok_or_else(|| format!("unknown branch `{name}`"))?;
        for child in children {
            if ignore_pests && (child == "BUG" || child == "ANT") {
                continue;
            }
            if child == "@" {
                fruits_by_depth
                    .entry(depth + 1)
                    .or_default()
                    .push(format!("{path}@"));
            } else if graph.contains_key(child) {
                stack.push((
                    child.clone(),
                    format!("{path}{}", branch_label(child)),
                    depth + 1,
                ));
            }
            // Terminal branch names without a definition lead to no fruit.
        }
    }
    let unique = fruits_by_depth
        .into_iter()
        .filter(|(_, paths)| paths.len() == 1)
        .collect::<Vec<_>>();
    if unique.len() != 1 {
        return Err(format!(
            "expected exactly one fruit with a unique path length, found {}",
            unique.len()
        ));
    }
    Ok(unique[0].1[0].clone())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    Ok(find_unique_fruit_path(input, false, false)?)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    Ok(find_unique_fruit_path(input, true, false)?)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    Ok(find_unique_fruit_path(input, true, true)?)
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
    fn invalid_empty_input() {
        test_invalid_msg(&[], solve, "input must not be empty");
    }

    #[test]
    fn invalid_missing_colon() {
        test_invalid_msg(&["RR A"], solve, "line must contain `:`");
    }

    #[test]
    fn invalid_missing_root() {
        test_invalid_msg(&["A:@"], solve, "root `RR` is missing");
    }
}
