# Repository Guidelines

## Project Structure & Module Organization
- `Cargo.toml`: Rust crate metadata and dependencies (`serde`, `serde_json`, `crossterm`, `ratatui`, and `rustix`, which crossterm brings in anyway, for one timed wait). One library and two programs; `cargo run` runs `otl`.
- `.cargo/config.toml`: whatever cargo runs (the tests, `cargo run`) gets at most 4 GB of memory, through `prlimit`. A test that allocates without end then fails by itself; one without the limit took 109 GB and brought the terminal down with it. Keep it, and run a test binary by hand the same way.
- `src/lib.rs`: the library both programs share. Nothing in it knows about a terminal.
  - `src/format.rs`: the `.OTL` reader (`parse_otl`, `build_tree`) and writer (`serialize_tree_to_otl`).
  - `src/key.rs`: a key press, named as the handbook names it (`kp+`, `c-i`, `a-enter`); two modifiers held at once are written `ca-=`.
  - `src/outline.rs`: the outline as the editor holds it (`Editor`) and SKPlus's commands on it. Keys go in by name, rows of text for the window come out. Its test replays every case under `testdata/cases/`.
  - `src/note.rs`: a note while its window is open (`Note`): what SKPlus's Notepad does with the keys that move, type and delete, the margin and its limits. `Editor` holds the open one and hands it the keys.
- `src/main.rs`: the `otl` CLI, which parses Sidekick Plus `.OTL` files and prints JSON, text, or canonical dumps.
- `src/bin/otled/`: `otled`, the editor that is to work as the SKPlus outliner does. So far (`otled FILE.OTL`) it moves through an outline, opens and closes headlines, edits the text inside a headline, makes, cuts, joins, deletes, promotes, demotes and moves headlines, opens and edits a headline's note, and saves; it has no blocks, clipboard or search yet. `otled --keytest` asks for SKPlus's keys and says how each arrived.
  - `app.rs`: the screen (Ratatui) and the key loop: one status line at the top (file, changed dot, Insert, what `otled` says or asks, line and level) and the outline below it, or the open note in the outline's place (then the headline's text for the file, line and column). `Look` is the one table of styles: the bar on the cursor's headline (a band between the terminal's two colors, or reverse video), the marks, the changed dot, a refusal, the status line's rules. Text and background are the terminal's own.
  - `file.rs`: the outline's file: `NAME.BAK` before a session's first save, write beside the file and move over it, notice a change on disk.
  - `term.rs`: takes the terminal (raw mode, its second screen, kitty keyboard protocol with every key reported as a code) and turns crossterm's events into the library's keys. `Session::colors` asks the terminal for its text and background colors (OSC 10 and 11), before the first key is read.
- `about_skplus/cmds_key_mappings.md`: the Outliner's commands and keys, transcribed from the 1988 handbook; `make skpdoc` renders it to PDF.
- `about_skplus/outliner_behavior.md`: what the outliner does where the handbook does not say, taken from the recorded cases. Read it before writing a command; add to it with each new recording.
- `about_skplus/otled_differences.md`: the one list of places where `otled` departs from SKPlus on purpose. Anything else that differs is a bug. Its last section, "Copied for now, though it looks wrong", is the list of what `otled` copies although it looks like a mistake in SKPlus, or is not what the handbook says: the places where it is to depart later. When a recording shows another such thing, copy it and add it there.
- `about_skplus/otl_file_format.md`: the `.OTL` format in full, with the evidence for each part (SKPlus's load/save code, the real files, runs of the real program). Change the parser or writer only in step with it.
- `testdata/skplus_features.OTL`: a small outline that SideKick Plus 1.00A loaded and saved back byte for byte; the tests read and re-write it.
- `tools/`: for questions about SideKick Plus itself; all need `tools/skplus-setup.sh` run once, read `~/SKPLUS` (or `$SKPLUS_DIR`) without changing it, and write only under `target/skplus/` (the recorder also under `testdata/cases/`). Keys are named as the handbook names them, one key to a token: `down kp+ c-k l text:hello`.
  - `skplus-run.sh NAME INPUT.OTL [KEY...]`: runs the real outliner off screen (DOSBox on a private Xvfb) on a file, sends it keys, keeps the file it saves and two screenshots; `new` in place of `INPUT.OTL` starts it without a file. DOSBox gets a key map without its own keys, so that `a-enter` reaches SKPlus. `skplus-keys.py` is its key sender.
  - `skplus-record.sh [-n] CASE INPUT.OTL KEY...`: records such a run as a test case in `testdata/cases/CASE/` (see Testing Guidelines). With `-n` the case ends in a note's window: the screen is that window's, and the file is saved after `esc` has closed it, since `f2` does nothing there.
  - `skplus-screen.py read SHOT.png...`: SKPlus's screen as text, from screenshots; `skplus-font.txt` holds the character shapes it matches (`learn` rebuilds it).
  - `skplus-cases.py`: writes the test outlines behind the format document's "Run" table and behind the recorded cases, and prints the run for each; `tools/skplus-cases.py | grep skplus-record | sh` records every case again (about 15 s each).
  - `skdis.py dis|refs|xref`: disassembles the outliner's code segment in `SKPOTL.EXE`, `SKPLUS.EXE` or `SKMAIN.BIN`.
- `watch-otl.sh`: Dev helper to watch `.OTL` files, show zero-context diffs of `--canon`, and archive snapshots to `.otl-archive/`.
- `target/`: Build artifacts (ignored by Git). Temporary `.otl-watch/` and `.otl-archive/` may appear next to watched files.
- `README.md`: Background and roadmap.

## Build, Test, and Development Commands
- Makefile (preferred):
  - Build: `make build` (use `RELEASE=0` for debug). Binary path: `make binpath`.
  - Run: `make run ARGS='--canon path/to/file.OTL'`
  - JSON: `make json FILE=path/to/file.OTL`
  - Canon diff: `make diff PREV=prev.OTL CURR=curr.OTL CURSOR=1`
  - Watch: `make watch [OTLDIR=<file|dir>] [ARGS='--validate']` (default `~/SKPLUS`; needs `inotifywait`, `diff`, `awk`).
  - Round-trip: `make roundtrip` reads, re-writes and compares every `.OTL` under `~/SKPLUS` (or `$OTL_SRC_RO_DIR`); it writes only under `target/`.
  - Hygiene: `make check` (fmt + clippy + test). See all: `make help`.
- Cargo (alternative): `cargo build --release`, `cargo run -- --canon file.OTL`, `cargo fmt --all`, `cargo clippy -- -D warnings`, `cargo test`.

## Coding Style & Naming Conventions
- Rust 2021 edition; idiomatic Rust.
- Format with `rustfmt` before pushing; keep warnings at zero with `clippy`.
- Naming: types `CamelCase`, functions/vars `snake_case`, modules `lowercase`.
- Keep `main.rs` focused on CLI/IO; prefer small pure helpers for parsing/rendering.
- Write American English (color, behavior) in code, docs and commit messages.
- What the editor does is taken from the real program, not from memory or the handbook alone: record SKPlus with `tools/skplus-run.sh` first.

## Testing Guidelines
- Unit tests live under `#[cfg(test)]` at the end of each source file. `src/format.rs`: text packing, parsing, tree building, what is rejected, and byte-for-byte `.OTL` → tree → `.OTL` round trips, one of them on `testdata/skplus_features.OTL`. `src/main.rs`: a golden `--canon` test. `src/key.rs` and `src/bin/otled/term.rs`: key names; `term.rs` also what a terminal answers when asked for its colors. `src/outline.rs`: replays every recorded case (below), and tests what no recording has: the length limit, typed characters, extra keys, marks, and that no run of random keys, in the outline and in a note, leaves an outline that is not sound. `src/note.rs`: a note's lines, a line indented beyond the margin, what a note holds, and random keys in a note, each of which may add only so much. `src/bin/otled/app.rs` and `file.rs`: the screen as drawn, with the style of each cell, saving, leaving and the questions, without a terminal. Run with `cargo test` (or `make check`).
- Two tests are `#[ignore]`d: `roundtrip_real_dir` (run by `make roundtrip`), which must reproduce every complete file byte for byte or differ only by spaces SKPlus left unfolded, and `generate_sample_tree_otl`, which writes a sample `.OTL` under `target/` to open in SKPLUS.
- Keep tests deterministic (normalize CRLF to LF as the app does).
- `testdata/cases/CASE/` is one recording of the real SKPlus, made by `tools/skplus-record.sh`: `in.OTL` (the outline it was given; none when SKPlus was started without a file), `keys.txt` (the keys, one to a line), `out.OTL` (what it saved on `f2` after the last key) and `screen.txt` (its screen after the last key, with the cursor's cell and the rows that have a colored background). A screen can end with one of SKPlus's boxes over the window's corner ("Cannot demote here", a question); the replay then compares the box's words too. A screen can also end in a note's window (recorded with `-n`, and listed in `RECORDED_IN_NOTE` in `tools/skplus-cases.py`); the replay then compares the note's rows, its line and column, its dot, typing mode and cursor, and the file after `esc`. The editor's commands must replay each case to the same file and the same window, with the same "changed" dot, typing mode and box (`recorded_cases_replay` in `src/outline.rs`); record the case before writing the command, and list it in `tools/skplus-cases.py`. The cases where `otled` departs from SKPlus on purpose are named in that test's `DIFFERENT_ON_PURPOSE`, each with what is to differ (the file, the rows, the cursor, the line and column, the "changed" dot); such a case must differ in that and in nothing else. Each stands for an entry in `about_skplus/otled_differences.md`.

## Commit & Pull Request Guidelines
- Commits: concise, imperative present. Examples: "improve --canon output", "recognize A_HASKIDS", "add --text option". Limit subject to ~72 chars; add a body if rationale is non-obvious.
- PRs: include a clear description, sample input and before/after snippets (e.g., `--canon` diff), flags used (`--validate`, `--show-cursor`, etc.), and any linked issues.
- CI hygiene: run `cargo fmt`, `cargo clippy`, and `cargo test` locally before opening.

## Security & Configuration Tips
- The tool reads untrusted `.OTL`; bounds checks exist, but avoid committing sample binaries with sensitive data. A file without the `1A 93` magic or without its closing `1A` is an error (exit 1), which is how `watch-otl.sh` tells an unfinished write.
- `watch-otl.sh` env: `OTL_ARCHDIR` to set archive location; `ALWAYS_ARCHIVE=1` to archive even when canonical is unchanged.
