//! [ec](https://everybody.codes/event/2025/quests/4)

use crate::ec::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 4,
        title: "Teeth of the Wind",
        solution: ("13149", "3445807770962", "355592224667"),
        example_solutions: vec![
            ("32400", "625000000000", "400"),
            ("15888", "1274509803922", "6818"),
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

fn parse_gears(input: PuzzleInput) -> Result<Vec<i64>, PuzzleError> {
    let mut gears = Vec::new();
    for line in input {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        let v = s
            .parse::<i64>()
            .map_err(|_| "invalid input: bad gear teeth count")?;
        if v <= 0 {
            return Err("invalid input: gear teeth must be positive".into());
        }
        gears.push(v);
    }
    if gears.is_empty() {
        return Err("invalid input: no gears".into());
    }
    Ok(gears)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let gears = parse_gears(input)?;
    let first = gears[0] as i128;
    let last = *gears.last().unwrap() as i128;
    let ans = (2025i128 * first) / last;
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let gears = parse_gears(input)?;
    let first = gears[0] as i128;
    let last = *gears.last().unwrap() as i128;
    let target = 10_000_000_000_000i128;
    let ans = (target * last - 1) / first + 1;
    Ok(ans.to_string())
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn mul_div_rational(
    num: &mut i128,
    den: &mut i128,
    mul: i128,
    div: i128,
) -> Result<(), PuzzleError> {
    if mul <= 0 || div <= 0 {
        return Err("invalid input: gear teeth must be positive".into());
    }
    let mut mul = mul;
    let mut div = div;
    let g1 = gcd_i128(mul, *den);
    mul /= g1;
    *den /= g1;
    let g2 = gcd_i128(*num, div);
    *num /= g2;
    div /= g2;
    *num = num
        .checked_mul(mul)
        .ok_or("answer overflow while multiplying")?;
    *den = den
        .checked_mul(div)
        .ok_or("answer overflow while multiplying")?;
    Ok(())
}

fn parse_single_gear(line: &str) -> Result<i128, PuzzleError> {
    if line.contains('|') {
        return Err("invalid input: expected a single gear".into());
    }
    let v = line
        .parse::<i128>()
        .map_err(|_| "invalid input: bad gear teeth count")?;
    if v <= 0 {
        return Err("invalid input: gear teeth must be positive".into());
    }
    Ok(v)
}

fn parse_gear_pair(line: &str) -> Result<(i128, i128), PuzzleError> {
    let mut parts = line.split('|');
    let left = parts
        .next()
        .ok_or("invalid input: missing left gear")?
        .trim()
        .parse::<i128>()
        .map_err(|_| "invalid input: bad left gear")?;
    let right = parts
        .next()
        .ok_or("invalid input: missing right gear")?
        .trim()
        .parse::<i128>()
        .map_err(|_| "invalid input: bad right gear")?;
    if parts.next().is_some() {
        return Err("invalid input: too many gears in a pair".into());
    }
    if left <= 0 || right <= 0 {
        return Err("invalid input: gear teeth must be positive".into());
    }
    Ok((left, right))
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let lines: Vec<&str> = input
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() < 2 {
        return Err("invalid input: need at least two gears".into());
    }
    let first = parse_single_gear(lines[0])?;
    let last = parse_single_gear(lines[lines.len() - 1])?;
    let mut num = 100i128;
    let mut den = 1i128;
    let mut prev_out = first;
    for line in &lines[1..lines.len() - 1] {
        let (left, right) = parse_gear_pair(line)?;
        mul_div_rational(&mut num, &mut den, prev_out, left)?;
        prev_out = right;
    }
    mul_div_rational(&mut num, &mut den, prev_out, last)?;
    Ok((num / den).to_string())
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
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid_msg(&[""], solve, "invalid input");
        test_invalid_msg(&["abc"], solve, "invalid input");
        test_invalid_msg(&["0"], solve, "invalid input");
    }
}
