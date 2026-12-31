//! [ec](https://everybody.codes/event/2025/quests/5)

use crate::ec::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 5,
        title: "Fishbone Order",
        solution: ("4254727547", "8774940906179", "32352229"),
        example_solutions: vec![("581078", "77053", "260"), ("0", "0", "4")],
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

fn parse_sword_line(line: &str) -> Result<(i64, Vec<i64>), PuzzleError> {
    let line = line.trim();
    if line.is_empty() {
        return Err("invalid input: empty line".into());
    }
    let (id_part, nums_part) = line
        .split_once(':')
        .ok_or("invalid input: missing ':' separator")?;
    let id = id_part
        .trim()
        .parse::<i64>()
        .map_err(|_| "invalid input: bad sword identifier")?;
    if id < 0 {
        return Err("invalid input: negative sword identifier".into());
    }
    if nums_part.trim().is_empty() {
        return Err("invalid input: missing quality numbers".into());
    }
    let mut nums = Vec::new();
    for raw in nums_part.split(',') {
        let s = raw.trim();
        if s.is_empty() {
            return Err("invalid input: empty quality number".into());
        }
        let v = s
            .parse::<i64>()
            .map_err(|_| "invalid input: bad quality number")?;
        if v < 0 {
            return Err("invalid input: negative quality number".into());
        }
        nums.push(v);
    }
    Ok((id, nums))
}

fn parse_sword(input: PuzzleInput) -> Result<(i64, Vec<i64>), PuzzleError> {
    if input.len() != 1 {
        return Err("invalid input: expected a single line".into());
    }
    parse_sword_line(input[0])
}

fn quality_string(nums: &[i64]) -> Result<String, PuzzleError> {
    if nums.is_empty() {
        return Err("invalid input: no quality numbers".into());
    }
    let spine = build_spine(nums)?;
    Ok(spine.iter().map(|v| v.to_string()).collect())
}

fn normalize_decimal(s: &str) -> &str {
    let t = s.trim_start_matches('0');
    if t.is_empty() { "0" } else { t }
}

fn cmp_decimal(a: &str, b: &str) -> std::cmp::Ordering {
    let a = normalize_decimal(a);
    let b = normalize_decimal(b);
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn sub_decimal(a: &str, b: &str) -> Result<String, PuzzleError> {
    if cmp_decimal(a, b) == std::cmp::Ordering::Less {
        return Err("internal error: negative difference".into());
    }
    let a: Vec<u8> = normalize_decimal(a).bytes().map(|c| c - b'0').collect();
    let b: Vec<u8> = normalize_decimal(b).bytes().map(|c| c - b'0').collect();
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i16;
    let mut ai = a.len();
    let mut bi = b.len();
    while ai > 0 {
        ai -= 1;
        let da = a[ai] as i16;
        let db = if bi > 0 {
            bi -= 1;
            b[bi] as i16
        } else {
            0
        };
        let mut d = da - db - borrow;
        if d < 0 {
            d += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(b'0' + d as u8);
    }
    if borrow != 0 {
        return Err("internal error: subtraction borrow".into());
    }
    result.reverse();
    let s = String::from_utf8(result).map_err(|_| "internal error: utf8")?;
    Ok(normalize_decimal(&s).to_string())
}

struct SpineSegment {
    value: i64,
    left: Option<i64>,
    right: Option<i64>,
}

fn build_fishbone(nums: &[i64]) -> Result<Vec<SpineSegment>, PuzzleError> {
    let mut spine: Vec<SpineSegment> = Vec::new();
    for &x in nums {
        let mut placed = false;
        for seg in spine.iter_mut() {
            if x < seg.value && seg.left.is_none() {
                seg.left = Some(x);
                placed = true;
                break;
            }
            if x > seg.value && seg.right.is_none() {
                seg.right = Some(x);
                placed = true;
                break;
            }
        }
        if !placed {
            spine.push(SpineSegment {
                value: x,
                left: None,
                right: None,
            });
        }
    }
    Ok(spine)
}

fn build_spine(nums: &[i64]) -> Result<Vec<i64>, PuzzleError> {
    Ok(build_fishbone(nums)?.into_iter().map(|s| s.value).collect())
}

fn fishbone_levels(spine: &[SpineSegment]) -> Vec<String> {
    spine
        .iter()
        .map(|seg| {
            let mut s = String::new();
            if let Some(l) = seg.left {
                s.push_str(&l.to_string());
            }
            s.push_str(&seg.value.to_string());
            if let Some(r) = seg.right {
                s.push_str(&r.to_string());
            }
            s
        })
        .collect()
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (_id, nums) = parse_sword(input)?;
    quality_string(&nums)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut best: Option<String> = None;
    let mut worst: Option<String> = None;
    let mut count = 0usize;
    for line in input {
        if line.trim().is_empty() {
            continue;
        }
        let (_id, nums) = parse_sword_line(line)?;
        let q = quality_string(&nums)?;
        count += 1;
        if best
            .as_ref()
            .is_none_or(|b| cmp_decimal(&q, b) == std::cmp::Ordering::Greater)
        {
            best = Some(q.clone());
        }
        if worst
            .as_ref()
            .is_none_or(|w| cmp_decimal(&q, w) == std::cmp::Ordering::Less)
        {
            worst = Some(q);
        }
    }
    if count == 0 {
        return Err("invalid input: no swords".into());
    }
    let best = best.ok_or("missing best sword")?;
    let worst = worst.ok_or("missing worst sword")?;
    sub_decimal(&best, &worst)
}

struct Sword {
    id: i64,
    quality: String,
    levels: Vec<String>,
}

fn compare_swords(a: &Sword, b: &Sword) -> std::cmp::Ordering {
    // Sort best first.
    let q = cmp_decimal(&b.quality, &a.quality);
    if q != std::cmp::Ordering::Equal {
        return q;
    }
    let max_len = a.levels.len().max(b.levels.len());
    for i in 0..max_len {
        let la = a.levels.get(i).map_or("", String::as_str);
        let lb = b.levels.get(i).map_or("", String::as_str);
        let c = cmp_decimal(lb, la);
        if c != std::cmp::Ordering::Equal {
            return c;
        }
    }
    b.id.cmp(&a.id)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut swords = Vec::new();
    for line in input {
        if line.trim().is_empty() {
            continue;
        }
        let (id, nums) = parse_sword_line(line)?;
        if nums.is_empty() {
            return Err("invalid input: no quality numbers".into());
        }
        let spine = build_fishbone(&nums)?;
        let quality: String = spine.iter().map(|s| s.value.to_string()).collect();
        let levels = fishbone_levels(&spine);
        swords.push(Sword {
            id,
            quality,
            levels,
        });
    }
    if swords.is_empty() {
        return Err("invalid input: no swords".into());
    }
    swords.sort_by(compare_swords);
    let mut checksum = 0i128;
    for (idx, sword) in swords.iter().enumerate() {
        checksum += (idx as i128 + 1) * (sword.id as i128);
    }
    Ok(checksum.to_string())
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
        test_invalid_msg(&["1:"], solve, "invalid input");
    }
}
