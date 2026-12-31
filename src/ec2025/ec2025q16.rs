//! [ec](https://everybody.codes/event/2025/quests/16)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 16,
        title: "Harmonics of Stone",
        solution: ("214", "140711510016", "93833615046611"),
        example_solutions: vec![("193", "270", "94439495762954")],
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

fn single_nonempty_line(input: PuzzleInput<'_>) -> Result<&str, String> {
    let mut lines = input.iter().map(|l| l.trim()).filter(|l| !l.is_empty());
    let line = lines.next().ok_or("empty input")?;
    if lines.next().is_some() {
        return Err("invalid input format".into());
    }
    Ok(line)
}

fn parse_numbers(input: PuzzleInput) -> Result<Vec<u64>, String> {
    let line = single_nonempty_line(input)?;
    let mut numbers = Vec::new();
    for token in line.split(',') {
        let n: u64 = token
            .trim()
            .parse()
            .map_err(|_| "invalid number".to_string())?;
        if n == 0 {
            return Err("spell number must be positive".into());
        }
        numbers.push(n);
    }
    if numbers.is_empty() {
        return Err("no numbers".into());
    }
    Ok(numbers)
}

fn parse_heights(input: PuzzleInput<'_>) -> Result<Vec<u64>, String> {
    let line = single_nonempty_line(input)?;
    let mut heights = Vec::new();
    for token in line.split(',') {
        let n: u64 = token
            .trim()
            .parse()
            .map_err(|_| "invalid height".to_string())?;
        heights.push(n);
    }
    if heights.is_empty() {
        return Err("no heights".into());
    }
    Ok(heights)
}

fn multiply_big(a: &str, b: u64) -> Result<String, String> {
    if b == 0 {
        return Ok("0".into());
    }
    let mut digits: Vec<u8> = a
        .bytes()
        .rev()
        .map(|c| c.checked_sub(b'0').ok_or("invalid digit"))
        .collect::<Result<_, _>>()?;
    let mut carry: u128 = 0;
    for d in digits.iter_mut() {
        let value = *d as u128 * b as u128 + carry;
        *d = (value % 10) as u8;
        carry = value / 10;
    }
    while carry > 0 {
        digits.push((carry % 10) as u8);
        carry /= 10;
    }
    let result: String = digits.iter().rev().map(|&d| (b'0' + d) as char).collect();
    Ok(result)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let numbers = parse_numbers(input).map_err(|e| format!("invalid input: {e}"))?;
    let wall_length: u64 = 90;
    let total: u64 = numbers.iter().map(|&n| wall_length / n).sum();
    Ok(total.to_string())
}

fn recover_spell(heights: &[u64]) -> Result<Vec<u64>, String> {
    let mut spell = Vec::new();
    for (idx, &height) in heights.iter().enumerate() {
        let n = idx as u64 + 1;
        let known = spell.iter().filter(|&&d| n.is_multiple_of(d)).count() as u64;
        let delta = height
            .checked_sub(known)
            .ok_or("inconsistent height sequence")?;
        match delta {
            0 => {}
            1 => spell.push(n),
            _ => return Err("invalid height sequence".into()),
        }
    }
    Ok(spell)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let heights = parse_heights(input).map_err(|e| format!("invalid input: {e}"))?;
    let spell = recover_spell(&heights).map_err(|e| format!("invalid input: {e}"))?;
    let mut product = "1".to_string();
    for factor in spell {
        product = multiply_big(&product, factor)?;
    }
    Ok(product)
}

const PART3_BLOCKS: u128 = 202_520_252_025_000;

fn blocks_needed(spell: &[u64], length: u128) -> u128 {
    spell.iter().map(|&k| length / k as u128).sum()
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let heights = parse_heights(input).map_err(|e| format!("invalid input: {e}"))?;
    let spell = recover_spell(&heights).map_err(|e| format!("invalid input: {e}"))?;
    let mut high: u128 = 1;
    while blocks_needed(&spell, high) <= PART3_BLOCKS {
        high *= 2;
    }
    let mut low: u128 = 0;
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        if blocks_needed(&spell, mid) <= PART3_BLOCKS {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(low.to_string())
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
        test_invalid(&[""], solve);
        test_invalid(&["1,0,2"], solve);
        test_invalid(&["1,x"], solve);
    }
}
