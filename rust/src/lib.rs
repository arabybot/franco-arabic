#![doc = include_str!("../README.md")]
#![doc(html_logo_url = "https://arabybot.com/assets/img/app/app-icon-512.png")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod letters;
mod reader;
mod rules;
mod steps;
mod token;

use letters::{clean, is_latin};
use reader::{Found, Reader};
use std::sync::OnceLock;
use token::Token;

/// One Arabic spelling of a Franco Arabic word.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Spelling {
    /// The word in Arabic letters.
    pub text: String,
    /// Higher is better. Only useful for comparing spellings of the same word.
    pub score: f64,
    /// False when the word is not in the list and was spelled from its letters.
    pub known: bool,
}

/// A part of a converted text: a word with its spellings, or whatever stands between words.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Piece {
    /// What was typed.
    pub source: String,
    /// The best Arabic spelling, or the source itself for spaces, numbers and links.
    pub text: String,
    /// Every spelling that fits, best first. Empty for a piece that is not a word.
    pub options: Vec<Spelling>,
}

/// The word list and the rules, ready for use.
///
/// Making one reads 36,000 words, so keep it. [`convert`] and [`parse`] share one that is made at the first call.
/// It never changes after that and can be used from any thread.
pub struct FrancoArabic {
    reader: Reader,
}

/// The whole text in Arabic script. Links, e-mail addresses, numbers and Arabic text stay as they are.
///
/// ```
/// assert_eq!(franco_arabic::convert("law sama7t, bekam da?"), "لو سمحت، بكام ده؟");
/// assert_eq!(franco_arabic::convert("shoof https://example.com"), "شوف https://example.com");
/// ```
pub fn convert(text: &str) -> String {
    shared().convert(text)
}

/// The text in pieces, each word with all its spellings.
///
/// ```
/// let pieces = franco_arabic::parse("fel matar 25");
/// assert_eq!(pieces[0].source, "fel matar");
/// assert_eq!(pieces[0].text, "في المطار");
/// assert_eq!(pieces[0].options[1].text, "في المطر");
/// assert!(pieces[2].options.is_empty());
/// ```
pub fn parse(text: &str) -> Vec<Piece> {
    shared().parse(text)
}

/// The instance that [`convert`] and [`parse`] use. Call it early if the first text has to be fast.
pub fn shared() -> &'static FrancoArabic {
    static SHARED: OnceLock<FrancoArabic> = OnceLock::new();
    SHARED.get_or_init(FrancoArabic::new)
}

impl Default for FrancoArabic {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for FrancoArabic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrancoArabic").finish_non_exhaustive()
    }
}

impl FrancoArabic {
    /// With the word list that comes with the crate.
    pub fn new() -> Self {
        Self::with_word_list(include_str!("words.txt"))
    }

    /// With your own words. The format is that of `words.txt`: one word a line, sorted, each with one letter after it
    /// that says how common the word is, from `a` (rare) to `z`.
    ///
    /// ```
    /// use franco_arabic::FrancoArabic;
    ///
    /// assert_eq!(FrancoArabic::with_word_list("قمرz\nكمرa").convert("2amar"), "قمر");
    /// ```
    pub fn with_word_list(words: &str) -> Self {
        Self {
            reader: Reader::new(words),
        }
    }

    /// The whole text in Arabic script. See [`convert`].
    pub fn convert(&self, text: &str) -> String {
        self.parse(text)
            .into_iter()
            .map(|piece| piece.text)
            .collect()
    }

    /// The best Arabic spellings of one word, best first.
    ///
    /// ```
    /// let words = franco_arabic::shared().spellings("matar", 2);
    /// assert_eq!(words.iter().map(|word| word.text.as_str()).collect::<Vec<_>>(), ["مطار", "مطر"]);
    /// ```
    pub fn spellings(&self, word: &str, limit: usize) -> Vec<Spelling> {
        let mut found = self
            .reader
            .read(&word.chars().collect::<Vec<_>>(), limit.max(1), false);
        found.truncate(limit);
        found.into_iter().map(Spelling::from).collect()
    }

    /// The text in pieces, each word with all its spellings. See [`parse`].
    pub fn parse(&self, text: &str) -> Vec<Piece> {
        let tokens = token::split(&text.chars().collect::<Vec<_>>());
        let (mut out, mut i) = (Vec::with_capacity(tokens.len()), 0);
        while let Some(token) = tokens.get(i) {
            let low = clean(&token.text);
            if token.is_address {
                out.push(other(&token.text, token.text.iter().collect()));
            } else if !low.iter().any(|&c| c.is_ascii_lowercase() || c == '$') {
                out.push(other(
                    &token.text,
                    token.text.iter().map(|&c| arabic_mark(c)).collect(),
                ));
            } else if let Some((piece, used)) = self.joined(&tokens[i..], &low) {
                out.push(piece);
                i += used;
                continue;
            } else {
                let mut parts = low.split(|&c| c == '-').filter(|part| !part.is_empty());
                let small = parts.next().is_some_and(steps::joins);
                let whole = parts.next().is_none();
                let word: Vec<char> = low.iter().copied().filter(|&c| c != '-').collect();
                out.push(piece(
                    &token.text,
                    self.reader.read(
                        &word,
                        5,
                        (whole || small) && is_bound(&low, &tokens[i + 1..]),
                    ),
                ));
            }
            i += 1;
        }
        out
    }

    /// "el makan", "w ana", "fel beit": the small word belongs to the next one. Gives the piece and how many tokens it took.
    fn joined(&self, tokens: &[Token], low: &[char]) -> Option<(Piece, usize)> {
        if !steps::joins(low) || !is_space(tokens.get(1)) {
            return None;
        }
        let mut next = clean(&tokens.get(2)?.text);
        if !next.iter().any(char::is_ascii_lowercase) {
            return None;
        }
        let (small, mut used) = (low.iter().collect::<String>(), 3);
        let mut front = match steps::single(&small) {
            Some(single) => {
                let mut front = single.to_owned();
                if let Some(after) = tokens
                    .get(4)
                    .filter(|_| steps::joins(&next) && is_space(tokens.get(3)))
                {
                    front += steps::article(&next.iter().collect::<String>());
                    next = clean(&after.text);
                    used = 5;
                }
                front
            }
            None => steps::prefix(&small).to_owned(),
        };
        if let Some(rest) = front.strip_prefix("لال") {
            front = format!("لل{rest}");
        }
        if next.len() < 2 {
            return None;
        }
        let has_article = front.ends_with("ال") || front.ends_with("لل");
        let before: Vec<char> = front.chars().collect();
        let mut options: Vec<Found> = self.reader.read(&next, 6, false);
        options.retain(|word| {
            !(has_article
                && word.text.starts_with(&['ا', 'ل'])
                && word.text != ['ا', 'ل', 'ل', 'ي'])
        });
        for word in &mut options {
            word.text.splice(0..0, before.iter().copied());
        }
        if low == ['l'] && used == 3 {
            // "l beit" is البيت or لبيت
            let mut text = self.reader.read(&next, 1, false).swap_remove(0).text;
            text.insert(0, 'ل');
            if text.starts_with(&['ل', 'ا', 'ل']) {
                text.remove(1);
            }
            options.insert(
                options.len().min(1),
                Found {
                    text,
                    score: 0.0,
                    known: true,
                },
            );
        }
        if options.is_empty() {
            let text = [before, self.reader.spell(&next)].concat();
            options.push(Found {
                text,
                score: 0.0,
                known: false,
            });
        }
        let source: Vec<char> = tokens[..used]
            .iter()
            .flat_map(|token| token.text.iter().copied())
            .collect();
        Some((piece(&source, options), used))
    }
}

fn piece(source: &[char], options: Vec<Found>) -> Piece {
    let options: Vec<Spelling> = options.into_iter().map(Spelling::from).collect();
    Piece {
        source: source.iter().collect(),
        text: options
            .first()
            .map(|best| best.text.clone())
            .unwrap_or_default(),
        options,
    }
}

fn other(source: &[char], text: String) -> Piece {
    Piece {
        source: source.iter().collect(),
        text,
        options: Vec::new(),
    }
}

fn is_space(token: Option<&Token>) -> bool {
    token.is_some_and(|token| token.text == [' '])
}

/// "maktabet el madrasa": an ending in -et, -it or -at before a word with the article is ة.
fn is_bound(low: &[char], after: &[Token]) -> bool {
    let ending = matches!(low, [.., before, 'e' | 'i' | 'a', 't'] if is_latin(*before));
    ending
        && is_space(after.first())
        && after
            .get(1)
            .is_some_and(|token| matches!(clean(&token.text)[..], ['e' | 'a' | 'i', 'l', ..]))
}

fn arabic_mark(c: char) -> char {
    match c {
        '?' => '؟',
        ',' => '،',
        ';' => '؛',
        _ => c,
    }
}

impl From<Found> for Spelling {
    fn from(found: Found) -> Self {
        Self {
            text: found.text.into_iter().collect(),
            score: found.score,
            known: found.known,
        }
    }
}
