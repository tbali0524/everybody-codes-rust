//! [ec](https://everybody.codes/story/2/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2,
        day: 1,
        title: "Nail Down Your Luck",
        solution: ("40", "1160", "42 119"),
        example_solutions: vec![
            ("26", "115", "13 43"),
            ("0", "0", "25 66"),
            ("0", "0", "39 122"),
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

struct Machine<'a> {
    board: Vec<&'a str>,
    tokens: Vec<&'a str>,
}

impl<'a> Machine<'a> {
    fn parse(input: &'a PuzzleInput<'a>) -> Result<Self, String> {
        let mut lines = input.iter().map(|line| line.trim());
        let mut board = Vec::new();
        let mut seen_blank = false;
        for line in lines.by_ref() {
            if line.is_empty() {
                seen_blank = true;
                break;
            }
            board.push(line);
        }
        if board.is_empty() {
            return Err("missing machine board".to_string());
        }
        let width = board[0].len();
        if width == 0 || width % 2 == 0 {
            return Err("board width must be a positive odd number".to_string());
        }
        for (row_idx, row) in board.iter().enumerate() {
            if row.len() != width {
                return Err(format!("board row {row_idx} has inconsistent width"));
            }
            if !row.bytes().all(|b| b == b'*' || b == b'.') {
                return Err(format!("board row {row_idx} contains invalid characters"));
            }
        }
        if !seen_blank {
            return Err("missing separator between board and tokens".to_string());
        }
        let mut tokens = Vec::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            if !line.bytes().all(|b| b == b'L' || b == b'R') {
                return Err(format!("token contains invalid characters: {line}"));
            }
            tokens.push(line);
        }
        if tokens.is_empty() {
            return Err("no tokens in input".to_string());
        }
        Ok(Machine { board, tokens })
    }

    fn final_column(&self, start_col: usize, token: &str) -> Result<usize, String> {
        let width = self.board[0].len();
        let mut col = start_col;
        let mut instructions = token.bytes();
        for (row_idx, row) in self.board.iter().enumerate() {
            if row.as_bytes()[col] != b'*' {
                continue;
            }
            let instr = instructions
                .next()
                .ok_or_else(|| format!("token ran out of instructions at row {row_idx}"))?;
            match instr {
                b'R' => {
                    if col + 1 < width {
                        col += 1;
                    } else {
                        col -= 1;
                    }
                }
                b'L' => {
                    if col > 0 {
                        col -= 1;
                    } else {
                        col += 1;
                    }
                }
                _ => return Err("invalid token instruction".to_string()),
            }
        }
        Ok(col)
    }
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        Err("empty input")?;
    }
    let machine = Machine::parse(&input)?;
    let slots = machine.board[0].len().div_ceil(2);
    if machine.tokens.len() > slots {
        Err("more tokens than toss slots".to_string())?;
    }
    let mut total: i64 = 0;
    for (idx, token) in machine.tokens.iter().enumerate() {
        let toss_slot = idx + 1;
        let start_col = 2 * idx;
        let final_col = machine.final_column(start_col, token)?;
        if final_col % 2 != 0 {
            Err("token did not end above a final slot".to_string())?;
        }
        let final_slot = final_col / 2 + 1;
        let coins = final_slot as i64 * 2 - toss_slot as i64;
        if coins > 0 {
            total += coins;
        }
    }
    Ok(total.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        Err("empty input")?;
    }
    let machine = Machine::parse(&input)?;
    let slots = machine.board[0].len().div_ceil(2);
    let mut total: i64 = 0;
    for token in &machine.tokens {
        let mut best: i64 = 0;
        for slot_idx in 0..slots {
            let toss_slot = slot_idx + 1;
            let final_col = machine.final_column(2 * slot_idx, token)?;
            if final_col % 2 != 0 {
                Err("token did not end above a final slot".to_string())?;
            }
            let final_slot = final_col / 2 + 1;
            let coins = final_slot as i64 * 2 - toss_slot as i64;
            if coins > best {
                best = coins;
            }
        }
        total += best;
    }
    Ok(total.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        Err("empty input")?;
    }
    let machine = Machine::parse(&input)?;
    let slots = machine.board[0].len().div_ceil(2);
    let tokens = machine.tokens.len();
    if tokens > slots {
        Err("more tokens than toss slots".to_string())?;
    }
    if tokens > 20 {
        Err("too many tokens for assignment".to_string())?;
    }
    let mut payoffs_by_slot = vec![vec![0i64; tokens]; slots];
    for (token_idx, token) in machine.tokens.iter().enumerate() {
        for (slot_idx, payoff_row) in payoffs_by_slot.iter_mut().enumerate() {
            let toss_slot = slot_idx + 1;
            let final_col = machine.final_column(2 * slot_idx, token)?;
            if final_col % 2 != 0 {
                Err("token did not end above a final slot".to_string())?;
            }
            let final_slot = final_col / 2 + 1;
            payoff_row[token_idx] = (final_slot as i64 * 2 - toss_slot as i64).max(0);
        }
    }

    let mask_count = 1usize << tokens;
    let full_mask = mask_count - 1;
    let mut min_dp = vec![i64::MAX; mask_count];
    let mut max_dp = vec![i64::MIN; mask_count];
    min_dp[0] = 0;
    max_dp[0] = 0;
    for slot_row in &payoffs_by_slot {
        let mut next_min = min_dp.clone();
        let mut next_max = max_dp.clone();
        for mask in 0..mask_count {
            if min_dp[mask] == i64::MAX {
                continue;
            }
            for (token_idx, &cost) in slot_row.iter().enumerate() {
                if mask & (1 << token_idx) != 0 {
                    continue;
                }
                let next_mask = mask | (1 << token_idx);
                next_min[next_mask] = next_min[next_mask].min(min_dp[mask] + cost);
                next_max[next_mask] = next_max[next_mask].max(max_dp[mask] + cost);
            }
        }
        min_dp = next_min;
        max_dp = next_max;
    }
    if min_dp[full_mask] == i64::MAX {
        Err("could not assign all tokens to distinct slots".to_string())?;
    }
    Ok(format!("{} {}", min_dp[full_mask], max_dp[full_mask]))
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
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "empty input");
        test_invalid_msg(&["*.*"], solve, "missing separator");
        test_invalid_msg(&["*.", "", "R"], solve, "positive odd");
        test_invalid_msg(&["*.*", "", "X"], solve, "invalid characters");
    }
}
