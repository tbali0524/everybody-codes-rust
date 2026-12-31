//! [ec](https://everybody.codes/event/2026/quests/19)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 19,
        title: "The Glasscraft",
        solution: ("3048242", "276833247642", "2046770519064"),
        example_solutions: vec![("144", "180", "18")],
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

type LayerBlocks<'a> = (Vec<&'a [u8]>, Vec<&'a [u8]>);

fn parse_layers<'a>(input: PuzzleInput<'a>) -> Result<LayerBlocks<'a>, String> {
    let mut blocks: Vec<Vec<&[u8]>> = Vec::new();
    let mut current: Vec<&[u8]> = Vec::new();
    for &line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(trimmed.as_bytes());
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    if blocks.len() != 2 {
        return Err(format!("expected 2 layers, found {}", blocks.len()));
    }
    let (first, second) = (&blocks[0], &blocks[1]);
    if first.len() != second.len() {
        return Err("layers have different heights".into());
    }
    let width = first[0].len();
    if width == 0 {
        return Err("empty layer".into());
    }
    for (a, b) in first.iter().zip(second.iter()) {
        if a.len() != width || b.len() != width {
            return Err("layer rows have inconsistent width".into());
        }
        for &c in a.iter().chain(b.iter()) {
            if !matches!(c, b'C' | b'M' | b'Y' | b'K') {
                return Err(format!("invalid colour {}", c as char));
            }
        }
    }
    Ok((blocks.remove(0), blocks.remove(0)))
}

fn mix(a: u8, b: u8) -> u8 {
    if a == b {
        return a;
    }
    if a == b'K' || b == b'K' {
        return b'K';
    }
    match (a, b) {
        (b'C', b'M') | (b'M', b'C') => b'B',
        (b'C', b'Y') | (b'Y', b'C') => b'G',
        (b'M', b'Y') | (b'Y', b'M') => b'R',
        _ => unreachable!(),
    }
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (first, second) = parse_layers(input)?;
    let mut counts = [0u64; 256];
    for (row_a, row_b) in first.iter().zip(second.iter()) {
        for (&a, &b) in row_a.iter().zip(row_b.iter()) {
            counts[mix(a, b) as usize] += 1;
        }
    }
    let mut colours: Vec<u64> = b"CMYKBGR".iter().map(|&c| counts[c as usize]).collect();
    colours.sort_unstable_by(|a, b| b.cmp(a));
    let ans = colours[0] * colours[1] * colours[2];
    Ok(ans.to_string())
}

fn parse_numeric_layers<'a>(input: PuzzleInput<'a>) -> Result<LayerBlocks<'a>, String> {
    let mut blocks: Vec<Vec<&[u8]>> = Vec::new();
    let mut current: Vec<&[u8]> = Vec::new();
    for &line in input {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(trimmed.as_bytes());
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    if blocks.len() != 2 {
        return Err(format!("expected 2 layers, found {}", blocks.len()));
    }
    let (first, second) = (&blocks[0], &blocks[1]);
    if first.len() != second.len() {
        return Err("layers have different heights".into());
    }
    let width = first[0].len();
    if width == 0 {
        return Err("empty layer".into());
    }
    for (a, b) in first.iter().zip(second.iter()) {
        if a.len() != width || b.len() != width {
            return Err("layer rows have inconsistent width".into());
        }
        for &c in a.iter() {
            if !matches!(c, b'C' | b'M' | b'Y' | b'K') {
                return Err(format!("invalid colour {}", c as char));
            }
        }
        for &c in b.iter() {
            if !matches!(c, b'1'..=b'4') {
                return Err(format!("invalid digit {}", c as char));
            }
        }
    }
    Ok((blocks.remove(0), blocks.remove(0)))
}

fn colour_index(c: u8) -> usize {
    match c {
        b'C' => 0,
        b'M' => 1,
        b'Y' => 2,
        b'K' => 3,
        _ => unreachable!(),
    }
}

fn top3_product(counts: &[u64]) -> u64 {
    let mut c: Vec<u64> = counts.to_vec();
    c.sort_unstable_by(|a, b| b.cmp(a));
    c[0] * c[1] * c[2]
}

fn permutations(items: &mut [u8], start: usize, out: &mut Vec<[u8; 4]>) {
    if start == items.len() {
        out.push([items[0], items[1], items[2], items[3]]);
        return;
    }
    for i in start..items.len() {
        items.swap(start, i);
        permutations(items, start + 1, out);
        items.swap(start, i);
    }
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (first, second) = parse_numeric_layers(input)?;
    let mut pair_counts = [[0u64; 4]; 4];
    for (row_a, row_b) in first.iter().zip(second.iter()) {
        for (&a, &b) in row_a.iter().zip(row_b.iter()) {
            pair_counts[colour_index(a)][(b - b'1') as usize] += 1;
        }
    }
    let colours = *b"CMYK";
    let mut perms = Vec::new();
    let mut items = colours;
    permutations(&mut items, 0, &mut perms);
    let mut best = 0u64;
    for perm in perms {
        let mut mixed = [0u64; 256];
        for (ci, &first_colour) in colours.iter().enumerate() {
            for (di, &second_colour) in perm.iter().enumerate() {
                mixed[mix(first_colour, second_colour) as usize] += pair_counts[ci][di];
            }
        }
        let counts: Vec<u64> = b"CMYKBGR".iter().map(|&c| mixed[c as usize]).collect();
        best = best.max(top3_product(&counts));
    }
    Ok(best.to_string())
}

fn parse_single_layer(input: PuzzleInput) -> Result<[u64; 4], String> {
    let mut counts = [0u64; 4];
    let mut width: Option<usize> = None;
    for &line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(w) = width {
            if line.len() != w {
                return Err("inconsistent layer width".into());
            }
        } else {
            width = Some(line.len());
        }
        for c in line.bytes() {
            let idx = match c {
                b'C' => 0,
                b'M' => 1,
                b'Y' => 2,
                b'K' => 3,
                _ => return Err(format!("invalid colour {}", c as char)),
            };
            counts[idx] += 1;
        }
    }
    if width.is_none() {
        return Err("empty layer".into());
    }
    Ok(counts)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let counts = parse_single_layer(input)?;
    let n = [counts[0], counts[1], counts[2]];
    let nk = counts[3];
    // Output colours (excluding K): 0=C, 1=M, 2=Y, 3=B, 4=G, 5=R.
    // Each first-layer colour group can produce the following output colours.
    let allowed: [u8; 3] = [
        (1 << 0) | (1 << 3) | (1 << 4), // first C -> C, B, G
        (1 << 1) | (1 << 3) | (1 << 5), // first M -> M, B, R
        (1 << 2) | (1 << 4) | (1 << 5), // first Y -> Y, G, R
    ];
    let cap = |mask: u8| -> u64 {
        let mut total = 0u64;
        for g in 0..3 {
            if allowed[g] & mask != 0 {
                total += n[g];
            }
        }
        total
    };
    let mut best = 0u64;
    // Case 1: the three most common colours are all non-black colours.
    for a in 0..6usize {
        for b in a + 1..6 {
            for c in b + 1..6 {
                let sa = 1u8 << a;
                let sb = 1u8 << b;
                let sc = 1u8 << c;
                let cap1 = cap(sa) as i64;
                let cap2 = cap(sb) as i64;
                let cap3 = cap(sc) as i64;
                let cap12 = cap(sa | sb) as i64;
                let cap13 = cap(sa | sc) as i64;
                let cap23 = cap(sb | sc) as i64;
                let total = cap(sa | sb | sc) as i64;
                let lo1 = (total - cap23).max(0);
                let hi1 = cap1.min(total);
                for x1 in lo1..=hi1 {
                    let low2 = 0i64.max(total - cap13).max(total - x1 - cap3);
                    let high2 = cap2.min(cap12 - x1).min(total - x1);
                    if low2 > high2 {
                        continue;
                    }
                    let mid = (total - x1) / 2;
                    for x2 in [mid.clamp(low2, high2), (mid + 1).clamp(low2, high2)] {
                        let x3 = total - x1 - x2;
                        if x3 < 0 {
                            continue;
                        }
                        let prod = (x1 as u64) * (x2 as u64) * (x3 as u64);
                        best = best.max(prod);
                    }
                }
            }
        }
    }
    // Case 2: black K is one of the three colours; its count is fixed.
    for a in 0..6usize {
        for b in a + 1..6 {
            let sa = 1u8 << a;
            let sb = 1u8 << b;
            let cap_a = cap(sa) as i64;
            let cap_b = cap(sb) as i64;
            let total = cap(sa | sb) as i64;
            let low = (total - cap_b).max(0);
            let high = cap_a.min(total);
            if low > high {
                continue;
            }
            let mid = total / 2;
            for xa in [mid.clamp(low, high), (mid + 1).clamp(low, high)] {
                let xb = total - xa;
                if xb < 0 {
                    continue;
                }
                best = best.max(nk * (xa as u64) * (xb as u64));
            }
        }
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
    fn example2_part3() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q19p3ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "343");
    }

    #[test]
    fn example3_part3() {
        let input_s = std::fs::read_to_string("input/2026/ec2026q19p3ex3.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part3(&input).unwrap(), "8000");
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
