use serde::Serialize;
use std::env;
use std::fs;
use std::io::{self, Read};

// The .OTL layout as SideKick Plus 1.00A reads and writes it. The details, and the
// evidence for each of them, are in about_skplus/otl_file_format.md.

/// Every outline starts with the word 931Ah.
const MAGIC: [u8; 2] = [0x1a, 0x93];
/// Ends a section. SKPlus looks for it only where a record would start.
const SECTION_END: u8 = 0x1a;
/// Ends a headline's text. SKPlus writes FF, but it also takes any byte below 10h as
/// the end, and keeps whichever byte it found.
const TEXT_END: u8 = 0xff;
/// In a headline's text: the next byte is a character as it stands.
const TEXT_ESCAPE: u8 = 0x80;
/// SKPlus drops what a headline has beyond this many characters.
const MAX_TEXT_CHARS: usize = 254;

// Attribute bits
const A_NOTE: u8 = 0x80; // a note follows the record (u16 length, then its bytes)
const A_NOINDENT: u8 = 0x40; // shown at the left edge, whatever its level
const A_CURSOR: u8 = 0x20; // the cursor was on this headline at the save
const A_SIBFOLLOWS: u8 = 0x08; // a later headline is its sibling; SKPlus works it out again on load
const A_MARKED: u8 = 0x04; // part of the marked block
const A_KNOWN: u8 = A_NOTE | A_NOINDENT | A_CURSOR | A_SIBFOLLOWS | A_MARKED;

/// In the open word: set = open (the sub-headlines show), clear = closed.
const OPEN_BIT: u16 = 0x0001;
const WORD_OPEN: u16 = 0xffff;
const WORD_CLOSED: u16 = 0xfffe;

#[derive(Debug, Clone)]
struct Rec {
    text: String,
    delta: i16, // level change from the record before: >0 child, 0 sibling, <0 that many levels up
    attr: u8,   // raw attribute bits
    open_word: u16, // raw open word (FFFF open, FFFE closed)
    term: u8,   // the byte that ended the text (FF in all that SKPlus writes)
    note: Option<String>,
    flags: Flags,

    // Byte offsets (for --offsets)
    off_text: usize,       // first text byte
    len_text: usize,       // text byte count as stored (before the terminator)
    off_terminator: usize, // the byte that ends the text
    off_attr: usize,       // attr byte
    off_open: usize,       // first of the 2 open-word bytes
    off_delta: usize,      // first of the 2 delta bytes
    off_note_len: Option<usize>,
    off_note: Option<usize>,

    // Raw note length from file (u16), independent of --enc decoding (0 if no note)
    note_len: usize,
}

impl Rec {
    fn collapsed(&self) -> bool {
        self.open_word & OPEN_BIT == 0
    }
}

#[derive(Debug, Clone, Serialize)]
struct Flags {
    has_note: bool,         // attr & 0x80
    no_indent: bool,        // attr & 0x40
    cursor: bool,           // attr & 0x20
    has_next_sibling: bool, // attr & 0x08
    marked: bool,           // attr & 0x04
}

#[derive(Debug, Clone, Serialize)]
struct Node {
    text: String,
    note: Option<String>,
    collapsed: bool,
    flags: Flags,
    // The next two are kept for the writer, which only the tests use so far.
    #[serde(skip)]
    #[cfg_attr(not(test), allow(dead_code))]
    open_word: u16, // as read; `collapsed` decides bit 0 when writing
    #[serde(skip)]
    #[cfg_attr(not(test), allow(dead_code))]
    term: u8,
    children: Vec<Node>,
}

/// A parsed file.
struct Outline {
    /// The headlines in file order. The root record that precedes them is left out.
    recs: Vec<Rec>,
    /// Where the file departs from what SKPlus writes (shown by --validate).
    anomalies: Vec<String>,
}

const ENCODINGS: [&str; 4] = ["cp437", "latin1", "ascii", "utf8"];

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

fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

fn cut_short(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, msg)
}

/// Code page 437, upper half: what the bytes 80h-FFh show as on the PC.
#[rustfmt::skip]
const CP437_HIGH: [char; 128] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', // 80
    'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ', // 90
    'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', // A0
    '░', '▒', '▓', '│', '┤', '╡', '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', // B0
    '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', // C0
    '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀', // D0
    'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩', // E0
    '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', '\u{a0}', // F0
];

/// Turn the bytes of a headline or a note into a string. Bytes below 80h stay as they
/// are in every encoding, so the line ends and tabs of a note survive.
fn decode_bytes(bytes: &[u8], enc: &str) -> String {
    match enc {
        "utf8" => String::from_utf8_lossy(bytes).to_string(),
        "latin1" => bytes.iter().map(|&b| b as char).collect(),
        "ascii" => bytes.iter().map(|&b| (b & 0x7f) as char).collect(),
        _ => bytes
            .iter()
            .map(|&b| match b {
                0x80..=0xff => CP437_HIGH[usize::from(b - 0x80)],
                _ => b as char,
            })
            .collect(),
    }
}

/// A headline's text as it comes out of the file.
struct TextRead {
    /// The characters, unpacked.
    bytes: Vec<u8>,
    /// Index of the byte that ended the text.
    end: usize,
    /// Spaces stored as a plain 20h that SKPlus's writer normally folds into the
    /// character before. It leaves one plain when the headline's text straddles two
    /// pages of its text heap.
    #[cfg_attr(not(test), allow(dead_code))]
    plain_spaces: usize,
}

/// Unpack a headline's text the way SKPlus's reader does: 80h takes the next byte as
/// it stands, a byte above 80h is a character with a space after it, FFh or a byte
/// below 10h ends the text.
fn read_text(buf: &[u8], start: usize) -> io::Result<TextRead> {
    let mut bytes = Vec::new();
    let mut plain_spaces = 0;
    let mut foldable = false; // the byte before could have taken a folded space
    let mut i = start;
    loop {
        let b = *buf
            .get(i)
            .ok_or_else(|| cut_short("the file ends inside a headline's text"))?;
        if b == TEXT_END || b < 0x10 {
            return Ok(TextRead {
                bytes,
                end: i,
                plain_spaces,
            });
        }
        i += 1;
        if b == TEXT_ESCAPE {
            let literal = *buf
                .get(i)
                .ok_or_else(|| cut_short("the file ends inside a headline's text"))?;
            i += 1;
            bytes.push(literal);
            foldable = false;
        } else if b > TEXT_ESCAPE {
            bytes.push(b & 0x7f);
            bytes.push(b' ');
            foldable = false;
        } else {
            if b == b' ' && foldable {
                plain_spaces += 1;
            }
            bytes.push(b);
            foldable = true;
        }
    }
}

/// Read records up to the 1A that closes a section. Returns them with the index just
/// past that 1A.
fn read_section(buf: &[u8], mut i: usize, enc: &str) -> io::Result<(Vec<Rec>, usize)> {
    let mut recs = Vec::<Rec>::new();
    loop {
        match buf.get(i) {
            None => {
                return Err(cut_short(
                    "the file ends before the closing 1A (an unfinished write?)",
                ))
            }
            Some(&SECTION_END) => return Ok((recs, i + 1)),
            Some(_) => {}
        }

        let t = read_text(buf, i)?;
        let k = t.end;
        // The terminator is followed by attr (1), open word (2) and delta (2).
        if k + 6 > buf.len() {
            return Err(cut_short("the file ends inside a record"));
        }
        let attr = buf[k + 1];
        let open_word = u16::from_le_bytes([buf[k + 2], buf[k + 3]]);
        let delta = i16::from_le_bytes([buf[k + 4], buf[k + 5]]);

        let off_text = i;
        i = k + 6;

        // Optional note
        let mut note: Option<String> = None;
        let mut off_note_len: Option<usize> = None;
        let mut off_note: Option<usize> = None;
        let mut note_len: usize = 0;

        if (attr & A_NOTE) != 0 {
            if i + 2 > buf.len() {
                return Err(cut_short("the file ends inside a note's length"));
            }
            off_note_len = Some(i);
            let nlen = usize::from(u16::from_le_bytes([buf[i], buf[i + 1]]));
            i += 2;
            if i + nlen > buf.len() {
                return Err(cut_short("the file ends inside a note"));
            }
            off_note = Some(i);
            note_len = nlen;
            note = Some(decode_bytes(&buf[i..i + nlen], enc));
            i += nlen;
        }

        recs.push(Rec {
            text: decode_bytes(&t.bytes, enc),
            delta,
            attr,
            open_word,
            term: buf[k],
            note,
            flags: Flags {
                has_note: (attr & A_NOTE) != 0,
                no_indent: (attr & A_NOINDENT) != 0,
                cursor: (attr & A_CURSOR) != 0,
                has_next_sibling: (attr & A_SIBFOLLOWS) != 0,
                marked: (attr & A_MARKED) != 0,
            },
            off_text,
            len_text: k - off_text,
            off_terminator: k,
            off_attr: k + 1,
            off_open: k + 2,
            off_delta: k + 4,
            off_note_len,
            off_note,
            note_len,
        });
    }
}

/// A file is the magic word and two sections, each closed by 1A. SKPlus writes the
/// first one empty and throws away whatever it reads there; the second holds the
/// outline: a root record with no text, then one record per headline.
fn parse_otl(buf: &[u8], enc: &str) -> io::Result<Outline> {
    if buf.len() < 2 || buf[..2] != MAGIC {
        return Err(invalid(
            if buf.len() >= 2 && (buf[..2] == [0x41, 0x1a] || buf[..2] == [0x93, 0x1a]) {
                "a scrambled outline (it starts with 41 1A or 93 1A): SKPlus reads these, this tool does not"
            } else {
                "not an outline (it does not start with 1A 93)"
            },
        ));
    }
    let mut anomalies = Vec::<String>::new();

    let (first, i) = read_section(buf, 2, enc)?;
    if !first.is_empty() {
        anomalies.push(format!(
            "the first section holds {} record(s); SKPlus writes it empty and discards what it reads there",
            first.len()
        ));
    }

    let (mut recs, end) = read_section(buf, i, enc)?;
    if !recs.is_empty() {
        let root = recs.remove(0);
        let usual = root.len_text == 0
            && root.term == TEXT_END
            && root.attr == 0
            && root.open_word == WORD_OPEN
            && root.delta == -1;
        if !usual {
            anomalies
                .push("the root record (the first one) is not the empty one SKPlus writes".into());
        }
    }
    if end < buf.len() {
        anomalies.push(format!(
            "{} byte(s) follow the outline's closing 1A",
            buf.len() - end
        ));
    }

    Ok(Outline { recs, anomalies })
}

/// Depth of each headline, 0 for the top level, by SKPlus's rule: a positive delta
/// makes a child of the headline before, zero a sibling, and a negative one climbs
/// that many levels (never above the top) before adding a sibling.
fn depths(recs: &[Rec]) -> Vec<usize> {
    let mut out = Vec::with_capacity(recs.len());
    let mut prev: Option<usize> = None;
    for r in recs {
        let depth = match prev {
            None => 0,
            Some(p) if r.delta > 0 => p + 1,
            Some(p) => p.saturating_sub(usize::from(r.delta.unsigned_abs())),
        };
        out.push(depth);
        prev = Some(depth);
    }
    out
}

fn build_tree(recs: &[Rec]) -> Vec<Node> {
    let mut top: Vec<Node> = Vec::new();
    let mut path: Vec<usize> = Vec::new(); // child indexes leading to the headline before

    for (r, depth) in recs.iter().zip(depths(recs)) {
        path.truncate(depth);
        let mut siblings = &mut top;
        for &idx in &path {
            siblings = &mut siblings[idx].children;
        }
        siblings.push(Node {
            text: r.text.clone(),
            note: r.note.clone(),
            collapsed: r.collapsed(),
            flags: r.flags.clone(),
            open_word: r.open_word,
            term: r.term,
            children: Vec::new(),
        });
        path.push(siblings.len() - 1);
    }

    top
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

// Encode helpers to write .OTL from a Node tree

/// The reverse of decode_bytes; a character the encoding lacks becomes '?'.
#[cfg(test)]
fn encode_str(s: &str, enc: &str) -> Vec<u8> {
    match enc {
        "utf8" => s.as_bytes().to_vec(),
        "latin1" => s
            .chars()
            .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
            .collect(),
        "ascii" => s.bytes().map(|b| b & 0x7f).collect(),
        _ => s
            .chars()
            .map(|c| {
                if c.is_ascii() {
                    c as u8
                } else {
                    CP437_HIGH
                        .iter()
                        .position(|&h| h == c)
                        .map_or(b'?', |p| 0x80 + p as u8)
                }
            })
            .collect(),
    }
}

/// Pack a headline's characters the way SKPlus's writer does: a space goes into the
/// high bit of the plain character before it, and a character that would read as
/// something else (below 10h, 7Fh and above) gets 80h in front of it.
///
/// Two departures, both read back correctly by SKPlus: no space is folded into an
/// escaped character (SKPlus does, and then reads a different character back), and a
/// leading 1Ah is escaped (SKPlus writes it bare, and then takes it for the end of
/// the outline).
#[cfg(test)]
fn encode_text(chars: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(chars.len());
    let mut foldable = false; // the last byte written can take a space in its high bit
    for (n, &c) in chars.iter().enumerate() {
        if c == b' ' && foldable {
            *out.last_mut().expect("foldable implies a byte") |= 0x80;
            foldable = false;
        } else if !(0x10..0x7f).contains(&c) || (n == 0 && c == SECTION_END) {
            out.push(TEXT_ESCAPE);
            out.push(c);
            foldable = false;
        } else {
            out.push(c);
            foldable = true;
        }
    }
    out
}

#[cfg(test)]
fn push_record(
    buf: &mut Vec<u8>,
    text: &[u8],
    term: u8,
    attr: u8,
    open_word: u16,
    delta: i16,
    note: Option<&[u8]>,
) {
    buf.extend(encode_text(text));
    buf.push(term);
    buf.push(attr);
    buf.extend_from_slice(&open_word.to_le_bytes());
    buf.extend_from_slice(&delta.to_le_bytes());
    if let Some(note) = note {
        let nlen = u16::try_from(note.len()).unwrap_or(u16::MAX);
        buf.extend_from_slice(&nlen.to_le_bytes());
        buf.extend(&note[..usize::from(nlen)]);
    }
}

/// Write a tree as SKPlus would save it: magic, the empty first section, the root
/// record, then the headlines depth first. The note and sibling bits come from the
/// tree's shape; cursor, mark, no-indent and the open word come from each node.
#[cfg(test)]
fn serialize_tree_to_otl(nodes: &[Node], enc: &str) -> Vec<u8> {
    fn walk(nodes: &[Node], depth: i16, prev_depth: &mut i16, enc: &str, buf: &mut Vec<u8>) {
        for (idx, n) in nodes.iter().enumerate() {
            let mut attr: u8 = 0;
            if n.note.is_some() {
                attr |= A_NOTE;
            }
            if n.flags.no_indent {
                attr |= A_NOINDENT;
            }
            if n.flags.cursor {
                attr |= A_CURSOR;
            }
            if idx + 1 < nodes.len() {
                attr |= A_SIBFOLLOWS;
            }
            if n.flags.marked {
                attr |= A_MARKED;
            }
            let open_word = if n.collapsed {
                n.open_word & !OPEN_BIT
            } else {
                n.open_word | OPEN_BIT
            };
            let note = n.note.as_ref().map(|s| encode_str(s, enc));
            push_record(
                buf,
                &encode_str(&n.text, enc),
                n.term,
                attr,
                open_word,
                depth - *prev_depth,
                note.as_deref(),
            );
            *prev_depth = depth;
            walk(&n.children, depth + 1, prev_depth, enc, buf);
        }
    }

    let mut buf = Vec::<u8>::new();
    buf.extend(MAGIC);
    buf.push(SECTION_END); // the first section, empty
    push_record(&mut buf, b"", TEXT_END, 0, WORD_OPEN, -1, None); // the root
    let mut prev_depth: i16 = -1;
    walk(nodes, 0, &mut prev_depth, enc, &mut buf);
    buf.push(SECTION_END);
    buf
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

/**************
 * Tests
 **************/
#[cfg(test)]
mod tests {
    use super::*;

    /// An outline that SideKick Plus 1.00A itself loaded and saved back byte for byte
    /// (in DOSBox, with the hidden marks displayed first). It exercises every part of
    /// the format; about_skplus/otl_file_format.md lists what is in it.
    const SKPLUS_FEATURES: &[u8] = include_bytes!("../testdata/skplus_features.OTL");

    // One record, text packed as SKPlus packs it and ended with FF.
    fn rec_bytes(text: &str, attr: u8, open_word: u16, delta: i16, note: Option<&[u8]>) -> Vec<u8> {
        let mut v = Vec::new();
        let note = if (attr & A_NOTE) != 0 {
            Some(note.unwrap_or(&[]))
        } else {
            None
        };
        push_record(
            &mut v,
            text.as_bytes(),
            TEXT_END,
            attr,
            open_word,
            delta,
            note,
        );
        v
    }

    // A whole file: magic, the empty first section, the root record, the given
    // headline records and the closing 1A.
    fn otl_file(records: Vec<Vec<u8>>) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend(MAGIC);
        v.push(SECTION_END);
        v.extend(rec_bytes("", 0x00, WORD_OPEN, -1, None));
        for r in records {
            v.extend(r);
        }
        v.push(SECTION_END);
        v
    }

    // What a record says, without where it sits in the file.
    fn essence(recs: &[Rec]) -> Vec<(String, u8, u16, u8, i16, Option<String>)> {
        recs.iter()
            .map(|r| {
                (
                    r.text.clone(),
                    r.attr,
                    r.open_word,
                    r.term,
                    r.delta,
                    r.note.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn parse_and_build_tree_basic() {
        // Parent, then Child1 with a note one level down, then Child2 as its sibling
        let parent = rec_bytes("Parent", 0x00, WORD_OPEN, 1, None);
        let note_text = b"Line1\r\nLine2"; // CRLF normalized later
        let child1 = rec_bytes(
            "Child1",
            A_NOTE | A_SIBFOLLOWS,
            WORD_OPEN,
            1,
            Some(note_text),
        );
        let child2 = rec_bytes("Child2", 0x00, WORD_OPEN, 0, None);
        let buf = otl_file(vec![parent, child1, child2]);

        let outline = parse_otl(&buf, "latin1").expect("parse otl");
        let recs = &outline.recs;
        assert!(outline.anomalies.is_empty(), "{:?}", outline.anomalies);
        assert_eq!(recs.len(), 3, "the root record is not a headline");
        assert!(recs[1].flags.has_note);
        assert_eq!(recs[1].note.as_deref().unwrap(), "Line1\r\nLine2");

        let tree = build_tree(recs);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].text, "Parent");
        assert_eq!(tree[0].children.len(), 2);
        assert_eq!(tree[0].children[0].text, "Child1");
        assert_eq!(tree[0].children[1].text, "Child2");

        // Plain render normalizes CRLF to LF inside notes
        let plain = render_plain_all(&tree, 0);
        assert_eq!(plain, "Parent\n  Child1\n    Line1\n    Line2\n  Child2\n");

        // Canon includes noteLen and note section
        let canon = render_canon(recs, false);
        assert!(canon.contains("noteLen="));
        assert!(canon.contains("note\nLine1\nLine2\n/note"));
    }

    #[test]
    fn roundtrip_tree_to_otl_and_back() {
        let parent = rec_bytes("Parent", 0x00, WORD_OPEN, 1, None);
        let child1 = rec_bytes(
            "Child1",
            A_NOTE | A_SIBFOLLOWS,
            WORD_OPEN,
            1,
            Some(b"Line1\r\nLine2"),
        );
        let child2 = rec_bytes("Child2", 0x00, WORD_CLOSED, 0, None);
        let buf = otl_file(vec![parent, child1, child2]);

        let tree = build_tree(&parse_otl(&buf, "latin1").expect("parse otl").recs);
        assert_eq!(serialize_tree_to_otl(&tree, "latin1"), buf);
    }

    // Generates a sample .OTL from a small tree and writes it to a temp dir.
    // Run manually: cargo test generate_sample_tree_otl -- --ignored --nocapture
    #[test]
    #[ignore]
    fn generate_sample_tree_otl() {
        use std::path::PathBuf;
        // Create a tree by parsing some bytes, then re-serialize via our serializer
        let a = rec_bytes("Demo", A_CURSOR | A_SIBFOLLOWS, WORD_OPEN, 1, None);
        let intro = rec_bytes(
            "Intro",
            A_NOTE,
            WORD_OPEN,
            0,
            Some(b"Created by tests\r\nEnjoy!"),
        );
        let tasks = rec_bytes("Tasks", 0x00, WORD_OPEN, 1, None);
        let item1 = rec_bytes("Item1", A_SIBFOLLOWS, WORD_OPEN, 1, None);
        let item2 = rec_bytes("Item2", 0x00, WORD_OPEN, 0, None);
        let buf = otl_file(vec![a, intro, tasks, item1, item2]);
        let recs = parse_otl(&buf, "latin1").expect("parse otl").recs;
        let tree = build_tree(&recs);

        let out_bytes = serialize_tree_to_otl(&tree, "latin1");

        // Use target tmpdir for test outputs
        let mut out =
            PathBuf::from(std::env::var("CARGO_TARGET_TMPDIR").unwrap_or_else(|_| "target".into()));
        out.push("roundtrip-demo.SKP.OTL");
        std::fs::create_dir_all(out.parent().unwrap()).ok();
        std::fs::write(&out, &out_bytes).expect("write sample .OTL");
        println!("Wrote sample .OTL to {}", out.display());
    }

    #[test]
    fn deltas_place_headlines_as_skplus_does() {
        // A
        //   B   (+3: any positive delta is one level down)
        // C     (-1)
        // D     (-5: never above the top level)
        //   E   (+1)
        //   F   (0)
        let buf = otl_file(vec![
            rec_bytes("A", 0x00, WORD_OPEN, 1, None),
            rec_bytes("B", 0x00, WORD_OPEN, 3, None),
            rec_bytes("C", 0x00, WORD_OPEN, -1, None),
            rec_bytes("D", 0x00, WORD_OPEN, -5, None),
            rec_bytes("E", 0x00, WORD_OPEN, 1, None),
            rec_bytes("F", 0x00, WORD_OPEN, 0, None),
        ]);
        let recs = parse_otl(&buf, "latin1").expect("parse otl").recs;
        assert_eq!(depths(&recs), vec![0, 1, 0, 0, 1, 1]);

        let tree = build_tree(&recs);
        let names = |nodes: &[Node]| nodes.iter().map(|n| n.text.clone()).collect::<Vec<_>>();
        assert_eq!(names(&tree), ["A", "C", "D"]);
        assert_eq!(names(&tree[0].children), ["B"]);
        assert_eq!(names(&tree[2].children), ["E", "F"]);
    }

    #[test]
    fn canon_golden_minimal() {
        // A (open), then B one level down: closed, marked, with a CRLF note.
        let a = rec_bytes("A", 0x00, WORD_OPEN, 1, None);
        let note = b"hello\r\nworld"; // length 12
        let b = rec_bytes("B", A_NOTE | A_MARKED, WORD_CLOSED, 1, Some(note));
        let buf = otl_file(vec![a, b]);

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

    #[test]
    fn text_packing_matches_skplus() {
        // (characters, bytes as SKPlus 1.00A wrote them)
        let cases: [(&[u8], &[u8]); 6] = [
            (b"hi there", b"h\xe9there"),
            // Only the character before a space carries it; a second space stands alone,
            // and a third goes into the second (A0h is two spaces).
            (
                b"  lead and  double   triple",
                b"\xa0lea\xe4an\xe4 doubl\xe5\xa0triple",
            ),
            // Box-drawing characters are escaped, and take no space.
            (
                b"box \xc4\xc4\xb3\xda\xbf end",
                b"bo\xf8\x80\xc4\x80\xc4\x80\xb3\x80\xda\x80\xbf end",
            ),
            (b"tab\there", b"tab\x80\x09here"),
            (b"", b""),
            (b"trailing ", b"trailin\xe7"),
        ];
        for (chars, packed) in cases {
            assert_eq!(encode_text(chars), packed, "packing {:?}", chars);
            let mut stored = packed.to_vec();
            stored.push(TEXT_END);
            let t = read_text(&stored, 0).expect("read text");
            assert_eq!(t.bytes, chars, "unpacking {:?}", packed);
            assert_eq!(t.end, packed.len());
            assert_eq!(t.plain_spaces, 0);
        }

        // A leading 1Ah must not read as the end of the outline.
        assert_eq!(encode_text(b"\x1a x"), b"\x80\x1a x");
        // The space SKPlus leaves plain at a page boundary of its text heap reads the same.
        let t = read_text(b"paper size\xff", 0).expect("read text");
        assert_eq!(t.bytes, b"paper size");
        assert_eq!(t.plain_spaces, 1);
    }

    #[test]
    fn cp437_maps_every_byte_both_ways() {
        let all: Vec<u8> = (0..=255u8).collect();
        let s = decode_bytes(&all, "cp437");
        assert_eq!(s.chars().count(), 256);
        assert_eq!(encode_str(&s, "cp437"), all);
        assert_eq!(decode_bytes(b"\xda\xc4\xbf\xb3\xf0\xe1", "cp437"), "┌─┐│≡ß");
    }

    #[test]
    fn skplus_fixture_reads_and_writes_back_byte_for_byte() {
        let outline = parse_otl(SKPLUS_FEATURES, "cp437").expect("parse fixture");
        assert!(outline.anomalies.is_empty(), "{:?}", outline.anomalies);
        let recs = &outline.recs;

        let texts: Vec<&str> = recs.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "alpha one",
                "kid a flag40",
                "kid b term05",
                "beta closed",
                "hidden 1",
                "hidden 2 marked",
                "box ──│┌┐ end",
                "  lead and  double   triple",
                "noted",
                "gamma marked",
            ]
        );
        assert_eq!(depths(recs), vec![0, 1, 1, 0, 1, 1, 0, 0, 0, 0]);

        assert!(recs[0].flags.cursor);
        assert_eq!(recs[0].open_word, 0xfffd, "bit 0 set: open");
        assert!(!recs[0].collapsed());
        assert!(recs[1].flags.no_indent);
        assert_eq!(recs[2].term, 0x05);
        assert!(recs[3].collapsed());
        assert!(recs[5].flags.marked && recs[9].flags.marked);
        assert_eq!(recs[8].note.as_deref(), Some("line1\r\nline2"));
        assert_eq!(recs.iter().filter(|r| r.flags.cursor).count(), 1);

        let tree = build_tree(recs);
        assert_eq!(serialize_tree_to_otl(&tree, "cp437"), SKPLUS_FEATURES);
    }

    #[test]
    fn reads_what_skplus_reads_and_says_what_is_odd() {
        // Records in the first section are discarded; so SKPlus does.
        let mut buf = Vec::new();
        buf.extend(MAGIC);
        buf.extend(rec_bytes("", 0x00, WORD_OPEN, -1, None));
        buf.extend(rec_bytes("ghost", 0x00, WORD_OPEN, 1, None));
        buf.push(SECTION_END);
        buf.extend(rec_bytes("", 0x00, WORD_OPEN, -1, None));
        buf.extend(rec_bytes("real", A_CURSOR, WORD_OPEN, 1, None));
        buf.push(SECTION_END);
        let outline = parse_otl(&buf, "cp437").expect("parse otl");
        assert_eq!(outline.recs.len(), 1);
        assert_eq!(outline.recs[0].text, "real");
        assert_eq!(outline.anomalies.len(), 1);
        assert!(outline.anomalies[0].contains("first section"));

        // Two empty sections: an outline with nothing in it.
        let outline = parse_otl(b"\x1a\x93\x1a\x1a", "cp437").expect("parse otl");
        assert!(outline.recs.is_empty() && outline.anomalies.is_empty());

        // Bytes after the closing 1A are reported.
        let mut buf = otl_file(vec![rec_bytes("x", A_CURSOR, WORD_OPEN, 1, None)]);
        buf.extend(b"junk");
        let outline = parse_otl(&buf, "cp437").expect("parse otl");
        assert_eq!(outline.recs.len(), 1);
        assert!(outline.anomalies[0].contains("4 byte(s) follow"));
    }

    #[test]
    fn rejects_what_is_not_a_whole_outline() {
        let whole = otl_file(vec![
            rec_bytes("one", A_CURSOR | A_SIBFOLLOWS, WORD_OPEN, 1, None),
            rec_bytes("two", A_NOTE, WORD_OPEN, 0, Some(b"note")),
        ]);
        assert!(parse_otl(&whole, "cp437").is_ok());

        let err = |buf: &[u8]| parse_otl(buf, "cp437").err().map(|e| e.kind());
        assert_eq!(err(b""), Some(io::ErrorKind::InvalidData));
        assert_eq!(err(b"plain text"), Some(io::ErrorKind::InvalidData));
        assert_eq!(err(&whole[2..]), Some(io::ErrorKind::InvalidData));
        // Cut anywhere, it is an unfinished write: an error, never a shorter outline.
        for cut in 2..whole.len() {
            assert_eq!(
                err(&whole[..cut]),
                Some(io::ErrorKind::UnexpectedEof),
                "cut at {cut}"
            );
        }
    }

    // Round-trip real files from a directory you specify via env var.
    // Usage:
    //   OTL_SRC_RO_DIR=/path/to/your/otl cargo test roundtrip_real_dir -- --ignored --nocapture
    //
    // Each file must come back byte for byte, or differ only by the spaces SKPlus left
    // plain (see TextRead::plain_spaces); those are written folded. Files that are
    // empty or lack the closing 1A are unfinished writes caught by the watcher: they
    // must fail to parse, and are counted apart.
    #[test]
    #[ignore]
    fn roundtrip_real_dir() {
        use std::path::{Path, PathBuf};

        fn ends_with_otl(p: &Path) -> bool {
            match p.extension().and_then(|e| e.to_str()) {
                Some(ext) => ext.eq_ignore_ascii_case("otl"),
                None => false,
            }
        }

        fn collect_files(root: &Path, out: &mut Vec<PathBuf>) {
            if let Ok(rd) = std::fs::read_dir(root) {
                for entry in rd.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        collect_files(&path, out);
                    } else if ends_with_otl(&path) {
                        out.push(path);
                    }
                }
            }
        }

        let dir = std::env::var("OTL_SRC_RO_DIR").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            format!("{}/SKPLUS", home)
        });
        let root = Path::new(&dir);
        assert!(root.is_dir(), "not a directory: {}", root.display());

        let mut files = Vec::<PathBuf>::new();
        collect_files(root, &mut files);
        files.sort();
        assert!(
            !files.is_empty(),
            "no .OTL files found under {}",
            root.display()
        );

        // Output directory for round-tripped files
        let outdir = PathBuf::from(
            std::env::var("CARGO_TARGET_TMPDIR").unwrap_or_else(|_| "target/otl-roundtrip".into()),
        );
        let _ = std::fs::create_dir_all(&outdir);

        let mut failures = Vec::<String>::new();
        let (mut identical, mut refolded, mut unfinished) = (0, 0, 0);
        println!("Found {} .OTL files; round-tripping...", files.len());

        for path in files {
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("file.OTL");
            let pretty = path.display().to_string();
            let buf = match std::fs::read(&path) {
                Ok(buf) => buf,
                Err(e) => {
                    failures.push(format!("{pretty}: read failed: {e}"));
                    continue;
                }
            };
            let parsed = parse_otl(&buf, "cp437");
            if buf.last() != Some(&SECTION_END) {
                match parsed {
                    Err(_) => unfinished += 1,
                    Ok(_) => failures.push(format!("{pretty}: no closing 1A, yet it parsed")),
                }
                continue;
            }
            let outline = match parsed {
                Ok(outline) => outline,
                Err(e) => {
                    failures.push(format!("{pretty}: parse failed: {e}"));
                    continue;
                }
            };
            if !outline.anomalies.is_empty() {
                failures.push(format!("{pretty}: {:?}", outline.anomalies));
                continue;
            }

            let buf2 = serialize_tree_to_otl(&build_tree(&outline.recs), "cp437");
            let mut outp = outdir.clone();
            outp.push(format!("{}.rt.OTL", fname));
            let _ = std::fs::write(&outp, &buf2);

            if buf2 == buf {
                identical += 1;
                continue;
            }
            let plain_spaces: usize = outline
                .recs
                .iter()
                .map(|r| {
                    read_text(&buf, r.off_text)
                        .expect("parsed once")
                        .plain_spaces
                })
                .sum();
            let same_content = parse_otl(&buf2, "cp437")
                .map(|again| essence(&again.recs) == essence(&outline.recs))
                .unwrap_or(false);
            if same_content && plain_spaces > 0 && buf.len() == buf2.len() + plain_spaces {
                refolded += 1;
                println!("{pretty}: same but for {plain_spaces} space(s) SKPlus left plain");
            } else {
                failures.push(format!("{pretty}: differs -> {}", outp.display()));
            }
        }

        println!(
            "{identical} byte for byte, {refolded} same but for plain spaces, \
             {unfinished} unfinished writes rejected, {} failed",
            failures.len()
        );
        assert!(failures.is_empty(), "{:#?}", failures);
    }
}
