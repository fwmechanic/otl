# Where otled differs from the SKPlus outliner, on purpose

`otled` is to work as the outliner of SideKick Plus 1.00A does: the same keys,
the same result in the file, the same arrangement on the screen. What the real
program does is recorded under `testdata/cases/` and described in
`outliner_behavior.md`. This is the one list of the places where otled departs
from it by intent. Anything else that differs is a bug.

The last section is the other list: what otled copies although it looks wrong
in SKPlus. Those are the places where it is likely to depart next.

## Keys SKPlus does not have

| Key | Does |
|-----|------|
| `a-=` | *Headline Open One Level*, as `kp+` |
| `a--` | *Headline Close One Level*, as `kp-` |
| `ca-=` | *Headline Open All Levels*, as `c-kp+` |
| `ca--` | *Headline Close All Levels*, as `c-kp-` |
| `c-k q` | leave without saving; asks "Abandon changes? (Y/N)" if the outline changed |

The first four are for a keyboard without a numeric keypad.

## The file

- The file is named on the command line (`otled FILE.OTL`); SKPlus asks for it.
  A file that does not exist starts a new outline, as in SKPlus.
- Before a session's first save, the file as it was is copied to `NAME.BAK`.
  SKPlus keeps no backup.
- A save writes a new file beside the old one and moves it over, so that a
  crash in the middle leaves the old file whole. SKPlus writes in place.
- If the file was changed by something else since otled read or saved it, a save
  asks before overwriting it. SKPlus does not look.
- Marks (attribute bit 04h) are written back as read. SKPlus drops the marks of
  a file it loads unless *Block Mark Hide/Display* is given before the save;
  otled has no block commands yet and would otherwise lose them.
- A space that SKPlus left unfolded where a headline's text straddled two pages
  of its heap is folded like any other (one byte shorter, read back the same).
  See "Text" in `otl_file_format.md`.

## A headline's text

- A headline holds 254 characters. SKPlus lets a 255th in when it is typed
  before the headline's end, saves it, and loses it at the next load
  (`type-limit-insert`, `type-limit-full-insert`); otled refuses it, so that
  what is saved is what comes back.
- A character that is refused is not shown. SKPlus draws it at the cursor's
  farthest place although the headline does not have it (`type-limit-append`,
  `char-right-260-type`).
- A refused character is named on the bottom line, with the reason: the
  headline is full, or the character is not in code page 437, which is all an
  .OTL file can hold. The curly quotes and long dashes that a paste brings are
  taken as the plain ones.

## What counts as a change

The dot for a changed outline comes on, and `esc` saves, only after a command
that left a headline's text or the outline's shape other than it was. SKPlus
counts these as changes too, though they change nothing:

- `del` at the end of a headline's text or beyond it (`delete-char-at-end`,
  `col-past-end-delete`, `no-join-on-del`, `no-join-on-del-wordstar`);
- `bksp` beyond the end, which only moves the cursor
  (`col-past-end-delete-before`);
- a space or `c-i` at the end, which is not kept (`trail-type`,
  `trail-type-home-end`, `trail-type-leave-and-back`, `tab-at-end`);
- `c-q l` with nothing to take back (`undo-nothing`, `undo-after-save`);
- `bksp` at the start of a headline that is too long to join the one above
  (`join-before-254`, `join-before-255`, `join-before-256`,
  `join-before-too-long`);
- N at "Delete hidden headlines (Y/N)?" (`delete-headline-closed-no`).

## The outline's shape

- At "Delete hidden headlines (Y/N)?" `esc` is a No, as at otled's own
  questions. SKPlus takes only Y or N there
  (`delete-headline-closed-other-key`).
- Marks go with the text: both parts of a marked headline cut in two with
  `enter` are marked, and a headline joined from a marked one is marked. In
  SKPlus the marks of a loaded file are gone by then (see "The file").

## The screen

- No frame at the sides, no key legend, no clock and no outline number: a top
  line (file, "Line n Level n"), the outline, a bottom line (SKPlus's dot for
  a changed outline, Insert unless typing overwrites, and what otled has to
  say or ask).
- What SKPlus says in a box over the window's corner ("Cannot demote here",
  its question before it deletes hidden headlines) is on the bottom line, with
  the cursor after it. As in SKPlus, the next key only takes a "Cannot"
  message away.
- The window is as large as the terminal, not 45 rows of 78 columns.
- A window that a long headline has moved sideways is back at the outline's
  left edge as soon as the cursor's column shows there: after `home`, and
  going left once the cursor is in what an unmoved window shows. SKPlus's
  window only follows the cursor, which stops two columns from its left edge.
  So after `home` it is still one column or more away, and headlines of a
  higher level are cut off at the left, "top one" showing as "p one"
  (`wide-end-home`, `wide-end-up-home`, `wide-end-file-start`).
- The terminal's own colors; the bar on the cursor's headline is reverse video.
- *Headline Indentation* is the option `--indent N`, not a menu entry.

## Not built

otled does what the outliner does with headlines: it moves through them,
opens and closes them, edits their text, and makes, cuts, joins, deletes,
promotes, demotes and moves them.

Version 1 leaves out: notes (kept and marked, but not opened), blocks, search,
Insert File, Write, Print, numbering, line drawing, date and time, several
outlines at once, Browse mode, `c-w`/`c-z`, `c-home`/`c-end`, `c-q-p`, the
menus and the help. A key for one of these says so on the bottom line.

## Copied for now, though it looks wrong

The real program is the spec, so otled does all of this as SKPlus does. But
each looks like a mistake, or is not what the handbook says, or is not what
one expects of an outliner. When a recording shows another such thing, it is
copied and added here. When otled departs from one, the entry moves up into
the lists above and its recordings into `DIFFERENT_ON_PURPOSE`.

Not what the handbook says:

- `del` at the end of a headline's text does not join the next headline to
  it. The handbook says it does, as `c-t` there does (`no-join-on-del`,
  `no-join-on-del-type`).
- `c-t` at the end joins the next headline also when that one has hidden
  headlines, which the handbook says prevent it (`join-next-closed`,
  `join-next-kids`).

Looks like a mistake:

- Two headlines join only if they have at most 253 characters together, one
  less than a headline holds (`join-next-253`, `join-next-254`,
  `join-before-253`, `join-before-254`).
- `bksp` at the start of a headline that cannot join the one above, for their
  length or because both have a note, still takes the cursor to the end of
  the upper headline (`join-before-too-long`, `join-before-both-noted`).
- When the outline's last headline is deleted, an empty headline is put at
  the outline's end on the top level, whatever level the deleted one had
  (`delete-headline-last`, `delete-headline-closed-last-yes`).
- An outline without headlines, which a file can hold, takes no key at all:
  it can never get a headline (`show-empty-keys`, `empty-type`,
  `enter-empty`).
- The file holds which headline the cursor was on, and a load does not use
  it: the cursor is on the first headline every time (`load-cursor-bit`,
  `load-cursor-bit-hidden`).
- `left`, `right`, `home`, `end`, `ins` and `del` leave a headline's changes
  open to `c-q l`; the Ctrl keys that do the same things (`c-s`, `c-d`,
  `c-q s`, `c-q d`, `c-v`, `c-g`) make them final
  (`undo-after-moving-in-line`, `undo-after-wordstar-left`,
  `undo-after-delete-char`, `undo-after-wordstar-delete`).
- After "Cannot promote here" and the like, the next key only takes the
  message away, whatever key it is (`box-then-key`, `box-then-type`). In
  SKPlus the message is in a box over the outline; in otled it is on the
  bottom line and covers nothing.

Not what one expects of an outliner:

- A new headline takes over the headlines under the cursor's: after `enter`
  at the end of an open headline they are under the new one, and after
  `a-enter` they are a level deeper under it (`enter-at-end`, `deeper-at-end`).
- *Promote* and *Demote* move the one headline and not the headlines showing
  under it. An open headline with headlines under it cannot be promoted at
  all, a closed one can; demoted, an open one leaves them beside it
  (`promote-kids`, `promote-closed`, `demote-kids`).
- `pgdn` and `pgup` are not each other's opposite. A window that cannot go
  down by a whole page stays and the cursor goes to the last headline; going
  up it moves as far as it can and the cursor keeps its row
  (`page-down-thrice`, `page-up-window-less-than-a-page`).
