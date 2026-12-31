//! [ec](https://everybody.codes/event/2025/quests/8)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 8,
        title: "The Art of Connection",
        solution: ("53", "2923729", "2794"),
        example_solutions: vec![("4", "21", "7")],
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

fn parse_sequence(line: &str) -> Result<Vec<usize>, String> {
    let mut seq = Vec::new();
    for tok in line.split(',') {
        let tok = tok.trim();
        let n: usize = tok.parse().map_err(|_| "invalid nail number")?;
        if n == 0 {
            return Err("invalid nail number".into());
        }
        seq.push(n);
    }
    if seq.len() < 2 {
        return Err("sequence too short".into());
    }
    Ok(seq)
}

fn parse_input(input: &[&str], default_nails: usize) -> Result<(usize, Vec<usize>), String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() || lines.len() > 2 {
        return Err("invalid input".into());
    }
    let seq = parse_sequence(lines[0])?;
    let nails = if lines.len() == 2 {
        lines[1]
            .parse::<usize>()
            .map_err(|_| "invalid nail count")?
    } else {
        default_nails
    };
    if nails == 0 || nails % 2 != 0 {
        return Err("nails must be a positive even number".into());
    }
    if seq.iter().any(|&n| n > nails) {
        return Err("nail number out of range".into());
    }
    Ok((nails, seq))
}

fn count_center_crossings(nails: usize, seq: &[usize]) -> usize {
    let half = nails / 2;
    seq.windows(2)
        .filter(|w| w[0].abs_diff(w[1]) == half)
        .count()
}

fn chords_cross(nails: usize, a: usize, b: usize, c: usize, d: usize) -> bool {
    if a == c || a == d || b == c || b == d {
        return false;
    }
    let dist = |x: usize, from: usize| (x + nails - from) % nails;
    let ab = dist(b, a);
    let between = |x: usize| dist(x, a) < ab;
    between(c) != between(d)
}

fn count_knots(nails: usize, seq: &[usize]) -> usize {
    let mut knots = 0usize;
    for i in 1..seq.len() {
        let (a, b) = (seq[i - 1], seq[i]);
        for j in 1..i {
            let (c, d) = (seq[j - 1], seq[j]);
            if chords_cross(nails, a, b, c, d) {
                knots += 1;
            }
        }
    }
    knots
}

fn best_cut(nails: usize, seq: &[usize]) -> Result<usize, String> {
    let mut weights = vec![vec![0u64; nails]; nails];
    let mut degree = vec![0u64; nails];
    for pair in seq.windows(2) {
        let u = pair[0] - 1;
        let v = pair[1] - 1;
        if u != v {
            weights[u][v] += 1;
            weights[v][u] += 1;
            degree[u] += 1;
            degree[v] += 1;
        }
    }
    let mut row_prefix = vec![vec![0u64; nails + 1]; nails];
    for u in 0..nails {
        for v in 0..nails {
            row_prefix[u][v + 1] = row_prefix[u][v] + weights[u][v];
        }
    }
    let mut best = 0usize;
    for a in 0..nails {
        let mut inside_edges = 0u64;
        let mut degree_sum = 0u64;
        for b in (a + 1)..nails {
            let incident_a = row_prefix[a][b] - row_prefix[a][a + 1];
            let incident_b = row_prefix[b][b] - row_prefix[b][a + 1];
            let crossing_total = degree_sum - 2 * inside_edges;
            let proper_crossings = crossing_total - incident_a - incident_b;
            let total = proper_crossings + weights[a][b];
            best = best.max(total as usize);
            inside_edges += incident_b;
            degree_sum += degree[b];
        }
    }
    Ok(best)
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let (nails, seq) = parse_input(input, 32)?;
    Ok(count_center_crossings(nails, &seq).to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (nails, seq) = parse_input(input, 256)?;
    Ok(count_knots(nails, &seq).to_string())
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (nails, seq) = parse_input(input, 256)?;
    Ok(best_cut(nails, &seq)?.to_string())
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
        test_invalid(&["1,2,3", "7"], solve);
        test_invalid(&["1,0,3"], solve);
    }
}
