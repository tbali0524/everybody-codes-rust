//! [ec](https://everybody.codes/event/2026/quests/9)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2026,
        day: 9,
        title: "The Sulphurprise",
        solution: ("246", "15491", "848783713004153"),
        example_solutions: vec![("27", "42", "0")],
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

struct Plant {
    _id: u128,
    growth: u128,
    limit: u128,
}

fn parse_plants(input: PuzzleInput) -> Result<Vec<Plant>, crate::ec::PuzzleError> {
    if input.is_empty() {
        return Err("invalid input".into());
    }
    let mut plants = Vec::new();
    for line in input {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut id = None;
        let mut growth = None;
        let mut limit = None;
        for field in line.split(',') {
            let field = field.trim();
            let (key, val) = field.split_once('=').ok_or("invalid plant field")?;
            let val = val
                .trim()
                .parse::<u128>()
                .map_err(|_| "invalid plant value")?;
            match key.trim() {
                "id" => id = Some(val),
                "growth" => growth = Some(val),
                "limit" => limit = Some(val),
                _ => return Err("unknown plant field".into()),
            }
        }
        let id = id.ok_or("missing id")?;
        let growth = growth.ok_or("missing growth")?;
        let limit = limit.ok_or("missing limit")?;
        if growth < 3 || growth % 2 == 0 {
            return Err("growth must be an odd number >= 3".into());
        }
        if limit == 0 {
            return Err("limit must be positive".into());
        }
        plants.push(Plant {
            _id: id,
            growth,
            limit,
        });
    }
    if plants.is_empty() {
        return Err("invalid input".into());
    }
    Ok(plants)
}

fn growth_time(plant: &Plant) -> u128 {
    let growth = usize::try_from(plant.growth).expect("growth fits in usize");
    let half = (growth - 1) / 2;
    let mut branches = vec![0u128; growth];
    branches[1] = 1;
    let mut branching_points = 0u128;
    let mut total = 1u128;
    let mut second = 1u128;
    while total < plant.limit {
        second += 1;
        let mut split = 0u128;
        for len in (1..growth).rev() {
            let count = branches[len];
            if count == 0 {
                continue;
            }
            branches[len] = 0;
            if len + 1 == growth {
                split += count;
            } else {
                branches[len + 1] += count;
            }
        }
        if split > 0 {
            branching_points += split;
            branches[half] += 2 * split;
            branches[1] += split;
        }
        total = branching_points;
        for (len, &count) in branches.iter().enumerate() {
            total += len as u128 * count;
        }
    }
    second
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let plants = parse_plants(input)?;
    let mut sum = 0u128;
    for plant in &plants {
        sum += growth_time(plant);
    }
    Ok(sum.to_string())
}

fn leaf_growth_time(plant: &Plant) -> u128 {
    let growth = usize::try_from(plant.growth).expect("growth fits in usize");
    let half = (growth - 1) / 2;
    let mut branches = vec![0u128; growth];
    branches[1] = 1;
    let mut leaves = 1u128;
    let mut second = 1u128;
    while leaves < plant.limit {
        second += 1;
        let mut split = 0u128;
        for len in (1..growth).rev() {
            let count = branches[len];
            if count == 0 {
                continue;
            }
            branches[len] = 0;
            if len + 1 == growth {
                split += count;
            } else {
                branches[len + 1] += count;
            }
        }
        if split > 0 {
            leaves += split;
            branches[half] += 2 * split;
            branches[1] += split;
        }
    }
    second
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let plants = parse_plants(input)?;
    let mut sum = 0u128;
    for plant in &plants {
        sum += leaf_growth_time(plant);
    }
    Ok(sum.to_string())
}

fn leaf_growth_time_fast(growth: u128, limit: u128) -> u128 {
    if limit <= 1 {
        return 1;
    }
    let target = limit - 1;
    let d1 = growth.div_ceil(2);
    let d2 = growth - 1;
    let mut max_depth = 8usize;
    loop {
        let mut ways = vec![vec![0u128; max_depth + 1]; max_depth + 1];
        ways[0][0] = 1;
        let mut events = Vec::with_capacity((max_depth + 1) * (max_depth + 2) / 2);
        for a in 0..=max_depth {
            for b in 0..=(max_depth - a) {
                if a > 0 || b > 0 {
                    let from_a = if a > 0 {
                        ways[a - 1][b].saturating_mul(2)
                    } else {
                        0
                    };
                    let from_b = if b > 0 { ways[a][b - 1] } else { 0 };
                    ways[a][b] = from_a.saturating_add(from_b).min(target);
                }
                let time = a as u128 * d1 + b as u128 * d2;
                events.push((time, ways[a][b]));
            }
        }
        events.sort_by_key(|&(time, _)| time);
        let mut cumulative = 0u128;
        let mut required_offset = None;
        for (time, count) in events {
            cumulative = cumulative.saturating_add(count);
            if cumulative >= target {
                required_offset = Some(time);
                break;
            }
        }
        let offset = match required_offset {
            Some(offset) => offset,
            None => {
                max_depth *= 2;
                continue;
            }
        };
        let min_unseen_time = (max_depth as u128 + 1) * d1;
        if offset < min_unseen_time {
            return growth + offset;
        }
        max_depth *= 2;
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let plants = parse_plants(input)?;
    let mut sum = 0u128;
    for plant in &plants {
        sum += leaf_growth_time_fast(plant.growth, plant.limit);
    }
    Ok(sum.to_string())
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
        test_invalid_msg(&["id=1, growth=4, limit=10"], solve, "odd");
    }
}
