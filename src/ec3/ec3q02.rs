//! [ec](https://everybody.codes/story/3/quests/2)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};
use std::collections::{HashSet, VecDeque};

const DIRS: [(i64, i64); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const DIRS_X3: [(i64, i64); 12] = [
    (-1, 0),
    (-1, 0),
    (-1, 0),
    (0, 1),
    (0, 1),
    (0, 1),
    (1, 0),
    (1, 0),
    (1, 0),
    (0, -1),
    (0, -1),
    (0, -1),
];

struct Grid {
    source: (i64, i64),
    bones: HashSet<(i64, i64)>,
}

fn parse_grid(input: PuzzleInput) -> Result<Grid, String> {
    if input.is_empty() {
        return Err("empty input".into());
    }
    let width = input[0].len();
    if width == 0 || input.iter().any(|row| row.len() != width) {
        return Err("grid rows must be non-empty and equal length".into());
    }
    let mut source = None;
    let mut bones = HashSet::new();
    for (r, row) in input.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            match ch {
                b'@' => {
                    if source.replace((r as i64, c as i64)).is_some() {
                        return Err("multiple sound sources".into());
                    }
                }
                b'#' => {
                    bones.insert((r as i64, c as i64));
                }
                b'.' => {}
                _ => return Err("invalid grid character".into()),
            }
        }
    }
    let source = source.ok_or("missing sound source")?;
    if bones.is_empty() {
        return Err("missing vocal bone".into());
    }
    Ok(Grid { source, bones })
}

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 3,
        day: 2,
        title: "How Quack Echoes Back",
        solution: ("211", "3592", "2924"),
        example_solutions: vec![("12", "47", "87"), ("0", "0", "239"), ("0", "0", "1539")],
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

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let mut pos = grid.source;
    let mut dir = 0usize;
    let mut visited = HashSet::new();
    visited.insert(pos);
    let mut steps: u64 = 0;
    loop {
        let (dr, dc) = DIRS[dir];
        let next = (pos.0 + dr, pos.1 + dc);
        if visited.contains(&next) {
            dir = (dir + 1) % 4;
            continue;
        }
        pos = next;
        visited.insert(pos);
        steps += 1;
        if grid.bones.contains(&pos) {
            return Ok(steps.to_string());
        }
        dir = (dir + 1) % 4;
    }
}

fn is_wall(p: (i64, i64), stream: &HashSet<(i64, i64)>, bones: &HashSet<(i64, i64)>) -> bool {
    stream.contains(&p) || bones.contains(&p)
}

/// Fill all empty cells in finite regions not reachable from outside the
/// current stream's bounding box, then report whether every bone is
/// surrounded (has no route to the outside through non-stream cells).
fn fill_and_check_all_bones(
    stream: &mut HashSet<(i64, i64)>,
    bones: &HashSet<(i64, i64)>,
    bounds: &mut (i64, i64, i64, i64),
) -> bool {
    let (mut rmin, mut rmax, mut cmin, mut cmax) = *bounds;
    // Pad the stream bounding box so that its border is guaranteed to be open.
    rmin -= 1;
    rmax += 1;
    cmin -= 1;
    cmax += 1;
    let h = (rmax - rmin + 1) as usize;
    let w = (cmax - cmin + 1) as usize;
    let idx = |r: i64, c: i64| -> usize { ((r - rmin) as usize) * w + ((c - cmin) as usize) };
    let mut outside = vec![false; h * w];
    let mut q = VecDeque::new();
    let push_outside = |r: i64, c: i64, outside: &mut Vec<bool>, q: &mut VecDeque<(i64, i64)>| {
        let i = idx(r, c);
        if !outside[i] && !is_wall((r, c), stream, bones) {
            outside[i] = true;
            q.push_back((r, c));
        }
    };
    for c in cmin..=cmax {
        push_outside(rmin, c, &mut outside, &mut q);
        push_outside(rmax, c, &mut outside, &mut q);
    }
    for r in rmin..=rmax {
        push_outside(r, cmin, &mut outside, &mut q);
        push_outside(r, cmax, &mut outside, &mut q);
    }
    while let Some((r, c)) = q.pop_front() {
        for (dr, dc) in DIRS {
            let nr = r + dr;
            let nc = c + dc;
            if nr < rmin || nr > rmax || nc < cmin || nc > cmax {
                continue;
            }
            let i = idx(nr, nc);
            if !outside[i] && !is_wall((nr, nc), stream, bones) {
                outside[i] = true;
                q.push_back((nr, nc));
            }
        }
    }
    // Any non-wall cell not reachable from outside is instantly filled.
    for r in rmin..=rmax {
        for c in cmin..=cmax {
            if !outside[idx(r, c)] && !is_wall((r, c), stream, bones) {
                stream.insert((r, c));
            }
        }
    }
    // Every bone must be unable to reach the open outside through non-stream
    // cells. Bones themselves are obstacles, so only empty outside neighbours
    // (or cells beyond the padded box) count as an escape route.
    for &(br, bc) in bones {
        for (dr, dc) in DIRS {
            let nr = br + dr;
            let nc = bc + dc;
            if nr < rmin || nr > rmax || nc < cmin || nc > cmax {
                return false;
            }
            if !is_wall((nr, nc), stream, bones) && outside[idx(nr, nc)] {
                return false;
            }
        }
    }
    true
}

fn simulate(input: PuzzleInput, pattern: &[(i64, i64)]) -> PuzzleResult {
    let grid = parse_grid(input)?;
    let mut stream = HashSet::new();
    stream.insert(grid.source);
    let mut pos = grid.source;
    let mut dir = 0usize;
    let mut steps: u64 = 0;
    // The bounding box must cover every obstacle (the bones) as well as the
    // stream, so that enclosed regions anywhere in the template are found
    // immediately, even ones not yet reached by the stream.
    let mut bounds = (grid.source.0, grid.source.0, grid.source.1, grid.source.1);
    for &(r, c) in &grid.bones {
        bounds.0 = bounds.0.min(r);
        bounds.1 = bounds.1.max(r);
        bounds.2 = bounds.2.min(c);
        bounds.3 = bounds.3.max(c);
    }
    loop {
        let mut moved = false;
        for _ in 0..pattern.len() {
            let (dr, dc) = pattern[dir];
            let next = (pos.0 + dr, pos.1 + dc);
            if is_wall(next, &stream, &grid.bones) {
                dir = (dir + 1) % pattern.len();
                continue;
            }
            pos = next;
            stream.insert(pos);
            steps += 1;
            bounds.0 = bounds.0.min(pos.0);
            bounds.1 = bounds.1.max(pos.0);
            bounds.2 = bounds.2.min(pos.1);
            bounds.3 = bounds.3.max(pos.1);
            dir = (dir + 1) % pattern.len();
            moved = true;
            break;
        }
        if !moved {
            Err("air stream got stuck before surrounding all bones")?;
        }
        if fill_and_check_all_bones(&mut stream, &grid.bones, &mut bounds) {
            return Ok(steps.to_string());
        }
    }
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    simulate(input, &DIRS)
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    simulate(input, &DIRS_X3)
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
    fn example3() {
        test_case(metadata, solve, 3);
    }

    #[test]
    fn invalid_input() {
        test_invalid(&["@#x"], solve);
        test_invalid(&["..", "."], solve);
        test_invalid(&[], solve);
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
