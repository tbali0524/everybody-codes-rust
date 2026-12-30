//! [ec](https://everybody.codes/event/2024/quests/5)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, HashSet};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 5,
        title: "Pseudo-Random Clap Dance",
        solution: ("2342", "14382053711565", "9581100610031005"),
        example_solutions: vec![("2323", "50877075", "6584")],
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

/// Parses the notes into four columns, where index 0 is the front of a column.
fn parse_columns(input: PuzzleInput) -> Result<Vec<Vec<u64>>, String> {
    if input.is_empty() {
        return Err("input must not be empty".to_string());
    }
    let mut rows = Vec::with_capacity(input.len());
    for line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err("input must not contain empty lines".to_string());
        }
        let row = trimmed
            .split_whitespace()
            .map(|token| {
                let value = token.parse::<u64>().map_err(|_| {
                    format!("column entries must be positive integers, found `{token}`")
                })?;
                if value == 0 {
                    return Err("column entries must be positive integers, found `0`".to_string());
                }
                Ok(value)
            })
            .collect::<Result<Vec<_>, String>>()?;
        if row.len() != 4 {
            return Err(format!(
                "every line must contain exactly 4 column entries, found {}",
                row.len()
            ));
        }
        rows.push(row);
    }
    let mut columns: Vec<Vec<u64>> = (0..4).map(|_| Vec::with_capacity(rows.len())).collect();
    for row in rows {
        for (col_idx, value) in row.into_iter().enumerate() {
            columns[col_idx].push(value);
        }
    }
    Ok(columns)
}

/// Simulates one round and returns the number shouted at the end of the round.
fn simulate_round(columns: &mut [Vec<u64>], round: usize) -> Result<String, String> {
    let source = round % 4;
    if columns[source].is_empty() {
        return Err(format!("column {source} is empty"));
    }
    let clapper = columns[source].remove(0);
    let target = (source + 1) % 4;
    let len = columns[target].len() as u64;
    if len == 0 {
        return Err(format!("target column {target} is empty"));
    }

    // Clap path: 0..len on the left side, then len-1..0 on the right side,
    // repeating as needed. Positions are 0-based from the front of the column.
    let position = (clapper - 1) % (2 * len);
    let insert_index = if position < len {
        // Left side: absorbed in front of the high-fived person.
        position as usize
    } else {
        // Right side: absorbed behind the high-fived person.
        (2 * len - 1 - position) as usize + 1
    };
    columns[target].insert(insert_index, clapper);

    let mut shout = String::new();
    for column in columns.iter() {
        let front = column
            .first()
            .ok_or_else(|| "column is empty after round".to_string())?;
        shout.push_str(&front.to_string());
    }
    Ok(shout)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let mut columns = parse_columns(input)?;
    let mut last_shout = String::new();
    for round in 0..10 {
        last_shout = simulate_round(&mut columns, round)?;
    }
    Ok(last_shout)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut columns = parse_columns(input)?;
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut round = 0usize;
    loop {
        let shout = simulate_round(&mut columns, round)?;
        let count = counts.entry(shout.clone()).or_insert(0);
        *count += 1;
        if *count == 2024 {
            let number = shout
                .parse::<u128>()
                .map_err(|_| format!("shouted number is not a valid integer: `{shout}`"))?;
            let answer = number
                .checked_mul((round + 1) as u128)
                .ok_or_else(|| "answer does not fit into u128".to_string())?;
            return Ok(answer.to_string());
        }
        round += 1;
    }
}

/// Encodes the full column state and the next source column into a flat key.
fn state_key(columns: &[Vec<u64>], next_source: usize) -> Vec<u64> {
    let total = columns.iter().map(Vec::len).sum::<usize>();
    let mut key = Vec::with_capacity(total + columns.len() + 1);
    for column in columns {
        key.extend_from_slice(column);
        key.push(0);
    }
    key.push(next_source as u64 + 1);
    key
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut columns = parse_columns(input)?;
    let mut seen = HashSet::new();
    seen.insert(state_key(&columns, 0));
    let mut highest = String::new();
    let mut round = 0usize;
    loop {
        let shout = simulate_round(&mut columns, round)?;
        if shout.len() > highest.len() || (shout.len() == highest.len() && shout > highest) {
            highest = shout;
        }
        if !seen.insert(state_key(&columns, (round + 1) % 4)) {
            break;
        }
        round += 1;
    }
    Ok(highest)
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
    fn invalid_column_count() {
        test_invalid_msg(
            &["1 2 3"],
            solve,
            "every line must contain exactly 4 column entries",
        );
    }

    #[test]
    fn invalid_non_numeric() {
        test_invalid_msg(
            &["1 2 3 x"],
            solve,
            "column entries must be positive integers, found `x`",
        );
    }

    #[test]
    fn invalid_zero_value() {
        test_invalid_msg(
            &["1 2 3 0"],
            solve,
            "column entries must be positive integers, found `0`",
        );
    }
}
