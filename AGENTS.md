# Repository Guidelines

## Project Structure & Module Organization
- `Cargo.toml`: Rust crate metadata and dependencies (`serde`, `serde_json`).
- `src/main.rs`: Single-binary CLI (`otl`) that parses Sidekick Plus `.OTL` files and prints JSON, text, or canonical dumps; also an `.OTL` writer (`serialize_tree_to_otl`), so far used by the tests.
- `about_skplus/cmds_key_mappings.md`: the Outliner's commands and keys, transcribed from the 1988 handbook; `make skpdoc` renders it to PDF.
- `about_skplus/otl_file_format.md`: the `.OTL` format in full, with the evidence for each part (SKPlus's load/save code, the real files, runs of the real program). Change the parser or writer only in step with it.
- `testdata/skplus_features.OTL`: a small outline that SideKick Plus 1.00A loaded and saved back byte for byte; the tests read and re-write it.
- `tools/`: for questions about SideKick Plus itself; all need `tools/skplus-setup.sh` run once, read `~/SKPLUS` (or `$SKPLUS_DIR`) without changing it, and write only under `target/skplus/`.
  - `skplus-run.sh NAME INPUT.OTL [KEY...]`: runs the real outliner off screen (DOSBox on a private Xvfb) on a file, sends it keys, keeps the file it saves and two screenshots. `skplus-keys.py` is its key sender.
  - `skplus-cases.py`: writes the test outlines behind the format document's "Run" table and prints the run for each.
  - `skdis.py dis|refs|xref`: disassembles the outliner's code segment in `SKPOTL.EXE`, `SKPLUS.EXE` or `SKMAIN.BIN`.
- `watch-otl.sh`: Dev helper to watch `.OTL` files, show zero-context diffs of `--canon`, and archive snapshots to `.otl-archive/`.
- `target/`: Build artifacts (ignored by Git). Temporary `.otl-watch/` and `.otl-archive/` may appear next to watched files.
- `README.md`: Background and roadmap. No separate library modules yet.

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

## Testing Guidelines
- Unit tests live under `#[cfg(test)]` at the end of `src/main.rs`: text packing, parsing, tree building, a golden `--canon` test, what is rejected, and byte-for-byte `.OTL` → tree → `.OTL` round trips, one of them on `testdata/skplus_features.OTL`. Run with `cargo test` (or `make check`).
- Two tests are `#[ignore]`d: `roundtrip_real_dir` (run by `make roundtrip`), which must reproduce every complete file byte for byte or differ only by spaces SKPlus left unfolded, and `generate_sample_tree_otl`, which writes a sample `.OTL` under `target/` to open in SKPLUS.
- Keep tests deterministic (normalize CRLF to LF as the app does).

## Commit & Pull Request Guidelines
- Commits: concise, imperative present. Examples: "improve --canon output", "recognize A_HASKIDS", "add --text option". Limit subject to ~72 chars; add a body if rationale is non-obvious.
- PRs: include a clear description, sample input and before/after snippets (e.g., `--canon` diff), flags used (`--validate`, `--show-cursor`, etc.), and any linked issues.
- CI hygiene: run `cargo fmt`, `cargo clippy`, and `cargo test` locally before opening.

## Security & Configuration Tips
- The tool reads untrusted `.OTL`; bounds checks exist, but avoid committing sample binaries with sensitive data. A file without the `1A 93` magic or without its closing `1A` is an error (exit 1), which is how `watch-otl.sh` tells an unfinished write.
- `watch-otl.sh` env: `OTL_ARCHDIR` to set archive location; `ALWAYS_ARCHIVE=1` to archive even when canonical is unchanged.
