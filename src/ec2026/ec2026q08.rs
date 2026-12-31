//! [ec](https://everybody.codes/event/2026/quests/8)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 8,
        title: "The Entgineering",
        solution: ("176", "1045", "899309"),
        example_solutions: vec![("32", "187", "899889")],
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

type StrInput<'a> = &'a [&'a str];

fn parse_field<'a>(input: StrInput<'a>) -> Result<Vec<&'a [u8]>, String> {
    if input.is_empty() || input.len() % 2 == 0 {
        return Err("invalid field".into());
    }
    let mut digits = 0usize;
    for line in input {
        if line.is_empty() {
            return Err("empty field row".into());
        }
        for &b in line.as_bytes() {
            if b == b'.' {
                continue;
            }
            if !(b'1'..=b'9').contains(&b) {
                return Err("invalid field cell".into());
            }
            digits += 1;
        }
    }
    if digits == 0 {
        return Err("no ents".into());
    }
    Ok(input.iter().map(|line| line.as_bytes()).collect())
}

fn count_visible(field: &[&[u8]], dr: isize, dc: isize) -> usize {
    // Group cells by line invariant and order them along the propagation direction.
    let mut cells: Vec<(isize, isize, i32)> = Vec::new();
    for (r, row) in field.iter().enumerate() {
        for (c, &b) in row.iter().enumerate() {
            if b == b'.' {
                continue;
            }
            let r = r as isize;
            let c = c as isize;
            let key = dc * r - dr * c;
            let order = dr * r + dc * c;
            cells.push((key, order, (b - b'0') as i32));
        }
    }
    cells.sort_unstable_by_key(|&(key, order, _)| (key, order));
    let mut visible = 0usize;
    let mut current_key = None;
    let mut shadow = 0i32;
    for (key, _, height) in cells {
        if current_key != Some(key) {
            current_key = Some(key);
            shadow = 0;
        }
        if height > shadow {
            visible += 1;
        }
        shadow = shadow.max(height) - 1;
    }
    visible
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let field = parse_field(input)?;
    let visible = count_visible(&field, 1, 1);
    Ok(visible.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let field = parse_field(input)?;
    let directions = [(1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1), (0, 2)];
    let total: usize = directions
        .iter()
        .map(|&(dr, dc)| count_visible(&field, dr, dc))
        .sum();
    Ok(total.to_string())
}

#[derive(Clone, Copy)]
enum CellState {
    Ent(u8),
    Seed(u8),
}

fn build_lines(cells: &[(isize, isize)], dr: isize, dc: isize) -> Vec<Vec<usize>> {
    let mut items: Vec<(isize, isize, usize)> = cells
        .iter()
        .enumerate()
        .map(|(i, &(r, c))| (dc * r - dr * c, dr * r + dc * c, i))
        .collect();
    items.sort_unstable_by_key(|&(key, order, _)| (key, order));
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut current_key = None;
    for (key, _, index) in items {
        if current_key != Some(key) {
            current_key = Some(key);
            lines.push(Vec::new());
        }
        lines.last_mut().unwrap().push(index);
    }
    lines
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    const TARGET_WARRIORS: usize = 100_000;
    let field = parse_field(input)?;
    let mut cells = Vec::new();
    let mut states = Vec::new();
    for (r, row) in field.iter().enumerate() {
        for (c, &b) in row.iter().enumerate() {
            if b == b'.' {
                continue;
            }
            cells.push((r as isize, c as isize));
            states.push(CellState::Ent(b - b'0'));
        }
    }
    let directions = [(1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1), (0, 2)];
    let lines: Vec<Vec<Vec<usize>>> = directions
        .iter()
        .map(|&(dr, dc)| build_lines(&cells, dr, dc))
        .collect();
    let n = cells.len();
    let mut receives = vec![false; n];
    let mut warriors = 0usize;
    let mut total_energy = 0u64;
    let mut round = 0usize;
    while warriors < TARGET_WARRIORS {
        for state in &mut states {
            if let CellState::Seed(remaining) = *state {
                if remaining == 0 {
                    *state = CellState::Ent(1);
                } else {
                    *state = CellState::Seed(remaining - 1);
                }
            }
        }
        let direction = round % directions.len();
        receives.fill(false);
        let mut round_energy = 0usize;
        for line in &lines[direction] {
            let mut shadow = 0i32;
            for &i in line {
                let height = match states[i] {
                    CellState::Ent(h) => h as i32,
                    CellState::Seed(_) => 0,
                };
                if height > 0 && height > shadow {
                    receives[i] = true;
                    round_energy += 1;
                }
                shadow = shadow.max(height) - 1;
            }
        }
        total_energy += round_energy as u64;
        for (i, &receives_energy) in receives.iter().enumerate() {
            if !receives_energy {
                continue;
            }
            match states[i] {
                CellState::Ent(9) => {
                    states[i] = CellState::Seed(3);
                    warriors += 1;
                }
                CellState::Ent(h) => states[i] = CellState::Ent(h + 1),
                CellState::Seed(_) => return Err("seed received energy".into()),
            }
        }
        round += 1;
    }
    Ok(total_energy.to_string())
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
        test_invalid_msg(&["..", "1."], solve, "invalid field");
    }
}
