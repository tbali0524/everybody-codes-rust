//! [ec](https://everybody.codes/story/1/quests/3)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 1,
        day: 3,
        title: "The Conical Snail Clock",
        solution: ("3443", "1043621", "95671800560"),
        example_solutions: vec![("1310", "14", "0")],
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

fn parse_snails(input: PuzzleInput) -> Result<Vec<(i64, i64)>, String> {
    if input.is_empty() {
        return Err("input must contain at least one snail".into());
    }
    input
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            if line.trim().is_empty() {
                return Err(format!("empty line at line {}", idx + 1));
            }
            let mut x = None;
            let mut y = None;
            for token in line.split_whitespace() {
                let (k, v) = token
                    .split_once('=')
                    .ok_or_else(|| format!("invalid token at line {}", idx + 1))?;
                let val = v
                    .parse::<i64>()
                    .map_err(|_| format!("invalid number at line {}", idx + 1))?;
                match k {
                    "x" => x = Some(val),
                    "y" => y = Some(val),
                    _ => return Err(format!("unknown key at line {}", idx + 1)),
                }
            }
            let x = x.ok_or_else(|| format!("missing x at line {}", idx + 1))?;
            let y = y.ok_or_else(|| format!("missing y at line {}", idx + 1))?;
            if x < 1 || y < 1 {
                return Err(format!("coordinates must be positive at line {}", idx + 1));
            }
            Ok((x, y))
        })
        .collect()
}

fn move_snail(x: i64, y: i64, days: i64) -> (i64, i64) {
    let size = x + y - 1;
    let new_x = (x - 1 + days) % size + 1;
    let new_y = size - new_x + 1;
    (new_x, new_y)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let snails = parse_snails(input)?;
    let mut sum = 0i64;
    for (x, y) in snails {
        let (nx, ny) = move_snail(x, y, 100);
        sum += nx + 100 * ny;
    }
    Ok(sum.to_string())
}

fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x, y) = egcd(b, a % b);
        (g, y, x - (a / b) * y)
    }
}

fn mod_inv(a: i128, m: i128) -> i128 {
    let (_, x, _) = egcd(a, m);
    x.rem_euclid(m)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let snails = parse_snails(input)?;
    let mut a: i128 = 0;
    let mut m: i128 = 1;
    for (x, y) in snails {
        let s = (x + y - 1) as i128;
        let r = (y - 1) as i128;
        let g = egcd(m, s).0;
        let diff = r - a;
        if diff % g != 0 {
            return Err("no alignment exists".into());
        }
        let m1 = m / g;
        let s1 = s / g;
        let k = if s1 == 1 {
            0
        } else {
            (diff / g).rem_euclid(s1) * mod_inv(m1.rem_euclid(s1), s1) % s1
        };
        a += m * k;
        m *= s1;
        a = a.rem_euclid(m);
    }
    Ok(a.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    solve_part2(input)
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
    fn movement_examples() {
        assert_eq!(move_snail(1, 3, 1), (2, 2));
        assert_eq!(move_snail(1, 3, 2), (3, 1));
        assert_eq!(move_snail(1, 3, 3), (1, 3));
        assert_eq!(move_snail(1, 2, 100), (1, 2));
    }

    #[test]
    fn part2_example2() {
        let input_s = std::fs::read_to_string("input/1/ec1q03p2ex2.txt").unwrap();
        let input = input_s
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(solve_part2(&input).unwrap(), "13659");
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "input must contain at least one snail");
        test_invalid_msg(&["x=1"], solve, "missing y");
        test_invalid_msg(&["x=1 z=2"], solve, "unknown key");
        test_invalid_msg(&["x=0 y=1"], solve, "positive");
    }
}
