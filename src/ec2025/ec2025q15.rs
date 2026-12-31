//! [ec](https://everybody.codes/event/2025/quests/15)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 15,
        title: "Definitely Not a Maze",
        solution: ("107", "3463", "570432167"),
        example_solutions: vec![("16", "0", "0")],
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

const DIRS: [(i64, i64); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

type Point = (i64, i64);
type Segment = (Point, Point);

fn parse_instructions(input: PuzzleInput) -> Result<Vec<(char, i64)>, String> {
    if input.is_empty() {
        return Err("empty input".into());
    }
    let line = input[0].trim();
    if line.is_empty() || input.iter().skip(1).any(|l| !l.trim().is_empty()) {
        return Err("invalid input format".into());
    }
    let mut instructions = Vec::new();
    for token in line.split(',') {
        let mut chars = token.chars();
        let turn = chars.next().ok_or("empty instruction")?;
        if turn != 'L' && turn != 'R' {
            return Err("invalid turn".into());
        }
        let steps: i64 = chars
            .as_str()
            .parse()
            .map_err(|_| "invalid segment length".to_string())?;
        if steps <= 0 {
            return Err("segment length must be positive".into());
        }
        instructions.push((turn, steps));
    }
    if instructions.is_empty() {
        return Err("no instructions".into());
    }
    Ok(instructions)
}

fn draw_wall(instructions: &[(char, i64)]) -> (Point, Point, HashSet<Point>) {
    let mut dir = 0usize; // initial direction: north, first turn makes first segment
    let (mut y, mut x) = (0i64, 0i64);
    let start = (0i64, 0i64);
    let mut wall = HashSet::new();
    for &(turn, steps) in instructions {
        dir = (dir + if turn == 'R' { 1 } else { 3 }) % 4;
        let (dy, dx) = DIRS[dir];
        for _ in 0..steps {
            y += dy;
            x += dx;
            wall.insert((y, x));
        }
    }
    let end = (y, x);
    (start, end, wall)
}

fn shortest_path(start: (i64, i64), end: (i64, i64), wall: &HashSet<(i64, i64)>) -> Option<usize> {
    let min_y = wall.iter().map(|&(y, _)| y).chain([start.0, end.0]).min()?;
    let max_y = wall.iter().map(|&(y, _)| y).chain([start.0, end.0]).max()?;
    let min_x = wall.iter().map(|&(_, x)| x).chain([start.1, end.1]).min()?;
    let max_x = wall.iter().map(|&(_, x)| x).chain([start.1, end.1]).max()?;
    let height = (max_y - min_y + 1) as usize;
    let width = (max_x - min_x + 1) as usize;
    let mut blocked = vec![vec![false; width]; height];
    for &(y, x) in wall {
        if (y, x) != end {
            blocked[(y - min_y) as usize][(x - min_x) as usize] = true;
        }
    }
    let mut dist = vec![vec![usize::MAX; width]; height];
    let sy = (start.0 - min_y) as usize;
    let sx = (start.1 - min_x) as usize;
    let ey = (end.0 - min_y) as usize;
    let ex = (end.1 - min_x) as usize;
    if blocked[sy][sx] {
        return None;
    }
    dist[sy][sx] = 0;
    let mut queue = VecDeque::new();
    queue.push_back((sy, sx));
    while let Some((cy, cx)) = queue.pop_front() {
        if (cy, cx) == (ey, ex) {
            return Some(dist[cy][cx]);
        }
        for (dy, dx) in DIRS {
            let ny = cy as i64 + dy;
            let nx = cx as i64 + dx;
            if ny < 0 || nx < 0 || ny as usize >= height || nx as usize >= width {
                continue;
            }
            let (ny, nx) = (ny as usize, nx as usize);
            if blocked[ny][nx] || dist[ny][nx] != usize::MAX {
                continue;
            }
            dist[ny][nx] = dist[cy][cx] + 1;
            queue.push_back((ny, nx));
        }
    }
    None
}

fn solve_shortest_path(input: PuzzleInput) -> PuzzleResult {
    let instructions = parse_instructions(input).map_err(|e| format!("invalid input: {e}"))?;
    let (start, end, wall) = draw_wall(&instructions);
    let dist = shortest_path(start, end, &wall).ok_or("no path to exit")?;
    Ok(dist.to_string())
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    solve_shortest_path(input)
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    solve_shortest_path(input)
}

fn draw_segments(instructions: &[(char, i64)]) -> (Point, Point, Vec<Segment>) {
    let mut dir = 0usize;
    let (mut y, mut x) = (0i64, 0i64);
    let start = (0i64, 0i64);
    let mut segments = Vec::with_capacity(instructions.len());
    for &(turn, steps) in instructions {
        dir = (dir + if turn == 'R' { 1 } else { 3 }) % 4;
        let (dy, dx) = DIRS[dir];
        let ny = y + dy * steps;
        let nx = x + dx * steps;
        segments.push(((y, x), (ny, nx)));
        y = ny;
        x = nx;
    }
    (start, (y, x), segments)
}

fn is_wall_cell(y: i64, x: i64, segments: &[Segment]) -> bool {
    for &((y1, x1), (y2, x2)) in segments {
        if y1 == y2 && y == y1 {
            if x1 < x2 {
                if x > x1 && x <= x2 {
                    return true;
                }
            } else if x >= x2 && x < x1 {
                return true;
            }
        } else if x1 == x2 && x == x1 {
            if y1 < y2 {
                if y > y1 && y <= y2 {
                    return true;
                }
            } else if y >= y2 && y < y1 {
                return true;
            }
        }
    }
    false
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let instructions = parse_instructions(input).map_err(|e| format!("invalid input: {e}"))?;
    let (start, end, segments) = draw_segments(&instructions);
    let mut xs = std::collections::BTreeSet::new();
    let mut ys = std::collections::BTreeSet::new();
    let mut critical: Vec<(i64, i64)> = vec![start, end];
    for &(p1, p2) in &segments {
        critical.push(p1);
        critical.push(p2);
    }
    for &(y, x) in &critical {
        for d in -1..=1 {
            xs.insert(x + d);
            ys.insert(y + d);
        }
    }
    let xs: Vec<i64> = xs.into_iter().collect();
    let ys: Vec<i64> = ys.into_iter().collect();
    let x_index: std::collections::HashMap<i64, usize> =
        xs.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let y_index: std::collections::HashMap<i64, usize> =
        ys.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let width = xs.len();
    let height = ys.len();
    let mut blocked = vec![false; width * height];
    for (yi, &y) in ys.iter().enumerate() {
        for (xi, &x) in xs.iter().enumerate() {
            if (y, x) != end && is_wall_cell(y, x, &segments) {
                blocked[yi * width + xi] = true;
            }
        }
    }
    let sy = y_index[&start.0];
    let sx = x_index[&start.1];
    let ey = y_index[&end.0];
    let ex = x_index[&end.1];
    let start_idx = sy * width + sx;
    let end_idx = ey * width + ex;
    if blocked[start_idx] || blocked[end_idx] {
        return Err("invalid wall endpoints".into());
    }
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut dist = vec![i64::MAX; width * height];
    dist[start_idx] = 0;
    let mut heap: BinaryHeap<(Reverse<i64>, usize)> = BinaryHeap::new();
    heap.push((Reverse(0), start_idx));
    while let Some((Reverse(d), idx)) = heap.pop() {
        if d != dist[idx] {
            continue;
        }
        if idx == end_idx {
            return Ok(d.to_string());
        }
        let yi = idx / width;
        let xi = idx % width;
        for (dy, dx) in DIRS {
            let ny = yi as i64 + dy;
            let nx = xi as i64 + dx;
            if ny < 0 || nx < 0 || ny as usize >= height || nx as usize >= width {
                continue;
            }
            let (ny, nx) = (ny as usize, nx as usize);
            let nidx = ny * width + nx;
            if blocked[nidx] {
                continue;
            }
            let nd = d + (ys[ny] - ys[yi]).abs() + (xs[nx] - xs[xi]).abs();
            if nd < dist[nidx] {
                dist[nidx] = nd;
                heap.push((Reverse(nd), nidx));
            }
        }
    }
    Err("no path to exit".into())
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
        test_invalid(&[""], solve);
        test_invalid(&["X3"], solve);
        test_invalid(&["R0"], solve);
        test_invalid(&["R1,,L2"], solve);
    }
}
