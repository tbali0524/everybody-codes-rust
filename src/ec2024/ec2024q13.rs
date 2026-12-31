//! [ec](https://everybody.codes/event/2024/quests/13)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2024,
        day: 13,
        title: "Never Gonna Let You Down",
        solution: ("151", "574", "549"),
        example_solutions: vec![("28", "0", "14")],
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

/// A single cell of the chamber.
struct Cell {
    level: u8,
}

type Grid = Vec<Vec<Option<Cell>>>;
type ParsedGrid = (Grid, Vec<(usize, usize)>, (usize, usize));

fn parse_grid(input: &PuzzleInput) -> Result<ParsedGrid, String> {
    let lines = *input;
    if lines.is_empty() || lines[0].is_empty() {
        return Err("empty input".to_owned());
    }
    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    if width == 0 {
        return Err("empty input".to_owned());
    }
    let height = lines.len();
    let mut cells: Grid = Vec::with_capacity(height);
    let mut starts = Vec::new();
    let mut end = None;
    for (r, line) in lines.iter().enumerate() {
        let mut row = Vec::with_capacity(width);
        for c in 0..width {
            let ch = line.as_bytes().get(c).copied().unwrap_or(b' ');
            let cell = match ch {
                b'#' | b' ' => None,
                b'S' => {
                    starts.push((r, c));
                    Some(Cell { level: 0 })
                }
                b'E' => {
                    if end.is_some() {
                        return Err("multiple end cells".to_owned());
                    }
                    end = Some((r, c));
                    Some(Cell { level: 0 })
                }
                b'0'..=b'9' => Some(Cell { level: ch - b'0' }),
                other => {
                    return Err(format!("invalid character '{}'", other as char));
                }
            };
            row.push(cell);
        }
        cells.push(row);
    }
    if starts.is_empty() {
        return Err("no start cell".to_owned());
    }
    let end = end.ok_or_else(|| "no end cell".to_owned())?;
    Ok((cells, starts, end))
}

/// Cyclic distance between two levels on a 10-level cylinder.
fn level_distance(a: u8, b: u8) -> u32 {
    let d = a.abs_diff(b);
    d.min(10 - d) as u32
}

fn dijkstra(
    cells: &[Vec<Option<Cell>>],
    starts: &[(usize, usize)],
    end: (usize, usize),
) -> Result<u32, String> {
    let height = cells.len();
    let width = cells[0].len();
    const INF: u32 = u32::MAX;
    let mut dist = vec![vec![INF; width]; height];
    let mut heap: BinaryHeap<Reverse<(u32, usize, usize)>> = BinaryHeap::new();
    for &(sr, sc) in starts {
        if dist[sr][sc] > 0 {
            dist[sr][sc] = 0;
            heap.push(Reverse((0, sr, sc)));
        }
    }

    while let Some(Reverse((d, r, c))) = heap.pop() {
        if d != dist[r][c] {
            continue;
        }
        if (r, c) == end {
            return Ok(d);
        }
        let current_level = cells[r][c].as_ref().unwrap().level;
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            if nr >= height || nc >= width {
                continue;
            }
            let Some(next) = cells[nr][nc].as_ref() else {
                continue;
            };
            let step = level_distance(current_level, next.level) + 1;
            let nd = d + step;
            if nd < dist[nr][nc] {
                dist[nr][nc] = nd;
                heap.push(Reverse((nd, nr, nc)));
            }
        }
    }
    Err("no path from start to end".to_owned())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (cells, starts, end) = parse_grid(&input)?;
    let answer = dijkstra(&cells, &starts, end)?;
    Ok(answer.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (cells, starts, end) = parse_grid(&input)?;
    let answer = dijkstra(&cells, &starts, end)?;
    Ok(answer.to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (cells, starts, end) = parse_grid(&input)?;
    let answer = dijkstra(&cells, &starts, end)?;
    Ok(answer.to_string())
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
