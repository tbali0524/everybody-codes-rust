---
name: solve-puzzle
description: Solve an Everybody Codes (EC) puzzle. Use this skill when the user asks to solve a puzzle or quest.
---

# Instructions

- This repo is for solutions in __Rust__. Refuse if the user asks for a different coding language.
- You need Rust installed on your system. You can check it with `rustc --version`. If it is not installed, do not install it, just terminate with an error message.
- For the correct local filenames and locations refer to the "Repo structure" section in the agent instructions.

## Solving a puzzle part

- First check if the puzzle __statement__ and __input__ for the puzzle part you are working on are available in the repo. If not, download them using the `download-puzzle` skill.
- If Part 1 is already solved, and you are working on Part 2, check if the statement also contains Part 2 description. If not, download and append it to the statement using the `download-puzzle` skill.
- If Part 1 and 2 are already solved, and you are working on Part 3, check if the statement also contains Part 3 description. If not, download and append it to the statement using the `download-puzzle` skill.
- A Part is already solved if the solution `metadata()` has a non-placeholder answer for that Part. "0" is the repo convention for an unknown/placeholder solution value.
- If the solution file exists as an untouched template, update it in place rather than treating it as already implemented.
- Check if the source code file for the puzzle solution already exists. If not, create it based on the empty template.
- Read the statement carefully and plan the solution.
- Implement the solution in Rust by writing the body of the function `pub fn solve_part{P}()`, where `{P}` is the part number. Do not change the function signature.
- You can work on Part 1, 2 and 3 of the puzzle in separate runs or together. The Part 2 description and input are available only after Part 1 is solved and submitted. The Part 3 description and input are available only after Part 1 and 2 are solved and submitted.
- You can create additional functions but only in the same source file. Do not create new additional source files.
- Do not modify the CLI runner (source files in `src/ec/` folder) unless it is explicitly asked.
- Most puzzles (especially in part 2 and 3 and in later days within a year) require an efficient algorithm. Even if the puzzle example is simple the real input is usually larger. Optimize your solution so that it should be able to run within a few seconds in release mode at most.
- Do not hardcode the inputs. The solutions shall be generic and work for any valid example inputs and the input.
- Add some basic input validation but do not focus too much on it. The puzzle input is expected to be valid according to the statement. The template parsing/validation must be adapted to each puzzle; the template's single-line guard is not valid for grid/multi-line inputs. If the input format is different for each part then move the input validation to that specific part.
- The solution template already contains test functions to run the solution for an example input and the input. Add more unit tests in the same file as needed to run additional examples (if there are any) and to test input validation.
- Add one unit test for each example the puzzle has, and align example_solutions ordering/count with the example files. Remove/rename template tests that do not apply — especially example2 for single-example puzzles.
- After solving the puzzle, also update its `pub fn metadata()` function with the puzzle title, year, day and the example solution(s). After the puzzle is solved, the solution for the normal input shall be also stored here for later runs. The `solve_method` field shall be `SolveMethod::AISolved`, the other variants of the enum are not used by this skill.
- The solution is not discoverable until you uncomment/add `pub mod ec{YYYY}q{DD};` and replace the corresponding `None` with `Some((ec{YYYY}q{DD}::metadata, ec{YYYY}q{DD}::solve))` in `src/ec{YYYY}.rs`.
- Only if starting to work on a completely new season: you need to update `src/ec.rs` and `src/lib.rs`, check "Adding a new solution manually" section in README.
- Answer the puzzles by running the CLI runner.
    - `cargo test ec{YYYY}q{DD}`
    - `cargo run --release -- {YYYY} {DD}`
    - Require all stored examples and the real input to pass with no [FAIL], and report the final answers/runtime to the user.
- Unless the user asks you explicitly to submit the solution to the EC site, do not submit the solution to the EC website, the user will do this manually.

## Submitting the solution for a puzzle part to the EC site

- Follow this section ONLY if the user asks you explicitly to submit the solution to the EC site. This section is not part of a simple "solve the puzzle" action.
- __Get the session cookie__: Check if there is a saved session cookie in `.ec_session_cookie` in the repository root. If yes, send it with all subsequent http requests to the `Everybody codes` site with `Cookie: everybody-codes={value}` header. If not, ask the user to log in manually and save it into that file. The file contains only the cookie `{value}`.
- Never print, echo, or store the cookie in any other file, reports, logs, etc. Never commit the cookie in the repo. (The file is already in `.gitignore`.)
- Submit a POST request to: [https://api.everybody.codes/event/{YYYY}/quest/{D}/part/{P}/answer] with the payload: `{ "answer": "ANSWER" }`, where `{D}` is the day without padding, `{P}` is the part, and `ANSWER` is the puzzle part solution.
- The site has rate limiting. Do not pass solutions to any puzzle twice within 60 seconds. If your answer is not accepted,  report this to the user but do not retry with another submit.

## Solving and submitting a puzzle completely

If the user asks to solve and submit all parts of a puzzle that was not yet solved, do the following steps:

- Download part 1 statement
- Solve part 1
- Submit part 1 solution to EC site
- Download part 2 statement
- Solve part 2
- Submit part 2 solution to EC site
- Download part 3 statement
- Solve part 3
- Submit part 3 solution to EC site

## Report

- After solving the puzzle, create or update a report markdown file in the `reports/{YYYY}/` subfolder. Create the folder if it does not exist. Filename convention is `ec{YYYY}q{DD}.report.md`.
- The report must be updated if Part 2 or Part 3 is solved later, without overwriting manual notes.
- Use the template in `reports/ecYYYYqDD.report.md`.
- Add whether it was solved manually or by AI, and that the report was generated by AI.
- It shall contain a summary of the solution approach, algorithms used, estimated time complexity, input validation applied, and any important implementation decisions you made for Part 1, 2 and 3. Fill out all sections in the template.

## Logging

- After solved a puzzle part, append a single line (per part solved) to the log file `agent_log.md`:
    - template: `[{date-time}] solved part {P} for [Year {YYYY} Quest {D}](src/ec{YYYY}/ec{YYYY}q{DD}.rs)`, where `{P}` is the part number. For Story puzzles (Year 1 to 4), write `Story` instead of `Year`.
    - `{date-time}` format is `YYYY-MM-DD HH:MM`, it is the current local time.

## Note

Canonical skills are stored in `.agents/skills/`,  other folders (`.claude/`, `.gemini/`, `.github/`) are only symlinks/copies generated by a build script, edit only the canonical files.
