//! [ec](https://everybody.codes/event/2024/quests/8)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

const PART2_ACOLYTES: u64 = 1111;
const PART2_BLOCKS: u64 = 20_240_000;
const PART3_ACOLYTES: u64 = 10;
const PART3_BLOCKS: u64 = 202_400_000;

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 8,
        title: "A Shrine for Nullpointer",
        solution: ("10580037", "125560657", "41082"),
        example_solutions: vec![("21", "27", "2")],
        solve_method: SolveMethod::AISolved,
    }
}

fn parse_number(line: &str, what: &str) -> Result<u64, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{what} must be a non-negative integer"));
    }
    trimmed
        .parse()
        .map_err(|_| format!("invalid {what} integer"))
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    // ---------- Part 1+2+3
    match part {
        1 => {
            if input.len() != 1 {
                Err("input must have a single line")?;
            }
            let blocks = parse_number(input[0], "input")?;
            solve_part1(blocks as u128)
        }
        2 => {
            let (priests, acolytes, blocks) = match input.len() {
                1 => (
                    parse_number(input[0], "priest count")?,
                    PART2_ACOLYTES,
                    PART2_BLOCKS,
                ),
                3 => (
                    parse_number(input[0], "priest count")?,
                    parse_number(input[1], "acolyte count")?,
                    parse_number(input[2], "block count")?,
                ),
                _ => Err("part 2 input must have 1 or 3 lines")?,
            };
            if acolytes == 0 {
                Err("acolyte count must be positive")?;
            }
            solve_part2(priests, acolytes, blocks)
        }
        3 => {
            let (priests, acolytes, blocks) = match input.len() {
                1 => (
                    parse_number(input[0], "high priest count")?,
                    PART3_ACOLYTES,
                    PART3_BLOCKS,
                ),
                3 => (
                    parse_number(input[0], "high priest count")?,
                    parse_number(input[1], "high priest acolyte count")?,
                    parse_number(input[2], "block count")?,
                ),
                _ => Err("part 3 input must have 1 or 3 lines")?,
            };
            if acolytes == 0 {
                Err("high priest acolyte count must be positive")?;
            }
            solve_part3(priests, acolytes, blocks)
        }
        _ => Err("invalid part")?,
    }
}

fn integer_sqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

fn solve_part1(blocks: u128) -> PuzzleResult {
    let completed_layers = integer_sqrt(blocks);
    let target_layers = completed_layers + 1;
    let missing = target_layers * target_layers - blocks;
    let width = 2 * target_layers - 1;
    Ok((missing * width).to_string())
}

fn solve_part2(priests: u64, acolytes: u64, blocks: u64) -> PuzzleResult {
    let mut thickness = 1u64;
    let mut cumulative = 0u128;
    let mut layer_width = 1u128;
    let blocks = blocks as u128;
    loop {
        if thickness == 0 {
            Err("layer thickness became zero before the shrine could be completed")?;
        }
        let layer_blocks = layer_width * thickness as u128;
        cumulative += layer_blocks;
        if cumulative >= blocks {
            let missing = cumulative - blocks;
            return Ok((missing * layer_width).to_string());
        }
        thickness = ((thickness as u128 * priests as u128) % acolytes as u128) as u64;
        layer_width += 2;
    }
}

fn shrine_blocks_needed(layers: u64, priests: u64, acolytes: u64) -> Result<u128, String> {
    if layers == 0 {
        return Ok(0);
    }
    if layers == 1 {
        return Ok(1);
    }
    let acolytes_u128 = acolytes as u128;
    let priests_u128 = priests as u128;
    let mut thicknesses = Vec::with_capacity(layers as usize);
    thicknesses.push(1u64);
    for _ in 1..layers {
        let previous = *thicknesses.last().unwrap();
        let next = ((previous as u128 * priests_u128) % acolytes_u128) as u64 + acolytes;
        thicknesses.push(next);
    }
    let width = (2 * layers - 1) as u128;
    let mut height = 0u128;
    let mut original_blocks = 0u128;
    let mut removed_blocks = 0u128;
    for distance in 0..layers {
        height += thicknesses[(layers - 1 - distance) as usize] as u128;
        if distance == 0 {
            original_blocks += 2 * height;
        } else if distance == layers - 1 {
            original_blocks += height;
            let removed = ((priests_u128 * width) % acolytes_u128 * height) % acolytes_u128;
            removed_blocks += removed.min(height);
        } else {
            original_blocks += 2 * height;
            let removed = ((priests_u128 * width) % acolytes_u128 * height) % acolytes_u128;
            removed_blocks += 2 * removed.min(height);
        }
    }
    if removed_blocks > original_blocks {
        Err("invalid shrine block calculation")?;
    }
    Ok(original_blocks - removed_blocks)
}

fn solve_part3(priests: u64, acolytes: u64, blocks: u64) -> PuzzleResult {
    let blocks = blocks as u128;
    let mut layers = 1u64;
    loop {
        let needed = shrine_blocks_needed(layers, priests, acolytes)?;
        if needed >= blocks {
            return Ok((needed - blocks).to_string());
        }
        layers += 1;
    }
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
    fn invalid_single_line() {
        test_invalid_msg(&["a", "b"], solve, "input must have a single line");
        test_invalid_msg(&[""], solve, "input must be a non-negative integer");
        test_invalid_msg(&["12x"], solve, "input must be a non-negative integer");
        assert!(solve(&[""], 2).is_err());
        assert!(solve(&["12x"], 2).is_err());
        assert!(solve(&["3", "5"], 2).is_err());
        assert!(solve(&["3", "0", "50"], 2).is_err());
        assert!(solve(&[""], 3).is_err());
        assert!(solve(&["2", "10"], 3).is_err());
        assert!(solve(&["2", "0", "160"], 3).is_err());
    }

    #[test]
    fn part3_table() {
        for &(layers, expected) in &[
            (1u64, 1u128),
            (2, 19),
            (3, 67),
            (4, 115),
            (5, 162),
            (6, 239),
            (7, 353),
            (8, 491),
            (9, 569),
            (10, 690),
            (16, 1885),
            (32, 7601),
            (64, 30655),
            (128, 123131),
            (256, 491005),
            (512, 1964801),
            (1024, 7863295),
            (2048, 31461371),
            (4096, 125820925),
        ] {
            assert_eq!(shrine_blocks_needed(layers, 2, 5).unwrap(), expected);
        }
    }
}
