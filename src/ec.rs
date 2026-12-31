//! Everybody Codes common type definitions, and submodules with runner and CLI functions.

pub mod ansi;
pub mod cli;
pub mod error;
pub mod runner;

pub const START_SEASON: usize = 2024;
pub const MAX_SEASONS: usize = 4; // empty YYYY season also included as a template
pub const MAX_DAYS: usize = 20;
pub const MAX_STORY_SEASONS: usize = 4;
pub const MAX_STORY_DAYS: usize = 3;

pub use error::PuzzleError;

/// The expected solution for a test case, containing all parts of the puzzle.
pub type PuzzleExpected<'a> = (&'a str, &'a str, &'a str);

/// The parameter type of `the solve()` functions: the puzzle input, already split to lines
pub type PuzzleInput<'a> = &'a [&'a str];

/// A candidate solution for a test case, containing one part of the puzzle.
pub type PuzzleSolution = String;

/// The return type of the `solve()` functions.
pub type PuzzleResult = Result<PuzzleSolution, PuzzleError>;

/// Each solution must have a `metadata()` function with this signature.
pub type MetaData<'a> = fn() -> PuzzleMetaData<'a>;

/// Each solution must have a `solve()` function with this signature.
pub type Solver = fn(PuzzleInput, part: usize) -> PuzzleResult;

/// An implemented puzzle: its `metadata()` and `solve()` functions, used by the `PUZZLES` constants in all season modules.
pub type Puzzle<'a> = (MetaData<'a>, Solver);

/// The array of the implemented puzzles, used by the [`PUZZLES`] constant in this (`ec`) module.
pub type Season<'a> = [Option<Puzzle<'a>>; MAX_DAYS];

#[derive(PartialEq)]
pub enum SolveMethod {
    NotSolved,
    Manual,
    ManualPartial,
    AISolved,
    AIAssisted,
}

/// Each solution must have a `metadata()` function, returning an instance of this struct.
pub struct PuzzleMetaData<'a> {
    pub year: usize,
    pub day: usize,
    pub title: &'a str,
    pub solution: PuzzleExpected<'a>,
    pub example_solutions: Vec<PuzzleExpected<'a>>,
    pub solve_method: SolveMethod,
}

/// Array of seasons containing the arrays of the implemented puzzles.
pub const PUZZLES: [Option<Season>; MAX_STORY_SEASONS + MAX_SEASONS] = [
    Some(crate::ec1::PUZZLES),
    Some(crate::ec2::PUZZLES),
    Some(crate::ec3::PUZZLES),
    Some(crate::ec4::PUZZLES),
    Some(crate::ec2024::PUZZLES),
    Some(crate::ec2025::PUZZLES),
    Some(crate::ec2026::PUZZLES),
    None, // Some(crate::ecYYYY::PUZZLES),
];
