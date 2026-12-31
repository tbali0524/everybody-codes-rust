//! [ec](https://everybody.codes/event/2025/quests/2)

use crate::ec::{PuzzleError, PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 2,
        title: "From Complex to Clarity",
        solution: ("[187108,972400]", "1313", "129676"),
        example_solutions: vec![("[357,862]", "4076", "406954")],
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

fn parse_complex(input: PuzzleInput) -> Result<(i128, i128), PuzzleError> {
    if input.len() != 1 {
        return Err("invalid input: expected a single line".into());
    }
    let line = input[0].trim();
    let inner = line
        .strip_prefix("A=[")
        .and_then(|s| s.strip_suffix(']'))
        .ok_or("invalid input: expected A=[X,Y]")?;
    let mut parts = inner.split(',');
    let x = parts
        .next()
        .ok_or("invalid input: missing X")?
        .trim()
        .parse::<i128>()
        .map_err(|_| "invalid input: bad X")?;
    let y = parts
        .next()
        .ok_or("invalid input: missing Y")?
        .trim()
        .parse::<i128>()
        .map_err(|_| "invalid input: bad Y")?;
    if parts.next().is_some() {
        return Err("invalid input: too many components".into());
    }
    Ok((x, y))
}

fn complex_mul(a: (i128, i128), b: (i128, i128)) -> (i128, i128) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn complex_div(a: (i128, i128), b: (i128, i128)) -> Result<(i128, i128), PuzzleError> {
    if b.0 == 0 || b.1 == 0 {
        return Err("division by zero".into());
    }
    Ok((a.0 / b.0, a.1 / b.1))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let a = parse_complex(input)?;
    let mut r = (0i128, 0i128);
    for _ in 0..3 {
        r = complex_mul(r, r);
        r = complex_div(r, (10, 10))?;
        r = (r.0 + a.0, r.1 + a.1);
    }
    Ok(format!("[{},{}]", r.0, r.1))
}

fn count_engraved(a: (i128, i128), steps: i64) -> usize {
    let (ax, ay) = (a.0 as i64, a.1 as i64);
    let limit = 1_000_000i64;
    let mut count = 0usize;
    let points = 1000 / steps + 1;
    for i in 0..points {
        for j in 0..points {
            let px = ax + i * steps;
            let py = ay + j * steps;
            let mut rx = 0i64;
            let mut ry = 0i64;
            let mut ok = true;
            for _ in 0..100 {
                let nx = rx * rx - ry * ry;
                let ny = rx * ry + ry * rx;
                rx = nx / 100_000 + px;
                ry = ny / 100_000 + py;
                if rx.abs() > limit || ry.abs() > limit {
                    ok = false;
                    break;
                }
            }
            if ok {
                count += 1;
            }
        }
    }
    count
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let a = parse_complex(input)?;
    Ok(count_engraved(a, 10).to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let a = parse_complex(input)?;
    Ok(count_engraved(a, 1).to_string())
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
    fn invalid() {
        test_invalid_msg(&["A=[1,2,3]"], solve, "invalid input");
        test_invalid_msg(&["B=[1,2]"], solve, "invalid input");
    }
}
