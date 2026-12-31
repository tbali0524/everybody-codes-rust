//! [ec](https://everybody.codes/event/2025/quests/10)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashMap, VecDeque};

const REAL_MOVES: usize = 4;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 10,
        title: "Feast on the Board",
        solution: ("154", "1767", "42569049703128"),
        example_solutions: vec![("27", "27", "15")],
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

struct Grid {
    cells: Vec<Vec<char>>,
    start: (usize, usize),
}

fn parse_grid(input: PuzzleInput, default_moves: usize) -> Result<(Grid, usize), String> {
    if input.is_empty() {
        return Err("invalid input: empty".into());
    }
    let mut rows: Vec<&str> = input
        .iter()
        .filter(|line| !line.trim().is_empty())
        .copied()
        .collect();
    if rows.is_empty() {
        return Err("invalid input: no grid".into());
    }
    let mut moves = default_moves;
    if let Some(last) = rows.last() {
        let trimmed = last.trim();
        if trimmed.chars().all(|c| c.is_ascii_digit()) {
            moves = trimmed.parse().map_err(|_| "invalid move count")?;
            rows.pop();
        }
    }
    if rows.is_empty() {
        return Err("invalid input: no grid".into());
    }
    let width = rows[0].len();
    if width == 0 {
        return Err("invalid input: empty row".into());
    }
    let mut cells = Vec::with_capacity(rows.len());
    let mut start = None;
    for (r, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err("invalid input: inconsistent row lengths".into());
        }
        let mut line = Vec::with_capacity(width);
        for (c, ch) in row.chars().enumerate() {
            match ch {
                '.' | 'S' | '#' => line.push(ch),
                'D' => {
                    if start.is_some() {
                        return Err("invalid input: multiple dragons".into());
                    }
                    start = Some((r, c));
                    line.push(ch);
                }
                _ => return Err("invalid input: unexpected character".into()),
            }
        }
        cells.push(line);
    }
    let start = start.ok_or("invalid input: missing dragon")?;
    Ok((Grid { cells, start }, moves))
}

const KNIGHT_MOVES: [(isize, isize); 8] = [
    (-2, -1),
    (-2, 1),
    (-1, -2),
    (-1, 2),
    (1, -2),
    (1, 2),
    (2, -1),
    (2, 1),
];

fn count_sheep_in_range(grid: &Grid, max_moves: usize) -> usize {
    let h = grid.cells.len();
    let w = grid.cells[0].len();
    let mut dist = vec![vec![usize::MAX; w]; h];
    let mut queue = VecDeque::new();
    dist[grid.start.0][grid.start.1] = 0;
    queue.push_back(grid.start);
    let mut count = 0;
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c];
        if grid.cells[r][c] == 'S' {
            count += 1;
        }
        if d == max_moves {
            continue;
        }
        for (dr, dc) in KNIGHT_MOVES {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if dist[nr][nc] == usize::MAX {
                dist[nr][nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    count
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (grid, moves) = parse_grid(input, REAL_MOVES)?;
    let ans = count_sheep_in_range(&grid, moves);
    Ok(ans.to_string())
}

const REAL_ROUNDS: usize = 20;

fn simulate_game(grid: &Grid, rounds: usize) -> usize {
    let h = grid.cells.len();
    let w = grid.cells[0].len();
    let mut dragon = vec![vec![false; w]; h];
    dragon[grid.start.0][grid.start.1] = true;
    let mut sheep = vec![vec![false; w]; h];
    for (r, row) in grid.cells.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == 'S' {
                sheep[r][c] = true;
            }
        }
    }
    let mut eaten_total = 0usize;
    for _ in 0..rounds {
        let mut next_dragon = vec![vec![false; w]; h];
        for (r, row) in dragon.iter().enumerate() {
            for (c, &active) in row.iter().enumerate() {
                if !active {
                    continue;
                }
                for (dr, dc) in KNIGHT_MOVES {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nc >= 0 && nr < h as isize && nc < w as isize {
                        next_dragon[nr as usize][nc as usize] = true;
                    }
                }
            }
        }
        dragon = next_dragon;

        let mut after_dragon_eating = vec![vec![false; w]; h];
        for (r, row) in sheep.iter().enumerate() {
            for (c, &present) in row.iter().enumerate() {
                if !present {
                    continue;
                }
                if dragon[r][c] && grid.cells[r][c] != '#' {
                    eaten_total += 1;
                } else {
                    after_dragon_eating[r][c] = true;
                }
            }
        }
        let mut next_sheep = vec![vec![false; w]; h];
        for (r, row) in after_dragon_eating.iter().enumerate() {
            for (c, &present) in row.iter().enumerate() {
                if !present {
                    continue;
                }
                if r + 1 < h {
                    next_sheep[r + 1][c] = true;
                }
                // Sheep on the bottom row that survive move off the board.
            }
        }
        for (r, row) in next_sheep.iter().enumerate() {
            for (c, &present) in row.iter().enumerate() {
                if present && dragon[r][c] && grid.cells[r][c] != '#' {
                    eaten_total += 1;
                    // remove by not copying below
                }
            }
        }
        let mut surviving = vec![vec![false; w]; h];
        for (r, row) in next_sheep.iter().enumerate() {
            for (c, &present) in row.iter().enumerate() {
                if present && !(dragon[r][c] && grid.cells[r][c] != '#') {
                    surviving[r][c] = true;
                }
            }
        }
        sheep = surviving;
    }
    eaten_total
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (grid, rounds) = parse_grid(input, REAL_ROUNDS)?;
    let ans = simulate_game(&grid, rounds);
    Ok(ans.to_string())
}

struct GameContext<'a> {
    h: usize,
    w: usize,
    cells: &'a [Vec<char>],
    memo_sheep: HashMap<u128, u128>,
    memo_dragon: HashMap<u128, u128>,
}

fn game_key(dragon: usize, sheep: &[u8], ctx: &GameContext<'_>) -> (u128, bool) {
    let base = (ctx.h + 1) as u128;
    let mut sheep_code = 0u128;
    let mut all_empty = true;
    for &s in sheep.iter().rev() {
        sheep_code = sheep_code * base + s as u128;
        if s != 0 {
            all_empty = false;
        }
    }
    let key = sheep_code * (ctx.h * ctx.w) as u128 + dragon as u128;
    (key, all_empty)
}

fn dragon_turn(dragon: usize, sheep: &[u8], ctx: &mut GameContext<'_>) -> u128 {
    let (key, _) = game_key(dragon, sheep, ctx);
    if let Some(&v) = ctx.memo_dragon.get(&key) {
        return v;
    }
    let dr = dragon / ctx.w;
    let dc = dragon % ctx.w;
    let mut total = 0u128;
    for (mr, mc) in KNIGHT_MOVES {
        let nr = dr as isize + mr;
        let nc = dc as isize + mc;
        if nr < 0 || nc < 0 || nr >= ctx.h as isize || nc >= ctx.w as isize {
            continue;
        }
        let nr = nr as usize;
        let nc = nc as usize;
        let next_dragon = nr * ctx.w + nc;
        let mut next_sheep = sheep.to_vec();
        if next_sheep[nc] == nr as u8 + 1 && ctx.cells[nr][nc] != '#' {
            next_sheep[nc] = 0;
        }
        total += game_count(next_dragon, &next_sheep, ctx);
    }
    ctx.memo_dragon.insert(key, total);
    total
}

fn game_count(dragon: usize, sheep: &[u8], ctx: &mut GameContext<'_>) -> u128 {
    let (key, all_empty) = game_key(dragon, sheep, ctx);
    if all_empty {
        return 1;
    }
    if let Some(&v) = ctx.memo_sheep.get(&key) {
        return v;
    }
    let dr = dragon / ctx.w;
    let dc = dragon % ctx.w;
    let mut legal_sheep = Vec::new();
    let mut can_move = false;
    for (c, &s) in sheep.iter().enumerate() {
        if s == 0 {
            continue;
        }
        let r = s as usize - 1;
        if r + 1 >= ctx.h {
            // Escaping is a legal move, but an escaped sheep can never be eaten.
            can_move = true;
            continue;
        }
        let nr = r + 1;
        if nr == dr && c == dc && ctx.cells[nr][c] != '#' {
            continue;
        }
        can_move = true;
        legal_sheep.push(c);
    }
    let result = if can_move {
        let mut total = 0u128;
        for c in legal_sheep {
            let mut next_sheep = sheep.to_vec();
            next_sheep[c] += 1;
            total += dragon_turn(dragon, &next_sheep, ctx);
        }
        total
    } else {
        dragon_turn(dragon, sheep, ctx)
    };
    ctx.memo_sheep.insert(key, result);
    result
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (grid, _) = parse_grid(input, 0)?;
    let h = grid.cells.len();
    let w = grid.cells[0].len();
    let mut sheep = vec![0u8; w];
    for (r, row) in grid.cells.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == 'S' {
                if sheep[c] != 0 {
                    return Err("invalid input: multiple sheep in a column".into());
                }
                sheep[c] = r as u8 + 1;
            }
        }
    }
    let dragon = grid.start.0 * w + grid.start.1;
    let mut ctx = GameContext {
        h,
        w,
        cells: &grid.cells,
        memo_sheep: HashMap::new(),
        memo_dragon: HashMap::new(),
    };
    let ans = game_count(dragon, &sheep, &mut ctx);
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
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn example2_part3() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q10p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "8");
    }

    #[test]
    fn example3_part3() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q10p3ex3.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "44");
    }

    #[test]
    fn example4_part3() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q10p3ex4.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "4406");
    }

    #[test]
    fn example5_part3() {
        let input_s = std::fs::read_to_string("input/2025/ec2025q10p3ex5.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "13033988838");
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["..."], solve, "missing dragon");
    }
}
