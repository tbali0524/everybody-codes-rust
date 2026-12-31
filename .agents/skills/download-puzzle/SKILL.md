---
name: download-puzzle
description: Download an Everybody Codes (EC) puzzle's statement and its input. Use this skill when the user asks to download or get a puzzle or quest, and also if you work on solving a puzzle, but you don't have the statement and input stored in the local repo yet.
---

# High-level instructions

1. Open EC webpage for the puzzle
2. Save the puzzle statement to file
3. Extract and save example inputs
4. Save the puzzle input to file

For the correct local filenames and locations refer to the "Repo structure" section in the agent instructions.

Detailed steps below.

## Open EC webpage for the puzzle

- For regular (event) puzzles, open the web page [ec-puzzle-page](https://everybody.codes/event/{YYYY}/quests/{D}), where `{YYYY}` is the puzzle __Year__ and `{D}` is the puzzle __Day__ with no leading zero for day.
- For Story puzzles, open the web page [ec-puzzle-page](https://everybody.codes/story/{S}/quests/{D}), where `{S}` is the Story number (1 to 4) and `{D}` is the puzzle __Day__ (1 to 3) with no leading zero. For story puzzles, use the story number 1, 2, 3, etc as the year `{YYYY}` in the local filename and other templates and when calling the CLI runner.
- For the EC URLs, the Day is not padded to two digits, but it is padded in the local filename conventions.
- The user must be logged in.
- The user is logged in if the page has a `[Log Out]` menu item in the top row, and not logged in if it has a `[Log In]` menu item.
- __Get the session cookie__: Check if there is a saved session cookie in `.ec_session_cookie` in the repository root. If yes, send it with all subsequent http requests to the `Everybody codes` site with `Cookie: everybody-codes={value}` header. If not, ask the user to log in manually and save it into that file. The file contains only the cookie `{value}`.
- Never print, echo, or store the cookie in any other file, reports, logs, etc. Never commit the cookie in the repo. (The file is already in `.gitignore`.)
- Confirm the response is the actual puzzle page and not a login/error page before writing files.

## Save the puzzle statement to file

- First check whether the statement file already exists. If it exists and contains all puzzle parts (both parts except the last day in the season which has only 1 part.), then skip this step entirely. If it exists but contains only Part 1 description, then append Part 2 description to the file if it is already available on the page. If it exists but contains only Part 1 and 2 descriptions, then append Part 3 description to the file if it is already available on the page.
- Do not copy the page menu, Part 1 description starts from line `Quest {D}: {Title}` line, followed by an illustration and a `Part I` line. Copy these lines as well (but not the illustration).
- If Part 1 is not yet solved, Part 1 description ends before a line `Your answer ...` plus a submit button. Do not copy this line.
- If Part 1 is already solved, Part 1 description ends before line `Part I solved with answer:...`. Do not copy this line.
- If Part 1 is already solved, Part 2 description starts from line `Part II`. Copy this line as well.
- Do not append Part 2 description if it is already present in the file.
- If Part 2 is not yet solved, Part 2 description ends before a line `Your answer ...` plus a submit button. Do not copy this line.
- If Part 2 is already solved, Part 2 description ends before line `Part II solved with answer:...`. Do not copy this line and any lines below.
- If Part 2 is already solved, Part 3 description starts from line `Part III`. Copy this line as well.
- Do not append Part 3 description if it is already present in the file.
- If Part 3 is not yet solved, Part 3 description ends before a line `Your answer ...` plus a submit button. Do not copy this line.
- If Part 3 is already solved, Part 3 description ends before line `Part III solved with answer:...`. Do not copy this line and any lines below.
- Preserve existing statement content and line endings.
- The puzzle __Title__ can be found in the first line of the Part 1 description: `Quest {D}: {Title}`. Write this title in the `title` field in the `metadata()` function of the solution code when creating solution code.

## Extract and save example inputs

- Read the statement and extract any example inputs and save them in local file(s). Skip this step if the example input files already exist and non-empty. There can be separate example input for each puzzle parts.
- Example input naming: `input/{YYYY}/ec{YYYY}q{DD}p{P}ex{N}.txt`, numbered in the same order as in the statement.
- Copy code blocks exactly, preserving internal blank lines/whitespace.
- Create one file per example and map each to the corresponding example_solutions entry.

## Save the puzzle input

- There can be separate example input for each puzzle parts. Skip this step if the input file already exists and is non-empty.
- __Get the session cookie__: Check if there is a saved session cookie in `.ec_session_cookie` in the repository root. If yes, send it with all subsequent http requests to the `Everybody codes` site with `Cookie: everybody-codes={value}` header. If not, ask the user to log in manually and save it into that file. The file contains only the cookie `{value}`.
- Never print, echo, or store the cookie in any other file, reports, logs, etc. Never commit the cookie in the repo. (The file is already in `.gitignore`.)
- __Get the seed value__: Send a GET request to: [https://api.everybody.codes/user/me] and read the `seed` value. The `{SEED}` is constant for the user, so you need to get it only once.
- __Get the encoded input__: Send a GET request to: [https://everybody.codes/assets/{YYYY}/{D}/input/{SEED}.json], where the Year and Day are not padded. The response will return encoded input notes for all 3 parts of the given puzzle in json with keys 1, 2 and 3.
- __Get the AES key__: Send a GET request to [https://api.everybody.codes/event/{YYYY}/quest/{D}], where the Year and Day are not padded. You will receive the AES keys required for decoding (for the parts you solved). Each part of each Quest has a different key.
- __Decrypt__ the encoded input with the AES key and save result to a local file in `input/{YYYY}/` subfolder. Filename convention is `ec{YYYY}q{DD}p{P}.txt`. where `{P}` is the part number (1, 2 or 3). Use the reusable standard-library Python decoder in [.agents/skills/download-puzzle/references/decode.py]: pass the key and either the encrypted hex string, a file containing it, or `-`/stdin (recommended for large inputs), plus an optional output file:
    - `python .agents/skills/download-puzzle/references/decode.py "<AES_KEY>" "<ENCRYPTED_HEX>" "input/{YYYY}/ec{YYYY}q{DD}p{P}.txt"`
    - The key is UTF-8 encoded and the IV is its first 16 bytes, matching [.agents/skills/download-puzzle/references/decode.java].

## Logging

- After downloading a puzzle statement part, append a single line (per part downloaded) to the log file `agent_log.md`:
    - template: `[{date-time}] downloaded statement part {P} for [Year {YYYY} Quest {D}](statements/{YYYY}/ec{YYYY}q{DD}.statement.txt)`, where `{P}` is the part number. For Story puzzles (Year 1 to 4), write `Story` instead of `Year`.
    - `{date-time}` format is `YYYY-MM-DD HH:MM`, it is the current local time.

## Note

Canonical skills are stored in `.agents/skills/`,  other folders (`.claude/`, `.gemini/`, `.github/`) are only symlinks/copies generated by a build script, edit only the canonical files.
