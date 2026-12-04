use std::env;
use std::fs;
use std::io::{self, Read};

use otl::format::*;

fn usage(prog: &str) -> ! {
    eprintln!(
        "Usage: {prog} <file | -> \
         [--json] [--dump] [--offsets] [--validate] \
         [--enc cp437|latin1|ascii|utf8] [--text] [--canon] \
         [--show-cursor] \
         [--diff <prev> <curr>]"
    );
    std::process::exit(2);
}

fn render_plain_all(nodes: &[Node], depth: usize) -> String {
    let mut out = String::new();
    for n in nodes {
        let indent = " ".repeat(depth * 2);
        out.push_str(&format!("{indent}{}\n", n.text));

        if let Some(note) = &n.note {
            let note_indent = " ".repeat((depth + 1) * 2);
            for line in note.replace("\r\n", "\n").lines() {
                out.push_str(&format!("{note_indent}{}\n", line));
            }
        }
        // Always descend (ignore collapsed)
        out.push_str(&render_plain_all(&n.children, depth + 1));
    }
    out
}

fn render_indented(nodes: &[Node], prefix: &str) -> String {
    let mut out = String::new();
    for n in nodes {
        let fold = if n.collapsed { "[+]" } else { "[-]" };
        let sel = if n.flags.cursor { "*" } else { " " };
        out.push_str(&format!("{prefix}{fold}{sel} {}\n", n.text));

        if let Some(note) = &n.note {
            for line in note.replace("\r\n", "\n").lines() {
                out.push_str(&format!("{prefix}    > {}\n", line));
            }
        }
        if !n.collapsed && !n.children.is_empty() {
            out.push_str(&render_indented(
                &n.children,
                &(prefix.to_string() + "    "),
            ));
        }
    }
    out
}

fn dump_recs(recs: &[Rec]) -> String {
    let mut s = String::new();
    for (idx, (r, depth)) in recs.iter().zip(depths(recs)).enumerate() {
        let c = if r.collapsed() { 'C' } else { 'E' };
        let cur = if r.flags.cursor { '*' } else { ' ' };
        let nxt = if r.flags.has_next_sibling { 'S' } else { ' ' };
        let mark = if r.flags.marked { 'M' } else { ' ' };
        // L counts from 1, like the "Level" SKPlus shows in the window frame.
        s.push_str(&format!(
            "{:>4}  L={:>3}  d={:>3}  attr=0x{:02x}  {} {} {} {}  note={:>5}  {}\n",
            idx,
            depth + 1,
            r.delta,
            r.attr,
            c,
            cur,
            nxt,
            mark,
            r.note_len,
            r.text
        ));
    }
    s
}

fn dump_offsets(recs: &[Rec]) -> String {
    let mut s = String::new();
    for (idx, r) in recs.iter().enumerate() {
        let [lo, hi] = r.open_word.to_le_bytes();
        s.push_str(&format!(
            "#{:03} text[{:#06x}+{:>4}] 0x{:02X}[{:#06x}] attr[{:#06x}=0x{:02x}] \
open[{:#06x}={:02X} {:02X}] delta[{:#06x}]{}{}  {}\n",
            idx,
            r.off_text,
            r.len_text,
            r.term,
            r.off_terminator,
            r.off_attr,
            r.attr,
            r.off_open,
            lo,
            hi,
            r.off_delta,
            match r.off_note_len {
                Some(o) => format!(" nlen[{:#06x}]", o),
                None => "".into(),
            },
            match r.off_note {
                Some(o) => format!(" note[{:#06x}]", o),
                None => "".into(),
            },
            r.text
        ));
    }
    s
}

// Escape backslash, quote and control characters for compact one-line headline printing
fn escape_headline(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            _ => out.push(ch),
        }
    }
    out
}

// Format attr bits as a compact string (bits 7..0):
// Known bits -> letters (lowercase=0, UPPER=1):
//   0x80 -> n/N (note present)
//   0x40 -> i/I (shown without its indent)
//   0x20 -> c/C (cursor) -- printed only if show_cursor=true
//   0x08 -> s/S (sibling follows later at this level)
//   0x04 -> m/M (in the marked block)
// Bits SKPlus never uses (0x10, 0x02, 0x01): print '1' when set; nothing when clear.
fn fmt_attr_bits(attr: u8, show_cursor: bool) -> String {
    let mut s = String::new();
    for i in (0..8).rev() {
        let mask = 1u8 << i;
        let set = (attr & mask) != 0;
        let letter = match mask {
            A_NOTE => 'n',
            A_NOINDENT => 'i',
            A_CURSOR if show_cursor => 'c',
            A_CURSOR => continue,
            A_SIBFOLLOWS => 's',
            A_MARKED => 'm',
            _ => {
                if set {
                    s.push('1');
                }
                continue;
            }
        };
        s.push(if set {
            letter.to_ascii_uppercase()
        } else {
            letter
        });
    }
    s
}

// "+" open, "-" closed; a word other than FFFF/FFFE is shown in full, with its sign.
fn open_field(w: u16) -> String {
    let sign = if w & OPEN_BIT != 0 { '+' } else { '-' };
    match w {
        WORD_OPEN | WORD_CLOSED => sign.to_string(),
        _ => format!("0x{:04x}:{}", w, sign),
    }
}

// Print signed single-digit deltas with a sign ("+0","-1","+7");
// fall back to raw 16-bit hex for anything outside -9..9.
fn delta_field(d: i16) -> String {
    if (-9..=9).contains(&d) {
        format!("{:+}", d) // "+0", "+1", "-1", ... (keeps columns aligned)
    } else {
        format!("0x{:04x}", d as u16)
    }
}

/// Offset-free, insertion-stable, bit-complete dump:
/// <attrbits> open=+|-|0xnnnn:+|0xnnnn:- delta=+1|+0|-1|0xnnnn textLen=%04x "text"
/// with " term=0xnn" appended when the text does not end with FF.
/// If a note exists, emit on following lines:
///   noteLen=%04x
///   note
///   <note text...>   (CRLF normalized to LF)
///   /note
fn render_canon(recs: &[Rec], show_cursor: bool) -> String {
    let mut out = String::new();
    for r in recs {
        let text_len_raw: u16 = r.len_text as u16;

        out.push_str(&format!(
            "{} open={} delta={} textLen={:04x} \"{}\"",
            fmt_attr_bits(r.attr, show_cursor),
            open_field(r.open_word),
            delta_field(r.delta),
            text_len_raw,
            escape_headline(&r.text)
        ));
        if r.term != TEXT_END {
            out.push_str(&format!(" term=0x{:02x}", r.term));
        }
        out.push('\n');

        if r.flags.has_note {
            out.push_str(&format!("noteLen={:04x}\n", r.note_len as u16));
            out.push_str("note\n");
            let note_norm = r.note.as_deref().unwrap_or("").replace("\r\n", "\n");
            out.push_str(&note_norm);
            if !note_norm.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("/note\n");
        }
    }
    out
}

/// Print to stderr everything in the file that SKPlus itself would not have written.
/// SKPlus loads such files all the same, so these are warnings.
fn validate(outline: &Outline) {
    for a in &outline.anomalies {
        eprintln!("WARN: {a}");
    }
    let recs = &outline.recs;
    let levels = depths(recs);
    let mut cursors = 0usize;

    for i in 0..recs.len() {
        let r = &recs[i];
        let my = levels[i];

        // 0x08: SKPlus sets it afresh from the deltas when it loads a file.
        let mut has_later_sibling = false;
        for &level in levels.iter().skip(i + 1) {
            if level < my {
                break;
            }
            if level == my {
                has_later_sibling = true;
                break;
            }
        }
        if has_later_sibling != r.flags.has_next_sibling {
            eprintln!(
                "WARN: rec #{:03} sibling bit mismatch (attr={}, expected={}) at attr[{:#06x}]",
                i, r.flags.has_next_sibling, has_later_sibling, r.off_attr
            );
        }

        let unknown = r.attr & !A_KNOWN;
        if unknown != 0 {
            eprintln!(
                "WARN: rec #{:03} unknown attr bits set: 0x{:02x} at attr[{:#06x}]",
                i, unknown, r.off_attr
            );
        }

        if r.delta > 1 || (i == 0 && r.delta != 1) {
            eprintln!(
                "WARN: rec #{:03} delta {:+} at delta[{:#06x}]: SKPlus writes +1 for the first headline and never more than +1 (it reads +2 as the end of the outline, any other positive value as +1)",
                i, r.delta, r.off_delta
            );
        }
        if r.open_word != WORD_OPEN && r.open_word != WORD_CLOSED {
            eprintln!(
                "WARN: rec #{:03} open word 0x{:04x} at open[{:#06x}] (SKPlus writes ffff or fffe unless the outline is in several windows)",
                i, r.open_word, r.off_open
            );
        }
        if r.term != TEXT_END {
            eprintln!(
                "WARN: rec #{:03} text ends with 0x{:02x}, not ff, at [{:#06x}]",
                i, r.term, r.off_terminator
            );
        }
        if r.text.chars().count() > MAX_TEXT_CHARS {
            eprintln!(
                "WARN: rec #{:03} text has more than {} characters; SKPlus drops the rest",
                i, MAX_TEXT_CHARS
            );
        }
        if r.flags.cursor {
            cursors += 1;
        }
    }

    if !recs.is_empty() && cursors != 1 {
        eprintln!(
            "WARN: {} headlines have the cursor bit (SKPlus sets it on exactly one)",
            cursors
        );
    }
}

/**************
 * --diff mode
 **************/
fn diff_two_recs(prev: &Rec, curr: &Rec, show_cursor: bool) -> Vec<String> {
    let mut changes = Vec::new();
    if prev.attr != curr.attr {
        changes.push(format!(
            "  attr: {} -> {}",
            fmt_attr_bits(prev.attr, show_cursor),
            fmt_attr_bits(curr.attr, show_cursor)
        ));
    }
    if prev.open_word != curr.open_word {
        changes.push(format!(
            "  open: {} -> {}",
            open_field(prev.open_word),
            open_field(curr.open_word)
        ));
    }
    if prev.delta != curr.delta {
        changes.push(format!(
            "  delta: {} -> {}",
            delta_field(prev.delta),
            delta_field(curr.delta)
        ));
    }
    if prev.len_text != curr.len_text {
        changes.push(format!(
            "  textLen: {:04x} -> {:04x}",
            prev.len_text as u16, curr.len_text as u16
        ));
    }
    if prev.term != curr.term {
        changes.push(format!(
            "  term: 0x{:02x} -> 0x{:02x}",
            prev.term, curr.term
        ));
    }
    if prev.note_len != curr.note_len {
        changes.push(format!(
            "  noteLen: {:04x} -> {:04x}",
            prev.note_len as u16, curr.note_len as u16
        ));
    }
    let prev_note = prev.note.as_deref().unwrap_or("");
    let curr_note = curr.note.as_deref().unwrap_or("");
    if prev_note != curr_note {
        if prev.note_len == curr.note_len {
            changes.push("  note: (text changed)".to_string());
        } else {
            changes.push("  note: (length and text changed)".to_string());
        }
    }
    changes
}

fn diff_mode(prev: &[Rec], curr: &[Rec], show_cursor: bool) -> String {
    // Greedy match by heading text (first unmatched occurrence)
    let mut out = String::new();
    let mut used_prev = vec![false; prev.len()];

    for c in curr.iter() {
        // find first unmatched prev with identical text
        let mut match_idx: Option<usize> = None;
        for (j, p) in prev.iter().enumerate() {
            if !used_prev[j] && p.text == c.text {
                match_idx = Some(j);
                break;
            }
        }
        if let Some(j) = match_idx {
            used_prev[j] = true;
            let changes = diff_two_recs(&prev[j], c, show_cursor);
            if !changes.is_empty() {
                out.push_str(&format!("~ \"{}\"\n", c.text));
                for line in changes {
                    out.push_str(&line);
                    out.push('\n');
                }
            }
        } else {
            out.push_str(&format!("+ \"{}\"\n", c.text));
        }
    }
    for (j, p) in prev.iter().enumerate() {
        if !used_prev[j] {
            out.push_str(&format!("- \"{}\"\n", p.text));
        }
    }
    out
}

fn main() {
    if let Err(e) = run() {
        eprintln!("otl: {e}");
        std::process::exit(1);
    }
}

// Read a file (or stdin for "-") and parse it; an error names the file.
fn load(file: &str, enc: &str) -> io::Result<Outline> {
    let mut buf = Vec::new();
    if file == "-" {
        io::stdin().read_to_end(&mut buf)?;
    } else {
        buf = fs::read(file).map_err(|e| io::Error::new(e.kind(), format!("{file}: {e}")))?;
    }
    parse_otl(&buf, enc).map_err(|e| io::Error::new(e.kind(), format!("{file}: {e}")))
}

fn run() -> io::Result<()> {
    // Fast path: --diff <prev> <curr> [--show-cursor]
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.first().map(|s| s.as_str()) == Some("--diff") {
        // Accept optional --show-cursor as a trailing flag
        let show_cursor = raw_args.iter().any(|s| s == "--show-cursor");
        let paths: Vec<&str> = raw_args
            .iter()
            .skip(1)
            .filter(|s| s.as_str() != "--show-cursor")
            .map(|s| s.as_str())
            .collect();
        if paths.len() != 2 {
            usage(&env::args().next().unwrap_or_else(|| "otl".into()));
        }
        let prev = load(paths[0], ENCODINGS[0])?;
        let curr = load(paths[1], ENCODINGS[0])?;
        let report = diff_mode(&prev.recs, &curr.recs, show_cursor);
        print!("{report}");
        return Ok(());
    }

    // Normal modes
    let mut args = env::args().skip(1);
    let mut file: Option<String> = None;
    let mut out_json = false;
    let mut do_dump = false;
    let mut do_offsets = false;
    let mut do_validate = false;
    let mut plain_text = false;
    let mut canon = false;
    let mut enc = String::from(ENCODINGS[0]);
    let mut show_cursor = false;

    while let Some(a) = args.next() {
        match a.as_str() {
            "--json" => out_json = true,
            "--dump" => do_dump = true,
            "--offsets" => do_offsets = true,
            "--validate" => do_validate = true,
            "--text" => plain_text = true,
            "--canon" => canon = true,
            "--show-cursor" => show_cursor = true,
            "--enc" => match args.next() {
                Some(v) if ENCODINGS.contains(&v.as_str()) => enc = v,
                _ => usage(&env::args().next().unwrap_or_else(|| "otl".into())),
            },
            _ => {
                if file.is_none() {
                    file = Some(a);
                } else {
                    usage(&env::args().next().unwrap_or_else(|| "otl".into()));
                }
            }
        }
    }

    let prog = env::args().next().unwrap_or_else(|| "otl".into());
    let file = file.unwrap_or_else(|| usage(&prog));

    let outline = load(&file, &enc)?;
    let recs = &outline.recs;
    if do_validate {
        validate(&outline);
    }
    if do_dump {
        print!("{}", dump_recs(recs));
        // fall through to also print offsets if requested
    }
    if do_offsets {
        print!("{}", dump_offsets(recs));
        if !out_json && !plain_text && !canon {
            return Ok(());
        }
    }

    let tree = build_tree(recs);
    if out_json {
        println!("{}", serde_json::to_string_pretty(&tree).unwrap());
    } else if plain_text {
        print!("{}", render_plain_all(&tree, 0));
    } else if canon {
        print!("{}", render_canon(recs, show_cursor));
    } else {
        print!("{}", render_indented(&tree, ""));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_canon_show_a_note_with_lf_line_ends() {
        // Parent, then Child1 with a CRLF note one level down, then Child2 as its sibling.
        let mut buf = vec![0x1a, 0x93, 0x1a, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff];
        push_record(&mut buf, b"Parent", 0xff, 0x00, 0xffff, 1, None);
        let note: &[u8] = b"Line1\r\nLine2";
        push_record(&mut buf, b"Child1", 0xff, 0x88, 0xffff, 1, Some(note));
        push_record(&mut buf, b"Child2", 0xff, 0x00, 0xffff, 0, None);
        buf.push(0x1a);

        let recs = parse_otl(&buf, "latin1").expect("parse otl").recs;
        let plain = render_plain_all(&build_tree(&recs), 0);
        assert_eq!(plain, "Parent\n  Child1\n    Line1\n    Line2\n  Child2\n");

        let canon = render_canon(&recs, false);
        assert!(canon.contains("noteLen="));
        assert!(canon.contains("note\nLine1\nLine2\n/note"));
    }

    #[test]
    fn canon_golden_minimal() {
        // A (open), then B one level down: closed, marked, with a CRLF note of 12 bytes.
        // The file starts with the magic, the empty first section and the root record.
        let mut buf = vec![0x1a, 0x93, 0x1a, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff];
        buf.extend(b"A\xff\x00\xff\xff\x01\x00");
        buf.extend(b"B\xff\x84\xfe\xff\x01\x00\x0c\x00hello\r\nworld");
        buf.push(0x1a);

        let recs = parse_otl(&buf, "latin1").expect("parse otl").recs;
        let canon = render_canon(&recs, false);

        let expected = concat!(
            "nism open=+ delta=+1 textLen=0001 \"A\"\n",
            "NisM open=- delta=+1 textLen=0001 \"B\"\n",
            "noteLen=000c\n",
            "note\n",
            "hello\nworld\n",
            "/note\n",
        );
        assert_eq!(canon, expected);
    }
}
