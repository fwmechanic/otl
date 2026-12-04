//! The editor's screen and its loop: draw the window, take a key, do what it says.

use crate::file::OutlineFile;
use crate::term::{self, Session};
use crossterm::event::{self, Event};
use otl::key::{Base, Key};
use otl::outline::{Editor, Outcome};
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::layout::Position;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};
use std::io;

/// A question on the bottom line, answered with Y or N.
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
    /// The file as named on the command line, for the top line.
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

    /// SKPlus's arrangement without its side frame and key legend: a top line with
    /// the file and the cursor's line and level, the outline, a bottom line with
    /// the typing mode and what otled has to say.
    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let (width, height) = (usize::from(area.width), usize::from(area.height));
        if height < 3 || width < 20 {
            return; // too small to show an outline in
        }
        self.ed.set_size(height - 2, width);

        let bar = Style::new().add_modifier(Modifier::REVERSED);
        let mut lines = vec![Line::raw(self.top_line(width))];
        for row in self.ed.window() {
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
        lines.resize(height - 1, Line::raw(""));
        let (bottom, question_end) = self.bottom_line(width);
        lines.push(Line::raw(bottom));
        frame.render_widget(Paragraph::new(lines), area);

        let at = match question_end {
            Some(col) => (col, height - 1),
            None => (self.ed.cursor_col(), 1 + self.ed.cursor_row()),
        };
        frame.set_cursor_position(Position::new(at.0.min(width - 1) as u16, at.1 as u16));
    }

    fn top_line(&self, width: usize) -> String {
        // An outline without headlines shows neither, as in SKPlus.
        let right = match self.ed.line_and_level() {
            Some((line, level)) => format!(" Line {line:4} Level {level:2} ═"),
            None => "═".to_string(),
        };
        let room = width.saturating_sub(right.chars().count() + 4);
        // Of a name too long for the line, its end says more than its start.
        let name: Vec<char> = self.name.chars().collect();
        let name: String = name[name.len().saturating_sub(room)..].iter().collect();
        let left = format!("═ {name} ");
        let fill = width.saturating_sub(left.chars().count() + right.chars().count());
        format!("{left}{}{right}", "═".repeat(fill))
    }

    /// The bottom line, and where a question on it ends (for the cursor).
    fn bottom_line(&self, width: usize) -> (String, Option<usize>) {
        // As on SKPlus's frame: a dot once the outline has changed, and "Insert"
        // unless typing overwrites.
        let mut line = "═".to_string();
        if self.ed.changed() {
            line.push_str(" •");
        }
        if !self.ed.overwrite() {
            line.push_str(" Insert");
        }
        if line.len() > "═".len() {
            line.push_str(" ═");
        }
        // What SKPlus says in a box over the window (a question of its own, a
        // command it cannot do) goes here too, and like its box it has the cursor
        // until a key answers it.
        let mut question_end = None;
        let notice = self.ed.notice();
        let said = match (self.asking, notice, self.ed.prefix()) {
            (Some(asking), _, _) => asking.question().to_string(),
            (None, Some(notice), _) => notice.text().to_string(),
            (None, None, Some(key)) => key.to_string(),
            (None, None, None) => self.message.clone(),
        };
        if !said.is_empty() {
            line.push_str(&format!(" {said} "));
            if self.asking.is_some() || notice.is_some() {
                question_end = Some(line.chars().count() - 1);
            }
        }
        let fill = width.saturating_sub(line.chars().count());
        line.push_str(&"═".repeat(fill));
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
                "═ T.OTL ═══════════ Line    2 Level  2 ═",
                "   A top",
                "    ▌B mid",
                "     ► C deep",
                "     B2 mid leaf",
                "   E closed leaf",
                "   F open leaf",
                "",
                "═ Insert ═══════════════════════════════",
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
        // Four rows of outline; the cursor keeps off the last of them, as in SKPlus.
        assert_eq!(
            rows[1..5],
            ["     B2 mid leaf", "   E closed leaf", "  ▌F open leaf", ""]
        );
        assert_eq!(cursor, (14, 3));
    }

    #[test]
    fn a_key_that_is_not_a_command_is_named_on_the_bottom_line() {
        let (mut app, _scratch) = app("unknown");
        keys(&mut app, "f9");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(
            rows[5].starts_with("═ Insert ═ f9 is not a command in this version ═"),
            "{}",
            rows[5]
        );
        keys(&mut app, "down");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(rows[5].starts_with("═ Insert ═══"), "{}", rows[5]);
        // The first key of a two-key command shows until the second comes.
        keys(&mut app, "c-k");
        let Drawn { rows, .. } = draw(&mut app, 60, 6);
        assert!(rows[5].starts_with("═ Insert ═ c-k ═"), "{}", rows[5]);
    }

    #[test]
    fn headlines_are_made_moved_and_joined() {
        let (mut app, _scratch) = app("shape");
        // A new headline below the first, typed into, then put under it.
        keys(&mut app, "end a-enter n e w");
        let Drawn { rows, cursor, .. } = draw(&mut app, 40, 8);
        assert_eq!(rows[1..4], ["   A top", "    ▌new", "       B mid"]);
        assert_eq!(cursor, (8, 2));
        assert!(rows[7].starts_with("═ • Insert ═══"), "{}", rows[7]);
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
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 6);
        assert!(
            rows[5].starts_with("═ Insert ═ Cannot demote here ═"),
            "{}",
            rows[5]
        );
        assert_eq!(cursor, (29, 5));
        // As in SKPlus the key that takes the message away does nothing else.
        keys(&mut app, "down");
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 6);
        assert!(rows[5].starts_with("═ Insert ═══"), "{}", rows[5]);
        assert_eq!(cursor, (3, 1));
        assert!(!app.ed.changed());
    }

    #[test]
    fn deleting_a_closed_headline_asks_about_those_under_it() {
        let (mut app, _scratch) = app("delete");
        keys(&mut app, "down c-kp- c-y");
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 8);
        assert!(
            rows[7].starts_with("═ Insert ═ Delete hidden headlines (Y/N)? ═"),
            "{}",
            rows[7]
        );
        assert_eq!(cursor, (41, 7));
        // Only an answer is taken; esc is a No, as at otled's own questions.
        keys(&mut app, "x esc");
        assert_eq!(app.ed.headlines().len(), 7);
        assert!(!app.leaving);
        assert!(!app.ed.changed());
        keys(&mut app, "c-y y");
        let Drawn { rows, .. } = draw(&mut app, 60, 8);
        assert_eq!(rows[1..3], ["   A top", "    ▌B2 mid leaf"]);
        assert_eq!(app.ed.headlines().len(), 4);
    }

    #[test]
    fn typing_changes_the_headline_and_esc_then_saves() {
        let (mut app, scratch) = app("type");
        keys(&mut app, "N o t e space");
        let Drawn { rows, cursor, .. } = draw(&mut app, 40, 6);
        assert_eq!(rows[1], "  ▌Note A top");
        assert_eq!(cursor, (8, 1));
        // The dot says the outline has changed since it was saved.
        assert!(rows[5].starts_with("═ • Insert ═══"), "{}", rows[5]);
        // In overwrite mode the word Insert goes, as in SKPlus.
        keys(&mut app, "ins");
        let Drawn { rows, .. } = draw(&mut app, 40, 6);
        assert!(rows[5].starts_with("═ • ═══"), "{}", rows[5]);
        keys(&mut app, "f2 ins");
        let Drawn { rows, .. } = draw(&mut app, 40, 6);
        assert!(rows[5].starts_with("═ Insert ═══"), "{}", rows[5]);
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
    fn a_character_that_cannot_go_in_is_refused_on_the_bottom_line() {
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
        let Drawn { rows, cursor, .. } = draw(&mut app, 60, 6);
        assert!(
            rows[5].starts_with("═ • Insert ═ Abandon changes? (Y/N) ═"),
            "{}",
            rows[5]
        );
        assert_eq!(cursor, (35, 5));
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
