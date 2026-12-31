//! [ec](https://everybody.codes/story/1/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 1,
        day: 1,
        title: "EniCode",
        solution: ("1444444491", "115576637906400", "619076392144178"),
        example_solutions: vec![("11611972920", "11051340", "3279640")],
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

#[derive(Debug, Clone, Copy)]
struct Note {
    a: u128,
    b: u128,
    c: u128,
    x: u128,
    y: u128,
    z: u128,
    m: u128,
}

fn parse_note(line: &str) -> Result<Note, String> {
    let mut values = [None; 7];
    for token in line.split_whitespace() {
        let (key, value) = token
            .split_once('=')
            .ok_or_else(|| format!("invalid note token: {token}"))?;
        let idx = match key {
            "A" => 0,
            "B" => 1,
            "C" => 2,
            "X" => 3,
            "Y" => 4,
            "Z" => 5,
            "M" => 6,
            _ => return Err(format!("unknown note key: {key}")),
        };
        if values[idx].is_some() {
            return Err(format!("duplicate note key: {key}"));
        }
        let value = value
            .parse::<u128>()
            .map_err(|_| format!("invalid integer for {key}: {value}"))?;
        values[idx] = Some(value);
    }
    let [a, b, c, x, y, z, m] = values;
    Ok(Note {
        a: a.ok_or("missing note key: A")?,
        b: b.ok_or("missing note key: B")?,
        c: c.ok_or("missing note key: C")?,
        x: x.ok_or("missing note key: X")?,
        y: y.ok_or("missing note key: Y")?,
        z: z.ok_or("missing note key: Z")?,
        m: m.ok_or("missing note key: M")?,
    })
}

fn parse_notes(input: PuzzleInput) -> Result<Vec<Note>, String> {
    if input.is_empty() {
        return Err("input must contain at least one note".into());
    }
    input
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            if line.trim().is_empty() {
                return Err(format!("empty note at line {}", idx + 1));
            }
            parse_note(line)
        })
        .collect()
}

fn decimal_digits(mut value: u128) -> u32 {
    let mut digits = 1;
    while value >= 10 {
        value /= 10;
        digits += 1;
    }
    digits
}

fn power10(exp: u32) -> Result<u128, String> {
    10u128
        .checked_pow(exp)
        .ok_or_else(|| "power of ten overflow".to_string())
}

fn eni(n: u128, exp: u128, modulo: u128) -> Result<u128, String> {
    if modulo == 0 {
        return Err("MOD must be positive".into());
    }
    let mut score = 1u128;
    let mut remainders = Vec::new();
    let exp = usize::try_from(exp).map_err(|_| "EXP is too large".to_string())?;
    remainders
        .try_reserve(exp)
        .map_err(|_| "EXP is too large".to_string())?;
    for _ in 0..exp {
        score = score
            .checked_mul(n % modulo)
            .ok_or_else(|| "score multiplication overflow".to_string())?
            % modulo;
        remainders.push(score);
    }
    let mut result = 0u128;
    for &remainder in remainders.iter().rev() {
        let factor = power10(decimal_digits(remainder))?;
        result = result
            .checked_mul(factor)
            .and_then(|v| v.checked_add(remainder))
            .ok_or_else(|| "eni result overflow".to_string())?;
    }
    Ok(result)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut best = 0u128;
    for note in notes {
        let first = eni(note.a, note.x, note.m)?;
        let second = eni(note.b, note.y, note.m)?;
        let third = eni(note.c, note.z, note.m)?;
        let total = first
            .checked_add(second)
            .and_then(|v| v.checked_add(third))
            .ok_or_else(|| "sum overflow".to_string())?;
        best = best.max(total);
    }
    Ok(best.to_string())
}

fn mod_pow(mut base: u128, mut exp: u128, modulo: u128) -> u128 {
    base %= modulo;
    let mut result = 1 % modulo;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % modulo;
        }
        base = (base * base) % modulo;
        exp >>= 1;
    }
    result
}

fn eni_last_five(n: u128, exp: u128, modulo: u128) -> Result<u128, String> {
    if modulo == 0 {
        return Err("MOD must be positive".into());
    }
    if exp == 0 {
        return Ok(0);
    }
    let first_exp = exp.saturating_sub(4).max(1);
    let mut result = 0u128;
    for power in (first_exp..=exp).rev() {
        let remainder = mod_pow(n, power, modulo);
        let factor = power10(decimal_digits(remainder))?;
        result = result
            .checked_mul(factor)
            .and_then(|v| v.checked_add(remainder))
            .ok_or_else(|| "eni result overflow".to_string())?;
    }
    Ok(result)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut best = 0u128;
    for note in notes {
        let first = eni_last_five(note.a, note.x, note.m)?;
        let second = eni_last_five(note.b, note.y, note.m)?;
        let third = eni_last_five(note.c, note.z, note.m)?;
        let total = first
            .checked_add(second)
            .and_then(|v| v.checked_add(third))
            .ok_or_else(|| "sum overflow".to_string())?;
        best = best.max(total);
    }
    Ok(best.to_string())
}

fn eni_sum(n: u128, exp: u128, modulo: u128) -> Result<u128, String> {
    if modulo == 0 {
        return Err("MOD must be positive".into());
    }
    if exp == 0 {
        return Ok(0);
    }
    let m = usize::try_from(modulo).map_err(|_| "MOD is too large".to_string())?;
    let mut seen = Vec::new();
    seen.try_reserve_exact(m)
        .map_err(|_| "MOD is too large".to_string())?;
    seen.resize(m, None);

    let mut sequence = Vec::new();
    let mut score = 1u128 % modulo;
    let n_mod = n % modulo;
    loop {
        if sequence.len() as u128 == exp {
            return Ok(sequence.iter().copied().sum());
        }
        score = (score * n_mod) % modulo;
        if let Some(cycle_start) = seen[score as usize] {
            let cycle_len = sequence.len() - cycle_start;
            let prefix_sum: u128 = sequence[..cycle_start].iter().copied().sum();
            let cycle_sum: u128 = sequence[cycle_start..].iter().copied().sum();
            let remaining = exp - cycle_start as u128;
            let full_cycles = remaining / cycle_len as u128;
            let remainder = (remaining % cycle_len as u128) as usize;
            let tail_sum: u128 = sequence[cycle_start..cycle_start + remainder]
                .iter()
                .copied()
                .sum();
            return Ok(prefix_sum + full_cycles * cycle_sum + tail_sum);
        }
        seen[score as usize] = Some(sequence.len());
        sequence.push(score);
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let notes = parse_notes(input)?;
    let mut best = 0u128;
    for note in notes {
        let first = eni_sum(note.a, note.x, note.m)?;
        let second = eni_sum(note.b, note.y, note.m)?;
        let third = eni_sum(note.c, note.z, note.m)?;
        let total = first
            .checked_add(second)
            .and_then(|v| v.checked_add(third))
            .ok_or_else(|| "sum overflow".to_string())?;
        best = best.max(total);
    }
    Ok(best.to_string())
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
    fn eni_statement_examples() {
        assert_eq!(eni(2, 4, 5).unwrap(), 1342);
        assert_eq!(eni(3, 5, 16).unwrap(), 311193);
        assert_eq!(eni_last_five(2, 7, 5).unwrap(), 34213);
        assert_eq!(eni_last_five(3, 8, 16).unwrap(), 111931);
        assert_eq!(eni_sum(2, 7, 5).unwrap(), 19);
        assert_eq!(eni_sum(3, 8, 16).unwrap(), 48);
    }

    #[test]
    fn part2_example2() {
        let input_s = std::fs::read_to_string("input/1/ec1q01p2ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "1507702060886");
    }

    #[test]
    fn part3_example2() {
        let input_s = std::fs::read_to_string("input/1/ec1q01p3ex2.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "7276515438396");
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input must contain at least one note");
        test_invalid_msg(&[""], solve, "empty note");
        test_invalid_msg(&["A=1 B=2 C=3 X=4 Y=5 Z=6"], solve, "missing note key");
        test_invalid_msg(
            &["A=1 A=2 B=2 C=3 X=4 Y=5 Z=6 M=7"],
            solve,
            "duplicate note key",
        );
        test_invalid_msg(&["A=x B=2 C=3 X=4 Y=5 Z=6 M=7"], solve, "invalid integer");
        test_invalid_msg(
            &["A=1 B=2 C=3 X=4 Y=5 Z=6 M=0"],
            solve,
            "MOD must be positive",
        );
    }
}
