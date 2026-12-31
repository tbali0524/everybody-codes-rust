//! [ec](https://everybody.codes/event/2025/quests/9)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2025,
        day: 9,
        title: "Encoded in the Scales",
        solution: ("6396", "322104", "38953"),
        example_solutions: vec![("414", "1245", "12")],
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

fn parse_scales(input: &[&str]) -> Result<Vec<String>, String> {
    let lines: Vec<&str> = input
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() < 3 {
        return Err("invalid input".into());
    }
    let mut scales = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let (label, dna) = line.split_once(':').ok_or("invalid scale")?;
        if label.trim().parse::<usize>().map_err(|_| "invalid label")? != i + 1 {
            return Err("invalid scale label".into());
        }
        let dna = dna.trim();
        if dna.is_empty() || !dna.chars().all(|c| matches!(c, 'A' | 'T' | 'C' | 'G')) {
            return Err("invalid DNA".into());
        }
        scales.push(dna.to_string());
    }
    let len = scales[0].len();
    if scales.iter().any(|s| s.len() != len) {
        return Err("DNA lengths differ".into());
    }
    Ok(scales)
}

fn inheritance_valid(child: &[u8], p0: &[u8], p1: &[u8]) -> bool {
    child
        .iter()
        .zip(p0.iter().zip(p1.iter()))
        .all(|(&c, (&a, &b))| c == a || c == b)
}

fn matching_symbols(child: &[u8], parent: &[u8]) -> u64 {
    child
        .iter()
        .zip(parent.iter())
        .filter(|(a, b)| a == b)
        .count() as u64
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    let scales = parse_scales(input)?;
    if scales.len() != 3 {
        return Err("expected exactly 3 scales".into());
    }
    let bytes: Vec<&[u8]> = scales.iter().map(String::as_bytes).collect();
    let mut child_idx = None;
    for i in 0..3 {
        let parents: Vec<usize> = (0..3).filter(|&j| j != i).collect();
        if inheritance_valid(bytes[i], bytes[parents[0]], bytes[parents[1]]) {
            if child_idx.is_some() {
                return Err("multiple possible children".into());
            }
            child_idx = Some(i);
        }
    }
    let child_idx = child_idx.ok_or("no valid child")?;
    let mut product = 1u64;
    for (j, scale) in bytes.iter().enumerate() {
        if j != child_idx {
            product *= matching_symbols(bytes[child_idx], scale);
        }
    }
    Ok(product.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let scales = parse_scales(input)?;
    let bytes: Vec<&[u8]> = scales.iter().map(String::as_bytes).collect();
    let n = bytes.len();
    let mut total: u64 = 0;
    for j in 0..n {
        for k in (j + 1)..n {
            let (p0, p1) = (bytes[j], bytes[k]);
            for (i, child) in bytes.iter().enumerate() {
                if i == j || i == k {
                    continue;
                }
                if inheritance_valid(child, p0, p1) {
                    total += matching_symbols(child, p0) * matching_symbols(child, p1);
                }
            }
        }
    }
    Ok(total.to_string())
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
    }
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let scales = parse_scales(input)?;
    let bytes: Vec<&[u8]> = scales.iter().map(String::as_bytes).collect();
    let n = bytes.len();
    let dna_len = bytes[0].len();
    let words = dna_len.div_ceil(64);
    let mut uf = UnionFind::new(n);
    for i in 0..n {
        let child = bytes[i];
        let others: Vec<usize> = (0..n).filter(|&x| x != i).collect();
        let mut masks: Vec<Vec<u64>> = Vec::with_capacity(others.len());
        for &x in &others {
            let other = bytes[x];
            let mut mask = vec![0u64; words];
            for (pos, (&a, &b)) in child.iter().zip(other.iter()).enumerate() {
                if a != b {
                    mask[pos / 64] |= 1u64 << (pos % 64);
                }
            }
            masks.push(mask);
        }
        for a in 0..others.len() {
            for b in (a + 1)..others.len() {
                let disjoint = masks[a]
                    .iter()
                    .zip(masks[b].iter())
                    .all(|(x, y)| (x & y) == 0);
                if disjoint {
                    uf.union(i, others[a]);
                    uf.union(i, others[b]);
                }
            }
        }
    }
    let mut counts = vec![0usize; n];
    let mut sums = vec![0u64; n];
    for i in 0..n {
        let root = uf.find(i);
        counts[root] += 1;
        sums[root] += (i + 1) as u64;
    }
    let mut best_count = 0usize;
    let mut best_sum = 0u64;
    for root in 0..n {
        if counts[root] > best_count || (counts[root] == best_count && sums[root] > best_sum) {
            best_count = counts[root];
            best_sum = sums[root];
        }
    }
    Ok(best_sum.to_string())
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
    fn example2_part3() {
        let input = std::fs::read_to_string("./input/2025/ec2025q09p3ex2.txt").unwrap();
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(solve(&lines, 3).unwrap(), "36");
    }

    #[test]
    fn invalid() {
        test_invalid(&["1:AAAA", "2:AAAA"], solve);
    }
}
