//! [ec](https://everybody.codes/story/3/quests/1)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 3,
        day: 1,
        title: "Scales, Bags and a Bit of a Mess",
        solution: ("50143", "88218", "10145735"),
        example_solutions: vec![("9166", "2456", "292320")],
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

fn parse_component(component: &str) -> Result<u32, String> {
    let bytes = component.as_bytes();
    if bytes.len() != 6 || !bytes.iter().all(|b| b.is_ascii_alphabetic()) {
        return Err(format!("invalid colour component: {component}"));
    }
    let mut value = 0u32;
    for &b in bytes {
        value = (value << 1) | u32::from(b.is_ascii_uppercase());
    }
    Ok(value)
}

fn parse_scale_line(line: &str, expected: usize) -> Result<(u64, Vec<u32>), String> {
    let (id_text, colours_text) = line
        .split_once(':')
        .ok_or_else(|| format!("missing ':' in line: {line}"))?;
    let id: u64 = id_text
        .trim()
        .parse()
        .map_err(|_| format!("invalid identifier: {id_text}"))?;
    let components: Vec<&str> = colours_text.split_whitespace().collect();
    if components.len() != expected {
        return Err(format!("expected {expected} components in line: {line}"));
    }
    let values = components
        .iter()
        .map(|c| parse_component(c))
        .collect::<Result<Vec<u32>, String>>()?;
    Ok((id, values))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let mut sum = 0u64;
    let mut any = false;
    for line in input {
        if line.trim().is_empty() {
            continue;
        }
        any = true;
        let (id, values) = parse_scale_line(line, 3)?;
        let (red, green, blue) = (values[0], values[1], values[2]);
        if green > red && green > blue {
            sum = sum.checked_add(id).ok_or("identifier sum overflow")?;
        }
    }
    if !any {
        return Err("empty input".into());
    }
    Ok(sum.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let mut best: Option<(u32, u32, u64)> = None; // (shine, colour_sum, id)
    for line in input {
        if line.trim().is_empty() {
            continue;
        }
        let (id, values) = parse_scale_line(line, 4)?;
        let colour_sum = values[0] + values[1] + values[2];
        let shine = values[3];
        let replace = match best {
            None => true,
            Some((best_shine, best_sum, _)) => {
                shine > best_shine || (shine == best_shine && colour_sum < best_sum)
            }
        };
        if replace {
            best = Some((shine, colour_sum, id));
        }
    }
    let (_, _, id) = best.ok_or("empty input")?;
    Ok(id.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let mut groups = [(0u64, 0u64); 6]; // (count, id sum)
    for line in input {
        if line.trim().is_empty() {
            continue;
        }
        let (id, values) = parse_scale_line(line, 4)?;
        let (red, green, blue, shine) = (values[0], values[1], values[2], values[3]);
        let colour = if red > green && red > blue {
            0
        } else if green > red && green > blue {
            1
        } else if blue > red && blue > green {
            2
        } else {
            continue;
        };
        let finish = if shine <= 30 {
            0
        } else if shine >= 33 {
            1
        } else {
            continue;
        };
        let group = &mut groups[colour * 2 + finish];
        group.0 += 1;
        group.1 = group.1.checked_add(id).ok_or("identifier sum overflow")?;
    }
    let mut best_count = 0u64;
    let mut best_sum = 0u64;
    for &(count, sum) in &groups {
        if count > best_count {
            best_count = count;
            best_sum = sum;
        }
    }
    if best_count == 0 {
        return Err("no scale assigned to a group".into());
    }
    Ok(best_sum.to_string())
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
}
