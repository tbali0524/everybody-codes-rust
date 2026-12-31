//! [ec](https://everybody.codes/event/2024/quests/19)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 19,
        title: "Encrypted Duck",
        solution: ("5483259746499886", "8569379923495661", "2616467161546512"),
        example_solutions: vec![("WIN", "VICTORY", "0")],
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

fn parse(input: PuzzleInput) -> Result<(String, Vec<Vec<u8>>), String> {
    let key = input
        .first()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or("missing key")?;
    if !key.bytes().all(|b| b == b'L' || b == b'R') {
        return Err("invalid key character".into());
    }
    let mut grid = Vec::new();
    let mut started = false;
    for line in input.iter().skip(1) {
        if !started {
            if line.trim().is_empty() {
                continue;
            }
            started = true;
        }
        grid.push(line.as_bytes().to_vec());
    }
    if grid.len() < 3 || grid[0].len() < 3 {
        return Err("grid too small".into());
    }
    let width = grid[0].len();
    for (r, row) in grid.iter().enumerate() {
        if row.len() != width {
            return Err(format!("invalid row width at row {r}"));
        }
    }
    Ok((key, grid))
}

fn rotate_ring<T: Copy>(grid: &mut [Vec<T>], r: usize, c: usize, right: bool) {
    let coords = [
        (r - 1, c - 1),
        (r - 1, c),
        (r - 1, c + 1),
        (r, c + 1),
        (r + 1, c + 1),
        (r + 1, c),
        (r + 1, c - 1),
        (r, c - 1),
    ];
    let vals: Vec<T> = coords.iter().map(|&(rr, cc)| grid[rr][cc]).collect();
    for (i, &(rr, cc)) in coords.iter().enumerate() {
        let src = if right { (i + 7) % 8 } else { (i + 1) % 8 };
        grid[rr][cc] = vals[src];
    }
}

fn decode_grid(input: PuzzleInput, rounds: usize) -> Result<String, String> {
    let (key, mut grid) = parse(input)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let key_bytes = key.as_bytes();
    for _ in 0..rounds {
        let mut op_idx = 0usize;
        for r in 1..rows - 1 {
            for c in 1..cols - 1 {
                let op = key_bytes[op_idx % key_bytes.len()];
                rotate_ring(&mut grid, r, c, op == b'R');
                op_idx += 1;
            }
        }
    }
    let mut found = None;
    for row in &grid {
        let start = row.iter().position(|&b| b == b'>');
        let end = row.iter().position(|&b| b == b'<');
        if let (Some(s), Some(e)) = (start, end)
            && s < e
        {
            let msg = std::str::from_utf8(&row[s + 1..e])
                .map_err(|_| "invalid utf-8 message")?
                .to_owned();
            found = Some(msg);
            break;
        }
    }
    found.ok_or_else(|| "message markers not found".into())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    decode_grid(input, 1).map_err(crate::ec::PuzzleError)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    decode_grid(input, 100).map_err(crate::ec::PuzzleError)
}

fn decode_cycles(input: PuzzleInput, rounds: u64) -> Result<String, String> {
    let (key, grid) = parse(input)?;
    let rows = grid.len();
    let cols = grid[0].len();
    let cells = rows * cols;
    let mut ids: Vec<Vec<usize>> = (0..rows)
        .map(|r| (0..cols).map(|c| r * cols + c).collect())
        .collect();
    let key_bytes = key.as_bytes();
    let mut op_idx = 0usize;
    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            let op = key_bytes[op_idx % key_bytes.len()];
            rotate_ring(&mut ids, r, c, op == b'R');
            op_idx += 1;
        }
    }
    let mut src = vec![0usize; cells];
    let mut old = vec![0u8; cells];
    for r in 0..rows {
        for c in 0..cols {
            let pos = r * cols + c;
            src[pos] = ids[r][c];
            old[pos] = grid[r][c];
        }
    }
    let mut result = vec![0u8; cells];
    let mut visited = vec![false; cells];
    for start in 0..cells {
        if visited[start] {
            continue;
        }
        let mut cycle = Vec::new();
        let mut cur = start;
        while !visited[cur] {
            visited[cur] = true;
            cycle.push(cur);
            cur = src[cur];
        }
        let len = cycle.len();
        let shift = (rounds % len as u64) as usize;
        for i in 0..len {
            result[cycle[i]] = old[cycle[(i + shift) % len]];
        }
    }
    let mut found = None;
    for r in 0..rows {
        let row = &result[r * cols..(r + 1) * cols];
        let start = row.iter().position(|&b| b == b'>');
        let end = row.iter().position(|&b| b == b'<');
        if let (Some(s), Some(e)) = (start, end)
            && s < e
        {
            let msg = std::str::from_utf8(&row[s + 1..e])
                .map_err(|_| "invalid utf-8 message")?
                .to_owned();
            found = Some(msg);
            break;
        }
    }
    found.ok_or_else(|| "message markers not found".into())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    decode_cycles(input, 1_048_576_000).map_err(crate::ec::PuzzleError)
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
    fn cycle_matches_example_100_rounds() {
        let input_s = std::fs::read_to_string("input/2024/ec2024q19p2ex1.txt").unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(decode_cycles(&input, 100).unwrap(), "VICTORY");
    }

    #[test]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
