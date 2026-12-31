//! [ec](https://everybody.codes/story/2/quests/3)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 2,
        day: 3,
        title: "The Dice that Never Lie (Unless I Tell Them To)",
        solution: ("620", "9,1,3,8,4,5,6,2,7", "154811"),
        example_solutions: vec![("844", "1,3,4,2", "33"), ("0", "0", "1125")],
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

struct Die {
    id: i64,
    faces: Vec<i64>,
    seed: i64,
    pulse: i64,
    roll: i64,
    idx: usize,
}

impl Die {
    fn new(id: i64, faces: Vec<i64>, seed: i64) -> Result<Self, String> {
        if faces.is_empty() {
            return Err("die has no faces".to_string());
        }
        if seed <= 0 {
            return Err("seed must be positive".to_string());
        }
        Ok(Die {
            id,
            faces,
            seed,
            pulse: seed,
            roll: 1,
            idx: 0,
        })
    }

    fn next_roll(&mut self) -> i64 {
        let len = self.faces.len() as i64;
        let spin = self.roll * self.pulse;
        self.idx = ((self.idx as i64 + spin % len) % len) as usize;
        let result = self.faces[self.idx];
        self.pulse = (self.pulse + spin) % self.seed;
        self.pulse += 1 + self.roll + self.seed;
        self.roll += 1;
        result
    }
}

fn parse_die_line(line: &str) -> Result<Die, String> {
    let open = line
        .find('[')
        .ok_or_else(|| format!("missing '[' in line: {line}"))?;
    let close = line
        .find(']')
        .ok_or_else(|| format!("missing ']' in line: {line}"))?;
    if close <= open {
        return Err(format!("invalid faces list in line: {line}"));
    }
    let prefix = line[..open].trim();
    let (id_text, _) = prefix
        .split_once(':')
        .ok_or_else(|| format!("missing id separator in line: {line}"))?;
    let id_text = id_text.trim();
    let id = id_text
        .parse::<i64>()
        .map_err(|_| format!("invalid die id '{id_text}' in line: {line}"))?;
    let faces_text = &line[open + 1..close];
    if faces_text.trim().is_empty() {
        return Err("die has no faces".to_string());
    }
    let mut faces = Vec::new();
    for part in faces_text.split(',') {
        let value = part
            .trim()
            .parse::<i64>()
            .map_err(|_| format!("invalid face value '{part}' in line: {line}"))?;
        faces.push(value);
    }
    let rest = line[close + 1..].trim();
    let seed_text = rest
        .strip_prefix("seed=")
        .ok_or_else(|| format!("missing seed in line: {line}"))?;
    let seed = seed_text
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("invalid seed '{seed_text}' in line: {line}"))?;
    Die::new(id, faces, seed)
}

fn parse_dice(input: PuzzleInput) -> Result<Vec<Die>, String> {
    let mut dice = Vec::new();
    for line in input.iter() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        dice.push(parse_die_line(line)?);
    }
    if dice.is_empty() {
        return Err("no dice in input".to_string());
    }
    Ok(dice)
}

fn parse_race_input(input: PuzzleInput) -> Result<(Vec<Die>, Vec<u8>), String> {
    let mut dice = Vec::new();
    let mut track = Vec::new();
    for raw_line in input.iter() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains('[') {
            dice.push(parse_die_line(line)?);
        } else {
            for ch in line.chars() {
                if !('1'..='9').contains(&ch) {
                    return Err(format!("invalid track digit '{ch}'"));
                }
                track.push(ch as u8 - b'0');
            }
        }
    }
    if dice.is_empty() {
        return Err("no dice in input".to_string());
    }
    if track.is_empty() {
        return Err("empty track".to_string());
    }
    Ok((dice, track))
}

fn solve_part1(input: PuzzleInput) -> PuzzleResult {
    if input.is_empty() {
        Err("empty input")?;
    }
    let mut dice = parse_dice(input)?;
    let mut total: i64 = 0;
    let mut rolls: i64 = 0;
    const TARGET: i64 = 10_000;
    while total < TARGET {
        rolls += 1;
        for die in dice.iter_mut() {
            total += die.next_roll();
        }
    }
    Ok(rolls.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let (mut dice, track) = parse_race_input(input)?;
    let mut finishes: Vec<(i64, i64)> = Vec::with_capacity(dice.len());
    for die in dice.iter_mut() {
        let mut pos = 0usize;
        let mut turn = 0i64;
        loop {
            turn += 1;
            let value = die.next_roll();
            if value == i64::from(track[pos]) {
                pos += 1;
                if pos == track.len() {
                    break;
                }
            }
        }
        finishes.push((turn, die.id));
    }
    finishes.sort_unstable();
    for pair in finishes.windows(2) {
        if pair[0].0 == pair[1].0 {
            Err("tie at finish line")?;
        }
    }
    let ans = finishes
        .iter()
        .map(|(_, id)| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    Ok(ans)
}

fn parse_grid_input(input: PuzzleInput) -> Result<(Vec<Die>, Vec<Vec<u8>>), String> {
    let mut dice = Vec::new();
    let mut grid: Vec<Vec<u8>> = Vec::new();
    let mut width: Option<usize> = None;
    for raw_line in input.iter() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains('[') {
            if !grid.is_empty() {
                return Err("dice lines must precede the grid".to_string());
            }
            dice.push(parse_die_line(line)?);
        } else {
            let mut row = Vec::with_capacity(line.len());
            for ch in line.chars() {
                if !('1'..='9').contains(&ch) {
                    return Err(format!("invalid grid digit '{ch}'"));
                }
                row.push(ch as u8 - b'0');
            }
            if let Some(w) = width {
                if row.len() != w {
                    return Err("inconsistent grid row width".to_string());
                }
            } else {
                width = Some(row.len());
            }
            grid.push(row);
        }
    }
    if dice.is_empty() {
        return Err("no dice in input".to_string());
    }
    if grid.is_empty() {
        return Err("empty grid".to_string());
    }
    Ok((dice, grid))
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let (dice, grid) = parse_grid_input(input)?;
    let height = grid.len();
    let width = grid[0].len();
    let total_bits = height * width;
    let words = total_bits.div_ceil(64);

    let mut digit_masks = vec![vec![0u64; words]; 10];
    let mut not_first_col = vec![0u64; words];
    let mut not_last_col = vec![0u64; words];
    for (r, row) in grid.iter().enumerate() {
        for (c, &digit) in row.iter().enumerate() {
            let idx = r * width + c;
            let word = idx / 64;
            let bit = 1u64 << (idx % 64);
            digit_masks[digit as usize][word] |= bit;
            if c > 0 {
                not_first_col[word] |= bit;
            }
            if c + 1 < width {
                not_last_col[word] |= bit;
            }
        }
    }

    let mut union = vec![0u64; words];
    let mut reach = vec![0u64; words];
    let mut next = vec![0u64; words];

    let shift_rows = width / 64;
    let shift_bits = width % 64;

    for mut die in dice {
        let first = die.next_roll();
        if !(1..=9).contains(&first) {
            continue;
        }
        reach.copy_from_slice(&digit_masks[first as usize]);
        for (u, r) in union.iter_mut().zip(reach.iter()) {
            *u |= *r;
        }
        loop {
            let value = die.next_roll();
            if !(1..=9).contains(&value) {
                break;
            }
            let dm = &digit_masks[value as usize];
            let mut any = 0u64;
            for w in 0..words {
                let cur = reach[w];
                let mut nb = cur;
                // right neighbor
                nb |= (cur & not_last_col[w]) << 1;
                if w > 0 {
                    nb |= (reach[w - 1] & not_last_col[w - 1]) >> 63;
                }
                // left neighbor
                nb |= (cur & not_first_col[w]) >> 1;
                if w + 1 < words {
                    nb |= (reach[w + 1] & not_first_col[w + 1]) << 63;
                }
                // down neighbor (index + width)
                if w >= shift_rows {
                    let s = reach[w - shift_rows];
                    nb |= if shift_bits == 0 { s } else { s << shift_bits };
                }
                if shift_bits > 0 && w > shift_rows {
                    nb |= reach[w - shift_rows - 1] >> (64 - shift_bits);
                }
                // up neighbor (index - width)
                if w + shift_rows < words {
                    let s = reach[w + shift_rows];
                    nb |= if shift_bits == 0 { s } else { s >> shift_bits };
                }
                if shift_bits > 0 && w + shift_rows + 1 < words {
                    nb |= reach[w + shift_rows + 1] << (64 - shift_bits);
                }
                let value_bits = nb & dm[w];
                next[w] = value_bits;
                union[w] |= value_bits;
                any |= value_bits;
            }
            if any == 0 {
                break;
            }
            std::mem::swap(&mut reach, &mut next);
        }
    }

    let ans: u32 = union.iter().map(|w| w.count_ones()).sum();
    Ok(ans.to_string())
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
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }

    #[test]
    fn invalid_input() {
        test_invalid_msg(&[], solve, "empty input");
        test_invalid_msg(&["garbage"], solve, "missing '['");
        test_invalid_msg(&["1: faces=[] seed=1"], solve, "die has no faces");
        test_invalid_msg(&["1: faces=[1,2] seed=0"], solve, "seed must be positive");
    }
}
