//! Helper module to run any puzzle solution.

use super::ansi::{ANSI_GREEN, ANSI_LIGHT_CYAN, ANSI_RED, ANSI_RESET, ANSI_YELLOW};
use super::{MAX_DAYS, MAX_STORY_DAYS, MAX_STORY_SEASONS, PUZZLES, START_SEASON};
use super::{PuzzleError, PuzzleExpected, PuzzleMetaData, SolveMethod, Solver};
use indicatif::ParallelProgressIterator;
use rayon::prelude::*;
use std::fs;
use std::path;
use std::time;

const MSG_NONE: &str = "      ";
const MSG_PASS: &str = "\x1b[1;37;42m[ OK ]\x1b[0m"; // cannot build &str const from mod ansi &str constants...
const MSG_FAIL: &str = "\x1b[1;37;41m[FAIL]\x1b[0m";
const MSG_PASS_TOTAL: &str = "\x1b[1;37;42m[ OK ] All tests passed. \x1b[0m";
const MSG_FAIL_TOTAL: &str = "\x1b[1;37;41m[FAIL] Some tests failed. \x1b[0m";
const DURATION_THRESHOLD_MILLIS: u64 = 500; // puzzle duration printed in yellow if taking longer than this

#[derive(Default)]
struct PuzzleCounter {
    pub seasons: usize,
    pub puzzles: usize,
    // pub skipped: usize,
    pub failed: usize,
    pub examples: usize,
    pub not_solved: usize,
    pub manual: usize,
    pub manual_partial: usize,
    pub ai_solved: usize,
    pub ai_assisted: usize,
    pub total: usize,
}

// ------------------------------------------------------------
/// Runs multiple puzzles.
///
/// * `year == None && day == None` : runs all seasons, all days
/// * `year == Some && day == None` : runs a single season, all days
/// * `year == Some && day == Some` : runs a single puzzle
/// * parallel == true  : run solutions in multiple threads, using rayon
/// * parallel == false : run solutions in sequence
///
/// Prints results to `stdout`.
///
/// Returns true if all puzzles that were run passed.
pub fn run_puzzles(year: Option<usize>, day: Option<usize>, parallel: bool) -> bool {
    let now = time::Instant::now();
    let mut counter = PuzzleCounter::default();
    let mut puzzle_list = Vec::new();
    for (idx_season, season_puzzles) in PUZZLES.iter().enumerate() {
        let season = if idx_season >= MAX_STORY_SEASONS {
            START_SEASON + idx_season - MAX_STORY_SEASONS
        } else {
            idx_season + 1
        };
        if year.is_some() && year.unwrap() != season {
            continue;
        }
        if season_puzzles.is_none() {
            if idx_season < MAX_STORY_SEASONS {
                counter.total += MAX_STORY_DAYS;
                counter.not_solved += MAX_STORY_DAYS;
            } else if idx_season < PUZZLES.len() - 1 {
                counter.total += MAX_DAYS;
                counter.not_solved += MAX_DAYS;
            }
            continue;
        }
        counter.seasons += 1;
        let season_puzzles = season_puzzles.unwrap();
        for (idx_day, puzzle_functions) in season_puzzles.iter().enumerate() {
            if season <= MAX_STORY_SEASONS && idx_day >= MAX_STORY_DAYS {
                continue;
            }
            if day.is_some() && day.unwrap() != idx_day + 1 {
                continue;
            }
            counter.total += 1;
            if puzzle_functions.is_none() {
                counter.not_solved += 1;
                continue;
            }
            let (metadata, solver) = puzzle_functions.unwrap();
            let puzzle = metadata();
            counter.puzzles += 1;
            counter.examples += puzzle.example_solutions.len();
            match puzzle.solve_method {
                SolveMethod::NotSolved => counter.not_solved += 1,
                SolveMethod::Manual => counter.manual += 1,
                SolveMethod::ManualPartial => counter.manual_partial += 1,
                SolveMethod::AISolved => counter.ai_solved += 1,
                SolveMethod::AIAssisted => counter.ai_assisted += 1,
            }
            puzzle_list.push((puzzle, solver));
        }
    }
    let results = if parallel {
        puzzle_list
            .par_iter()
            .progress_count(puzzle_list.len() as u64)
            .map(|(puzzle, solver)| run_puzzle(puzzle, *solver))
            .collect::<Vec<_>>()
    } else {
        puzzle_list
            .iter()
            .map(|(puzzle, solver)| run_puzzle(puzzle, *solver))
            .collect::<Vec<_>>()
    };
    let elapsed = now.elapsed();
    let mut all_passed = true;
    let mut prev_season = 0;
    for (idx, (passed, message)) in results.iter().enumerate() {
        all_passed = all_passed && *passed;
        if !passed {
            counter.failed += 1;
        }
        let season = puzzle_list[idx].0.year;
        let msg_season = if season <= MAX_STORY_SEASONS {
            format!("Story {season}")
        } else {
            format!("Event {season}")
        };
        if season != prev_season {
            println!("====== {msg_season} ============================================");
        }
        prev_season = season;
        print!("{message}");
    }
    let msg_skip_fail = if counter.failed > 0 {
        format!(" ({ANSI_RED}{}{ANSI_RESET} failed)", counter.failed)
    } else {
        String::new()
    };
    println!(
        "====== Total: === Time: {:5} ms, {}{}{} season{}, {}{}{} puzzle{}{}, {}{}{} example{}",
        elapsed.as_millis(),
        ANSI_LIGHT_CYAN,
        counter.seasons,
        ANSI_RESET,
        get_plural(counter.seasons),
        ANSI_GREEN,
        counter.puzzles,
        ANSI_RESET,
        get_plural(counter.puzzles),
        msg_skip_fail,
        ANSI_LIGHT_CYAN,
        counter.examples,
        ANSI_RESET,
        get_plural(counter.examples),
    );
    if day.is_none() {
        println!(
            "====== Stats: === Solved: {}{}{} manually, {}{}{} partially, {}{}{} AI-assisted, {}{}{} by AI. Unsolved: {}{}{}, Total: {}{}{}",
            ANSI_GREEN,
            counter.manual,
            ANSI_RESET,
            ANSI_YELLOW,
            counter.manual_partial,
            ANSI_RESET,
            ANSI_LIGHT_CYAN,
            counter.ai_assisted,
            ANSI_RESET,
            ANSI_LIGHT_CYAN,
            counter.ai_solved,
            ANSI_RESET,
            ANSI_YELLOW,
            counter.not_solved,
            ANSI_RESET,
            ANSI_LIGHT_CYAN,
            counter.total,
            ANSI_RESET,
        );
    }
    println!();
    let msg = if all_passed {
        MSG_PASS_TOTAL
    } else {
        MSG_FAIL_TOTAL
    };
    if counter.puzzles > 0 {
        println!("{msg}\n");
    }
    all_passed
}

// ------------------------------------------------------------
/// Runs a single puzzle, including all examples.
/// Returns tuple of a bool with true if all test cases passed, and a multiple-line message.
pub fn run_puzzle(puzzle: &PuzzleMetaData, solve: Solver) -> (bool, String) {
    let now = time::Instant::now();
    let mut all_passed = true;
    let mut all_message = String::new();
    let count_examples = puzzle.example_solutions.len();
    let mut cases = (1..=count_examples).collect::<Vec<_>>();
    cases.push(0);
    for case in cases {
        for part in 1..=3 {
            let (passed, message) = run_part(puzzle, solve, case, part);
            if !passed && message == "skip part" {
                continue;
            }
            all_passed = all_passed && passed;
            all_message += &message;
        }
    }
    let elapsed = now.elapsed();
    let threshold = time::Duration::from_millis(DURATION_THRESHOLD_MILLIS);
    let msg_ai = if puzzle.solve_method == SolveMethod::AISolved {
        format!("{ANSI_LIGHT_CYAN}[AI]{ANSI_RESET}")
    } else {
        "====".to_string()
    };
    let (msg_pre, msg_post) = if elapsed >= threshold {
        (ANSI_YELLOW, ANSI_RESET)
    } else {
        ("", "")
    };
    let message = format!(
        "=== EC {} Quest {:2} {} [time: {}{:5} ms{}] : {}\n{}\n",
        puzzle.year,
        puzzle.day,
        msg_ai,
        msg_pre,
        elapsed.as_millis(),
        msg_post,
        puzzle.title,
        all_message,
    );
    (all_passed, message)
}

// ------------------------------------------------------------
/// Runs a single puzzle with a single input test case for a single part.
///
/// Returns tuple of a bool with true if test case passed, and a multiple-line message.
pub fn run_part(
    puzzle: &PuzzleMetaData,
    solve: Solver,
    case: usize,
    part: usize,
) -> (bool, String) {
    let mut all_message = String::new();
    let input_result = read_input(puzzle, case, part);
    if let Err(e) = input_result {
        if part == 1 {
            return (false, get_case_error(case, e));
        }
        return (false, "skip part".to_owned());
    }
    let input_s = input_result.unwrap();
    let input = input_s.lines().collect::<Vec<&str>>();
    let result = solve(&input, part);
    if let Err(e) = result {
        return (false, get_case_error(case, e));
    }
    let ans = result.unwrap();
    let expected = get_expected(puzzle, case);
    let mut all_passed = true;
    let expected_case = match part {
        1 => expected.0,
        2 => expected.1,
        3 => expected.2,
        _ => return (false, "invalid part".to_string()),
    };
    let mut pre_msg = MSG_NONE;
    let mut ans_msg = String::new();
    let mut post_msg = String::new();
    if !expected_case.is_empty() && expected_case != "0" {
        if ans == expected_case {
            pre_msg = MSG_PASS;
            ans_msg = ans.clone();
        } else {
            all_passed = false;
            pre_msg = MSG_FAIL;
            ans_msg = format!("{ANSI_YELLOW}{ans}{ANSI_RESET}");
            post_msg = format!(
                "{}[expected: {}]",
                " ".repeat(20 - ans.len()),
                expected_case
            );
        };
    } else if case == 0 {
        if !ans.is_empty() {
            ans_msg = ans.clone() + " ";
        }
        post_msg = format!("{ANSI_YELLOW}[missing expected solution]{ANSI_RESET}");
    } else {
        ans_msg = format!("{ANSI_YELLOW}n/a{ANSI_RESET}");
    }
    if case == 0 {
        all_message += &format!("{pre_msg} Puzzle     part #{part} : {ans_msg}{post_msg}\n");
    } else {
        all_message += &format!("{pre_msg} Example #{case} part #{part} : {ans_msg}{post_msg}\n");
    }
    (all_passed, all_message)
}

// ------------------------------------------------------------
fn get_plural(item: usize) -> String {
    if item == 1 {
        String::new()
    } else {
        String::from('s')
    }
}

// ------------------------------------------------------------
fn get_case_error(case: usize, e: PuzzleError) -> String {
    if case == 0 {
        format!("{MSG_FAIL} Puzzle             : {e:?}\n")
    } else {
        format!("{MSG_FAIL} Example #{case}         : {e:?}\n")
    }
}

// ------------------------------------------------------------
fn get_expected<'a>(puzzle: &'a PuzzleMetaData, case: usize) -> PuzzleExpected<'a> {
    if case == 0 {
        puzzle.solution
    } else {
        puzzle.example_solutions[case - 1]
    }
}

// ------------------------------------------------------------
/// Reads input from file for a specific test case.
///
/// * `case == 0` for the puzzle input
/// * `case == 1, 2, ...` for example inputs
pub fn read_input(
    puzzle: &PuzzleMetaData,
    case: usize,
    part: usize,
) -> Result<String, PuzzleError> {
    if case > puzzle.example_solutions.len() {
        Err(format!("missing expected solution for example #{case}"))?;
    }
    let input_path = if case == 0 {
        format!(
            "./input/{}/ec{}q{:0>2}p{}.txt",
            puzzle.year, puzzle.year, puzzle.day, part
        )
    } else {
        format!(
            "./input/{}/ec{}q{:0>2}p{}ex{}.txt",
            puzzle.year, puzzle.year, puzzle.day, part, case
        )
    };
    let input = fs::read_to_string(path::Path::new(&input_path))
        .map_err(|_| format!("cannot read input file: {input_path}"))?;
    if input.is_empty() {
        Err("empty input")?;
    }
    Ok(input)
}

// ------------------------------------------------------------
#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ec::{MetaData, PuzzleInput, SolveMethod};

    fn invalid_puzzle_metadata() -> PuzzleMetaData<'static> {
        PuzzleMetaData {
            year: 2024,
            day: 0,
            title: "Test",
            solution: ("0", "0", "0"),
            example_solutions: vec![("0", "0", "0"), ("0", "0", "0")],
            solve_method: SolveMethod::NotSolved,
        }
    }

    #[test]
    fn read_input_invalid_input_files() {
        let puzzle = invalid_puzzle_metadata();
        let result = read_input(&puzzle, 1, 1);
        assert_eq!(result, Err(PuzzleError("empty input".into())));
        let result = read_input(&puzzle, 3, 1);
        assert_eq!(
            result,
            Err(PuzzleError(
                "missing expected solution for example #3".into()
            ))
        );
        let result = read_input(&puzzle, 2, 1);
        assert!(result.is_err()); // cannot read input file: ...
    }

    // ------------------------------------------------------------
    /// Helper function to be used in puzzle solution tests, running a single test case from file input.
    ///
    /// Similar to [`run_case()`] but using assertions and no output.
    pub fn test_case(metadata: MetaData, solve: Solver, case: usize) {
        let puzzle = metadata();
        let expected = get_expected(&puzzle, case);
        let input_s = read_input(&puzzle, case, 1).unwrap();
        let input = input_s.lines().collect::<Vec<&str>>();
        let ans = solve(&input, 1).unwrap();
        if !expected.0.is_empty() && expected.0 != "0" {
            assert_eq!(&ans, expected.0, "Testing part 1");
        }
        if !expected.1.is_empty() && expected.1 != "0" {
            let input_s = read_input(&puzzle, case, 2).unwrap();
            let input = input_s.lines().collect::<Vec<&str>>();
            let ans = solve(&input, 2).unwrap();
            assert_eq!(&ans, expected.1, "Testing part 2");
        }
        if !expected.2.is_empty() && expected.2 != "0" {
            let input_s = read_input(&puzzle, case, 3).unwrap();
            let input = input_s.lines().collect::<Vec<&str>>();
            let ans = solve(&input, 3).unwrap();
            assert_eq!(&ans, expected.2, "Testing part 3");
        }
    }

    /// Helper function to be used in puzzle solution tests, for checking the handling of invalid puzzle inputs.
    pub fn test_invalid(input: PuzzleInput, solve: Solver) {
        assert!(solve(input, 1).is_err());
    }

    /// Similar to `test_invalid()`, but also checks if the error message contains the givent string slice.
    pub fn test_invalid_msg(input: PuzzleInput, solve: Solver, msg: &str) {
        let result = solve(input, 1);
        assert!(result.is_err());
        if !msg.is_empty() {
            let e = result.unwrap_err().0;
            if !e.contains(msg) {
                eprintln!("*** Error message does not match the expected: {e} != {msg}");
            }
            assert!(e.contains(msg));
        }
    }
}
