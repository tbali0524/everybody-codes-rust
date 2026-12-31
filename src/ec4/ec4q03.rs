//! [ec](https://everybody.codes/story/4/quests/3)

use crate::ec::{PuzzleInput, PuzzleMetaData, PuzzleResult, SolveMethod};

struct Floorplan {
    width: usize,
    height: usize,
    horizontal: Vec<u8>,
    vertical: Vec<u8>,
}

fn parse_offsets(value: &str) -> Result<Vec<u8>, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("offset sequence must not be empty".into());
    }
    let mut offsets = Vec::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        match ch {
            '0' => offsets.push(0),
            '1' => offsets.push(1),
            other => return Err(format!("invalid offset digit: {other}")),
        }
    }
    Ok(offsets)
}

fn parse_floorplan(input: PuzzleInput) -> Result<Floorplan, String> {
    let mut width = None;
    let mut height = None;
    let mut horizontal = None;
    let mut vertical = None;
    for raw in input {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("invalid line: {line}"))?;
        match key.trim() {
            "width" => {
                width = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| format!("invalid width: {value}"))?,
                );
            }
            "height" => {
                height = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| format!("invalid height: {value}"))?,
                );
            }
            "horizontal-offsets" => horizontal = Some(parse_offsets(value)?),
            "vertical-offsets" => vertical = Some(parse_offsets(value)?),
            other => return Err(format!("unknown key: {other}")),
        }
    }
    let width = width.ok_or("missing width")?;
    let height = height.ok_or("missing height")?;
    let horizontal = horizontal.ok_or("missing horizontal-offsets")?;
    let vertical = vertical.ok_or("missing vertical-offsets")?;
    if width == 0 || height == 0 {
        return Err("width and height must be positive".into());
    }
    Ok(Floorplan {
        width,
        height,
        horizontal,
        vertical,
    })
}

fn count_isolated(plan: &Floorplan) -> usize {
    let hl = plan.horizontal.len();
    let vl = plan.vertical.len();
    let mut count = 0;
    for y in 0..plan.height {
        let top_off = plan.horizontal[y % hl];
        let bottom_off = plan.horizontal[(y + 1) % hl];
        let y_parity = (y & 1) as u8;
        for x in 0..plan.width {
            let x_parity = (x & 1) as u8;
            if x_parity == top_off
                && x_parity == bottom_off
                && y_parity == plan.vertical[x % vl]
                && y_parity == plan.vertical[(x + 1) % vl]
            {
                count += 1;
            }
        }
    }
    count
}

pub fn metadata() -> PuzzleMetaData<'static> {
    PuzzleMetaData {
        year: 4,
        day: 3,
        title: "Hitomezashi Sashiko Floorplan",
        solution: ("210", "25633", "524437795499915"),
        example_solutions: vec![("27", "15", "0")],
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
    let plan = parse_floorplan(input)?;
    let ans = count_isolated(&plan);
    Ok(ans.to_string())
}

fn solve_part2(input: PuzzleInput) -> PuzzleResult {
    let plan = parse_floorplan(input)?;
    let hl = plan.horizontal.len();
    let vl = plan.vertical.len();
    let width = plan.width;
    let height = plan.height;
    let mut prev = vec![0u8; width];
    let mut cur = vec![0u8; width];
    let mut groups = [0usize; 2];
    for y in 0..height {
        if y == 0 {
            cur.fill(0);
            for x in 1..width {
                let y_parity = 0u8;
                let flip = (y_parity == plan.vertical[x % vl]) as u8;
                cur[x] = cur[x - 1] ^ flip;
            }
        } else {
            let y_parity = (y & 1) as u8;
            let flip = ((0u8) == plan.horizontal[y % hl]) as u8;
            cur[0] = prev[0] ^ flip;
            for x in 1..width {
                let flip = (y_parity == plan.vertical[x % vl]) as u8;
                cur[x] = cur[x - 1] ^ flip;
            }
        }
        let top_off = plan.horizontal[y % hl];
        let bottom_off = plan.horizontal[(y + 1) % hl];
        let y_parity = (y & 1) as u8;
        for x in 0..width {
            let x_parity = (x & 1) as u8;
            if x_parity == top_off
                && x_parity == bottom_off
                && y_parity == plan.vertical[x % vl]
                && y_parity == plan.vertical[(x + 1) % vl]
            {
                groups[cur[x] as usize] += 1;
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    let ans = groups[0].max(groups[1]);
    Ok(ans.to_string())
}

fn count_larger_color_group(plan: &Floorplan) -> u128 {
    let hl = plan.horizontal.len();
    let vl = plan.vertical.len();

    // P_h(y) = XOR over horizontal grid lines i = 1..=y of (h[i % hl] == 0).
    // It is periodic in y with period hl up to a toggle when the number of zeroes
    // in one horizontal period is odd, hence the common period 2*hl.
    let h_zero_parity = (plan.horizontal.iter().filter(|&&d| d == 0).count() % 2) as u8;
    let mut h_prefix = vec![0u8; hl];
    for r in 1..hl {
        h_prefix[r] = h_prefix[r - 1] ^ u8::from(plan.horizontal[r] == 0);
    }

    // P_v(x, y) = XOR over vertical grid lines j = 1..=x of (v[j % vl] == y % 2).
    // Its period in x is at most 2*vl (parity of full cycles plus the tile parity).
    let v_parity_count = [
        (plan.vertical.iter().filter(|&&d| d == 0).count() % 2) as u8,
        (plan.vertical.iter().filter(|&&d| d == 1).count() % 2) as u8,
    ];
    let mut v_prefix = [vec![0u8; vl], vec![0u8; vl]];
    for parity in 0..2u8 {
        for r in 1..vl {
            v_prefix[parity as usize][r] =
                v_prefix[parity as usize][r - 1] ^ u8::from(plan.vertical[r] == parity);
        }
    }

    let period_x = 2 * vl;
    let period_y = 2 * hl;

    let color = |x: usize, y: usize| -> usize {
        let qy = (y / hl) % 2;
        let ry = y % hl;
        let p_h = ((qy as u8) * h_zero_parity) ^ h_prefix[ry];

        let y_parity = y & 1;
        let qx = (x / vl) % 2;
        let rx = x % vl;
        let p_v = ((qx as u8) * v_parity_count[y_parity]) ^ v_prefix[y_parity][rx];

        (p_h ^ p_v) as usize
    };

    let is_isolated = |x: usize, y: usize| -> bool {
        let x_parity = (x & 1) as u8;
        let y_parity = (y & 1) as u8;
        x_parity == plan.horizontal[y % hl]
            && x_parity == plan.horizontal[(y + 1) % hl]
            && y_parity == plan.vertical[x % vl]
            && y_parity == plan.vertical[(x + 1) % vl]
    };

    let mut base = [0u128; 2];
    for y in 0..period_y {
        for x in 0..period_x {
            if is_isolated(x, y) {
                base[color(x, y)] += 1;
            }
        }
    }

    let width = plan.width as u128;
    let height = plan.height as u128;
    let px = period_x as u128;
    let py = period_y as u128;
    let full_x = width / px;
    let rem_x = (width % px) as usize;
    let full_y = height / py;
    let rem_y = (height % py) as usize;

    let mut groups = [base[0] * full_x * full_y, base[1] * full_x * full_y];

    for y in 0..period_y {
        for x in 0..rem_x {
            if is_isolated(x, y) {
                groups[color(x, y)] += full_y;
            }
        }
    }
    for y in 0..rem_y {
        for x in 0..period_x {
            if is_isolated(x, y) {
                groups[color(x, y)] += full_x;
            }
        }
    }
    for y in 0..rem_y {
        for x in 0..rem_x {
            if is_isolated(x, y) {
                groups[color(x, y)] += 1;
            }
        }
    }

    groups[0].max(groups[1])
}

fn solve_part3(input: PuzzleInput) -> PuzzleResult {
    let plan = parse_floorplan(input)?;
    let ans = count_larger_color_group(&plan);
    Ok(ans.to_string())
}

// ------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ec::runner::tests::*;

    fn read_example(part: usize, case: usize) -> String {
        std::fs::read_to_string(format!("input/4/ec4q03p{part}ex{case}.txt")).unwrap()
    }

    #[test]
    fn example1() {
        test_case(metadata, solve, 1);
        let input_s = read_example(1, 1);
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 3).unwrap(), "15");
    }

    #[test]
    fn example2() {
        let input_s = read_example(2, 2);
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 2).unwrap(), "7");
        assert_eq!(solve(&input, 3).unwrap(), "7");
    }

    #[test]
    fn example3() {
        let input_s = read_example(2, 3);
        let input = input_s.lines().collect::<Vec<&str>>();
        assert_eq!(solve(&input, 2).unwrap(), "269");
        assert_eq!(solve(&input, 3).unwrap(), "269");
    }

    #[test]
    fn invalid_inputs() {
        test_invalid(&["width=10", "height=5", "horizontal-offsets=01"], solve);
        test_invalid(
            &[
                "width=0",
                "height=5",
                "horizontal-offsets=01",
                "vertical-offsets=10",
            ],
            solve,
        );
        test_invalid(
            &[
                "width=10",
                "height=5",
                "horizontal-offsets=012",
                "vertical-offsets=10",
            ],
            solve,
        );
        test_invalid(
            &[
                "width=10",
                "height=5",
                "horizontal-offsets=01",
                "vertical-offsets=10",
                "extra=1",
            ],
            solve,
        );
    }

    #[test]
    #[ignore]
    fn puzzle() {
        test_case(metadata, solve, 0);
    }
}
