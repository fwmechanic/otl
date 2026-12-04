//! The editor's screen and its loop: draw the window, take a key, do what it says.

use crate::file::OutlineFile;
use crate::term::{self, Session};
use crossterm::event::{self, Event};
use otl::key::{Base, Key};
use otl::note::{MAX_LINE_CHARS, MAX_NOTE_BYTES};
use otl::outline::{screen_char, Editor, Outcome, MARK_NOTE};
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::layout::Position;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};
use std::io;

/// A question on the status line, answered with Y or N.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Asking {
    /// `c-k q` with changes not saved.
    Abandon,
    /// A save when the file is no longer what otled read or wrote; then leave or not.
    Overwrite { leave: bool },
}

impl Asking {
    fn question(self) -> &'static str {
        match self {
            Asking::Abandon => "Abandon changes? (Y/N)",
            Asking::Overwrite { .. } => "The file changed on disk. Overwrite it? (Y/N)",
        }
    }
}

pub struct App {
    ed: Editor,
    file: OutlineFile,
    /// The file as named on the command line, for the status line.
    name: String,
    message: String,
    asking: Option<Asking>,
    leaving: bool,
}

/// Open the file and edit it until the user leaves.
pub fn run(name: &str, indent: usize) -> Result<(), String> {
    let (file, bytes) = OutlineFile::open(name).map_err(|e| format!("{name}: {e}"))?;
    let mut ed = match &bytes {
        Some(bytes) => Editor::from_otl(bytes).map_err(|e| format!("{name}: {e}"))?,
        None => Editor::new(),
    };
    ed.set_indent(indent);
    let mut app = App::new(ed, file, name);
    if bytes.is_none() {
        app.message = "New file".to_string();
    }

    let session = Session::start(true)?;
    let result = Terminal::new(CrosstermBackend::new(io::stdout()))
        .and_then(|mut terminal| app.run(&mut terminal))
        .map_err(|e| format!("the terminal failed: {e}"));
    drop(session);
    result
}

impl App {
    fn new(ed: Editor, file: OutlineFile, name: &str) -> App {
        App {
            ed,
            file,
            name: name.to_string(),
            message: String::new(),
            asking: None,
            leaving: false,
        }
    }

    fn run(&mut self, terminal: &mut Terminal<impl Backend<Error = io::Error>>) -> io::Result<()> {
        while !self.leaving {
            terminal.draw(|frame| self.draw(frame))?;
            if let Event::Key(ev) = event::read()? {
                if let Some(key) = term::key_of(&ev) {
                    self.key(key);
                }
            }
        }
        Ok(())
    }

    fn key(&mut self, key: Key) {
        if let Some(asking) = self.asking {
            match key.base {
                Base::Char('y' | 'Y') => {
                    self.asking = None;
                    match asking {
                        Asking::Abandon => self.leaving = true,
                        Asking::Overwrite { leave } => self.write(leave),
                    }
                }
                Base::Char('n' | 'N') | Base::Esc => self.asking = None,
                _ => {}
            }
            return;
        }
        self.message.clear();
        match self.ed.key(key) {
            Outcome::Done | Outcome::Prefix => {}
            Outcome::Save => self.save(false),
            Outcome::Leave if self.ed.changed() => self.save(true),
            Outcome::Leave => self.leaving = true,
            Outcome::Abandon if self.ed.changed() => self.asking = Some(Asking::Abandon),
            Outcome::Abandon => self.leaving = true,
            Outcome::Full => self.message = "A headline holds 254 characters".to_string(),
            Outcome::NoteLineFull => {
                self.message = format!("A line of a note holds {MAX_LINE_CHARS} characters")
            }
            Outcome::NoteFull => self.message = format!("A note holds {MAX_NOTE_BYTES} bytes"),
            Outcome::NoSuchChar(c) => {
                self.message = format!("An .OTL file cannot hold the character {c}")
            }
            Outcome::Unknown(key) => {
                self.message = format!("{key} is not a command in this version")
            }
        }
    }

    fn save(&mut self, leave: bool) {
        if self.file.changed_on_disk() {
            self.asking = Some(Asking::Overwrite { leave });
        } else {
            self.write(leave);
        }
    }

    fn write(&mut self, leave: bool) {
        match self.file.save(&self.ed.to_otl()) {
            Ok(()) => {
                self.ed.set_changed(false);
                self.message = "Saved".to_string();
                self.leaving = leave;
            }
            Err(e) => self.message = format!("Not saved: {e}"),
        }
    }

    /// SKPlus's arrangement without its frame and key legend: one line at the top
    /// with all that otled has to say, and the outline below it. While a note's
    /// window is open the note is there in the outline's place.
    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let (width, height) = (usize::from(area.width), usize::from(area.height));
        if height < 3 || width < 20 {
            return; // too small to show an outline in
        }
        self.ed.set_size(height - 1, width);

        let bar = Style::new().add_modifier(Modifier::REVERSED);
        let (status, question_end) = self.status_line(width);
        let mut lines = vec![Line::raw(status)];
        let note = self.ed.note();
        if let Some(note) = note {
            lines.extend(note.window().into_iter().map(Line::raw));
        }
        let outline = if note.is_some() {
            Vec::new()
        } else {
            self.ed.window()
        };
        for row in outline {
            if row.current {
                let cells: Vec<char> = row.text.chars().collect();
                let from = row.bar_from.min(cells.len());
                let mut rest: String = cells[from..].iter().collect();
                rest.extend(std::iter::repeat_n(' ', width.saturating_sub(cells.len())));
                lines.push(Line::from(vec![
                    Span::raw(cells[..from].iter().collect::<String>()),
                    Span::styled(rest, bar),
                ]));
            } else {
                lines.push(Line::raw(row.text));
            }
        }
        frame.render_widget(Paragraph::new(lines), area);

        let at = match (question_end, note) {
            (Some(col), _) => (col, 0),
            (None, Some(note)) => (note.cursor_col(), 1 + note.cursor_row()),
            (None, None) => (self.ed.cursor_col(), 1 + self.ed.cursor_row()),
        };
        frame.set_cursor_position(Position::new(at.0.min(width - 1) as u16, at.1 as u16));
    }

    /// The status line, and where the cursor goes on it while a question or a
    /// "Cannot" message is up. From the left: the file's name; SKPlus's dot once
    /// the outline has changed, and "Insert" unless typing overwrites; what otled
    /// says or asks; at the right the cursor's line and level. SKPlus has these on
    /// its frame's two lines and in a box over the window. While a note's window
    /// is open, the name gives its place to the note's mark and the text of the
    /// note's headline, and the level to the cursor's column, as on the frame of
    /// SKPlus's window for a note.
    fn status_line(&self, width: usize) -> (String, Option<usize>) {
        let len = |s: &str| s.chars().count();
        let mut state = Vec::new();
        if self.ed.changed() {
            state.push("•");
        }
        if !self.ed.overwrite() {
            state.push("Insert");
        }
        let state = state.join(" ");
        // A question and a "Cannot" message have the cursor, as SKPlus's box has,
        // until a key answers.
        let notice = self.ed.notice();
        let asks = self.asking.is_some() || notice.is_some();
        let said = match (self.asking, notice, self.ed.prefix()) {
            (Some(asking), _, _) => asking.question().to_string(),
            (None, Some(notice), _) => notice.text().to_string(),
            (None, None, Some(key)) => key.to_string(),
            (None, None, None) => self.message.clone(),
        };
        // An outline without headlines shows neither line nor level, as in SKPlus.
        let mut right = match (self.ed.note(), self.ed.line_and_level()) {
            (Some(note), _) => {
                let (line, col) = note.line_and_col();
                format!("═ Line {line:4} Col {col:3} ═")
            }
            (None, Some((line, level))) => format!("═ Line {line:4} Level {level:2} ═"),
            (None, None) => "═".to_string(),
        };
        let mut parts: Vec<String> = [state, said]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        // "═ part ═ part " and, for a question, the cursor's cell and a space.
        let taken = |parts: &[String]| {
            let between = 3 * parts.len().saturating_sub(1);
            3 + parts.iter().map(|p| len(p)).sum::<usize>() + between + if asks { 2 } else { 0 }
        };
        // In a narrow window the name gives way first: of a path its end is kept,
        // as long as the file's own name shows whole. Then the line and level
        // give way, and what is left is cut at the window's edge. Of a note's
        // headline the start is kept, as much as there is room for.
        let others = taken(&parts) + if parts.is_empty() { 0 } else { 3 };
        let room = width.saturating_sub(others + len(&right));
        let headline = self.ed.current().filter(|_| self.ed.note().is_some());
        if let Some(headline) = headline {
            let text = headline.text.iter().map(|&b| screen_char(b));
            let shown: String = [MARK_NOTE, ' ']
                .into_iter()
                .chain(text)
                .take(room)
                .collect();
            if len(&shown) > 2 || headline.text.is_empty() && room >= 1 {
                parts.insert(0, shown.trim_end().to_string());
            }
        }
        let name: Vec<char> = self.name.chars().collect();
        let file = name.iter().rev().take_while(|&&c| c != '/').count();
        if headline.is_some() {
            if taken(&parts) + len(&right) > width {
                right.clear();
            }
        } else if room >= file {
            let name: String = name[name.len().saturating_sub(room)..].iter().collect();
            parts.insert(0, name);
        } else if taken(&parts) + len(&right) > width {
            right.clear();
        }
        let mut line = format!("═ {} ", parts.join(" ═ "));
        let question_end = asks.then(|| len(&line));
        if asks {
            line.push_str("  ");
        }
        let fill = width.saturating_sub(len(&line) + len(&right));
        line.push_str(&"═".repeat(fill));
        line.push_str(&right);
        (line.chars().take(width).collect(), question_end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use std::fs;
    use std::path::PathBuf;

    /// A top / B mid / C deep / D deepest / B2 mid leaf / E closed leaf / F open leaf,
    /// all open but E.
    const OUTLINE: &[u8] = include_bytes!("../../../testdata/cases/view-close-all/in.OTL");

    struct Scratch {
        dir: PathBuf,
        path: PathBuf,
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    /// An app on a copy of the outline in a folder of its own.
    fn app(test: &str) -> (App, Scratch) {
        let dir = std::env::temp_dir().join(format!("otled-app-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("T.OTL");
        fs::write(&path, OUTLINE).unwrap();
        let (file, bytes) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        let ed = Editor::from_otl(&bytes.unwrap()).unwrap();
        (App::new(ed, file, "T.OTL"), Scratch { dir, path })
    }

    fn keys(app: &mut App, keys: &str) {
        for name in keys.split_whitespace() {
            app.key(Key::parse(name).unwrap_or_else(|| panic!("{name}: not a key")));
        }
    }

    /// The screen as rows of text, the cursor's place, and the cells of the bar.
    struct Drawn {
        rows: Vec<String>,
        cursor: (u16, u16),
        bar: Vec<(u16, u16)>,
    }

    fn draw(app: &mut App, width: u16, height: u16) -> Drawn {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        let mut rows = Vec::new();
        let mut bar = Vec::new();
        for y in 0..height {
            let mut row = String::new();
            for x in 0..width {
                let cell = &buffer[(x, y)];
                row.push_str(cell.symbol());
                if cell.modifier.contains(Modifier::REVERSED) {
                    bar.push((x, y));
                }
            }
            rows.push(row.trim_end().to_string());
        }
        let at = terminal.get_cursor_position().unwrap();
        Drawn {
            rows,
            cursor: (at.x, at.y),
            bar,
        }
    }

    #[test]
    fn the_screen_is_skplus_s_without_its_frame_and_legend() {
        let (mut app, _scratch) = app("screen");
        keys(&mut app, "down kp-");
        let Drawn { rows, cursor, bar } = draw(&mut app, 40, 9);
        assert_eq!(
            rows,
            [
                "═ T.OTL ═ Insert ══ Line    2 Level  2 ═",
                "   A top",
                "    ▌B mid",
                "     ► C deep",
                "     B2 mid leaf",
                "   E closed leaf",
                "   F open leaf",
                "",
                "",
            ]
        );
        assert_eq!(cursor, (5, 2));
        // The bar runs from the mark before the text to the edge of the screen.
        assert_eq!(bar, (4..40).map(|x| (x, 2)).collect::<Vec<_>>());
    }

    #[test]
    fn the_window_is_as_tall_as_the_screen_allows() {
        let (mut app, _scratch) = app("small");
        keys(&mut app, "c-pgdn");
        let Drawn { rows, cursor, .. } = draw(&mut app, 30, 6);
        // Five rows of outline; the cursor keeps off the last of them, as in SKPlus.
        assert_eq!(
            rows[1..6],
            [
                "         D deepest",
                "     B2 mid leaf",
                "   E closed leaf",
                "  ▌F open leaf",
                ""
            ]
        );
        assert_eq!(cursor, (14, 4));
    }

    #[test]
    fn a_key_that_is_not_a_command_is_named_on_the_status_line() {
        let (mut app, _scratch) = app("unknown");
        keys(&mut app, "f7");
        let Drawn { rows, .. } = draw(&mut app, 80, 6);
        assert!(
            rows[0].starts_with("═ T.OTL ═ Insert ═ f7 is not a command in this version ═"),
            "{}",
            rows[0]
        );
        assert!(rows[0].ends_with("═ Line    1 Level  1 ═"), "{}", rows[0]);
        keys(&mut app, "down");
        let Drawn { rows, .. } = draw(&mut app, 80, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ Insert ═══"), "{}", rows[0]);
        // The first key of a two-key command shows until the second comes.
        keys(&mut app, "c-k");
        let Drawn { rows, .. } = draw(&mut app, 80, 6);
        assert!(
            rows[0].starts_with("═ T.OTL ═ Insert ═ c-k ═"),
            "{}",
            rows[0]
        );
    }

    #[test]
    fn in_a_narrow_window_the_name_gives_way_then_line_and_level() {
        let (mut app, _scratch) = app("narrow");
        keys(&mut app, "f7");
        // Of a path, as much of its end as there is room for.
        app.name = "some/where/T.OTL".to_string();
        assert_eq!(
            draw(&mut app, 88, 4).rows[0],
            "═ some/where/T.OTL ═ Insert ═ f7 is not a command in this version ═ Line    1 Level  1 ═"
        );
        assert_eq!(
            draw(&mut app, 80, 4).rows[0],
            "═ re/T.OTL ═ Insert ═ f7 is not a command in this version ═ Line    1 Level  1 ═"
        );
        assert_eq!(
            draw(&mut app, 77, 4).rows[0],
            "═ T.OTL ═ Insert ═ f7 is not a command in this version ═ Line    1 Level  1 ═"
        );
        // The file's own name shows whole or not at all.
        assert_eq!(
            draw(&mut app, 76, 4).rows[0],
            "═ Insert ═ f7 is not a command in this version ════════ Line    1 Level  1 ═"
        );
        // Then the line and level go, and then the message is cut.
        assert_eq!(
            draw(&mut app, 68, 4).rows[0],
            "═ Insert ═ f7 is not a command in this version ═════════════════════"
        );
        assert_eq!(
            draw(&mut app, 30, 4).rows[0],
            "═ Insert ═ f7 is not a command"
        );
        // Without a message there is room.
        keys(&mut app, "down");
        assert_eq!(
            draw(&mut app, 50, 4).rows[0],
            "═ some/where/T.OTL ═ Insert ═ Line    2 Level  2 ═"
        );
    }

    #[test]
    fn headlines_are_made_moved_and_joined() {
        let (mut app, _scratch) = app("shape");
        // A new headline below the first, typed into, then put under it.
        keys(&mut app, "end a-enter n e w");
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 8);
        assert_eq!(rows[1..4], ["   A top", "    ▌new", "       B mid"]);
        assert_eq!(cursor, (8, 2));
        assert!(rows[0].starts_with("═ T.OTL ═ • Insert ═══"), "{}", rows[0]);
        // enter in the middle of a text cuts the headline in two; bksp at the
        // start of the lower one joins them again.
        keys(&mut app, "left enter");
        let Drawn { rows, .. } = draw(&mut app, 40, 8);
        assert_eq!(rows[1..4], ["   A top", "     ne", "    ▌w"]);
        keys(&mut app, "bksp");
        let Drawn { rows, cursor, .. } = draw(&mut app, 40, 8);
        assert_eq!(rows[1..4], ["   A top", "    ▌new", "       B mid"]);
        assert_eq!(cursor, (7, 2));
        // Without it, B mid is right under A top again. It goes below B2 mid
        // leaf with all that is under it; s-tab then takes B2 mid leaf a level
        // up, and B mid is under it.
        keys(&mut app, "c-y c-down up s-tab");
        let Drawn { rows, .. } = draw(&mut app, 40, 8);
        assert_eq!(rows[1..4], ["   A top", "  ▌B2 mid leaf", "     B mid"]);
        assert_eq!(app.ed.line_and_level(), Some((2, 1)));
    }

    #[test]
    fn a_command_that_cannot_be_done_says_so_and_takes_the_next_key() {
        let (mut app, _scratch) = app("cannot");
        keys(&mut app, "tab");
        let Drawn { rows, cursor, .. } = draw(&mut app, 62, 6);
        assert_eq!(
            rows[0],
            "═ T.OTL ═ Insert ═ Cannot demote here   ═ Line    1 Level  1 ═"
        );
        // The cursor is after the message, a space apart.
        assert_eq!(cursor, (38, 0));
        // As in SKPlus the key that takes the message away does nothing else.
        keys(&mut app, "down");
        let Drawn { rows, cursor, .. } = draw(&mut app, 62, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ Insert ═══"), "{}", rows[0]);
        assert_eq!(cursor, (3, 1));
        assert!(!app.ed.changed());
    }

    #[test]
    fn deleting_a_closed_headline_asks_about_those_under_it() {
        let (mut app, _scratch) = app("delete");
        keys(&mut app, "down c-kp- c-y");
        let Drawn { rows, cursor, .. } = draw(&mut app, 80, 8);
        assert!(
            rows[0].starts_with("═ T.OTL ═ Insert ═ Delete hidden headlines (Y/N)?   ═"),
            "{}",
            rows[0]
        );
        assert_eq!(cursor, (50, 0));
        // Only an answer is taken; esc is a No, as at otled's own questions.
        keys(&mut app, "x esc");
        assert_eq!(app.ed.headlines().len(), 7);
        assert!(!app.leaving);
        assert!(!app.ed.changed());
        keys(&mut app, "c-y y");
        let Drawn { rows, .. } = draw(&mut app, 80, 8);
        assert_eq!(rows[1..3], ["   A top", "    ▌B2 mid leaf"]);
        assert_eq!(app.ed.headlines().len(), 4);
    }

    #[test]
    fn typing_changes_the_headline_and_esc_then_saves() {
        let (mut app, scratch) = app("type");
        keys(&mut app, "N o t e space");
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 6);
        assert_eq!(rows[1], "  ▌Note A top");
        assert_eq!(cursor, (8, 1));
        // The dot says the outline has changed since it was saved.
        assert!(rows[0].starts_with("═ T.OTL ═ • Insert ═"), "{}", rows[0]);
        // In overwrite mode the word Insert goes, as in SKPlus.
        keys(&mut app, "ins");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ • ═"), "{}", rows[0]);
        keys(&mut app, "f2");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ Saved ═"), "{}", rows[0]);
        keys(&mut app, "ins");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ Insert ═"), "{}", rows[0]);
        keys(&mut app, "! esc");
        assert!(app.leaving);
        let saved = fs::read(&scratch.path).unwrap();
        assert_eq!(saved, app.ed.to_otl());
        assert_eq!(
            Editor::from_otl(&saved).unwrap().headlines()[0].text,
            b"Note !A top"
        );
    }

    #[test]
    fn a_note_takes_the_outline_s_place() {
        let (mut app, scratch) = app("note");
        keys(&mut app, "down f9 o n e enter t w o");
        let Drawn { rows, cursor, bar } = draw(&mut app, 50, 6);
        // The note's mark and its headline, and the cursor's line and column.
        assert_eq!(
            rows,
            [
                "═ ≡ B mid ═ • Insert ═════════ Line    2 Col   4 ═",
                "one",
                "two",
                "",
                "",
                "",
            ]
        );
        assert_eq!(cursor, (3, 2));
        assert!(bar.is_empty());
        // In a narrow window the headline is cut, then left out.
        for (width, top) in [
            (43, "═ ≡ B mid ═ • Insert ══ Line    2 Col   4 ═"),
            (42, "═ ≡ B mid ═ • Insert ═ Line    2 Col   4 ═"),
            (41, "═ ≡ B mi ═ • Insert ═ Line    2 Col   4 ═"),
            (39, "═ ≡ B ═ • Insert ══ Line    2 Col   4 ═"),
            (38, "═ ≡ B ═ • Insert ═ Line    2 Col   4 ═"),
            (37, "═ • Insert ══════ Line    2 Col   4 ═"),
        ] {
            assert_eq!(draw(&mut app, width, 6).rows[0], top, "{width} wide");
        }
        // esc closes the note's window: the outline is back, the headline has
        // the mark of a note, and nothing is saved yet.
        keys(&mut app, "esc");
        let Drawn { rows, cursor, .. } = draw(&mut app, 50, 6);
        assert!(rows[0].starts_with("═ T.OTL ═ • Insert ═"), "{}", rows[0]);
        assert_eq!(rows[2], "    ≡B mid");
        assert_eq!(cursor, (5, 2));
        assert!(!app.leaving);
        assert_eq!(fs::read(&scratch.path).unwrap(), OUTLINE);
        // The next esc leaves, and saves the note with the outline.
        keys(&mut app, "esc");
        assert!(app.leaving);
        let saved = Editor::from_otl(&fs::read(&scratch.path).unwrap()).unwrap();
        assert_eq!(
            saved.headlines()[1].note.as_deref(),
            Some(&b"one\r\ntwo"[..])
        );
    }

    #[test]
    fn what_a_note_does_not_take_is_said_on_the_status_line() {
        let (mut app, _scratch) = app("note-refused");
        // F2 does nothing in SKPlus's window for a note either.
        keys(&mut app, "f9 f2");
        assert_eq!(app.message, "f2 is not a command in this version");
        app.key(Key::new(Base::Char('€'), false, false, false));
        assert_eq!(app.message, "An .OTL file cannot hold the character €");
        assert!(!app.ed.changed());
        // The first key of a two-key command shows while it waits for the second.
        keys(&mut app, "c-q");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(
            rows[0].starts_with("═ ≡ A top ═ Insert ═ c-q ═"),
            "{}",
            rows[0]
        );
        keys(&mut app, "d");
        for _ in 0..300 {
            keys(&mut app, "x");
        }
        assert_eq!(app.message, "A line of a note holds 248 characters");
        assert_eq!(app.ed.headlines()[0].note.as_ref().unwrap().len(), 248);
    }

    #[test]
    fn a_character_that_cannot_go_in_is_refused_on_the_status_line() {
        let (mut app, _scratch) = app("refused");
        app.key(Key::new(Base::Char('€'), false, false, false));
        assert_eq!(app.message, "An .OTL file cannot hold the character €");
        assert!(!app.ed.changed());
        for _ in 0..300 {
            keys(&mut app, "x");
        }
        assert_eq!(app.message, "A headline holds 254 characters");
        assert_eq!(app.ed.headlines()[0].text.len(), 254);
    }

    #[test]
    fn a_long_headline_moves_the_window_sideways() {
        let (mut app, _scratch) = app("sideways");
        for _ in 0..40 {
            keys(&mut app, "x");
        }
        // 30 columns: the cursor keeps off the last one, and the rest moves left.
        let Drawn { rows, cursor, bar } = draw(&mut app, 30, 6);
        assert_eq!(cursor, (28, 1));
        assert_eq!(rows[1], "xxxxxxxxxxxxxxxxxxxxxxxxxxxxA");
        assert_eq!(rows[2], "");
        assert_eq!(bar, (0..30).map(|x| (x, 1)).collect::<Vec<_>>());
        // Back at the start of the text, the window is back at the left edge.
        keys(&mut app, "home");
        let Drawn { rows, cursor, .. } = draw(&mut app, 30, 6);
        assert_eq!(cursor, (3, 1));
        assert!(rows[1].starts_with("  ▌xxxx"), "{}", rows[1]);
        assert_eq!(rows[2], "     B mid");
    }

    #[test]
    fn f2_saves_and_keeps_the_file_from_before_as_bak() {
        let (mut app, scratch) = app("save");
        keys(&mut app, "c-kp- f2");
        assert!(!app.leaving);
        assert_eq!(app.message, "Saved");
        assert_eq!(fs::read(&scratch.path).unwrap(), app.ed.to_otl());
        assert_ne!(fs::read(&scratch.path).unwrap(), OUTLINE);
        assert_eq!(fs::read(scratch.dir.join("T.BAK")).unwrap(), OUTLINE);
        // c-k d is the same command.
        keys(&mut app, "down c-k d");
        assert_eq!(fs::read(&scratch.path).unwrap(), app.ed.to_otl());
    }

    #[test]
    fn esc_leaves_and_saves_only_a_changed_outline() {
        // As in SKPlus, a headline closed or a cursor moved is not a change. Nor,
        // other than in SKPlus, is a command that had nothing to do: del at the
        // end of the text, an undo with nothing to take back.
        let (mut clean, scratch) = app("esc-clean");
        let before = fs::metadata(&scratch.path).unwrap().modified().unwrap();
        keys(&mut clean, "c-kp- down end del c-q l esc");
        assert!(clean.leaving);
        assert_eq!(
            fs::metadata(&scratch.path).unwrap().modified().unwrap(),
            before
        );
        assert_eq!(fs::read(&scratch.path).unwrap(), OUTLINE);
        assert!(!scratch.dir.join("T.BAK").exists());

        let (mut changed, scratch) = app("esc-changed");
        keys(&mut changed, "c-kp- x esc");
        assert!(changed.leaving);
        assert_eq!(fs::read(&scratch.path).unwrap(), changed.ed.to_otl());
        assert_eq!(fs::read(scratch.dir.join("T.BAK")).unwrap(), OUTLINE);
    }

    #[test]
    fn abandoning_changes_asks_first() {
        let (mut app, scratch) = app("abandon");
        keys(&mut app, "x c-k q");
        assert!(!app.leaving);
        // In 60 columns the question takes the name's place.
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 6);
        assert_eq!(
            rows[0],
            "═ • Insert ═ Abandon changes? (Y/N)   ═ Line    1 Level  1 ═"
        );
        assert_eq!(cursor, (36, 0));
        // Any other key leaves the question standing; n takes it back.
        keys(&mut app, "down");
        assert!(app.asking.is_some());
        keys(&mut app, "n");
        assert!(app.asking.is_none() && !app.leaving);
        keys(&mut app, "c-k q y");
        assert!(app.leaving);
        assert_eq!(fs::read(&scratch.path).unwrap(), OUTLINE);

        // With nothing changed there is nothing to ask.
        let (mut clean, _scratch) = self::app("abandon-clean");
        keys(&mut clean, "c-k q");
        assert!(clean.leaving);
    }

    #[test]
    fn a_file_changed_by_someone_else_is_not_overwritten_unasked() {
        let (mut app, scratch) = app("overwrite");
        fs::write(&scratch.path, b"someone else wrote this meanwhile").unwrap();
        keys(&mut app, "c-kp- f2");
        assert_eq!(app.asking, Some(Asking::Overwrite { leave: false }));
        assert_eq!(
            fs::read(&scratch.path).unwrap(),
            b"someone else wrote this meanwhile"
        );
        keys(&mut app, "n");
        assert_eq!(
            fs::read(&scratch.path).unwrap(),
            b"someone else wrote this meanwhile"
        );
        // Esc with a change to save asks the same, and stays when the answer is no.
        app.ed.set_changed(true);
        keys(&mut app, "esc n");
        assert!(!app.leaving);
        keys(&mut app, "esc y");
        assert!(app.leaving);
        assert_eq!(fs::read(&scratch.path).unwrap(), app.ed.to_otl());
        assert_eq!(
            fs::read(scratch.dir.join("T.BAK")).unwrap(),
            b"someone else wrote this meanwhile"
        );
    }
}
