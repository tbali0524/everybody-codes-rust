//! [ec](https://everybody.codes/event/2026/quests/3)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 3,
        title: "The ISOlation",
        solution: ("16399", "25413406997", "344482"),
        example_solutions: vec![("1478", "1161463", "50987")],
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

fn parse_digits(text: &str) -> Result<Vec<u32>, crate::ec::PuzzleError> {
    let digits: Vec<u32> = text
        .chars()
        .map(|c| c.to_digit(10).ok_or("invalid digit".into()))
        .collect::<Result<_, crate::ec::PuzzleError>>()?;
    if digits.is_empty() {
        return Err("empty digit string".into());
    }
    Ok(digits)
}

fn weight_at(bases: &[u32], exp: usize) -> Result<u128, crate::ec::PuzzleError> {
    let base_index = bases.len() - 1 - (exp % bases.len());
    let base = bases[base_index] as u128;
    if exp == 0 {
        Ok(1)
    } else {
        base.checked_pow(exp as u32)
            .ok_or_else(|| "value overflow".into())
    }
}

fn evaluate_iso(standard: &str, vote: &str) -> Result<u128, crate::ec::PuzzleError> {
    let bases = parse_digits(standard)?;
    let digits = parse_digits(vote)?;
    let len = digits.len();
    let mut value = 0u128;
    for (i, &digit) in digits.iter().enumerate() {
        let exp = len - 1 - i;
        let power = weight_at(&bases, exp)?;
        let term = (digit as u128).checked_mul(power).ok_or("value overflow")?;
        value = value.checked_add(term).ok_or("value overflow")?;
    }
    Ok(value)
}

fn parse_vote_line(line: &str) -> Result<(&str, &str), crate::ec::PuzzleError> {
    let mut parts = line.split_whitespace();
    let iso = parts.next().ok_or("missing ISO standard")?;
    let vote = parts.next().ok_or("missing vote value")?;
    if parts.next().is_some() {
        return Err("too many fields".into());
    }
    let standard = iso.strip_prefix("ISO-").ok_or("missing ISO- prefix")?;
    Ok((standard, vote))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut total = 0u128;
    let mut votes = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        votes += 1;
        let (standard, vote) = parse_vote_line(line)?;
        if standard.len() != vote.len() {
            return Err("standard and vote length mismatch".into());
        }
        total = total
            .checked_add(evaluate_iso(standard, vote)?)
            .ok_or("total overflow")?;
    }
    if votes == 0 {
        return Err("invalid input".into());
    }
    Ok(total.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut total = 0u128;
    let mut votes = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        votes += 1;
        let (standard, vote) = parse_vote_line(line)?;
        total = total
            .checked_add(evaluate_iso(standard, vote)?)
            .ok_or("total overflow")?;
    }
    if votes == 0 {
        return Err("invalid input".into());
    }
    Ok(total.to_string())
}

fn search_digits(
    pos: usize,
    rem: u128,
    weights: &[u128],
    max_rem: &[u128],
    len: usize,
    digits: &mut [u32],
) -> bool {
    if pos == 0 {
        if rem <= 9 {
            digits[0] = rem as u32;
            return true;
        }
        return false;
    }
    let weight = weights[pos];
    let min_digit = if pos == len - 1 { 1 } else { 0 };
    for d in min_digit..=9u32 {
        let contrib = weight * (d as u128);
        if contrib > rem {
            break;
        }
        let next_rem = rem - contrib;
        if next_rem > max_rem[pos] {
            continue;
        }
        if search_digits(pos - 1, next_rem, weights, max_rem, len, digits) {
            digits[pos] = d;
            return true;
        }
    }
    false
}

/// Finds the smallest non-negative integer whose decimal digits, interpreted
/// with the given repeating standard, evaluate to `value`.
fn minimal_representation(
    standard: &str,
    value: u128,
    max_len: usize,
) -> Result<Option<u128>, crate::ec::PuzzleError> {
    let bases = parse_digits(standard)?;
    let mut weights = Vec::with_capacity(max_len);
    for exp in 0..max_len {
        weights.push(weight_at(&bases, exp)?);
    }
    let mut max_rem = vec![0u128; max_len + 1];
    for j in 1..=max_len {
        let add = weights[j - 1].checked_mul(9).ok_or("value overflow")?;
        max_rem[j] = max_rem[j - 1].checked_add(add).ok_or("value overflow")?;
    }
    for len in 1..=max_len {
        let mut digits = vec![0u32; len];
        if search_digits(len - 1, value, &weights, &max_rem, len, &mut digits) {
            let mut num = 0u128;
            for &d in digits.iter().rev() {
                num = num
                    .checked_mul(10)
                    .and_then(|x| x.checked_add(d as u128))
                    .ok_or("value overflow")?;
            }
            return Ok(Some(num));
        }
    }
    Ok(None)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut total = 0u128;
    let mut votes = 0usize;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        votes += 1;
        let mut parts = line.split_whitespace();
        let iso = parts.next().ok_or("missing ISO2 standard")?;
        let vote = parts.next().ok_or("missing vote value")?;
        if parts.next().is_some() {
            return Err("too many fields".into());
        }
        let standard = iso.strip_prefix("ISO2-").ok_or("missing ISO2- prefix")?;
        parse_digits(vote)?;
        let value = evaluate_iso(standard, vote)?;
        let vote_num: u128 = vote.parse().map_err(|_| "invalid vote number")?;
        let minimal = minimal_representation(standard, value, vote.len())?
            .ok_or("no representation found")?;
        if minimal == vote_num {
            total = total.checked_add(value).ok_or("total overflow")?;
        }
    }
    if votes == 0 {
        return Err("invalid input".into());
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
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&["abc"], solve, "missing vote value");
    }
}
