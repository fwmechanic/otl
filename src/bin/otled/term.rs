//! The terminal: raw mode, the kitty keyboard protocol, and keys as the library names them.

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::{execute, terminal};
use otl::key::{Base, Key};
use std::io;

/// The terminal while the program has it. Dropping it gives the terminal back as it
/// was, also when the program panics.
pub struct Session {
    /// The program draws on the terminal's second screen, and what was on the first
    /// comes back when it ends.
    own_screen: bool,
}

impl Session {
    /// Take the terminal: raw mode, and every key reported as a code. SKPlus's keys
    /// need that much of the protocol; at its mildest setting the keypad's + is
    /// still a plain "+". An error says why the terminal will not do.
    pub fn start(own_screen: bool) -> Result<Session, String> {
        terminal::enable_raw_mode().map_err(|e| format!("cannot take the terminal: {e}"))?;
        // From here on a failure gives the terminal back.
        let mut session = Session { own_screen: false };
        match terminal::supports_keyboard_enhancement() {
            Ok(true) => {}
            _ => {
                drop(session);
                return Err(
                    "this terminal lacks the kitty keyboard protocol, which otled needs \
                     to tell SKPlus's keys apart (kp+ from +, c-i from tab). \
                     WezTerm has it with enable_kitty_keyboard = true."
                        .to_string(),
                );
            }
        }
        // The second screen first: a terminal keeps the keyboard's setting per screen.
        if own_screen {
            execute!(io::stdout(), terminal::EnterAlternateScreen)
                .map_err(|e| format!("cannot take the screen: {e}"))?;
            session.own_screen = true;
        }
        // With every key a code, a shifted key arrives as the key and Shift; the
        // alternate keys add the character the two make ("1" and Shift: "!").
        let flags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
            | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS;
        execute!(io::stdout(), PushKeyboardEnhancementFlags(flags))
            .map_err(|e| format!("cannot set up the keyboard: {e}"))?;
        Ok(session)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
        if self.own_screen {
            let _ = execute!(
                io::stdout(),
                terminal::LeaveAlternateScreen,
                crossterm::cursor::Show
            );
        }
        let _ = terminal::disable_raw_mode();
    }
}

/// A key press as the library names it. `None` for what is not one: a release, a
/// modifier on its own, a key SKPlus has no use for.
pub fn key_of(ev: &KeyEvent) -> Option<Key> {
    if ev.kind == KeyEventKind::Release {
        return None;
    }
    let keypad = ev.state.contains(KeyEventState::KEYPAD);
    let base = match ev.code {
        KeyCode::Char(c) if keypad => Base::Keypad(c),
        KeyCode::Char(c) => Base::Char(typed(c, ev)),
        KeyCode::Enter if keypad => Base::KeypadEnter,
        KeyCode::Enter => Base::Enter,
        KeyCode::Tab | KeyCode::BackTab => Base::Tab,
        KeyCode::Backspace => Base::Backspace,
        KeyCode::Esc => Base::Esc,
        KeyCode::Insert => Base::Insert,
        KeyCode::Delete => Base::Delete,
        KeyCode::Home => Base::Home,
        KeyCode::End => Base::End,
        KeyCode::PageUp => Base::PageUp,
        KeyCode::PageDown => Base::PageDown,
        KeyCode::Up => Base::Up,
        KeyCode::Down => Base::Down,
        KeyCode::Left => Base::Left,
        KeyCode::Right => Base::Right,
        KeyCode::F(n) => Base::F(n),
        _ => return None,
    };
    let shift = ev.modifiers.contains(KeyModifiers::SHIFT) || ev.code == KeyCode::BackTab;
    Some(Key::new(
        base,
        ev.modifiers.contains(KeyModifiers::CONTROL),
        ev.modifiers.contains(KeyModifiers::ALT),
        shift,
    ))
}

/// The character a key types. The terminal reports a letter key as its small
/// letter and says apart whether Shift is held or Caps Lock is on. (Where it also
/// sends the shifted character, crossterm has put that in and taken Shift out.)
fn typed(c: char, ev: &KeyEvent) -> char {
    let shift = ev.modifiers.contains(KeyModifiers::SHIFT);
    let caps = ev.state.contains(KeyEventState::CAPS_LOCK);
    match (shift, caps) {
        (true, false) if c.is_lowercase() => c.to_uppercase().next().unwrap_or(c),
        (false, true) if c.is_lowercase() => c.to_uppercase().next().unwrap_or(c),
        (false, true) if c.is_uppercase() => c.to_lowercase().next().unwrap_or(c),
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(code: KeyCode, mods: KeyModifiers, state: KeyEventState) -> String {
        let mut ev = KeyEvent::new(code, mods);
        ev.state = state;
        key_of(&ev).map_or("none".to_string(), |k| k.to_string())
    }

    // The events below are what crossterm 0.29 reported in WezTerm (nightly 20261203,
    // enable_kitty_keyboard = true) with the flags Session::start sets.
    #[test]
    fn wezterm_events_get_their_handbook_names() {
        let (none, pad) = (KeyEventState::NONE, KeyEventState::KEYPAD);
        let (plain, ctrl, alt, shift) = (
            KeyModifiers::NONE,
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::SHIFT,
        );
        assert_eq!(name(KeyCode::Char('+'), plain, pad), "kp+");
        assert_eq!(name(KeyCode::Char('-'), ctrl, pad), "c-kp-");
        assert_eq!(name(KeyCode::Char('*'), plain, pad), "kp*");
        assert_eq!(name(KeyCode::Char('+'), plain, none), "+");
        assert_eq!(name(KeyCode::Char('A'), shift, none), "A");
        assert_eq!(name(KeyCode::Char('i'), ctrl, none), "c-i");
        assert_eq!(name(KeyCode::Tab, plain, none), "tab");
        assert_eq!(name(KeyCode::BackTab, shift, none), "s-tab");
        assert_eq!(name(KeyCode::Char('m'), ctrl, none), "c-m");
        assert_eq!(name(KeyCode::Enter, plain, none), "enter");
        assert_eq!(name(KeyCode::Enter, alt, none), "a-enter");
        assert_eq!(name(KeyCode::Enter, plain, pad), "kpenter");
        assert_eq!(name(KeyCode::Char('h'), ctrl, none), "c-h");
        assert_eq!(name(KeyCode::Backspace, plain, none), "bksp");
        assert_eq!(name(KeyCode::Left, ctrl, none), "c-left");
        assert_eq!(name(KeyCode::Home, plain, pad), "home");
        assert_eq!(name(KeyCode::Char('='), ctrl | alt, none), "ca-=");
        assert_eq!(name(KeyCode::F(2), plain, none), "f2");
        assert_eq!(name(KeyCode::CapsLock, plain, none), "none");
    }

    #[test]
    fn a_release_is_not_a_press() {
        let mut ev = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        ev.kind = KeyEventKind::Release;
        assert_eq!(key_of(&ev), None);
    }
}
