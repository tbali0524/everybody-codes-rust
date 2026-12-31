//! [ec](https://everybody.codes/event/2026/quests/16)
//!
//! `@todo`: solve

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 16,
        title: "The Sortcery",
        solution: ("57", "24990215", "24774182015015"),
        example_solutions: vec![("3", "1053", "135154"), ("26", "0", "0")],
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

fn parse_shelf(input: PuzzleInput) -> Result<Vec<u8>, crate::ec::PuzzleError> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() != 1 {
        return Err("expected a single shelf line".into());
    }
    let shelf = lines[0].as_bytes();
    if shelf.is_empty() || !shelf.iter().all(|b| b.is_ascii_alphabetic()) {
        return Err("invalid shelf".into());
    }
    Ok(shelf.to_vec())
}

#[derive(Clone, Copy)]
struct Group {
    len: u32,
    color: u8,
}

fn build_groups(section: &[u8], copies: usize) -> Result<Vec<Group>, crate::ec::PuzzleError> {
    let total_len = section
        .len()
        .checked_mul(copies)
        .ok_or("shelf length overflow")?;
    if total_len > u32::MAX as usize {
        return Err("shelf too long".into());
    }
    let mut groups: Vec<Group> = Vec::new();
    for _ in 0..copies {
        for &color in section {
            if let Some(last) = groups.last_mut()
                && last.color == color
            {
                last.len += 1;
                continue;
            }
            groups.push(Group { len: 1, color });
        }
    }
    Ok(groups)
}

#[derive(Clone, Copy)]
struct Segment {
    start: u32,
    end: u32,
    len: u32,
}

fn sort_shelf_groups(mut active: Vec<Group>) -> Result<(usize, u128), crate::ec::PuzzleError> {
    let mut flips = 0usize;
    let mut total_length = 0u128;
    loop {
        let mut group_counts = [0usize; 256];
        for group in &active {
            group_counts[group.color as usize] += 1;
        }
        let mut finished = 0usize;
        while finished < active.len() && group_counts[active[finished].color as usize] == 1 {
            finished += 1;
        }
        if finished > 0 {
            active = active.split_off(finished);
        }
        if active.is_empty() {
            break;
        }
        let color = active[0].color;
        let mut c_positions: Vec<u32> = Vec::new();
        for (i, group) in active.iter().enumerate() {
            if group.color == color {
                c_positions.push(i as u32);
            }
        }
        let k = c_positions.len();
        if k < 2 {
            return Err("internal error: split color count mismatch".into());
        }
        let mut segments: Vec<Segment> = Vec::with_capacity(k - 1);
        let mut markers: Vec<u32> = Vec::with_capacity(k - 1);
        let mut body_total = 0u128;
        for t in 0..k - 1 {
            let start = c_positions[t] + 1;
            let end = c_positions[t + 1];
            let mut seg_len = 0u128;
            for group in &active[start as usize..end as usize] {
                seg_len += group.len as u128;
            }
            let marker_len = active[end as usize].len;
            body_total += seg_len + marker_len as u128;
            if seg_len > u32::MAX as u128 {
                return Err("segment too long".into());
            }
            segments.push(Segment {
                start,
                end,
                len: seg_len as u32,
            });
            markers.push(marker_len);
        }
        let tail_start = (c_positions[k - 1] + 1) as usize;
        let tail_end = active.len();

        // Alternating reversal simulation on the segments between the first
        // and last group of this color.
        let mut seg_l = 0usize;
        let mut seg_r = segments.len();
        let mut mark_l = 0usize;
        let mut mark_r = markers.len();
        let mut order_rev = false;
        let mut orientation = 0u8;
        let mut extracted: Vec<(u32, u8)> = Vec::with_capacity(segments.len());
        while seg_l < seg_r {
            flips += 1;
            total_length += body_total;
            order_rev = !order_rev;
            orientation ^= 1;
            let marker_len = if !order_rev {
                let value = markers[mark_l];
                mark_l += 1;
                value
            } else {
                mark_r -= 1;
                markers[mark_r]
            };
            let seg_idx = if !order_rev {
                seg_r -= 1;
                seg_r
            } else {
                let value = seg_l;
                seg_l += 1;
                value
            };
            let seg = segments[seg_idx];
            body_total -= marker_len as u128 + seg.len as u128;
            extracted.push((seg_idx as u32, orientation));
        }

        let mut new_active: Vec<Group> = Vec::with_capacity(active.len());
        let push_group = |new_active: &mut Vec<Group>,
                          color: u8,
                          len: u32|
         -> Result<(), crate::ec::PuzzleError> {
            if let Some(last) = new_active.last_mut()
                && last.color == color
            {
                last.len = last.len.checked_add(len).ok_or("group length overflow")?;
                return Ok(());
            }
            new_active.push(Group { len, color });
            Ok(())
        };
        for &(seg_idx, ori) in extracted.iter().rev() {
            let seg = segments[seg_idx as usize];
            let range = &active[seg.start as usize..seg.end as usize];
            if ori == 0 {
                for group in range {
                    push_group(&mut new_active, group.color, group.len)?;
                }
            } else {
                for group in range.iter().rev() {
                    push_group(&mut new_active, group.color, group.len)?;
                }
            }
        }
        for group in &active[tail_start..tail_end] {
            push_group(&mut new_active, group.color, group.len)?;
        }
        active = new_active;
    }
    Ok((flips, total_length))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let section = parse_shelf(input)?;
    let groups = build_groups(&section, 1)?;
    Ok(sort_shelf_groups(groups)?.0.to_string())
}

const PART2_COPIES: usize = 10;

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let section = parse_shelf(input)?;
    let groups = build_groups(&section, PART2_COPIES)?;
    Ok(sort_shelf_groups(groups)?.1.to_string())
}

const PART3_COPIES: usize = 100;

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let section = parse_shelf(input)?;
    let groups = build_groups(&section, PART3_COPIES)?;
    Ok(sort_shelf_groups(groups)?.1.to_string())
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
        test_invalid_msg(&[], solve, "expected a single shelf line");
        test_invalid_msg(&["AB1"], solve, "invalid shelf");
    }
}
