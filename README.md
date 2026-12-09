# OTL - "Sidekick Plus" Outliner file decoder

[![check](https://github.com/fwmechanic/otl/actions/workflows/check.yml/badge.svg?branch=master)](https://github.com/fwmechanic/otl/actions/workflows/check.yml)

Provide comprehension of the file format (extension .OTL) used by the (circa 1988) Borland MS-DOS "Sidekick Plus" Outliner (called Outlook).

# Build & Dev

- Build: `make build` (use `RELEASE=0` for debug). Binary: `target/(release|debug)/otl`.
- Run: `make run ARGS='--canon path/to/file.OTL'`
- JSON: `make json FILE=path/to/file.OTL`
- Diff: `make diff PREV=prev.OTL CURR=curr.OTL` (`otl --diff OLD NEW`): the two versions as one outline, with a mark on each line that differs: `<` moved away, `>` moved here, `~` changed (text, level or note), `-` gone, `+` new. Matching repeated titles uses their notes and levels first; the cursor's place, what is open and what is marked are left out.
- History: `make history FILE=path/to/file.OTL [FIND=text]` (`otl --history FILE [--find TEXT]`): the saves of a file, newest first, from the versions `otled` kept in `.kbackup` beside it: when each version was written, how many headlines the save added (`+`), took away (`-`) and changed or moved (`~`), and the first one it took away. With `--find`, only the saves in which a headline with that text came, went or changed. Given several files (`otl --history a.OTL b.OTL ...`), those are the versions, oldest first.
- Watch: `make watch [OTLDIR=<file|dir>] [ARGS='--validate']` (default `~/SKPLUS`; needs `inotifywait`, `diff`, `flock`). A new file or changed bytes create a binary snapshot and a full canonical dump. The displayed diff omits note bodies.
- Round-trip: `make roundtrip` reads, re-writes and compares every `.OTL` under `~/SKPLUS` (or `$OTL_SRC_RO_DIR`); it writes only under `target/`.
- Hygiene: `make check` (fmt + clippy + test). Clippy checks the test targets too. All targets: `make help`.
- Editor: `cargo run --release --bin otled -- FILE.OTL`. So far it moves through the outline, opens and closes headlines (`kp+`, `kp-`, `c-kp+`, `c-kp-`, or `a-=`, `a--`, `ca-=`, `ca--` without a keypad), edits the text inside a headline, makes, cuts, joins, deletes, promotes, demotes and moves headlines, and opens a headline's note (`f9` or `kp*`; `esc` closes it), all with SKPlus's keys; it saves on `f2` and leaves on `esc`. Every save keeps the version it replaces as `.kbackup/NAME.OTL.YYYYMMDD_HHMMSS` beside the file, as k_edit does. A paste from the host's clipboard (`c-v`, or the terminal's own paste) goes into the headline's text, or, if it has several lines, into its note; a pasted character that an .OTL file cannot hold (the file's characters are code page 437's) goes in in its plain form, as `iconv` has it: `"` for a quote of another kind, `EUR` for the euro sign, `?` for one that has none; `c-c` copies the headline or the open note out. `c-k w` writes the marked block, or while a headline is hoisted that headline and those under it, to a new .OTL file, and never over a file that is there. SKPlus's command on the first, *Go to Next Screen*, is on `a-c`; its command on the second, *Options Insert Mode*, is on no key: typing always inserts, and otled has no overwrite mode. A headline whose note holds a web address (`http://`, `https://`), a `file://` address or the path of a file (a word that starts with `/` or `~/`) shows `↗`, and `a-u` opens it (through `xdg-open`: an address in the browser, a file with the program the desktop has for it); a pasted address can go straight into the note, without its `?...` tail if you say so. A word with two or more capitals (`WikiWord`, `OTL`) is a WikiWord: wherever it stands it is drawn in amber once a headline begins with it (with an amber line under it until then; `OTLED_WIKI_COLOR` names another color), and `a-u` with the cursor in it goes to that headline, or offers to make one; `a-left` goes back to where you came from and `a-right` forward again, as in a browser. `a-bksp` takes back the latest change to the outline, whatever it was (a deleted headline with all under it, a join, a move, a paste, a replacement), and pressed again the one before it; `as-bksp` puts it back. In a note's window the two keys do the same for the note. SKPlus's own undo of one headline's text (`c-q l`) is not in otled. `a-[` hoists the cursor's headline: it and those under it are the whole outline for a while, for every command and for a search, and `a-]` leaves the hoist; the file always holds the whole outline. `c-k [` hoists the marked block: its headlines from anywhere in the outline show alone, each with those under it, and are worked on there as anywhere, but for what would cross from one of them to another, which is refused. A word in a headline that begins with `@` can be a time tag: a day (`@261209` is December 9, 2026: the year has two digits, and `@20261209` is read too; with a time `@261209_1500`), a deadline (`@<261209`: before that day) or its opposite (`@>261209`: not before it), business hours (`@bh`, or `@bhe` for the East's), a season (`@spring`), or the mark of a done headline (`@!261209`); a tag is drawn in cyan, and a word that is none stays plain. With the cursor on a tag the status line says what it is worth now (`deadline Fri Dec 11: 4d away`). A typed `@wed`, `@tomorrow` or `@12/9` becomes its date at the next space (`@<wed` a deadline's), and `a-x` marks the cursor's headline done or takes the mark away. `a-f` lists the filters (Now, Today, This week, Overdue, Done this week) and shows the headlines that the chosen one finds, each with those under it, as `c-k [` shows the block's; there a tag is green if it holds and red if it does not, and `a-r` runs the filter again. `f7` and `f8` mark a block of headlines, `c-k l` a single line; `c-k c` copies the block to after the cursor's headline, `c-k v` moves it there, `c-k y` deletes it. `a-h` lists the headlines that saves took away, newest first, and `enter` there brings one back, with those below it and their notes, where it was. `c-d` types the date, the time and the weekday (`20261205_1254 Sat`), and `c-q u` starts a new headline with them at the outline's end. `c-q f` finds a text in the headlines and their notes from the cursor on, `c-l` finds the next place, `c-q a` replaces, asking at each place to the outline's end (at its question `a` replaces from there on without asking again, and `q` ends), and `c-q o` sets how (capitals, from the top or from the cursor, notes or not, whole words, hidden headlines, the marked block). A place in a note shows in the note's window; `esc` closes it and `c-l` goes on from there, and the same keys work inside a note. `f1` lists the keys. Sorting a block and the search for words that sound alike are not built yet. It needs a terminal with the kitty keyboard protocol (WezTerm with `enable_kitty_keyboard = true`); `otled --keytest` asks for the SKPlus outliner's keys one at a time and says how each arrived.

**Opening the same outline twice.** The first `otled` session can edit.
A second opens the last saved outline with **Read-only** on the status line.
You can browse, search, copy text, and export to a new file. To edit the
latest version, close the writer and reopen the outline. An empty file such
as `.work.OTL.lock` stays beside `work.OTL`. Leave it there. The system
releases the lock when the writer exits, even after a crash.

# File format

`about_skplus/otl_file_format.md` describes the format in full, with the
evidence for each part: SideKick Plus's own load and save code, the files
under `~/SKPLUS`, and test files run through the real program.
`testdata/skplus_features.OTL` is one of those test files.

`about_skplus/outliner_behavior.md` says what the outliner does where the
handbook does not, and `about_skplus/otled_differences.md` where `otled`
departs from it on purpose.

To ask SideKick Plus itself, after `tools/skplus-setup.sh` (once):

- `tools/skplus-run.sh NAME INPUT.OTL [KEY...]` runs the real outliner off
  screen on a copy of a file, sends it the keys, and keeps what it saves and
  shows under `target/skplus/out/`.
- `tools/skplus-record.sh CASE INPUT.OTL KEY...` records such a run under
  `testdata/cases/` as a test case the editor must replay: the saved file,
  and the screen as text.
- `tools/skplus-cases.py` lists the runs the format document and the recorded
  cases rest on.
- `tools/skdis.py` disassembles the outliner's code.

# Storytime

As someone who *actually used* DOS-era outliners (and found them VERY
useful, and lamented their passing from the scene), I have periodically pined
for them over the ensuing decades, and have even taken stabs over the past
4-5 yearrs at running Grandview 2.0 in DOSbox, and found it partially
satisfying, but not compelling, in light of the integration challenges any
DOSbox-hosted app presents (primarily, lack of host-OS-clipboard
integration).

Aside: in the past month (25.07), I tried using `Logseq` which was touted as
one of the mainstream OSS "desktop" apps maintaining the legacy of DOS-era
outliners (or perhaps more accurately as a inheritor of the later
extrapolations of the direction taken by GV2: PIM = outliner w/spreadsheet?).
The experience (running a 5yo app that appears to be somewhat popular) was
poor.  And as a recovering C/C++ dev & firmware engineer, I took a dim view
of the code bloat associated (to provide minimal functionality), which took
contributing to that project off the table as a possible direction for me.

In some respects I found the Sidekick Plus outliner (I'll call it SKPOTL)
superior: simplicity (vs GV2 which added a bunch of PIM features which I
never used) and (of all things) outline expand/collapse commands which work
incrementally (vs GV2's which are "all levels at once"), plus a different
"note editing" mode which might be more intuitive.  But it had been so very
long since I had used SKPOTL, that most of my memories of actual capabilities
beyond that had faded almost into oblivion.

Days ago I ran SKPOTL for the first time in DOSbox (on Linux).  While I'm
still toying with whether to actually use SKPOTL in anger, the answer depends
in part on whether an ability to import and export data in .OTL files to the
2025 world can be devised.  The creation of this simple utility, written with
gpt-5's help, which (fully?) comprehends the .OTL file format, solves (albeit
clumsily) the export problem.

However, the more I use SKPOTL in DOSbox, and with this repo's capability
established, I think the path of less resistance might be to recreate the
SKPOTL app as a Rust TUI app (using https://github.com/ratatui/ratatui?):

Cons:
 - WTF???  Recreating org-mode/logseq/Workflowy (with far far fewer features)?

Pros:
 - it appears to be a feasible 1-person part-time, AI-assisted project.
 - low bar: SKPOTL file format is fairly simple but seems capable of supporting most needs "as is", and "support" for it is already almost done.
 - ratatui is likely to be a complete solution to the TUI dev challenge.
 - Another rust crate is sure to offer host-OS-clipboard integration.

Base Feature-list:
 - OTL file read/write
 - import/export foreign structured content types, e.g. markdown (JSON?).
 - TUI rendering of OTL file.
 - Headline-text editing
 - Headline (OTL structure) modify-in-place commands (eg collapse/expand)
 - Headline (OTL structure) reorganization commands (eg move tree)
 - Note-text editing
 - host-OS-clipboard integration.

Extra Feature-list:
 - URL recognition (hiding) and "execution" (`xdg_open`/`start`?)


```
                                                      ch8 Outlook                         ch7 Notepad
                                                      |       Outlook Cmd Diagram          |
                                                      |       |   ch13 Installing          |
                                                      |       |   |       ch14 Changing    |
                                                      |       |   |       |       ch15 DYO |
                                                      |       |   |       |       |        |
cutpdf Borland.Sidekick.Plus.Owners.Handbook.1988.pdf 145-172,444,317-354,359-360,411-414,125-144
```
