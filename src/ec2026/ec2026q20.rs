//! [ec](https://everybody.codes/event/2026/quests/20)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 20,
        title: "The Matchmatics",
        solution: ("368", "45415", "47794"),
        example_solutions: vec![("75", "101", "125")],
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

fn digit_segments(c: u8) -> Result<u64, String> {
    match c {
        b'0' => Ok(6),
        b'1' => Ok(2),
        b'2' => Ok(5),
        b'3' => Ok(5),
        b'4' => Ok(4),
        b'5' => Ok(5),
        b'6' => Ok(6),
        b'7' => Ok(3),
        b'8' => Ok(7),
        b'9' => Ok(6),
        _ => Err(format!("invalid digit {}", c as char)),
    }
}

fn segments_for_side(side: &str) -> Result<u64, String> {
    let mut total = 0;
    for c in side.chars() {
        if c == ' ' {
            continue;
        }
        if c.is_ascii_digit() {
            total += digit_segments(c as u8)?;
        } else if c == '+' {
            total += 2;
        } else if c == '-' {
            total += 1;
        } else {
            return Err(format!("invalid character {c:?}"));
        }
    }
    Ok(total)
}

fn parse_side(side: &str) -> Result<i128, String> {
    let expr: String = side.chars().filter(|c| !c.is_whitespace()).collect();
    if expr.is_empty() {
        return Err("empty expression".into());
    }
    let bytes = expr.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == 0 {
        return Err(format!("invalid expression: {expr}"));
    }
    let mut value: i128 = expr[..idx].parse().map_err(|_| "invalid number")?;
    while idx < bytes.len() {
        let op = bytes[idx];
        if op != b'+' && op != b'-' {
            return Err(format!("invalid operator in {expr}"));
        }
        idx += 1;
        let start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        if start == idx {
            return Err(format!("missing number after operator in {expr}"));
        }
        let rhs: i128 = expr[start..idx].parse().map_err(|_| "invalid number")?;
        if op == b'+' {
            value += rhs;
        } else {
            value -= rhs;
        }
    }
    Ok(value)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let mut total = 0u64;
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('=');
        let left = parts.next().ok_or("missing left side")?;
        let right = parts.next().ok_or("missing right side")?;
        if parts.next().is_some() {
            return Err(format!("multiple '=' in equation: {line}").into());
        }
        if parse_side(left)? == parse_side(right)? {
            total += segments_for_side(left)? + 2 + segments_for_side(right)?;
        }
    }
    Ok(total.to_string())
}

fn parse_side_in_base(side: &str, base: u32) -> Result<i128, String> {
    let expr: String = side.chars().filter(|c| !c.is_whitespace()).collect();
    if expr.is_empty() {
        return Err("empty expression".into());
    }
    let parse_number = |s: &str| -> Result<i128, String> {
        if s.is_empty() {
            return Err("missing number".into());
        }
        let mut value: i128 = 0;
        for c in s.chars() {
            let digit = match c {
                '0'..='9' => c as u32 - '0' as u32,
                'A' if base == 11 => 10,
                _ => return Err(format!("invalid digit {c:?} for base {base}")),
            };
            if digit >= base {
                return Err(format!("invalid digit {c:?} for base {base}"));
            }
            value = value
                .checked_mul(base as i128)
                .and_then(|v| v.checked_add(digit as i128))
                .ok_or("number overflow")?;
        }
        Ok(value)
    };
    let bytes = expr.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b'A') {
        idx += 1;
    }
    if idx == 0 {
        return Err(format!("invalid expression: {expr}"));
    }
    let mut value = parse_number(&expr[..idx])?;
    while idx < bytes.len() {
        let op = bytes[idx];
        if op != b'+' && op != b'-' {
            return Err(format!("invalid operator in {expr}"));
        }
        idx += 1;
        let start = idx;
        while idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b'A') {
            idx += 1;
        }
        if start == idx {
            return Err(format!("missing number after operator in {expr}"));
        }
        let rhs = parse_number(&expr[start..idx])?;
        if op == b'+' {
            value += rhs;
        } else {
            value -= rhs;
        }
    }
    Ok(value)
}

fn segments_for_side_base(side: &str, base: u32) -> Result<u64, String> {
    let mut total = 0;
    for c in side.chars() {
        if c == ' ' {
            continue;
        }
        if c.is_ascii_digit() {
            total += digit_segments(c as u8)?;
        } else if c == 'A' && base == 11 {
            total += 6;
        } else if c == '+' {
            total += 2;
        } else if c == '-' {
            total += 1;
        } else {
            return Err(format!("invalid character {c:?}"));
        }
    }
    Ok(total)
}

fn to_base(mut value: u64, base: u64) -> String {
    if value == 0 {
        return "0".into();
    }
    let digits = b"0123456789ABCDEF";
    let mut out = Vec::new();
    while value > 0 {
        out.push(digits[(value % base) as usize]);
        value /= base;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut total = 0u64;
    for &line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('=');
        let left = parts.next().ok_or("missing left side")?;
        let right = parts.next().ok_or("missing right side")?;
        if parts.next().is_some() {
            return Err(format!("multiple '=' in equation: {line}").into());
        }
        if parse_side_in_base(left, 11)? == parse_side_in_base(right, 11)? {
            total += segments_for_side_base(left, 11)? + 2 + segments_for_side_base(right, 11)?;
        }
    }
    Ok(to_base(total, 11))
}

const DIGIT_CHARS: [u8; 11] = *b"0123456789A";
// Seven-segment masks with bits a,b,c,d,e,f,g = 0..6.
const DIGIT_MASKS: [u8; 11] = [
    0b011_1111, // 0: a b c d e f
    0b000_0110, // 1: b c
    0b101_1011, // 2: a b d e g
    0b100_1111, // 3: a b c d g
    0b110_0110, // 4: b c f g
    0b110_1101, // 5: a c d f g
    0b111_1101, // 6: a c d e f g
    0b000_0111, // 7: a b c
    0b111_1111, // 8: all
    0b110_1111, // 9: a b c d f g
    0b111_0111, // A: a b c e f g
];
const DIGIT_SEGMENTS: [u64; 11] = [6, 2, 5, 5, 4, 5, 6, 3, 7, 6, 6];

fn digit_index(c: u8) -> Option<usize> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as usize),
        b'A' => Some(10),
        _ => None,
    }
}

fn eval_tokens(tokens: &[u8], r1: (usize, u8), r2: (usize, u8)) -> Option<bool> {
    let mut left = 0i128;
    let mut right = 0i128;
    let mut sign = 1i128;
    let mut num = 0i128;
    let mut has_digit = false;
    let mut seen_eq = false;
    let mut side = 0u8;
    for (i, &orig) in tokens.iter().enumerate() {
        let ch = if i == r1.0 {
            r1.1
        } else if i == r2.0 {
            r2.1
        } else {
            orig
        };
        if let Some(d) = digit_index(ch) {
            num = num.checked_mul(11)?.checked_add(d as i128)?;
            has_digit = true;
        } else if ch == b'+' || ch == b'-' {
            if !has_digit {
                return None;
            }
            let term = sign * num;
            if side == 0 {
                left += term;
            } else {
                right += term;
            }
            sign = if ch == b'+' { 1 } else { -1 };
            num = 0;
            has_digit = false;
        } else if ch == b'=' {
            if seen_eq || !has_digit {
                return None;
            }
            left += sign * num;
            seen_eq = true;
            side = 1;
            sign = 1;
            num = 0;
            has_digit = false;
        } else {
            return None;
        }
    }
    if !seen_eq || !has_digit {
        return None;
    }
    right += sign * num;
    Some(left == right)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut same_move: Vec<Vec<usize>> = vec![Vec::new(); 11];
    let mut down: Vec<Vec<usize>> = vec![Vec::new(); 11];
    let mut up: Vec<Vec<usize>> = vec![Vec::new(); 11];
    for i in 0..11 {
        let mask = DIGIT_MASKS[i];
        for j in 0..11 {
            if i != j
                && DIGIT_SEGMENTS[i] == DIGIT_SEGMENTS[j]
                && (mask ^ DIGIT_MASKS[j]).count_ones() == 2
            {
                same_move[i].push(j);
            }
        }
        for bit in 0..7 {
            if mask & (1 << bit) != 0 {
                let removed = mask & !(1 << bit);
                if let Some(j) = DIGIT_MASKS.iter().position(|&m| m == removed)
                    && !down[i].contains(&j)
                {
                    down[i].push(j);
                }
            } else {
                let added = mask | (1 << bit);
                if let Some(j) = DIGIT_MASKS.iter().position(|&m| m == added)
                    && !up[i].contains(&j)
                {
                    up[i].push(j);
                }
            }
        }
    }
    const NO_REPLACE: (usize, u8) = (usize::MAX, 0);
    let mut total_segments = 0u64;
    for &raw_line in input {
        let tokens: Vec<u8> = raw_line
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .collect();
        if tokens.is_empty() {
            continue;
        }
        let original = eval_tokens(&tokens, NO_REPLACE, NO_REPLACE)
            .ok_or_else(|| format!("invalid equation: {}", raw_line.trim()))?;
        let mut repairable = original;
        if !repairable {
            'search: for i in 0..tokens.len() {
                let ch = tokens[i];
                if let Some(di) = digit_index(ch) {
                    for &dj in &same_move[di] {
                        if eval_tokens(&tokens, (i, DIGIT_CHARS[dj]), NO_REPLACE) == Some(true) {
                            repairable = true;
                            break 'search;
                        }
                    }
                    for &down_dj in &down[di] {
                        let new_src = DIGIT_CHARS[down_dj];
                        for j in 0..tokens.len() {
                            if j == i {
                                continue;
                            }
                            let dst = tokens[j];
                            if let Some(dj) = digit_index(dst) {
                                for &up_dj in &up[dj] {
                                    if eval_tokens(&tokens, (i, new_src), (j, DIGIT_CHARS[up_dj]))
                                        == Some(true)
                                    {
                                        repairable = true;
                                        break 'search;
                                    }
                                }
                            } else if dst == b'-'
                                && eval_tokens(&tokens, (i, new_src), (j, b'+')) == Some(true)
                            {
                                repairable = true;
                                break 'search;
                            }
                        }
                    }
                } else if ch == b'+' {
                    for j in 0..tokens.len() {
                        if j == i {
                            continue;
                        }
                        let dst = tokens[j];
                        if let Some(dj) = digit_index(dst) {
                            for &up_dj in &up[dj] {
                                if eval_tokens(&tokens, (i, b'-'), (j, DIGIT_CHARS[up_dj]))
                                    == Some(true)
                                {
                                    repairable = true;
                                    break 'search;
                                }
                            }
                        } else if dst == b'-'
                            && eval_tokens(&tokens, (i, b'-'), (j, b'+')) == Some(true)
                        {
                            repairable = true;
                            break 'search;
                        }
                    }
                }
            }
        }
        if repairable {
            for &ch in &tokens {
                if let Some(d) = digit_index(ch) {
                    total_segments += DIGIT_SEGMENTS[d];
                } else if ch == b'+' {
                    total_segments += 2;
                } else if ch == b'-' {
                    total_segments += 1;
                } else if ch == b'=' {
                    total_segments += 2;
                }
            }
        }
    }
    Ok(to_base(total_segments, 11))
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
    fn example2_part3() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q20p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "693");
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid() {
        test_invalid(&["bad"], solve);
    }
}
