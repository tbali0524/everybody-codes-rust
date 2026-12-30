# Instructions for coding [agents](https://agents.md/)

## Overview

This repo is used to solve __Everybody Codes__ ("__EC__") solo I/O coding puzzles, either manually or with an AI agent.

## Repo structure

- Each puzzle (EC also calls them "quest") has a __Year__ and a __Day__ (also called quest number). In the description below, replace `{YYYY}` with the Year and `{DD}` with the Day (also remove the curly brackets). The day must be padded to two digits with a leading `0`.
- Regular puzzles (also called "Event" puzzles) have Year 2024, 2025 and so on, and Day 1 to 20.
- There are also some so-called "Story" puzzles. Stories are numbered from 1 to 4, with only 3 days (quests) in each story. Use the story number as Year, so for these puzzles replace `{YYYY}` in the template with 1, 2 and so on (without padding).
- Each puzzle has 3 related __Parts__. The second part is accessible only after the correct solution for the first part has been ever submitted to the EC website by the user. Similarly, the third part is accessible only after the second part is submitted.
- Each puzzle __statement__ is a text file in the `statements/{YYYY}/` subfolder. Filename convention is `ec{YYYY}q{DD}.statement.txt`.
- Each puzzle __input__ is a text file in the `input/{YYYY}/` subfolder. Filename convention is `ec{YYYY}q{DD}p{P}.txt`, where `{P}` is the part number (1, 2 or 3). Each part has separate input.
- Most puzzle statements also contain one or more (typically shorter) example inputs and the expected result for these inputs. These example inputs are also in the `input/{YYYY}/` subfolder, with filenames `ec{YYYY}q{DD}p{P}ex{N}.txt`, where `{N}` is 1, 2, etc.
- Each puzzle __solution__ is in a Rust source file in the `src/ec{YYYY}/` subfolder. Filename convention is `ec{YYYY}q{DD}.rs`.
    - Empty template for starting a new puzzle solution is in `src/ecYYYYqDD.rs`.
    - Each puzzle solution implements the function `pub fn solve()`.
    - Each puzzle solution contains a `pub fn metadata()` function with the puzzle title, year, day and the example solution(s).
    - No puzzle has "0" as the valid solution, so "0" is used as a placeholder for unknown, unsolved values. (These are not reported as FAIL by the CLI runner.)
    - The solution functions are referenced in the `PUZZLES` array in `src/ec.rs` and in the `src/ec{YYYY}.rs` files. The CLI runner uses this array.

## Skills

- Use the skills `download-puzzle` and `solve-puzzle` in the repo as needed.

## Running and testing puzzles

The repo has a simple CLI runner in the `main()`.

- Use `cargo run --release -- {YYYY} {DD}` to run a specific puzzle.
- Use `cargo run --release -- {YYYY}` to run all puzzles for a given Year.
- Use `cargo run --release` to run all puzzles for all years.
- Use `cargo test ec{YYYY}q{DD}` to run unit tests for a given puzzle.

## Coding style

- Use only stable Rust features. Never use unsafe code.
- Preferably use only the standard library. If needed, use the dependencies already added to `Cargo.toml`. Add new dependencies only as a last resort.
- Use common Rust coding style and best practices.
- Use `cargo check --workspace --all-targets --message-format=short --color=never` after editing Rust files to check if the source code builds.
- Use `cargo clippy --workspace --all-targets --message-format=short --fix --allow-dirty -- -D warnings` before finishing the task to detect and fix any clippy issues.
- Use `cargo fmt --all` before finishing the task to format the code you generated.
- When making markdown files, follow `.editorconfig`: LF line endings, final newline, 4-space indentation.
