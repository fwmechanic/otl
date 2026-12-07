# What the SKPlus outliner does

The handbook (`cmds_key_mappings.md`) names the commands and their keys. This
says what SideKick Plus 1.00A does with them where the handbook is silent or
loose. All of it comes from recordings of the real program, run in DOSBox:
each statement names the cases under `testdata/cases/` that show it, and
`otled` replays every case (`recorded_cases_replay` in `src/outline.rs`).

Where otled differs on purpose, `otled_differences.md` says so.

Rows and columns count from 0 inside the window, the area between the frame's
lines. On DOSBox's 80x50 screen the window is 45 rows of 78 columns.

## The screen

- The top frame line holds the file's name and "Line n Level n". Line counts
  only the headlines that show, from 1; Level is 1 for the top level
  (`move-skips-hidden`).
- The bottom frame line holds the outline's number, a dot (`•`) once the
  outline has changed since it was last saved (see "Saving and leaving"), the
  word Insert in insert mode and nothing in its place in overwrite mode, and
  the time. Three rows of key legend follow.
- One headline to a row; a headline is never wrapped.
- A top-level headline's text starts in column 3. Each level adds the
  *Headline Indentation*, 2 columns as installed. A headline with attribute
  bit 40h starts in column 3 whatever its level (`show-no-indent`,
  `show-no-indent-deep`, `show-no-indent-closed`).
- Before the text:

  | Column | Shows |
  |--------|-------|
  | two before the text | `►` if the headline is closed and has something under it; a closed headline with nothing under it shows nothing |
  | one before the text | `≡` if the headline has a note; else `▌` on the cursor's headline |

  A note's mark is not replaced by the cursor's (`show-notes`,
  `show-note-current`, `show-note-closed-current`, `view-close-all`).
- The cursor's headline has a bar, from the column before its text to the
  window's right edge.
- Text that does not fit is cut at the window's edge (`show-long`,
  `show-long-current`); see "How the window follows sideways".
- An outline without headlines shows an empty window: no "Line n Level n", no
  bar, the cursor in the window's first row and column. No key for moving,
  opening or closing does anything there, and neither does a typed character
  (`show-empty`, `show-empty-keys`, `empty-type`).

## After a load

The cursor is on the first headline, at the start of its text, whichever
headline has the cursor's bit in the file (`load-cursor-bit`,
`load-cursor-bit-hidden`). The window starts at the first headline. The
headline that has the bit is the previous position, one key away; see "The
previous position".

## Moving from headline to headline

- `up` and `down` (`c-e`, `c-x`) go to the headline before or after among
  those that show; at either end of the outline nothing happens
  (`move-down-up`, `move-up-at-top`, `move-down-at-end`,
  `move-wordstar-keys`, `move-skips-hidden`).
- The cursor keeps its column on the screen. It is never left of the start of
  the headline's text, so going to a deeper level pushes it right; it can be
  right of the end of the text, and stays there (`move-down-up`,
  `col-end-up-4`, `col-end-up-6`, `col-end-up-6-down-6`, `col-long-to-short`,
  `col-long-to-short-twice`, `col-long-to-short-and-back`,
  `col-long-to-short-down`).
- It is never right of the headline's farthest place either, the one after
  the 254th character. From the farthest place of a headline on the second
  level, `up` to one on the first puts the cursor two columns left, at that
  headline's farthest place: a character typed there is refused, and after
  `left` three times it is the headline's 252nd (`col-farthest-up`,
  `col-farthest-up-type`, `col-farthest-up-left`,
  `col-farthest-up-left-type`).

## How the window follows

- The cursor keeps off the window's last row. From the row before it, `down`
  moves the window by one headline and the cursor stays on that row; this
  holds at the outline's end too, where the last row is then empty
  (`scroll-down-44`, `scroll-down-45`, `scroll-down-46`, `scroll-down-98`,
  `scroll-down-99`). An outline of exactly as many headlines as the window has
  rows is no exception: its last headline can be seen on the last row, but
  going to it moves the window (`fit-down-43`, `fit-down-44`, `fit-file-end`).
- Going `up` from the window's first or second row, the window moves by one
  headline and the cursor keeps its row, as long as there is a headline above
  the window. So the cursor comes to the second row and stays there until the
  first headline is in the window, and only then goes to the first row; a
  cursor that a page move left on the first row stays on the first row
  (`scroll-down-60-up-17`, `scroll-down-60-up-59`, `scroll-end-up-44`,
  `scroll-end-up-45`, `page-down-then-up`, `page-down-then-up-twice`).

## A screen at a time

A page is the window less one row (44 headlines in a window of 45).

- `pgdn` and `pgup` (`c-c`, `c-r`) move the window and the cursor by a page,
  so the cursor keeps its row (`page-down`, `page-down-from-row-3`,
  `page-down-from-row-20`, `page-up-from-row-20`, `page-down-up`,
  `page-wordstar-keys`).
- The window can end up showing the outline's end at its top, with empty rows
  below (`page-down-twice`, `fit46-page-down`, `fit46-page-down-down`).
- Going down, a window that cannot move by a whole page does not move at all;
  the cursor then goes to the outline's last headline (`page-down-thrice`,
  `page-down-past-end`, `page-down-short`).
- Going up, the window moves as far as there are headlines above it, less than
  a page if need be, and the cursor keeps its row
  (`page-up-window-near-top`, `page-up-window-less-than-a-page`). Only in a
  window that is at the outline's start already does the cursor move: up by a
  page, at most to the first headline (`page-up-near-top`,
  `page-up-past-start`, `page-up-short`).
- Going down, the window also stays if a whole page would leave only the
  outline's last headline in it. In an outline of 45 headlines `pgdn` from the
  top takes the cursor to the last headline, and the window moves by one row
  for it, as it does for `down` (`fit-page-down`, `fit-page-down-up`,
  `fit-page-down-up-down`). With 46 headlines the window moves the whole page
  and shows the last two (`fit46-page-down`).

## The ends of the outline

- `c-pgup` (`c-q r`) goes to the first headline, at the start of its text, with
  the window at the top (`file-end-start`, `file-start-wordstar-keys`).
- `c-pgdn` (`c-q c`) goes to the last headline that shows, at the END of its
  text. The window moves only as far as it must, which puts the cursor on the
  row before the last (`file-end`, `file-end-short`, `file-end-wordstar-keys`,
  `file-end-wordstar-ctrl`, `page-up-from-end`, `fit46-file-end`).
- The second key of a two-key command counts the same with or without Ctrl:
  `c-q c` and `c-q c-c` (`file-end-wordstar-keys`, `file-end-wordstar-ctrl`).

## The ends of the window

- *Go to Start of Window* (`c-home`, `c-q e`) takes the cursor to the headline
  on the window's first row, wherever the window is in the outline
  (`window-start`, `window-start-wordstar-keys`, `window-start-at-end`,
  `window-start-past-end`).
- *Go to End of Window* (`c-end`, `c-q x`) takes it to the row before the
  window's last, which is as far down as the cursor goes by itself, or to the
  outline's last headline if that is higher up (`window-end`,
  `window-end-wordstar-keys`, `window-end-fit`, `window-end-short`,
  `window-end-at-end`, `window-end-past-end`, `window-end-after-scroll`).
- The window stays, and the cursor keeps its column as it does for `up` and
  `down` (`window-start-col`, `window-end-col`, `window-end-start-short`,
  `window-start-undo`).

## The window alone

- *Scroll Up* (`c-w`) and *Scroll Down* (`c-z`) move the window by one
  headline, toward the outline's start and toward its end. The cursor stays
  on its headline (`scroll-window-up`, `scroll-window-up-from-row-43`,
  `scroll-window-down-from-row-6`).
- It gives way where it would come to a row it keeps off. Scrolling up, from
  the window's last row it goes to the headline on the row before
  (`scroll-window-up-from-row-44`, `scroll-window-up-50`). Scrolling down,
  from the first row or from above the window it goes to the headline on the
  second row (`scroll-window-down`, `scroll-window-down-thrice`,
  `scroll-window-down-from-row-2`, `scroll-window-down-60`,
  `scroll-window-up-down`). It keeps its column (`scroll-window-up-col`,
  `scroll-window-down-col`).
- Up, the window stops at the outline's first headline
  (`scroll-window-up-at-top`, `scroll-window-up-50`). Down, it goes on until
  the outline's last headline is alone on its first row, with the cursor on
  it (`scroll-window-down-at-end`, `scroll-window-down-to-last`). An outline
  shorter than the window scrolls in the same way
  (`scroll-window-down-short`, `scroll-window-down-short-11`,
  `scroll-window-down-short-12`, `scroll-window-down-short-15`,
  `scroll-window-down-up-short`, `scroll-window-down-12-up-short`).
- From there `up` brings the window back a headline at a time, as it does
  from any first row (`scroll-window-down-short-15-up`,
  `scroll-window-down-then-up`).
- Both make the changes to the cursor's headline final, though the cursor
  stays on it (`scroll-window-down-undo`).

## The previous position

- SKPlus keeps one headline as the previous position. *Go to Previous
  Position* (`c-q p`) puts the cursor at the start of that headline's text,
  whatever column it was in there, and the headline it leaves is the previous
  position then: a second `c-q p` goes back (`previous-file-end`,
  `previous-file-end-twice`, `previous-col`, `previous-col-end`,
  `previous-there-and-back`, `previous-back-again`, `previous-back-thrice`).
- After a load it is the headline that has the cursor's bit in the file. So
  `c-q p` as the first key takes the cursor to where it was at the save
  (`previous-after-load`, `previous-after-load-far`). If that headline does
  not show, the closed headlines it is under are opened, without the dot for
  a changed outline (`previous-after-load-hidden`,
  `previous-after-load-hidden-deep`, `previous-after-load-hidden-back`). If
  it is the first headline, the cursor only goes to the start of its text
  (`previous-after-load-first`, `previous-after-load-typed`). Of two headlines
  with the bit it is the later one (`previous-after-load-two-bits`).
- These commands make the cursor's headline the previous position before they
  do anything, whether they then go anywhere or not:
  - `up`, `down`, `pgup`, `pgdn`, `c-pgup`, `c-pgdn`, `c-home` and `c-end`
    (`previous-down`, `previous-down-up`, `previous-page-down`,
    `previous-set-up`, `previous-set-down`, `previous-set-page-up`,
    `previous-set-page-down`, `previous-set-file-start`,
    `previous-set-window-start`, `previous-set-window-end`), also where they
    do not move the cursor (`previous-set-up-at-top`,
    `previous-set-down-at-end`, `previous-set-window-end-twice`);
  - `enter` and `a-enter`. Where `enter` cuts a headline in two, the previous
    position is the upper part
    (`previous-set-enter`, `previous-set-enter-at-end`,
    `previous-set-enter-inside`, `previous-set-enter-deeper`);
  - the four commands that open and close (`previous-set-close`,
    `previous-set-close-all`, `previous-set-open`, `previous-set-open-all`);
  - promoting, demoting and moving a headline, also when SKPlus says "Cannot"
    (`previous-set-promote`, `previous-set-demote`,
    `previous-set-promote-refused`, `previous-set-move-up`,
    `previous-set-move-down`);
  - `bksp` at the start of a headline's text and `c-t` at its end or beyond,
    whether two headlines then join or not (`previous-set-join-refused`,
    `previous-set-join-both-noted`, `previous-set-join-next`,
    `previous-set-join-next-refused`).

  After the ones that leave the cursor on its headline, `c-q p` only takes
  the cursor to the start of the text: where it was before is forgotten.
- No other command changes it: not moving inside a headline, typing, `ins`,
  deleting characters, a word or the rest of a headline, *Delete Undo
  Headline*, a note's window, going to another note, nor scrolling, even
  where it takes the cursor to another headline (`previous-kept-right`,
  `previous-kept-end`, `previous-kept-home`, `previous-kept-next-word`,
  `previous-kept-type`, `previous-kept-insert-mode`, `previous-kept-tab`,
  `previous-kept-delete-before`, `previous-kept-delete`,
  `previous-kept-delete-word`, `previous-kept-delete-rest`,
  `previous-kept-undo`, `previous-kept-note`, `previous-kept-note-typed`,
  `previous-kept-next-note`, `previous-kept-previous-note`,
  `previous-kept-scroll-up`, `previous-kept-scroll-down`,
  `previous-kept-scroll-down-moved`, `previous-kept-scroll-down-moved-tall`).
- *Delete Headline* leaves it too (`previous-kept-delete-headline`), with one
  exception: when the outline's last headline is deleted, the previous
  position is then the headline before the new, empty one, whatever it was
  (`previous-delete-last`, `previous-delete-last-back`). In an outline of one
  headline it stays on that headline (`previous-delete-only`).
- The window stays if the headline is on one of its rows other than the first
  and the last (`previous-window-second-row`, `previous-window-row-44`). On
  the first row, or one row above the window, the window moves up by one
  headline (`previous-window-first-row`, `previous-window-first-row-same`,
  `previous-window-one-above`). On the last row, or one row below, it moves
  down by one (`previous-window-last-row`, `previous-window-one-below`).
  Farther away, the window is put with the headline on its second row
  (`previous-window-two-above`, `previous-window-far-above`,
  `previous-window-two-below`, `previous-window-far-below`,
  `previous-after-load-far`).
- That can leave the cursor on the window's last row, which it otherwise
  keeps off (`previous-window-one-below`). From there `down`, `enter` and
  `pgdn` move the window as they do from the row before, and the cursor stays
  on the last row (`previous-window-one-below-down`,
  `previous-window-one-below-enter`, `previous-window-one-below-page-down`);
  `up`, `c-end` and `c-w` take it off that row
  (`previous-window-one-below-up`, `previous-window-one-below-window-end`,
  `previous-window-one-below-scroll-up`).
- Without a previous position `c-q p` stops SKPlus: it took no key after it
  in any run, not `down`, `home`, a letter or `f2`. That is so in a new
  outline (a run with `tools/skplus-run.sh` of `new text:abc c-q p text:zzz`
  showed "abc" and saved no file), after the load of a file in which no
  headline has the cursor's bit (`previous-after-load-no-bit`,
  `previous-none-stops-skplus`), and once the headline that was the previous
  position is gone: deleted (`previous-gone-delete`,
  `previous-gone-delete-hidden`), or joined to the one above it by `bksp`
  (`previous-gone-join`). These cases have the file as it was given: SKPlus
  wrote none.

## Opening and closing

The four commands change the cursor's headline and those under it, nothing
else, and the window does not move (`view-close-scrolled`,
`view-open-at-bottom`). The two that go by one level go by what shows, not by
the outline's shape.

- *Headline Open One Level* (`kp+`): take the cursor's headline and those
  showing under it. Among the ones that are closed and have something under
  them, find the deepest level. Every showing headline of that level is
  opened, and every headline right under one of them is closed, whether it has
  anything under it or not. So one more level comes into sight where the
  outline was open deepest, and a closed headline higher up waits for the next
  `kp+` (`view-open-one-level` to `view-open-four-levels`,
  `view-open-one-closed`, `view-open-two-closed`, `view-open-inner`,
  `view-open-mixed`, `view-open-mixed-twice`, `view-open-mixed-rev`,
  `view-open-mixed-rev-twice`, `view-open-mixed-deep`). If no showing headline
  is closed with something under it, nothing changes: a closed headline with
  nothing under it stays closed (`view-open-leaf`).
- *Headline Close One Level* (`kp-`): the deepest level that shows under the
  cursor's headline goes out of sight, by closing every showing headline one
  level above it, also those with nothing under them. Headlines that do not
  show are left as they are. With nothing showing under the cursor's headline,
  nothing changes (`view-close-one-level` to `view-close-four-levels`,
  `view-close-inner`, `view-close-leaf`, `view-close-mixed`,
  `view-close-mixed-rev`, `view-close-mixed-deep`,
  `view-close-mixed-deep-twice`).
- *Headline Open All Levels* (`c-kp+`): the cursor's headline and every
  headline under it are opened (`view-open-all-closed`,
  `view-open-inner-all`, `view-open-all-leaf`, `view-open-all-mixed`,
  `view-close-all-open-all`).
- *Headline Close All Levels* (`c-kp-`): only the cursor's headline is closed.
  Those under it keep their state, out of sight (`view-close-all`,
  `view-close-inner-all`, `view-close-all-leaf`, `view-close-all-mixed`,
  `view-close-all-at-end`, `view-close-then-end`).

## Moving inside a headline

- `left` and `right` (`c-s`, `c-d`) move by one column (`char-right`,
  `char-right-left`, `char-wordstar-keys`). At the start of the text `left`
  stays: it does not go to the headline before (`char-left-at-start`,
  `char-left-at-file-start`). `right` goes on beyond the end of the text
  (`char-right-past-end`), up to the place after the 254th character and no
  farther (`char-right-300`, `char-right-300-left-type`). Beyond the end both
  keys move by one column as they do inside the text (`col-past-end-left`,
  `col-past-end-right`).
- `home` (`c-q s`) goes to the start of the text, `end` (`c-q d`) to the place
  after its last character (`line-end`, `line-end-home`,
  `line-wordstar-keys`, `line-wordstar-keys-back`).
- A word is a run of letters and digits. Every other character parts two
  words: the space, every punctuation mark, and every character above 7Fh,
  the accented letters among them. The handbook's list of such characters is
  shorter than what the program does (`seps-word-next`, `seps-word-prev`,
  `high-word-next`).
- `c-f` goes to the start of the next word, and from the last word to the end
  of the text. It does not go on to the next headline (`word-next-1` to
  `word-next-20`, `word-next-at-end`, `spaces-word-next`). From beyond the end
  of the text it comes back to the end (`col-past-end-word-next`).
- `c-a` goes to the start of the word the cursor is in; from a word's start or
  from between two words, to the start of the word before. At the start of the
  text it stays (`word-prev-1` to `word-prev-18`, `word-prev-mid-word`,
  `word-prev-at-start`, `spaces-word-prev`). From beyond the end of the text
  it goes to the start of the last word (`col-past-end-word-prev`).

## How the window follows sideways

When the cursor goes beyond the window's width, the whole window moves
sideways: every row is cut at the same column, so shorter headlines can be out
of sight altogether (`wide-end`, `wide-right-72`).

- The cursor keeps off the window's last column. From the column before it,
  going right moves the window by one column (`wide-right-70`,
  `wide-right-71`, `wide-right-72`, `wide-right-90`); a jump to the right
  moves it as far as that takes (`wide-end`, `wide-word-next-12`,
  `wide-type-at-end`).
- Going left, the cursor stops two columns from the window's left edge, and
  from there the window moves instead (`wide-end-left-60`,
  `wide-end-left-100`). A jump to the left ends the same way: after `home` the
  start of the text is in the third column, with its mark and one more column
  before it (`wide-end-home`, `wide-end-up-home`), and so it is after
  `c-pgup` (`wide-end-file-start`). So a window that has moved sideways does
  not come all the way back by these keys: at least one column stays cut off
  at the left.
- Going to another headline changes neither the window's place sideways nor
  the cursor's column on the screen (`wide-end-up`, `wide-end-down`,
  `wide-end-up-left`).

## Typing

- In insert mode, as the outliner starts, a character goes in at the cursor
  and pushes the rest along (`type-insert`, `type-at-end`, `type-then-move`).
  In overwrite mode it takes the place of the character under the cursor, and
  at the end of the text it is added (`type-overwrite`,
  `type-overwrite-at-end`). `ins` or `c-v` goes from one mode to the other
  (`type-insert-again`, `type-wordstar-toggle`).
- With the cursor beyond the end of the text, the gap is filled with spaces,
  in both modes (`col-past-end-type`, `col-past-end-overwrite`).
- Spaces at the start of a headline are kept like any character
  (`type-spaces`).
- *Insert Tab* (`c-i`): the tab stops are 8 columns apart, counted from the
  column where a top-level headline's text starts (columns 3, 11, 19 and so
  on), whatever the headline's level. In insert mode spaces are put in up to
  the next stop (`tab-at-start`, `tab-mid`, `tab-twice`). In overwrite mode
  only the cursor goes there; the text is not changed (`tab-overwrite`,
  `tab-overwrite-past-end`).

## Deleting

- `del` (`c-g`) takes out the character under the cursor (`delete-char`,
  `delete-char-wordstar`). At the end of the text or beyond it, no character
  goes (`delete-char-at-end`, `col-past-end-delete`).
- `bksp` (`c-h`) takes out the character before the cursor, and the cursor
  goes one column left (`delete-before`, `delete-before-wordstar`). Beyond
  the end of the text only the cursor goes left
  (`col-past-end-delete-before`). At the start of the text it joins the
  headline to the one above; see "Joining two headlines".
- *Delete Word* (`c-t`). On a space: the spaces from the cursor on go, however
  many, and nothing else. On any other character: that character goes, with
  the letters and digits right after it, and with one space if one follows. So
  a word goes with the one space after it, and a mark such as `(` goes with
  the word it stands before (`delete-word`, `delete-word-twice`,
  `delete-word-thrice`, `delete-word-mid`, `delete-word-6`, `delete-word-10`,
  `delete-word-14`, `delete-word-on-space`, `spaces-delete-word`,
  `spaces-delete-word-on-space`, `spaces-delete-word-on-space-2`,
  `spaces-delete-word-mid-run`, `seps-delete-word-3` to
  `seps-delete-word-21`, `high-delete-word`). At the end of the text or beyond
  it, it joins the next headline to this one, if it can; see "Joining two
  headlines". Where it cannot, nothing goes (`delete-word-at-end`,
  `col-past-end-delete-word`).
- *Delete Rest of Headline* (`c-q y`) takes out everything from the cursor on;
  the cursor stays. At the start of the text it leaves an empty headline
  (`delete-rest`, `delete-rest-at-start`); beyond the end nothing goes
  (`col-past-end-delete-rest`).

## Spaces at the end of a headline

- A headline that has been changed never ends in a space. Spaces typed at the
  end move the cursor and are not kept (`trail-type`); `end` then goes to the
  last character that is not a space (`trail-type-home-end`,
  `trail-type-leave-and-back`). The same after `c-q y` behind a space
  (`trail-delete-rest`, `trail-delete-rest-home-end`), and after `c-i` at the
  end of the text, which only moves the cursor (`tab-at-end`).
- A headline that came from the file with spaces at its end keeps them while
  it is not changed: `end` goes behind them and a save writes them
  (`trail-load`, `trail-load-end`, `trail-load-down-up-end`). SKPlus cannot
  make such a headline itself; none of the 548 headlines in the real files
  has one.

## The most a headline holds

- The cursor's farthest place is the one after the 254th character
  (`char-right-300-left-type`). A character typed there is refused
  (`type-limit-append`).
- Elsewhere in the headline a character is put in as long as the headline has
  fewer than 255. So a headline of 254 characters takes one more before its
  end, though none at its end (`type-limit-insert`,
  `type-limit-full-insert`). Overwriting needs no room
  (`type-limit-full-overwrite`).
- SKPlus saves the 255 characters, and its loader drops the 255th: after a
  load and a save of `type-limit-insert`'s saved file the headline is 254
  characters long (a run with `tools/skplus-run.sh`; the format document has
  the loader's limit from the code).
- A character refused at the cursor's farthest place is still drawn on the
  screen, though the headline does not have it: the "f" in
  `type-limit-append`, the "Z" in `char-right-260-type` and in
  `col-farthest-up-type`.

## Taking changes back

*Delete Undo Headline* (`c-q l`) puts the text of the cursor's headline back
as it was before the changes that are not final yet. The cursor stays in its
column (`undo-headline-twice`, `undo-after-end`); a second `c-q l` finds
nothing more to take back.

Changes become final:

- when the cursor leaves the headline (`undo-headline-after-leaving`);
- when any command is given other than a typed character, `left`, `right`,
  `home`, `end`, `ins` and `del`. Those seven leave everything open
  (`undo-typing-after-move`, `undo-after-moving-in-line`, `undo-after-home`,
  `undo-after-end`, `undo-after-insert-toggle`, `undo-after-delete-char`,
  `undo-overwrite`). Every other command first makes final what was changed
  before it, and then does its own work, which `c-q l` can still take back:
  `bksp` (`undo-after-delete-before`), `c-t` (`undo-headline`,
  `undo-after-delete-word-twice`, `undo-after-delete-word-typing`), `c-q y`
  (`undo-after-delete-rest`), `c-i` (`undo-after-tab`), `c-a` and `c-f`
  (`undo-after-word-prev`, `undo-after-word-move`), `kp+` and `kp-`
  (`undo-after-open`, `undo-after-close`), `f2` (`undo-after-save`).
- The Ctrl keys that otherwise do what a plain key does are commands in this
  sense, and make changes final where the plain key does not: `c-s`, `c-d`,
  `c-g`, `c-v`, `c-q s` and `c-q d` (`undo-after-wordstar-left`,
  `undo-after-wordstar-right`, `undo-after-wordstar-delete`,
  `undo-after-wordstar-toggle`, `undo-after-wordstar-home`,
  `undo-after-wordstar-end`).

## A new headline

- *Insert Headline Current Level* (`enter`, `c-m`, the keypad's Enter) with
  the cursor at the end of the text or beyond it makes a new, empty headline
  on the same level below the cursor's, and the cursor goes to it
  (`enter-at-end`, `enter-at-end-type`, `enter-leaf-end`,
  `enter-leaf-end-plain`, `enter-last`, `enter-twice`, `enter-wordstar`,
  `enter-keypad`). The headline the cursor was on gets no spaces for a cursor
  beyond its end (`enter-past-end`).
- Below an open headline the new one comes right after it: the headlines that
  showed under the cursor's headline are then under the new one
  (`enter-at-end`). Below a closed headline it comes after the hidden
  headlines, which stay where they are (`enter-closed`,
  `enter-closed-end-plain`, `enter-closed-leaf-end`).
- With the cursor inside the text the headline is cut in two at the cursor.
  The part before the cursor becomes a headline of its own above, with nothing
  under it and without spaces at its end. The part from the cursor on, with a
  space it may start with, keeps the note and all that was under the headline,
  and the cursor goes to its start (`enter-mid`, `enter-mid-type`,
  `enter-leaf-mid`, `enter-kids-inner-mid`, `enter-before-space`,
  `enter-noted`). At the start of the text that leaves an empty headline above
  (`enter-at-start`, `enter-leaf-start`).
- In the file the upper part keeps the open bit the headline had. The lower
  part's is set only if headlines showed under it; the lower part of a closed
  headline is closed and hides what it hid, and the lower part of a headline
  with none under it has the bit clear (`enter-closed-mid`,
  `enter-closed-start`, `enter-closed-leaf-mid`, `enter-leaf-mid`). A new,
  empty headline has the bit set.
- A headline made from one with bit 40h (no indentation) has that bit too
  (`enter-no-indent`, `deeper-no-indent`).
- The typing mode makes no difference (`enter-overwrite`,
  `enter-overwrite-mid`).
- The window follows as for `down`: the cursor does not get onto its last row
  (`enter-at-bottom-row`).
- *Insert Headline Deeper Level* (`a-enter`) makes a new, empty headline right
  below the cursor's and one level deeper, wherever the cursor is in the text;
  it never cuts the text (`deeper-at-end`, `deeper-mid`, `deeper-leaf`,
  `deeper-last`, `deeper-twice`). Everything that was under the cursor's
  headline goes one level deeper with it, under the new headline. A closed
  headline is opened, so what it hid shows (`deeper-closed`).
- Alt with the keypad's Enter is not that command, nor any other: it does
  nothing (`enter-keypad-alt`).
- In an outline without headlines neither command does anything
  (`enter-empty`, `enter-empty-type`, `enter-empty-twice-type`,
  `deeper-empty`).
- Both are final at once: `c-q l` after them takes back only what was typed
  since (`enter-undo`, `enter-mid-undo`, `enter-mid-up-undo`).

## Joining two headlines

- `bksp` (`c-h`) at the start of a headline's text joins it to the headline
  that shows above it, if that one is on the same level and has no headlines
  under it, showing or hidden. Its text goes after the upper headline's, and
  the cursor to where the two meet (`join-before`, `join-before-type`). Below
  a headline of another level, or a closed one with hidden headlines, nothing
  happens (`join-before-shallower-prev`, `delete-before-at-start`,
  `join-before-deeper-prev`, `join-before-prev-closed`), and nothing at the
  outline's first headline (`delete-before-at-file-start`).
- *Delete Word* (`c-t`) at the end of the text or beyond it joins the next
  headline to the cursor's under the same condition: the next headline that
  shows is on the same level, so the cursor's has none under it (`join-next`,
  `join-next-type`). Otherwise nothing happens (`join-next-shallower`,
  `join-next-current-kids`, `join-next-current-closed`, `join-next-last`,
  `delete-word-at-end`). The cursor stays; beyond the end, the gap up to the
  cursor is filled with spaces (`join-next-past-end`).
- `del` (`c-g`) at the end of the text joins nothing, though the handbook says
  it does (`no-join-on-del`, `no-join-on-del-type`, `no-join-on-del-wordstar`).
- What is under the lower headline does not matter, hidden or not, though the
  handbook says hidden headlines there prevent the join: it is all under the
  joined headline afterwards (`join-before-current-kids`, `join-next-kids`).
  The joined headline keeps the upper one's open bit. So headlines that a
  closed lower one hid come into sight under an open upper one
  (`join-before-current-closed`, `join-next-closed`), and an upper headline
  marked closed stays so (`join-before-prev-closed-leaf`). It keeps the upper
  one's bit 40h as well (`join-before-no-indent`).
- A note of either headline is the joined headline's note
  (`join-before-noted`, `join-next-noted`, `join-before-prev-noted`,
  `join-next-current-noted`). Two headlines that both have a note are not
  joined; `bksp` still takes the cursor to the end of the upper one
  (`join-before-both-noted`, `join-next-both-noted`).
- Spaces at the end of the upper headline stay between the two texts
  (`join-before-spaces`, `join-next-spaces`).
- The two join only if together they have at most 253 characters, one less
  than a headline holds (`join-next-248`, `join-next-250`, `join-next-251`,
  `join-next-252`, `join-next-253`, `join-before-252`, `join-before-253`).
  With more they stay apart (`join-next-254`, `join-next-255`,
  `join-next-256`, `join-next-too-long`, `join-before-254`, `join-before-255`,
  `join-before-256`, `join-before-too-long`). `bksp` then still takes the
  cursor to the end of the upper headline, and the dot for a changed outline
  comes on; after `c-t` nothing has changed at all.
- A join is final at once: `c-q l` does not part the two (`join-before-undo`,
  `join-next-undo`).

## Deleting a headline

- *Delete Headline* (`c-y`) takes out the cursor's headline. The cursor goes
  to the start of the text of the headline that follows
  (`delete-headline-leaf`, `delete-headline-leaf-type`,
  `delete-headline-last-kid`, `delete-headline-col`, `delete-headline-twice`).
- The headlines under an open headline stay, each one level up
  (`delete-headline-kids`, `delete-headline-kids-inner`).
- For a closed headline with headlines under it SKPlus asks "Delete hidden
  headlines (Y/N)?" (`delete-headline-closed`,
  `delete-headline-closed-first`). Y deletes them with it
  (`delete-headline-closed-yes`, `delete-headline-closed-first-yes`). N
  deletes nothing, but the cursor is at the start of the text then and the dot
  for a changed outline is on (`delete-headline-closed-no`). No other key does
  anything, `esc` included (`delete-headline-closed-ignored-key`,
  `delete-headline-closed-other-key`). A headline marked closed with none
  under it goes unasked (`delete-headline-closed-leaf`).
- After the outline's last headline none follows, and SKPlus puts an empty
  headline there, on the top level whatever level the deleted one had
  (`delete-headline-last`, `delete-headline-last-top`,
  `delete-headline-closed-last-yes`). So an outline's only headline cannot be
  deleted, only emptied (`delete-headline-only`, `delete-headline-only-type`,
  `new-outline-delete`).
- `c-q l` does not bring a headline back (`delete-headline-undo`).

## A level up, a level down

- *Headline Promote* (`c-left`, `s-tab`) puts the cursor's headline one level
  up (`promote-last-kid`, `promote-last-kid-stab`, `promote-twice`). Only its
  own level changes: the headlines after it on the level it leaves are under
  it afterwards (`promote-first-kid`).
- An open headline with headlines under it cannot be promoted, and neither can
  a top-level headline: "Cannot promote here" (`promote-kids`, `promote-top`).
- A closed headline takes its hidden headlines along. It stays closed if no
  others come under it (`promote-closed-last`). If some do, it is opened, and
  what it hid shows as well (`promote-closed`, `promote-closed-leaf`).
- *Headline Demote* (`c-right`, `tab`) puts it one level down, under the
  headline before it on its level (`demote-leaf`, `demote-leaf-tab`). Only its
  own level changes: the headlines that showed under it are beside it
  afterwards (`demote-kids`). A closed headline takes its hidden headlines
  along and stays closed (`demote-closed`).
- "Cannot demote here": the outline's first headline, the first headline under
  another, and a headline that would go under a closed one with hidden
  headlines (`demote-first`, `demote-first-kid`, `demote-twice`,
  `demote-under-closed`). Under a headline that is marked closed and has none
  under it, it does go, and that headline is opened
  (`demote-under-closed-leaf`).
- The cursor stays on its character, so it moves sideways with the text
  (`promote-col`, `demote-col`, `promote-demote`).

## Moving a headline

- *Headline Move Down* and *Move Up* (`c-down`, `c-up`) exchange the cursor's
  headline, with everything under it, open or closed, and the next or previous
  headline on its level, with everything under that one (`move-down-leaf`,
  `move-down-kids`, `move-down-kids-leaf`, `move-down-closed`,
  `move-down-twice`, `move-up-leaf`, `move-up-kids`, `move-up-over-kids`,
  `move-up-closed`). The cursor stays on its character (`move-down-col`).
- A headline moves only among those under the same headline. The last of them
  cannot go down and the first cannot go up: "Cannot move headline here"
  (`move-down-last-kid`, `move-down-last-top`, `move-up-first-kid`).
- The window follows the cursor as for `down` and `up`
  (`move-down-at-bottom-row`, `move-up-at-top-row`).

## The marked block

Each headline is in the marked block or is not, and the file keeps that in
the headline's attribute bit 04h. Apart from that the block shows or does not
show.

- A headline of the block, while the block shows, has a gray background over
  the whole row. The cursor's headline has its own bar instead, in the block
  or out of it (`block-start-end`, `block-start`).
- After a load the block does not show, whatever the file's headlines carry.
  *Block Mark Hide/Display* (`c-k h`) then shows it (`block-loaded-display`).
- A save writes the marks only while the block shows (`block-hide`,
  `block-hide-after-save`, `block-go-start-not-shown`). So a file that is
  loaded and saved again has lost its block, unless the block was shown in
  between.

*Block Mark Start* (`f7`, `c-k b`) and *Block Mark End* (`f8`, `c-k k`):

- With no headline marked, either one marks the cursor's headline alone
  (`block-start`, `block-end-alone`).
- *Block Mark Start* makes the block run from the cursor's headline to the
  last headline that is marked, and *Block Mark End* from the first headline
  that is marked to the cursor's. Every headline between the two is then in
  the block, also one that is hidden under a closed headline, and no other
  headline is (`block-start-end`, `block-start-end-wordstar`,
  `block-over-closed`, `block-start-inside`, `block-end-inside`,
  `block-end-farther`, `block-end-last`, `block-start-to-marked-line`,
  `block-end-drops-marked-line`).
- If the last marked headline is before the cursor at *Block Mark Start*, or
  the first one after the cursor at *Block Mark End*, the block is the
  cursor's headline alone (`block-start-after-end`, `block-end-before-start`,
  `block-end-before-start-far`).
- What is hidden under the block's last headline is in the block; what shows
  under an open one is not (`block-start-closed`, `block-end-closed`,
  `block-end-open-parent`, `block-start-end-same`).
- Both use the marks of a block that does not show, and show the block
  (`block-hide-then-start`, `block-hide-then-end`, `block-loaded-start`).
- Given again at the same headline, either one leaves the block as it is
  (`block-start-twice`).
- Both count as a change of the outline, also when they mark what is marked
  already (`block-start-after-save`).

*Block Mark Line* (`c-k l`, `c-k c-l`):

- It marks the cursor's headline if that is not marked, and takes its mark
  away if it is. Every headline under it, whether it shows or is hidden, is
  then set as the cursor's headline was, whatever it was before
  (`block-line`, `block-line-wordstar`, `block-line-top`, `block-line-leaf`,
  `block-line-closed`, `block-line-twice`, `block-line-under-marked`,
  `block-line-over-marked`, `block-line-over-marked-leaf`,
  `block-line-off-over-unmarked`, `block-line-closed-over-marked`).
- So a line can be added to a block, and taken out of it, which can leave
  the block in two parts (`block-add-line`, `block-line-out-of-block`,
  `block-line-out-of-block-end`, `block-line-out-and-in`,
  `block-line-out-of-block-start`).
- If the block does not show, all marks are taken away first, and the block
  shows (`block-hide-then-line`, `block-loaded-line`,
  `block-loaded-line-closed`). Marks that came with the file and have been
  shown stay (`block-loaded-display-line`).
- It does not count as a change of the outline, though a save then writes
  other marks (`block-line`, `block-line-after-start-saved`).

*Block Mark Hide/Display* (`c-k h`):

- The block stops showing, or shows again; the marks stay as they are
  (`block-hide`, `block-hide-display`). Without a block nothing is seen to
  happen (`block-hide-none`).
- It does not count as a change of the outline (`block-hide-after-save`),
  though a save then writes the marks or leaves them out.

*Go to Start of Block* (`c-q b`) and *Go to End of Block* (`c-q k`):

- The cursor goes to the start of the text of the first marked headline, or
  of the last, also when these are not one block's ends, and also when the
  block does not show (`block-go-start`, `block-go-end`, `block-go-end-there`,
  `block-go-start-lines`, `block-go-end-lines`, `block-go-start-not-shown`).
- A closed headline that hides the headline to go to is opened
  (`block-go-end-hidden`).
- The window follows as for *Go to Previous Position*
  (`block-go-start-far`, `block-go-end-far`, `block-go-start-above-window`,
  `block-go-end-below-window`, `block-go-start-on-first-row`,
  `block-go-end-on-last-row`, `block-go-start-in-window`).
- With no headline marked they do nothing (`block-go-start-none`,
  `block-go-end-none`).
- They leave the previous position as it was, the only keys that go to
  another headline and do (`block-go-start-previous`,
  `block-go-end-previous`).

None of the marking commands sets the previous position
(`block-line-previous`, `block-start-previous`, `block-end-previous`,
`block-hide-previous`). After *Block Mark Line* or *Block Mark Start*,
*Delete Undo Headline* has nothing to take back (`block-line-undo`,
`block-start-undo`).

What the other commands do to the marks:

- A headline's mark goes with it when the headline moves, changes its level
  or is hidden (`block-move-headline`, `block-promote`, `block-close-over`).
- A new headline made with `enter` at the end of a marked headline's text, or
  with `a-enter`, is marked (`block-new-headline`, `block-new-headline-after`,
  `block-new-headline-deeper`), and both parts of a marked headline that
  `enter` cuts in two are (`block-cut-headline`, `block-new-headline-before`).
  After an unmarked headline the new one is not marked
  (`block-new-headline-unmarked`).
- That holds only while the block shows. While it does not, the new headline
  is not marked, and of a marked headline cut in two only the upper part is
  (`block-new-headline-mark-not-shown`, `block-new-headline-hidden`,
  `block-new-headline-deeper-mark-not-shown`,
  `block-cut-headline-mark-not-shown`, `block-cut-headline-hidden`).
- Two headlines joined have the mark of the upper one, whether the block
  shows or not (`block-join`, `block-join-marked-first`,
  `block-join-unmarked-first`, `block-join-previous`,
  `block-join-marked-first-hidden`, `block-join-unmarked-first-hidden`,
  `block-join-mark-not-shown`).
- *Delete Headline* takes a marked headline out of the block with nothing
  else changed; the headlines that were under an open one stay marked
  (`block-delete-headline`, `block-delete-start`).

## Copying, transferring and deleting a block

*Block Copy* (`c-k c`), *Block Transfer* (`c-k v`) and *Block Delete*
(`c-k y`) do nothing while the block does not show, or with no headline
marked (`block-copy-not-shown`, `block-transfer-not-shown`,
`block-delete-not-shown`, `block-copy-none`, `block-transfer-none`,
`block-delete-none`). None of them asks before it acts, and *Delete Undo
Headline* given after one of them changes nothing (`block-copy-undo`,
`block-delete-undo`).

What a copy or a transfer takes:

- Every marked headline that shows, and with a closed one everything hidden
  under it, marked or not (`block-copy-closed`, `block-copy-closed-all-under`,
  `block-transfer-closed`, `block-transfer-closed-all-under`).
- Under an open headline only the headlines that are marked themselves
  (`block-copy-open-alone`, `block-transfer-open-alone`).
- Not a marked headline that is hidden under one that is not marked. It stays
  where it is, and stays marked (`block-copy-hidden-mark-stays`,
  `block-transfer-hidden-mark-stays`). With nothing else marked, a copy
  copies nothing, and still counts as a change (`block-copy-hidden-mark`).

Where it goes:

- After the cursor's headline, and after what is hidden under that one if it
  is closed (`block-copy`, `block-copy-after-leaf`, `block-copy-after-closed`,
  `block-copy-on-closed-block`, `block-transfer`).
- A headline of the block that is not under another one of the block goes to
  the level of the cursor's headline, or one deeper if headlines show under
  the cursor's headline (`block-copy-under-open`, `block-copy-deeper-block`,
  `block-transfer-closed`). That holds for each such headline, so the parts
  of a block in several parts all land on the same level, one after the
  other (`block-copy-two-lines`, `block-copy-three-lines`,
  `block-copy-two-roots`, `block-copy-kid-of-another`,
  `block-transfer-two-lines`, `block-transfer-two-roots`).
- A headline that is under another one of the block goes one level below
  that one, also when headlines between them were not marked
  (`block-copy-line-and-kid`, `block-copy-skipped-kid`,
  `block-transfer-line-and-kid`).
- The cursor may be on the block's last headline, or on the last headline of
  one of its parts, or between two parts (`block-copy-at-block-end`,
  `block-copy-on-part-end`, `block-copy-between-parts`,
  `block-transfer-at-block-end`, `block-transfer-on-part-end`). On a headline
  of the block that has another one of the block after it, the box says
  "Destination is in block" and nothing is copied or moved
  (`block-copy-inside`, `block-transfer-inside`).

*Block Copy*:

- The copies are the marked block from then on; the headlines they were made
  from are no longer marked (`block-copy`).
- A copy has no note (`block-copy-note`).
- The cursor goes to the first headline of the copy and keeps its column
  (`block-copy`, `block-copy-two-lines`). More exactly it goes to the
  outline's first marked headline: when that one is hidden under a headline
  that is not marked, the cursor stays where it was
  (`block-copy-hidden-mark-stays`). A refused copy takes the cursor to the
  block's first headline, which shows only once the box is gone
  (`block-copy-inside`, `block-copy-inside-next-key`).
- The previous position stays as it was (`block-copy-previous`).

*Block Transfer*:

- The block's headlines go to the new place with their notes, and are still
  the marked block (`block-transfer`, `block-transfer-note`).
- What was under an open headline of the block, and is not of the block,
  stays behind a level up (`block-transfer-open-alone`). So a headline can be
  moved to after one that was under it (`block-transfer-under-own-kid`).
- With the cursor on the headline before the block, or on the block's last
  headline, the block stays where it is (`block-transfer-same-place`,
  `block-transfer-at-block-end`). That counts as a change all the same
  (`block-transfer-after-save`).
- The cursor goes to the block's first headline and keeps its column
  (`block-transfer`, `block-transfer-at-block-end`). A refused transfer
  leaves the cursor where it is (`block-transfer-inside`).
- A previous position on a headline of the block is none afterwards; on
  another headline it stays (`block-transfer-previous-gone`,
  `block-transfer-previous-stays`).

*Block Delete*:

- Every marked headline is deleted, also one that is hidden under a headline
  that is not marked, and with a closed one everything hidden under it
  (`block-delete`, `block-delete-line`, `block-delete-leaf`,
  `block-delete-two-lines`, `block-delete-closed-all-under`,
  `block-delete-hidden-mark`, `block-delete-hidden-only`).
- What was under an open headline of the block, and is not marked, stays, a
  level up for each headline above it that is gone
  (`block-delete-open-alone`, `block-delete-open-alone-deep`,
  `block-delete-leaves-kid`, `block-delete-parts-in-tree`).
- The cursor goes to the headline that follows the first headline of the
  block that showed, wherever the cursor was, and keeps its column
  (`block-delete`, `block-delete-cursor-elsewhere`,
  `block-delete-cursor-above`, `block-delete-cursor-column`,
  `block-delete-two-lines`). With nothing after the block it goes to the
  outline's last headline (`block-delete-at-end`). If no headline of the
  block showed, it stays (`block-delete-hidden-only`).
- A block that is the whole outline leaves one empty headline
  (`block-delete-all`).
- A previous position on a deleted headline is none afterwards; on another
  headline it stays (`block-delete-previous-gone`,
  `block-delete-previous-stays`).

The window after any of the three: its first row is the same row of the
outline as before, counted from the outline's start, and then it follows the
cursor as for *Go to Previous Position* (`block-copy-far-down`,
`block-copy-far-up`, `block-copy-on-last-row`, `block-copy-near-last-row`,
`block-transfer-far-down`, `block-transfer-far-up`,
`block-transfer-on-last-row`, `block-delete-far-above`,
`block-delete-far-below`, `block-delete-in-window`,
`block-delete-window-top`).

One arrangement of marks goes wrong. In a marked headline's family, once an
unmarked headline with marked headlines under it has been passed, the marked
headlines that follow in the family are left out: a copy lacks them
(`block-copy-leaves-out`), and a transfer deletes them from their old place
without putting them in the new one (`block-transfer-loses`).

## Searching

*Search Find* (`c-q f`), *Search Again* (`c-l`), *Search Replace* (`c-q a`)
and *Search Options* (`c-q o`). Most of the cases are on the outline `search`
of `tools/skplus-cases.py`: the word "apple" at the start of the first
headline, with a capital in the second, twice in the third (once inside
"pineapple"), under a closed headline, in a note, in capitals, and in the
last headline but one.

### The boxes that ask for a text

- `c-q f` opens a box "Find" with a field for the text. `enter` searches.
  `esc` closes the box and nothing has happened: what was typed is forgotten,
  and *Search Again* still repeats the search before it (`search-find-esc`,
  `search-find-esc-keeps-last`). `bksp` deletes the last character
  (`search-find-bksp`).
- The field holds the text of the last search, whether a *Search Find* or a
  *Search Replace* gave it, and `enter` takes it as it is
  (`search-find-remembered`, `replace-then-find`). The first character typed
  takes that text's place (`search-find-other-text`).
- `enter` in an empty field does nothing (`search-find-empty`).
- `c-u` does nothing in these boxes, and `c-p a`, which the handbook gives as
  another way to type the wildcard, did not make one (runs with
  `tools/skplus-run.sh`).
- `c-q a` opens a box "Search and Replace" with two fields, "Search for :"
  and "Replace with:". `enter` in the first goes on to the second, `enter`
  in the second starts the command. The first holds the text of the last
  search (`replace-after-find`). An empty second field is a replacement by
  nothing (`replace-delete`).
- Once a *Search Replace* has been given, both fields hold its texts, and
  `enter` in the first starts the command at once: the second is not asked
  for (`replace-remembered`, where the second `enter` answered the first
  question with No and the `y` was typed into the headline).
- In an outline without headlines the boxes open and take their keys, and
  then nothing happens and nothing is said (`search-no-headlines`,
  `replace-no-headlines`). In a new outline, with its one headline without
  text, a search is a search that finds nothing (`search-new-outline`).

### What Search Find finds

- The search goes through the texts of the headlines, from the cursor toward
  the outline's end, and stops there: it never goes backward and never
  starts over at the top (`search-before-cursor`, `search-from-last`,
  `search-again-not-found`, `search-on-top-row`).
- The cursor's own place is searched: a text that starts right at the cursor
  is found there (`search-find`, `search-at-cursor`). One that starts before
  the cursor is not, though the cursor is inside it
  (`search-from-inside-match`).
- A text inside a longer word is found, and a second one in the same
  headline is the next place (`search-again-in-word`,
  `search-again-same-headline`).
- Headlines that do not show are passed over, and notes are never searched
  (`search-again-skips-hidden`, `search-from-closed`, `search-again-last`).
- Capitals and small letters count as the same (`search-again`,
  `search-upper`).
- A `?` in the text stands for any one character, a space too; it does not
  stand for none (`search-wildcard`, `search-wildcard-space`,
  `search-wildcard-end`).
- Found: the cursor goes to the first character of the text in the headline.
  The window follows as for *Go to Previous Position* (`search-far`,
  `search-far-last`, `search-far-in-window`, `search-far-last-row`,
  `search-far-below`, `search-far-again`), and sideways
  as far as it takes for the cursor to show (`search-wide`,
  `search-wide-last`, `search-wide-again`, `search-wide-next-headline`).
  Nothing has changed: no dot.
- Not found: a box "Search string not found", and the cursor stays
  (`search-not-found`). The next key takes the box away and does nothing
  else (`search-not-found-typed`, `search-not-found-down`).
- *Search Find* leaves the previous position as it was, found or not
  (`search-previous-find`, `search-previous-first`,
  `search-previous-not-found`).

### The place found last

SKPlus keeps the place where the last *Search Find* or *Search Again* found
its text: the headline and the column.

- A search that starts with the cursor exactly there starts one character
  further on, whatever it searches for. So a second *Search Find* for the
  same text finds the next place (`search-find-twice`), and one for another
  text misses a match right at the cursor (`search-find-other-text`: "a"
  after "apple" was found at the first headline's start is found in the
  second headline).
- Moving away and back changes nothing (`search-moved-and-back`,
  `search-moved-down-and-back`).
- Anywhere else a match at the cursor is found, as said above: on another
  headline where the text also starts at the cursor
  (`search-moved-to-a-match`, `search-moved-to-a-match-again`), and in the
  same headline once a typed character has moved the cursor
  (`search-after-typing`).
- A search that finds nothing forgets the place: after the box, *Search
  Again* finds the text the cursor is still on, and the one after that finds
  nothing again (`search-again-after-not-found`,
  `search-again-after-not-found-twice`).
- A *Search Replace* does not keep its places this way
  (`replace-local-no-again`: after No, *Search Again* asks at the same place
  again). But it honors the place a *Search Find* left
  (`replace-after-find`: started at the top, where "apple" had just been
  found, it asked at the second headline).

### Search Again

- `c-l` repeats the last *Search Find* or *Search Replace* (`search-again`,
  `search-not-found-again`, `replace-local-again`,
  `replace-local-again-yes`, `replace-no-again`, `replace-no-ask-again`),
  with the options as they are now, not as they were
  (`search-again-new-options`). Before the first search it does nothing
  (`search-again-first`).
- When it repeats a *Search Find*, it first sets the previous position to
  the cursor's headline, and does so even if it then finds nothing
  (`search-previous`, `search-previous-same-headline`,
  `search-previous-again-not-found`).

### Search Options

- `c-q o` opens a menu of eight rows. With SKPlus as installed they read:
  Ignore Case YES, Global Search YES, Ask Before Replace YES, Whole Words
  Only NO, Sound alike Words NO, Open Headlines NO, Marked Headlines NO,
  Number of Times 1.
- The cursor starts on the first row. `down` and `up` move it, from the last
  row to the first and back (`search-options-wrap`, `search-options-up`).
  `enter` turns the row's YES into NO or its NO into YES, and the cursor
  stays on the row. `esc` closes the menu. What was set stays set
  (`search-options-twice`).
- On *Number of Times* the number is typed, and `enter` takes it (the cases
  with `text:2`, `text:3` and `text:9`). In runs with `tools/skplus-run.sh`
  that `enter` also put the cursor back on the first row, the field took
  three digits and no more, and after a 0 a *Search Replace* worked on one
  place.
- The menu opens in an outline without headlines too
  (`search-options-no-headlines`).

What each does:

- *Ignore Case* NO: a text is found only as it was typed (`search-case`,
  `search-case-capital`, `replace-case`).
- *Whole Words Only* YES: a place counts only if no letter and no digit is
  right before it or right behind it. Every other character parts words,
  `_` too (`search-whole`, `search-whole-b`, `search-whole-c`,
  `search-whole-d`, `search-whole-i`, `search-whole-j`, `search-whole-k`,
  `search-whole-s`, `search-whole-x`, `search-whole-two`,
  `search-whole-with-separator`, `replace-whole`; not found:
  `search-whole-t`, `search-whole-u`, `search-whole-digit`,
  `search-whole-start`). But a place that ends where the headline's text
  ends counts whatever is before it: "pple" is found at the end of
  "pineapple and apple", and "v" at the end of "2v" (`search-whole-end`,
  `search-whole-v`).
- *Open Headlines* YES: headlines that do not show are searched too, and
  when the cursor goes to one, the closed headlines over it are opened. That
  is no change: no dot (`search-open`, `search-open-on`,
  `search-open-nothing-hidden`).
- *Marked Headlines* YES: only the headlines of the marked block are
  searched, and only while the block shows (`search-marked`,
  `search-marked-again`, `search-marked-none`, `search-marked-not-shown`,
  `replace-marked`).
- *Global Search*, *Ask Before Replace* and *Number of Times* are for
  *Search Replace*, below. *Search Find* finds one place whatever the number
  is, and starts at the cursor whatever *Global Search* says
  (`search-times`).
- *Sound alike Words* YES finds words that sound like the text: in runs with
  `tools/skplus-run.sh`, "aple" found "apple" and "bananna" found "banana".
  No case records it.

### Search Replace

- With *Global Search* YES the cursor goes to the outline's first headline,
  and the search starts there (`replace-global-from-middle`); it goes there
  even if nothing is found (`replace-not-found-from-middle`). With NO the
  search starts at the cursor (`replace-local`).
- The command works on as many places as *Number of Times* says, one as
  installed.
- With *Ask Before Replace* YES the cursor goes to each place, which opens
  the closed headlines over it if *Open Headlines* is YES
  (`replace-open-ask`), and a box asks "Replace (Y/N)?" with an N behind the
  question (`replace-ask`). `y` or `Y` replaces, and the cursor is behind
  the replacement (`replace-yes`, `replace-capital-y`, `replace-longer`,
  `replace-open-ask-yes`). `n` or `enter` does not, and the cursor is on the
  place's first character (`replace-no`, `replace-enter`,
  `replace-open-ask-no`). `esc` ends the command with the cursor on the
  place (`replace-esc`, `replace-times-yes-esc`). So does `c-u`, with a box
  "*** INTERRUPTED" that the next key takes away, doing nothing else
  (`replace-interrupt`, `replace-interrupt-key`,
  `replace-interrupt-second`). No other key does anything
  (`replace-other-keys`), `a` and `q` among them (`replace-ask-a`,
  `replace-ask-q`). A key after the answer is a key in the outline
  (`replace-yes-over`).
- A place answered with No counts as one of the number (`replace-times`,
  `replace-times-yes-yes`, `replace-times-no`, `replace-times-no-yes`).
- With *Ask Before Replace* NO it replaces without moving the cursor and
  without opening a headline: a hidden headline's text is replaced where it
  is (`replace-all-open`). When the number is reached, the cursor goes
  behind the last replacement (`replace-no-ask`, `replace-times-no-ask`,
  `replace-times-from-middle`, `replace-local-exact`).
- When there are no more places before the number is reached, the cursor
  stays where it is: not asked, that is where the search started
  (`replace-all`, `replace-all-from-middle`, `replace-all-local`,
  `replace-marked`); asked, at the last place (`replace-all-ask`,
  `replace-all-ask-no`). With *Global Search* NO the box "Search string not
  found" comes then in any case (`replace-all-local`,
  `replace-local-not-found`); with YES only if there was no place at all
  (`replace-not-found`). In `replace-all-local` the box is up over rows that
  still show the old text; they are drawn anew once it is gone
  (`replace-all-local-box-gone`).
- The replacement goes in as it was typed: a `?` in it is a question mark
  (`replace-wildcard`), and its capitals are kept whatever the replaced text
  had (`replace-case`, `replace-all`). What was put in is not searched again
  by the same command (`replace-same`); a *Search Again* is a new one, and
  finds it (`replace-no-ask-again`).
- A replacement that leaves a space at the headline's end loses the space,
  as after any change, and the cursor is where the replacement ended
  (`replace-delete-at-end`).
- *Delete Undo Headline* does not take a replacement back (`replace-undo`).
- A replacement is a change of the outline, with its dot, also when the text
  put in is the text that was there (`replace-by-the-same`).
- The previous position stays as it was (`replace-global-previous`,
  `replace-local-previous`).
- A replacement can make a headline longer than typing at its end can: 255
  characters. What does not fit is cut off at the headline's end, and the
  command goes on (`replace-too-long`: nine times one character more in a
  headline of 252, which is 255 long afterward; `replace-too-long-full`: one
  more in a headline of 254). See "The most a headline holds".

## The time and date

- *Insert Time & Date at Cursor* (`c-q t`) puts SKPlus's time and date into
  the headline at the cursor, as `12:54pm Dec 05,2026`: 19 characters, no
  space behind them. What follows the cursor moves right, in overwrite mode
  too, and the cursor goes behind the date (`date-at-cursor`,
  `date-overwrite`).
- With the cursor beyond the text's end, spaces fill the text up to it
  (`date-past-end`).
- What was typed in the headline before is final, and so is the date:
  *Delete Undo Headline* right after takes neither back (`date-undo`).
- A headline without room for the date gets it all the same, and is cut off
  behind its 255th character, one more than a headline holds
  (`date-no-room`: 252 characters and the date leave 255).
- *Insert Time & Date at End of File* (`c-q u`) makes a new headline of the
  top level at the outline's end, whatever the level of the last one and
  whether or not that one shows, with the date for its text and the cursor
  behind it (`date-at-end`, `date-at-end-deep`, `date-at-end-hidden`). The
  previous position stays what it was (`date-at-end-previous`), and what was
  typed in the headline the cursor left is final (`date-at-end-undo`).
- In an outline without a headline neither command does anything
  (`date-empty`, `date-at-end-empty`).
- In a note's window `c-q t` puts the date into the note at the cursor
  (`note-date`).
- The recorder writes `--:--xm` for the first time of day in each row of
  `screen.txt`, since SKPlus's clock differs in every run; the replay types
  the time and date that the saved file has.

## Boxes over the window

- A command that cannot be done where the cursor is says so in a box over the
  window's top left corner, with the cursor in the box: "Cannot promote here",
  "Cannot demote here", "Cannot move headline here", "Destination is in
  block". The next key, whichever
  it is, takes the box away and does nothing else (`box-then-key`,
  `box-then-type`; a run with `tools/skplus-run.sh` of `c-right esc` left the
  outliner open).
- The question "Delete hidden headlines (Y/N)?" is in such a box, which stays
  until Y or N.
- So are "Search string not found", which the next key takes away like a
  "Cannot" box, and the question "Replace (Y/N)?" of *Search Replace*; see
  "Searching".
- `f2` is a key like any other here. The recorder presses it twice, so that a
  case that ends with a "Cannot" box has the outline as it is in its
  `out.OTL`; a case that ends with the question has the file as it was given.

## A new outline

- Started without a file, SKPlus shows one headline without text, and "Line
  1 Level 1" (`new-outline`). Typing and the commands work in it as in any
  outline (`new-outline-type`, `new-outline-delete`), and `f2` writes a file
  with what it holds.
- That is not the outline without headlines that a file can hold, where
  nothing can be typed; see "The screen".

## Saving and leaving

- `f2` (`c-k d`) writes the file every time, changed or not. The cursor's bit
  goes on the cursor's headline and each headline's open bit is written as it
  stands (every case's `out.OTL` is such a save).
- `esc` leaves. It writes the file first only if the outline has changed since
  the last save, which is what the dot on the bottom frame line shows; a save
  takes the dot away (`changed-mark-after-save`).
- Moving the cursor, opening and closing are not changes: after any of them
  `esc` leaves the file untouched, and only `f2` puts them in the file (runs
  with `tools/skplus-run.sh`: `esc`; `down esc`; `kp- esc`; `down up esc`; the
  file was not written in any of them).
- A change to a headline's text is one, and so is every command that makes,
  cuts, joins, deletes, promotes, demotes or moves a headline. So are some
  commands that change nothing: N at "Delete hidden headlines (Y/N)?"
  (`delete-headline-closed-no`), `bksp` at the start of a headline that is too
  long to join the one above (`join-before-too-long`), `del` at the end of the
  text or beyond it (`delete-char-at-end`, `col-past-end-delete`), `bksp`
  beyond the end (`col-past-end-delete-before`), a space or `c-i` at the end
  (`trail-type`, `tab-at-end`), and `c-q l`, also with nothing to take back
  (`undo-nothing`). When `c-q l` takes back every change, the dot stays
  (`changed-mark-after-undo`). After `del` beyond the end and after a lone
  `c-q l`, `esc` did write the file (two runs with `tools/skplus-run.sh`).
- Not changes: `ins`, `c-q y` at the end of the text or beyond it
  (`col-past-end-delete-rest`), `c-t` there and `bksp` at the start of the
  text when they join nothing (`delete-word-at-end`,
  `col-past-end-delete-word`, `join-next-too-long`,
  `delete-before-at-file-start`, `join-before-both-noted`), a command that
  SKPlus answers with a "Cannot" box (`demote-first`), a character that is
  refused (`char-right-260-type`).

## A note's window

A note is edited by SKPlus's Notepad, in a window of its own. What follows is
what that window does with the keys the outliner's handbook names for a
headline; the Notepad's other commands (blocks, search, reformatting a
paragraph, its settings) were not looked at.

- *Attached Note* (`f9`, or `*` on the keypad) opens the note of the cursor's
  headline in a window over the outline's top left corner: 8 rows of 48
  columns in a double frame, while the outline's frame goes single. The top
  frame line holds the headline's text and "Line n Col n", both counted from
  1. The bottom one holds a dot once the note has changed, the word Insert in
  insert mode, "Indent", "Margin 65" and the time. The legend's last row reads
  "Outlook Attached Note" and ends in "Esc-Outline" (`note-open`,
  `note-open-keypad`). A headline without a note gets an empty window
  (`note-open-new`).
- The cursor starts at Line 1 Col 1, also in a note that was open before
  (`note-reopen`).
- The window's dot is its own: it says that the note has changed since this
  window was opened, and is gone when the note is opened again
  (`note-reopen-changed`). The outline's dot goes on with it and stays
  (`note-close-new-typed`).
- Insert and overwrite mode are the Notepad's own. The outline's mode does not
  go into the window (`note-open-own-insert-mode`), the window's does not come
  back to the outline (`note-close-overwrite`), and the next note's window
  opens in the mode the last one was left in (`note-reopen-overwrite`).
- Inside the window `f9` does nothing (`note-f9-inside`), and `*` on the
  keypad types a `*` (`note-keypad-star-inside`).
- `f2` does nothing in the window: no file is written. So a recording that
  ends in the window is made with `tools/skplus-record.sh -n`, which closes
  the window with `esc` before it saves.

## Moving in a note

- The cursor goes anywhere: right of a line's end as well (`note-right`,
  `note-right-past-end`), and `up` and `down` keep its column whatever the
  lines hold (`note-down-keeps-col`). It stops at the note's first and last
  line (`note-up-at-top`, `note-down-at-end`), and at column 1 going left:
  `left` does not go on to the line above (`note-left-at-start`).
- `end` goes behind the line's last character and `home` to column 1
  (`note-end`, `note-end-home`); `c-pgup` goes to the note's start, `c-pgdn`
  behind the last character of its last line (`note-note-end`,
  `note-note-end-start`).
- The WordStar keys do the same: `c-e`, `c-x`, `c-s` and `c-d` for the arrows,
  `c-q s` and `c-q d` for the line's ends, `c-q r` and `c-q c` for the note's,
  `c-r` and `c-c` for a screen (`note-wordstar-moves`,
  `note-wordstar-line-end`, `note-wordstar-line-start`,
  `note-wordstar-note-start`, `note-wordstar-pages`).
- `c-home` (`c-q e`) goes to the window's first row, and `c-end` (`c-q x`) to
  the row before its last, or to the note's last line if that is higher up.
  The cursor keeps its column and the text does not move (`note-window-start`,
  `note-window-start-wordstar-keys`, `note-window-start-col`,
  `note-window-start-at-end`, `note-window-end`,
  `note-window-end-wordstar-keys`, `note-window-end-col`,
  `note-window-end-short`, `note-window-end-at-end`).
- *Word Right* (`c-f`). A word is letters and digits; everything else stands
  between words. The cursor goes to the start of the next word on its line,
  and after the line's last word to the line's end (`note-word-right-3`,
  `note-word-right-4`, `note-word-right-punct`). From the end of a line, or
  from beyond it, it goes to the first word of the lines below, over lines
  that have none (`note-word-right-over-empty`, `note-word-right-past-end`);
  with no word below, to the end of the note's last line
  (`note-word-right-last`, `note-word-right-no-more`).
- *Word Left* (`c-a`) goes to the start of the word the cursor is in or behind
  (`note-word-left-first-word`, `note-word-left-punct`). With no word before
  the cursor on its line it goes to the end of the line above, an empty one
  too (`note-word-left-line-above`, `note-word-left-twice`,
  `note-word-left-empty-above`); on the note's first line, to column 1
  (`note-word-left-at-start`).

## How a note's window follows

- Down, the cursor keeps off the window's last row, as in the outline: from
  the row before it the text moves up instead (`note-scroll-down-6`,
  `note-scroll-down-7`, `note-scroll-down-9`). Up, the text moves only when
  the cursor is on the first row (`note-scroll-down-9-up-8`). A jump moves
  the text as little as it takes (`note-long-end`, `note-page-then-end`).
- `pgdn` moves the text and the cursor 7 lines down, the cursor staying on its
  row (`note-page-down`, `note-page-down-twice`, `note-page-down-row-3`).
  Neither goes beyond the note's last line, so the text can end with that
  line alone on the window's first row (`note-page-down-thrice`), and a note
  shorter than the window does so at once (`note-page-down-short`). `pgup`
  takes both 7 lines up, as far as there are lines (`note-page-down-up`,
  `note-page-up-from-end`, `note-page-up-near-top`).
- `c-w` and `c-z` move the text by one line and leave the cursor on its line
  (`note-scroll-window-up`, `note-scroll-window-down-from-row-2`,
  `note-scroll-window-down-from-row-4`, `note-scroll-window-up-down`). `c-w`
  shows one more line above, up to the note's first
  (`note-scroll-window-up-at-top`); a cursor that would come to the window's
  last row goes up a line instead (`note-scroll-window-up-from-row-7`,
  `note-scroll-window-up-thrice`). `c-z`
  shows one more line below; a cursor on the window's first row goes down
  with it, and here stays on the first row (`note-scroll-window-down`,
  `note-scroll-window-down-thrice`, `note-scroll-window-down-then-up`). It
  goes on only until the window's last row is empty, so a note of seven lines
  or fewer does not scroll (`note-scroll-window-down-25`,
  `note-scroll-window-down-at-end`, `note-scroll-window-down-short`,
  `note-scroll-window-down-7-lines`, `note-scroll-window-down-8-lines`,
  `note-scroll-window-down-9-lines`). The cursor keeps its column
  (`note-scroll-window-down-col`).
- Sideways the text moves as little as it takes, in both directions, and the
  cursor can stand on the window's first and last column (`note-wide-end`,
  `note-wide-end-left-30`, `note-wide-end-left-60`, `note-wide-right-47`,
  `note-wide-right-50`, `note-wide-right-50-left-10`); `home` brings it back
  to the left edge (`note-wide-end-home`). So does a new line
  (`note-enter-wide`) and the wrapping of a line (`note-wrap-wide-end`).

## A note's previous position

- The Notepad keeps a line and a column as the previous position. `c-q p`
  puts the cursor there, and where the cursor was is the previous position
  then: a second `c-q p` goes back (`note-position-back`,
  `note-position-col`). The text moves as for any jump
  (`note-position-window`).
- When a note's window opens, it is the note's first character, also in a
  note that was open before (`note-position-at-open`,
  `note-position-reopen`).
- A command given by a Ctrl-letter key makes the cursor's place the previous
  position before it does anything: `c-x`, `c-e`, `c-d`, `c-s`, `c-f`,
  `c-a`, `c-r`, `c-c`, `c-w`, `c-z`, `c-g`, `c-h`, `c-t`, `c-y`, and after
  `c-q` the keys `s`, `d`, `r`, `c`, `e`, `x` and `y`
  (`note-position-set-down`, `note-position-set-up`,
  `note-position-set-right`, `note-position-set-left`,
  `note-position-set-word-right`, `note-position-set-word-left`,
  `note-position-set-page-up`, `note-position-set-page-down`,
  `note-position-set-scroll-up`, `note-position-set-scroll-down`,
  `note-position-set-delete`, `note-position-set-delete-before`,
  `note-position-set-join`, `note-position-set-delete-word`,
  `note-position-set-delete-line`, `note-position-set-line-start`,
  `note-position-set-line-end`, `note-position-set-note-start`,
  `note-position-set-note-end`, `note-position-set-window-start`,
  `note-position-set-window-end`, `note-position-set-delete-rest`).
- The same commands by their other keys leave it alone: the arrows, `home`,
  `end`, `pgup`, `pgdn`, `c-pgup`, `c-home`, `c-end`, `bksp` and `del`. So do
  typing, `enter`, and three Ctrl-letter keys: `c-m`, `c-i` and `c-v`
  (`note-position-kept-arrows`, `note-position-kept-line-ends`,
  `note-position-kept-pages`, `note-position-kept-note-start`,
  `note-position-kept-window-ends`, `note-position-kept-join`,
  `note-position-kept-join-next`, `note-position-kept-delete`,
  `note-position-kept-type`, `note-position-kept-enter`,
  `note-position-kept-enter-wordstar`, `note-position-kept-tab`,
  `note-position-kept-insert-mode`).
- It is a line and a column, not a place in the text. Characters typed or
  deleted before it on its line leave it in its column
  (`note-position-typed-before`, `note-position-rest-deleted`), and so does
  `enter` on its line, before or after it: it stays on the upper part
  (`note-position-line-cut`, `note-position-line-cut-after`). Lines put in or
  taken out above it move it with its line (`note-position-kept-enter`,
  `note-position-kept-join`, `note-position-kept-join-next`). When its line
  is joined to the one above, it goes to that line, in its column
  (`note-position-line-joined`, `note-position-next-line-joined`,
  `note-position-set-join`). When a paragraph is filled again and has fewer
  lines, a previous position on a line that is gone is on the paragraph's
  last line (`note-position-wrapped-above`, `note-position-wrapped`).
- `c-y` makes the cursor's place the previous position like the other
  Ctrl-letter keys, so it is then on the line that took the deleted one's
  place, or on the note's last line, emptied (`note-position-line-deleted`,
  `note-position-last-line-deleted`).

## Typing in a note

- In insert mode a character goes in at the cursor and pushes the rest of the
  line along; in overwrite mode it takes the place of the character under the
  cursor, and at the line's end it is added (`note-type-insert`,
  `note-type-overwrite`, `note-type-overwrite-end`, `note-type-new`). `ins` or
  `c-v` goes from one mode to the other (`note-wordstar-insert-mode`).
- Beyond the end of a line the gap is filled with spaces
  (`note-type-past-end`, `note-type-empty-line`).
- A space typed at the end of a line or beyond it moves the cursor and is not
  kept (`note-space-at-end`); the spaces are there once a character follows
  them (`note-space-then-text`). In overwrite mode a space typed over a
  line's last character takes that character away (`note-overwrite-space-last`).

## A new line, and the tab

- `enter` (`c-m`) in insert mode cuts the line in two at the cursor. The upper
  part keeps what it ends in, spaces too. The lower part starts with as many
  spaces as the upper part starts with ("Indent" on the frame), and the
  cursor goes behind them (`note-enter-mid`, `note-enter-end`,
  `note-enter-start`, `note-enter-past-end`, `note-enter-indent`,
  `note-enter-indent-mid`, `note-enter-before-space`, `note-wordstar-enter`).
  Inside a line's own indentation, only the spaces before the cursor count
  (`note-enter-in-indent`, `note-enter-in-indent-1`). At the line's end
  there is nothing to take down: the new line is empty, and the cursor stands
  in the column where the spaces would end (`note-enter-wide`).
- In overwrite mode `enter` cuts nothing: the cursor goes to column 1 of the
  next line, and only after the note's last line is there a new one
  (`note-enter-overwrite`, `note-enter-overwrite-indent`,
  `note-enter-overwrite-last`).
- `tab` (`c-i`) goes by the nearest line above that is not empty: to the
  column where that line's next word starts, or to its end after its last
  word (`note-tab`, `note-tab-thrice`, `note-tab-ctrl-i`,
  `note-tab-empty-line`, `note-tab-twice-comma`, `note-tab-from-line-end`,
  `note-tab-under-empty-line`, `note-tab-under-empty-line-twice`,
  `note-tab-under-empty-line-mid`). A line of nothing but spaces is not
  empty: its end is the stop (`note-tab-under-spaces`). A word is what
  stands between spaces here, with its hyphens, commas and periods
  (`note-tab-punctuation`); for `c-f` and `c-a` it is letters and digits.
- In insert mode spaces are put in at the cursor up to the stop. In overwrite
  mode, and with the cursor at the end of its own line or beyond it, only
  the cursor moves (`note-tab-overwrite`, `note-tab-from-line-end`).
- On the note's first line `tab` does nothing (`note-tab-first-line`,
  `note-tab-first-line-mid`).
- With the cursor at the end of that line above or beyond it, `tab` goes to
  the first character that is not a space in the cursor's own line, which
  can be to the left (`note-tab-beyond-line-above`,
  `note-tab-beyond-no-indent`, `note-tab-overwrite-past-line-above`). In
  insert mode, where that is to the right, the spaces put in push the text
  as far again: an indented line moves right by its indentation with each
  `tab` (`note-tab-past-line-above`, `note-tab-past-line-above-twice`). If
  the cursor's line has no such character, the column is that of the first
  one in the lines below (`note-tab-beyond-empty-then-indent`,
  `note-tab-beyond-on-empty-line`, `note-tab-beyond-on-spaces`,
  `note-tab-line-end-then-beyond`), and column 1 if there is none
  (`note-tab-beyond-last-line`, `note-tab-only-empty-above`).

## The margin

- A character typed in a column beyond the margin, 65, wraps its line if the
  line is then longer than the margin (`note-wrap-64`, `note-wrap-65`,
  `note-wrap-66`, `note-wrap-more`). Typing before the margin never wraps,
  however long the line gets (`note-wrap-not-before-margin`,
  `note-wrap-wide-start`); typing beyond it does so in overwrite mode too
  (`note-wrap-overwrite`), and with the cursor far beyond the line's end
  (`note-wrap-free-cursor`, `note-wrap-free-cursor-66`).
- The line is cut at the last space that leaves it no longer than the margin.
  That space goes, with any that follow it; spaces before it stay at the end
  of the upper line (`note-wrap-two-spaces`, `note-wrap-spaces-kept`,
  `note-wrap-end-spaces-kept`). The break is in the note as a line's end: the
  file has the lines as the window shows them.
- A word longer than the margin is not cut: the line is cut at the first space
  after it, and without one not at all (`note-wrap-long-word`,
  `note-wrap-long-first-word`). A word of just 65 characters fills a line,
  and the word typed after it goes to the next (`note-wrap-word-64-space-text`,
  `note-wrap-word-65-space-text`).
- Wrapping fills the rest of the paragraph again: the cursor's line and the
  lines below it, up to a line that is empty or all spaces or to the note's
  end, are taken as one text, each line joined to the one before by a single
  space in place of the spaces it starts with, and that text is cut at the
  margin line after line (`note-wrap-paragraph`, `note-wrap-paragraph-more`,
  `note-wrap-three-lines`, `note-wrap-empty-line-ends`,
  `note-wrap-spaces-line-ends`, `note-wrap-indented-line-joins`,
  `note-wrap-full-line-below`, `note-wrap-last-line`, `note-wrap-wide-end`,
  `note-wrap-wide-mid`).
- Every line cut off starts with as many spaces as the cursor's line does
  (`note-wrap-indent`, `note-wrap-indent-paragraph`).
- The cursor stays with the character it was at
  (`note-wrap-64-space-text`, `note-wrap-65-space-text`,
  `note-wrap-paragraph-65-space-text`, `note-wrap-wide-mid`,
  `note-wrap-wide-mid-space`).
- A space typed at a line's end is not kept beyond the margin either
  (`note-wrap-65-space`, `note-wrap-paragraph-65-space`,
  `note-wrap-free-cursor-space`). But when the line is longer than the margin
  the space wraps it all the same, and the cursor then comes back to the end
  of the text: the space is lost, and the next character joins the last word.
  So a line from a file that is longer than the margin is cut into lines by a
  space at its end (`note-wrap-wide-end-space`), the word typed after that
  space joins the line's last word (`note-wrap-wide-end-space-text`), and the
  word typed after a word longer than the margin becomes part of it
  (`note-wrap-long-word-space`, `note-wrap-long-word-space-text`,
  `note-wrap-word-66-space-text`, `note-wrap-short-then-long-word`).

## Deleting in a note

- `bksp` (`c-h`) takes out the character before the cursor (`note-bksp-mid`).
  Beyond a line's end only the cursor goes left (`note-bksp-past-end`). In
  column 1 it joins the line to the one above, the cursor where the two meet
  (`note-bksp-line-start`); at the note's start it does nothing
  (`note-bksp-note-start`).
- `del` (`c-g`) takes out the character under the cursor (`note-del-mid`,
  `note-wordstar-delete`). At a line's end it joins the next line to it, and
  from beyond the end it first fills the gap with spaces
  (`note-del-line-end`, `note-del-past-end`); at the note's end it does
  nothing (`note-del-note-end`).
- *Delete Word* (`c-t`). On a space: the spaces from the cursor on go. On any
  other character: that character goes, with the letters and digits right
  after it and with every space that follows them, not one as in a headline
  (`note-delete-word`, `note-delete-word-mid`, `note-delete-word-on-space`,
  `note-delete-word-indent`, `note-delete-word-last`,
  `note-delete-word-comma`, `note-delete-word-two-spaces`,
  `note-delete-word-mid-two-spaces`). At a line's end or beyond it, it joins
  the next line as `del` does (`note-delete-word-line-end`,
  `note-delete-word-past-end`).
- `c-y` takes out the cursor's line, and the cursor goes to column 1 of the
  line that takes its place (`note-delete-line-first`,
  `note-delete-line-mid`). The note's last line is emptied and stays
  (`note-delete-line-last`).
- `c-q y` takes out the rest of the line from the cursor on (`note-delete-rest`,
  `note-delete-rest-last-word`).

## Taking changes back in a note

The Notepad has *Delete Undo Line* on `c-q l` as well. It puts the cursor's
line back as it was when the cursor came to it, and the cursor stays in its
column (`note-undo-typed`, `note-undo-deleted`, `note-undo-word`,
`note-undo-rest`, `note-undo-overwrite`, `note-undo-beyond-end`). A second
`c-q l` changes nothing (`note-undo-twice`), and what is typed after the
first is taken back by the next (`note-undo-then-type`, `note-undo-again`).
Only the cursor's line comes back: a line changed earlier, and left since,
stays as it is (`note-undo-second-line`).

- With nothing to take back the text stays, but the window's dot and the
  outline's go on (`note-undo-nothing`, `note-undo-after-close`).
- It comes by a Ctrl letter, so the cursor's place becomes the previous
  position (`note-undo-sets-previous`).
- The line stays open to it over the keys that move inside the line or
  change the typing mode: `right`, `home`, `c-f` and `c-a`, `c-q d` and
  `c-q s`, `ins` (`note-undo-after-right`, `note-undo-after-home`,
  `note-undo-after-words`, `note-undo-after-line-ends`,
  `note-undo-after-insert-mode`). Unlike in a headline, the Ctrl keys count
  as the plain ones do. It also stays open over a key that does nothing
  where the cursor is: `up` on the first line and `down` on the last
  (`note-undo-after-up-at-top`, `note-undo-after-down-at-end`), `c-home` on
  the window's first row (`note-undo-after-window-start`), `c-w` while the
  window shows the note's start (`note-undo-after-scroll-none`), `c-i` on
  the first line (`note-undo-after-tab-first-line`), and `f9`
  (`note-undo-after-f9`).
- Nothing is left to take back once the cursor has been off the line
  (`note-undo-left-line`) or the window has been closed
  (`note-undo-after-close`).
- Some keys end it although the cursor stays on its line: `pgup` on the
  note's first line (`note-undo-after-page-up`), `c-pgup` there
  (`note-undo-after-note-start`), `c-pgdn` on the last line
  (`note-undo-after-note-end`), `c-q x` on the row it goes to
  (`note-undo-after-window-end`), `c-q p` (`note-undo-after-previous`), and
  `c-z` and `c-w` when they did move the window (`note-undo-after-scroll`,
  `note-undo-after-scroll-up`).
- `tab` below the first line ends it as well, and before it does its own
  work: what was typed before the `tab` stays (`note-undo-after-tab`,
  `note-undo-after-tab-overwrite`), and the spaces that the `tab` put in
  are taken back (`note-undo-tab-spaces`), with what was typed after it
  (`note-undo-after-tab-typed`).
- A line break, a join and a deleted line are not taken back
  (`note-undo-enter`, `note-undo-join`, `note-undo-line-deleted`), and
  neither is the note's last line, which `c-y` only empties
  (`note-undo-last-line-deleted`). What is typed after one of them is taken
  back, to the line as it was left (`note-undo-after-enter`,
  `note-undo-after-join`, `note-undo-after-join-above`,
  `note-undo-after-line-deleted`).
- After typing that wrapped the line the cursor is on a new line, and that
  line comes back as the wrap left it (`note-undo-wrap`); right after the
  wrap there is nothing to take back (`note-undo-at-wrap`). A character
  typed beyond the margin, on a line longer than the margin, ends it even
  when nothing can be wrapped: of 70 letters typed without a space none is
  taken back (`note-undo-beyond-margin`).

## Spaces at the end of a note's line

- A line of a note can end in spaces: those that came from the file stay
  (`note-trail-end`), and typing or deleting elsewhere in the line leaves
  them (`note-trail-type`, `note-trail-space`, `note-trail-overwrite`,
  `note-trail-del-first`, `note-trail-delete-word-first`), as does deleting
  some of the spaces themselves (`note-trail-bksp-end`,
  `note-trail-bksp-space`, `note-trail-delete-rest-spaces`).
- They go when a deletion that reaches the line's end takes out a character
  that is not a space: the line then ends at its last such character
  (`note-trail-bksp-last-letter`, `note-trail-del-last-letter`,
  `note-trail-bksp-four`, `note-trail-delete-word`, `note-trail-delete-rest`,
  `note-trail-bksp-last-word`, `note-trail-del-last-word`,
  `note-trail-del-last-word-enter`, `note-trail-split-then-bksp`).

## Closing a note

- `esc` closes the window, and the outline is as it was before, with the mark
  of a note before the headline if it has one now (`note-close-unchanged`,
  `note-close-new-typed`).
- A note without any text is no note: the headline has none after the window
  was opened and closed (`note-close-new-empty`), after what was typed was
  deleted again (`note-close-typed-deleted`), after spaces that were not kept
  (`note-close-spaces`), and when the note's text was deleted
  (`note-close-delete-line`, `note-close-delete-rest`).
- Empty lines are text: a note of one line's end is kept
  (`note-close-enter-only`), and so are the empty lines a note ends in
  (`note-close-empty-lines`).

## From note to note

- `c-q z` goes to the next headline that shows and has a note, and opens the
  note; `c-q w` does the same toward the outline's start (`note-next`,
  `note-next-twice`, `note-next-thrice`, `note-next-first`, `note-previous`,
  `note-previous-end`, `note-next-esc`, `note-next-thrice-esc`). A note under
  a closed headline is passed over. The cursor comes to the headline as
  `up` and `down` bring it, keeping its column.
- With no such headline nothing happens (`note-next-none`,
  `note-previous-none`, `note-previous-first`).
- On the outline's last headline `c-q z` opens that headline's own note, if it
  has one (`note-next-on-last`); without one nothing happens
  (`note-next-none-at-end`).
- From inside a note's window both keys close it first and then do the same
  (`note-next-from-note`, `note-next-from-changed-note`); with no other note
  to go to, the window is closed all the same (`note-next-from-note-none`,
  `note-previous-from-note-none`).

## The most a note holds

- A line takes 248 characters from the keyboard; the cursor's farthest place
  is column 249 (`note-line-248`).
- A line of 249 characters in a file is shown whole, and `end` puts the cursor
  on its last character, not behind it (`note-line-249`). One of 250 or more
  gets the box "Line too long - CR inserted" when the window opens (runs
  with `tools/skplus-run.sh` on lines of 250, 254, 255, 256 and 300
  characters).
- A note of more than 8192 bytes is cut to its first 8192 bytes when its
  window is opened, and is saved so even if nothing in it was changed
  (`note-over-8192-bytes`). A note that is not opened is saved as it came,
  whatever its length.
