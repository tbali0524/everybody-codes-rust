//! [ec](https://everybody.codes/event/2024/quests/17)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 17,
        title: "Galactic Geometry",
        solution: ("140", "1288", "6082356420"),
        example_solutions: vec![("16", "0", "15624")],
        solve_method: SolveMethod::AISolved,
    }
}

pub fn solve(input: PuzzleInput, part: usize) -> PuzzleResult {
    match part {
        1 => solve_part1(input),
        2 => solve_part2(input),
        3 => solve_part3(input),
        _ => Err("invalid part".into()),
    }
}

fn parse_stars(input: PuzzleInput) -> Result<Vec<(i64, i64)>, String> {
    let mut stars = Vec::new();
    let width = input.first().map(|l| l.len()).unwrap_or(0);
    if input.is_empty() || width == 0 {
        return Err("empty input".into());
    }
    for (r, line) in input.iter().enumerate() {
        if line.len() != width {
            return Err(format!("invalid row width at row {r}"));
        }
        for (c, ch) in line.chars().enumerate() {
            match ch {
                '*' => stars.push((r as i64, c as i64)),
                '.' => {}
                _ => return Err(format!("invalid character at row {r}")),
            }
        }
    }
    if stars.is_empty() {
        return Err("no stars".into());
    }
    Ok(stars)
}

fn manhattan_mst_weight(stars: &[(i64, i64)]) -> i64 {
    let n = stars.len();
    let mut used = vec![false; n];
    let mut dist = vec![i64::MAX; n];
    dist[0] = 0;
    let mut total = 0;
    for _ in 0..n {
        let mut u = usize::MAX;
        for i in 0..n {
            if !used[i] && (u == usize::MAX || dist[i] < dist[u]) {
                u = i;
            }
        }
        used[u] = true;
        total += dist[u];
        for v in 0..n {
            if !used[v] {
                let d = (stars[u].0 - stars[v].0).abs() + (stars[u].1 - stars[v].1).abs();
                if d < dist[v] {
                    dist[v] = d;
                }
            }
        }
    }
    total
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let stars = parse_stars(input).map_err(crate::ec::PuzzleError)?;
    let result = stars.len() as i64 + manhattan_mst_weight(&stars);
    Ok(result.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    solve_part1(input)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let stars = parse_stars(input).map_err(crate::ec::PuzzleError)?;
    let n = stars.len();
    let mut visited = vec![false; n];
    let mut sizes = Vec::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        let mut queue = vec![start];
        let mut comp = Vec::new();
        let mut qi = 0;
        while qi < queue.len() {
            let u = queue[qi];
            qi += 1;
            comp.push(stars[u]);
            for v in 0..n {
                if !visited[v] {
                    let d = (stars[u].0 - stars[v].0).abs() + (stars[u].1 - stars[v].1).abs();
                    if d < 6 {
                        visited[v] = true;
                        queue.push(v);
                    }
                }
            }
        }
        let size = comp.len() as i64 + manhattan_mst_weight(&comp);
        sizes.push(size);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    if sizes.len() < 3 {
        return Err("fewer than three brilliant constellations".into());
    }
    let result = sizes[0] * sizes[1] * sizes[2];
    Ok(result.to_string())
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
}
