//! WikiWords, which SKPlus knows nothing of: a word with two or more capitals
//! in it (`WikiWord`, `OTL`) names the headline that begins with it, and
//! wherever else the word stands it is a link to that headline. Nothing of it
//! is in the file: a link is a word, and where it leads is found by looking.

use crate::url;
use std::ops::Range;

/// A word's character: a letter or a digit. Of code page 437's letters only
/// the plain ones count, so an accented letter ends a word.
fn in_word(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

/// Whether a word is a WikiWord: it has two or more capitals. Capitals count
/// in telling two apart as well: `OTL` is not `Otl`.
pub fn is_wiki(word: &[u8]) -> bool {
    word.iter().filter(|b| b.is_ascii_uppercase()).count() >= 2
}

/// The words of a line, each a run of letters and digits: where they are.
fn words(line: &[u8]) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut at = 0;
    while at < line.len() {
        if !in_word(line[at]) {
            at += 1;
            continue;
        }
        let end = (at..line.len())
            .find(|&i| !in_word(line[i]))
            .unwrap_or(line.len());
        words.push(at..end);
        at = end;
    }
    words
}

/// The WikiWords in some lines, which are a headline's text or the lines of
/// a note: the line and the columns of each. A word inside a URL or the path
/// of a file belongs to that, and is none.
pub fn wiki_words<L: AsRef<[u8]>>(lines: &[L]) -> Vec<(usize, Range<usize>)> {
    let urls = url::urls(lines);
    let in_url = |line: usize, word: &Range<usize>| {
        let mut parts = urls.iter().flat_map(|url| &url.parts);
        parts.any(|(l, cols)| *l == line && cols.start < word.end && word.start < cols.end)
    };
    let mut found = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let line = line.as_ref();
        for word in words(line) {
            if is_wiki(&line[word.clone()]) && !in_url(n, &word) {
                found.push((n, word));
            }
        }
    }
    found
}

/// Where the word is that a headline begins with, if that is a WikiWord: the
/// first run of letters and digits in its text. The headline is then that
/// word's own, the one its links lead to.
pub fn name_at(text: &[u8]) -> Option<Range<usize>> {
    let first = words(text).into_iter().next()?;
    let (_, wiki) = wiki_words(&[text]).into_iter().next()?;
    (wiki == first).then_some(first)
}

/// The WikiWord that a headline begins with, if it begins with one.
pub fn name(text: &[u8]) -> Option<&[u8]> {
    name_at(text).map(|at| &text[at])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(line: &str) -> Vec<&str> {
        let words = wiki_words(&[line]);
        words.into_iter().map(|(_, at)| &line[at]).collect()
    }

    /// Two capitals make a WikiWord, wherever they are in the word; digits
    /// are of the word, and anything else ends it.
    #[test]
    fn what_is_a_wiki_word_and_what_is_not() {
        assert_eq!(
            found("WikiWord and OTL, a PDF: myConfigAPI x2FA"),
            ["WikiWord", "OTL", "PDF", "myConfigAPI", "x2FA"]
        );
        assert_eq!(found("Otl otl One two A b I"), [""; 0]);
        // A file's name is two words, and so is a word with a hyphen.
        assert_eq!(found("NOTES.OTL Big-ABC"), ["NOTES", "OTL", "ABC"]);
        assert!(is_wiki(b"OTL") && is_wiki(b"iOS") && !is_wiki(b"Otl") && !is_wiki(b""));
    }

    /// A word inside a URL or a path belongs to that.
    #[test]
    fn a_word_in_a_url_is_no_wiki_word() {
        assert_eq!(
            found("see https://github.com/OpenAI/API and OpenAI"),
            ["OpenAI"]
        );
        assert_eq!(found("in ~/SKPLUS/NOTES.OTL or /tmp/XY but A/BC"), ["BC"]);
        // In a note, a URL cut into full lines is one URL still.
        let long = format!("https://a.example/{}", "Xy".repeat(200));
        let mut lines = url::cut(long.as_bytes());
        assert!(lines.len() > 1);
        lines.push(b"and XY".to_vec());
        let last = lines.len() - 1;
        assert_eq!(wiki_words(&lines), [(last, 4..6)]);
    }

    /// A headline is the word's that it begins with.
    #[test]
    fn the_word_a_headline_begins_with() {
        assert_eq!(name(b"OTL file format"), Some(&b"OTL"[..]));
        assert_eq!(name(b"  (OpenAI) notes"), Some(&b"OpenAI"[..]));
        assert_eq!(name_at(b"  (OpenAI) notes"), Some(3..9));
        assert_eq!(name(b"the OTL format"), None);
        assert_eq!(name(b"Otl"), None);
        assert_eq!(name(b"~/OTL/notes"), None);
        assert_eq!(name(b""), None);
    }
}
