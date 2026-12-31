//! [ec](https://everybody.codes/event/2024/quests/10)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::VecDeque;

const ALL_LETTERS: u32 = (1 << 26) - 1;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 10,
        title: "Shrine Needs to Shine",
        solution: ("HPGZWJCQDBSKRNXT", "195459", "209077"),
        example_solutions: vec![("PTBVRCZHFLJWGMNS", "1851", "3889")],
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

fn parse_grid(input: PuzzleInput) -> Result<Vec<Vec<char>>, String> {
    if input.len() != 8 {
        return Err(format!(
            "grid must have exactly 8 rows, found {}",
            input.len()
        ));
    }
    let mut grid = Vec::with_capacity(8);
    for line in input {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() != 8 {
            return Err(format!(
                "each grid row must have 8 cells, found {}",
                chars.len()
            ));
        }
        for &c in &chars {
            if !(c.is_ascii_uppercase() || c == '.' || c == '*') {
                return Err(format!("invalid grid cell `{c}`"));
            }
        }
        grid.push(chars);
    }
    Ok(grid)
}

fn solve_grid(grid: &mut [Vec<char>]) -> Result<String, String> {
    for r in 2..6 {
        for c in 2..6 {
            if grid[r][c] != '.' {
                continue;
            }
            let row_symbols: Vec<char> = (0..8)
                .filter_map(|cc| {
                    let ch = grid[r][cc];
                    (ch != '.' && ch != '*').then_some(ch)
                })
                .collect();
            let col_symbols: Vec<char> = (0..8)
                .filter_map(|rr| {
                    let ch = grid[rr][c];
                    (ch != '.' && ch != '*').then_some(ch)
                })
                .collect();
            let mut found = None;
            for &sym in &row_symbols {
                if col_symbols.contains(&sym) {
                    if found.is_some() {
                        return Err("grid cell has multiple possible symbols".to_owned());
                    }
                    found = Some(sym);
                }
            }
            grid[r][c] = found.ok_or("grid cell has no possible symbol")?;
        }
    }
    let mut word = String::new();
    for row in &grid[2..6] {
        for &ch in &row[2..6] {
            word.push(ch);
        }
    }
    Ok(word)
}

fn word_power(word: &str) -> usize {
    word.chars()
        .enumerate()
        .map(|(idx, ch)| (ch as u8 - b'A' + 1) as usize * (idx + 1))
        .sum()
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let mut grid = parse_grid(input)?;
    let word = solve_grid(&mut grid)?;
    Ok(word)
}

fn parse_part2_grids(input: PuzzleInput) -> Result<Vec<Vec<Vec<char>>>, String> {
    if input.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for &line in input {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    if blocks.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    let mut grids = Vec::new();
    for block in blocks {
        if block.len() != 8 {
            return Err(format!(
                "each sample block must have 8 rows, found {}",
                block.len()
            ));
        }
        let mut rows_chunks: Vec<Vec<&str>> = Vec::with_capacity(8);
        let mut chunk_count = None;
        for line in &block {
            let chunks: Vec<&str> = line.split_whitespace().collect();
            if let Some(expected) = chunk_count {
                if chunks.len() != expected {
                    return Err(
                        "all rows in a sample block must have the same number of grids".to_owned(),
                    );
                }
            } else {
                chunk_count = Some(chunks.len());
            }
            rows_chunks.push(chunks);
        }
        let chunk_count = chunk_count.unwrap_or(0);
        if chunk_count == 0 {
            return Err("empty sample block".to_owned());
        }
        for chunk_idx in 0..chunk_count {
            let mut grid = Vec::with_capacity(8);
            for chunks in &rows_chunks {
                let chunk = chunks[chunk_idx];
                let chars: Vec<char> = chunk.chars().collect();
                if chars.len() != 8 {
                    return Err(format!(
                        "each grid row must have 8 cells, found {}",
                        chars.len()
                    ));
                }
                for &c in &chars {
                    if !(c.is_ascii_uppercase() || c == '.' || c == '*') {
                        return Err(format!("invalid grid cell `{c}`"));
                    }
                }
                grid.push(chars);
            }
            grids.push(grid);
        }
    }
    Ok(grids)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut grids = parse_part2_grids(input)?;
    let mut total = 0usize;
    for grid in &mut grids {
        let word = solve_grid(grid)?;
        total += word_power(&word);
    }
    Ok(total.to_string())
}

fn parse_wall(input: PuzzleInput) -> Result<Vec<Vec<char>>, String> {
    if input.is_empty() {
        return Err("input cannot be empty".to_owned());
    }
    let height = input.len();
    let width = input[0].chars().count();
    if height < 8 || width < 8 {
        return Err("wall must be at least 8x8".to_owned());
    }
    if (height - 2) % 6 != 0 || (width - 2) % 6 != 0 {
        return Err("wall dimensions must be 6*blocks + 2".to_owned());
    }
    let mut wall = Vec::with_capacity(height);
    for line in input {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() != width {
            return Err("all wall rows must have the same width".to_owned());
        }
        for &c in &chars {
            if !(c.is_ascii_uppercase() || c == '?' || c == '*' || c == '.') {
                return Err(format!("invalid wall cell `{c}`"));
            }
        }
        wall.push(chars);
    }
    Ok(wall)
}

struct SideInfo {
    known_masks: [u32; 4],
    known_all: u32,
    unknown_groups: Vec<usize>,
    unknown_coords: Vec<(usize, usize)>,
}

fn parse_side(
    wall: &[Vec<char>],
    top: usize,
    left: usize,
    is_row_side: bool,
) -> Result<Option<SideInfo>, String> {
    let mut known_masks = [0u32; 4];
    let mut known_all = 0u32;
    let mut unknown_groups = Vec::new();
    let mut unknown_coords = Vec::new();
    for (group, group_mask) in known_masks.iter_mut().enumerate() {
        for cell_idx in 0..4 {
            let offset = match cell_idx {
                0 => 0,
                1 => 1,
                2 => 6,
                3 => 7,
                _ => unreachable!(),
            };
            let (lr, lc) = if is_row_side {
                (2 + group, offset)
            } else {
                (offset, 2 + group)
            };
            let ch = wall[top + lr][left + lc];
            if ch == '?' {
                unknown_groups.push(group);
                unknown_coords.push((lr, lc));
            } else if ch.is_ascii_uppercase() {
                let bit = 1u32 << (ch as u8 - b'A');
                if known_all & bit != 0 {
                    return Ok(None);
                }
                known_all |= bit;
                *group_mask |= bit;
            } else {
                return Err(format!("unexpected border cell `{ch}`"));
            }
        }
    }
    Ok(Some(SideInfo {
        known_masks,
        known_all,
        unknown_groups,
        unknown_coords,
    }))
}

struct Assignment {
    masks: [u32; 4],
    vals: Vec<u8>,
}

fn generate_assignments(
    known_masks: &[u32; 4],
    unknown_groups: &[usize],
    missing_mask: u32,
) -> Vec<Assignment> {
    fn rec(
        idx: usize,
        groups: &[usize],
        remaining: u32,
        masks: &mut [u32; 4],
        vals: &mut [u8],
        out: &mut Vec<Assignment>,
    ) {
        if idx == groups.len() {
            out.push(Assignment {
                masks: *masks,
                vals: vals.to_vec(),
            });
            return;
        }
        let mut avail = remaining;
        while avail != 0 {
            let bit = avail.isolate_lowest_one();
            avail ^= bit;
            let letter = bit.trailing_zeros() as u8;
            masks[groups[idx]] |= bit;
            vals[idx] = letter;
            rec(idx + 1, groups, remaining ^ bit, masks, vals, out);
            masks[groups[idx]] ^= bit;
        }
    }
    let mut out = Vec::new();
    let mut masks = *known_masks;
    let mut vals = vec![0u8; unknown_groups.len()];
    rec(
        0,
        unknown_groups,
        missing_mask,
        &mut masks,
        &mut vals,
        &mut out,
    );
    out
}

fn generate_combinations(avail: u32, need: usize, current: u32, out: &mut Vec<u32>) {
    if need == 0 {
        out.push(current);
        return;
    }
    if (avail.count_ones() as usize) < need {
        return;
    }
    let bit = avail.isolate_lowest_one();
    let rest = avail ^ bit;
    generate_combinations(rest, need - 1, current | bit, out);
    generate_combinations(rest, need, current, out);
}

enum GridEval {
    NoSolution,
    MultipleWords,
    Unique {
        word: String,
        possible: Vec<((usize, usize), u32)>,
    },
}

fn evaluate_grid(wall: &[Vec<char>], top: usize, left: usize) -> Result<GridEval, String> {
    let Some(row_side) = parse_side(wall, top, left, true)? else {
        return Ok(GridEval::NoSolution);
    };
    let Some(col_side) = parse_side(wall, top, left, false)? else {
        return Ok(GridEval::NoSolution);
    };
    let union = row_side.known_all | col_side.known_all;
    let union_count = union.count_ones() as usize;
    if union_count > 16 {
        return Ok(GridEval::NoSolution);
    }
    let need_extra = 16 - union_count;
    let available = ALL_LETTERS & !union;
    let mut extra_sets = Vec::new();
    generate_combinations(available, need_extra, 0, &mut extra_sets);

    let mut first_word: Option<String> = None;
    let mut row_possible = vec![0u32; row_side.unknown_coords.len()];
    let mut col_possible = vec![0u32; col_side.unknown_coords.len()];

    for extra in extra_sets {
        let full_set = union | extra;
        let row_missing = full_set & !row_side.known_all;
        let col_missing = full_set & !col_side.known_all;
        if row_missing.count_ones() as usize != row_side.unknown_coords.len()
            || col_missing.count_ones() as usize != col_side.unknown_coords.len()
        {
            continue;
        }
        let row_assignments =
            generate_assignments(&row_side.known_masks, &row_side.unknown_groups, row_missing);
        let col_assignments =
            generate_assignments(&col_side.known_masks, &col_side.unknown_groups, col_missing);
        for ra in &row_assignments {
            for ca in &col_assignments {
                let mut word = String::with_capacity(16);
                let mut valid = true;
                for row_mask in &ra.masks {
                    for col_mask in &ca.masks {
                        let inter = *row_mask & *col_mask;
                        if inter.count_ones() != 1 {
                            valid = false;
                            break;
                        }
                        let idx = inter.trailing_zeros() as u8;
                        word.push((b'A' + idx) as char);
                    }
                    if !valid {
                        break;
                    }
                }
                if !valid {
                    continue;
                }
                if let Some(ref existing) = first_word {
                    if *existing != word {
                        return Ok(GridEval::MultipleWords);
                    }
                } else {
                    first_word = Some(word);
                }
                for (i, &v) in ra.vals.iter().enumerate() {
                    row_possible[i] |= 1u32 << v;
                }
                for (i, &v) in ca.vals.iter().enumerate() {
                    col_possible[i] |= 1u32 << v;
                }
            }
        }
    }

    match first_word {
        None => Ok(GridEval::NoSolution),
        Some(word) => {
            let mut possible =
                Vec::with_capacity(row_side.unknown_coords.len() + col_side.unknown_coords.len());
            for (i, &coord) in row_side.unknown_coords.iter().enumerate() {
                possible.push((coord, row_possible[i]));
            }
            for (i, &coord) in col_side.unknown_coords.iter().enumerate() {
                possible.push((coord, col_possible[i]));
            }
            Ok(GridEval::Unique { word, possible })
        }
    }
}

fn enqueue_containing(
    wr: usize,
    wc: usize,
    queue: &mut VecDeque<(usize, usize)>,
    in_queue: &mut [Vec<bool>],
) {
    for (br, row_in_queue) in in_queue.iter_mut().enumerate() {
        let top = 6 * br;
        if wr < top || wr > top + 7 {
            continue;
        }
        for (bc, slot) in row_in_queue.iter_mut().enumerate() {
            let left = 6 * bc;
            if wc < left || wc > left + 7 {
                continue;
            }
            if !*slot {
                *slot = true;
                queue.push_back((br, bc));
            }
        }
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut wall = parse_wall(input)?;
    let height = wall.len();
    let width = wall[0].len();
    let nbr = (height - 2) / 6;
    let nbc = (width - 2) / 6;
    let mut word_counted = vec![vec![false; nbc]; nbr];
    let mut done = vec![vec![false; nbc]; nbr];
    let mut in_queue = vec![vec![false; nbc]; nbr];
    let mut queue = VecDeque::new();
    for (br, row_in_queue) in in_queue.iter_mut().enumerate() {
        for (bc, slot) in row_in_queue.iter_mut().enumerate() {
            *slot = true;
            queue.push_back((br, bc));
        }
    }
    let mut total = 0usize;
    while let Some((br, bc)) = queue.pop_front() {
        in_queue[br][bc] = false;
        if done[br][bc] {
            continue;
        }
        let top = 6 * br;
        let left = 6 * bc;
        match evaluate_grid(&wall, top, left)? {
            GridEval::NoSolution => {
                done[br][bc] = true;
            }
            GridEval::MultipleWords => {}
            GridEval::Unique { word, possible } => {
                if !word_counted[br][bc] {
                    total += word_power(&word);
                    word_counted[br][bc] = true;
                }
                let mut filled_any = false;
                let mut all_resolved = true;
                for ((lr, lc), mask) in possible {
                    let wr = top + lr;
                    let wc = left + lc;
                    if wall[wr][wc] != '?' {
                        continue;
                    }
                    if mask.count_ones() == 1 {
                        let idx = mask.trailing_zeros() as u8;
                        wall[wr][wc] = (b'A' + idx) as char;
                        filled_any = true;
                        enqueue_containing(wr, wc, &mut queue, &mut in_queue);
                    } else {
                        all_resolved = false;
                    }
                }
                if all_resolved {
                    done[br][bc] = true;
                } else if filled_any && !in_queue[br][bc] {
                    in_queue[br][bc] = true;
                    queue.push_back((br, bc));
                }
            }
        }
    }
    Ok(total.to_string())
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
    fn invalid_grid() {
        test_invalid_msg(&["a"], solve, "grid must have exactly 8 rows");
        test_invalid_msg(&["abcdefgh"; 8], solve, "invalid grid cell");
    }

    #[test]
    fn invalid_wall() {
        let e = solve(&[], 3).unwrap_err().0;
        assert!(e.contains("input cannot be empty"));
        let e = solve(&["a"; 8], 3).unwrap_err().0;
        assert!(e.contains("wall must be at least 8x8"));
        let e = solve(&["aaaaaaaa"; 9], 3).unwrap_err().0;
        assert!(e.contains("wall dimensions must be 6*blocks + 2"));
        let e = solve(&["aaaaaaaa"; 8], 3).unwrap_err().0;
        assert!(e.contains("invalid wall cell"));
    }
}
