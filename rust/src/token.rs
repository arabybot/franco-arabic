//! A text cut into words, addresses and what stands between them.

pub(crate) struct Token {
    pub text: Vec<char>,
    /// A link, an e-mail address, a @name or a #tag.
    pub is_address: bool,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || "ḥḍṣṭẓéèêáàâāíîīóôōúûūç’‘`´'-$".contains(c)
}

fn is_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The spaces of JavaScript, which are not all of those of Rust.
fn is_space(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}')
}

/// Where the signs that pass end.
fn run(text: &[char], from: usize, test: impl Fn(char) -> bool) -> usize {
    text.get(from..).map_or(text.len(), |rest| {
        rest.iter()
            .position(|&c| !test(c))
            .map_or(text.len(), |n| from + n)
    })
}

pub(crate) fn split(text: &[char]) -> Vec<Token> {
    let (mut out, mut i) = (Vec::new(), 0);
    while i < text.len() {
        let rest = &text[i..];
        let (length, is_address) = if let Some(found) = link(rest).or_else(|| address(rest)) {
            found
        } else if matches!(rest[0], '@' | '#') {
            (run(rest, 1, |c| is_name(c) || c == '.'), true)
        } else if is_word(rest[0]) {
            (run(rest, 0, is_word), false)
        } else {
            (run(rest, 0, |c| c != '@' && c != '#' && !is_word(c)), false)
        };
        out.push(Token {
            text: rest[..length].to_vec(),
            is_address,
        });
        i += length;
    }
    out
}

fn link(text: &[char]) -> Option<(usize, bool)> {
    ["https://", "http://", "www."].iter().find_map(|start| {
        let length = start.len();
        let begins = text.len() > length && start.chars().eq(text[..length].iter().copied());
        let end = if begins {
            run(text, length, |c| !is_space(c))
        } else {
            0
        };
        (end > length).then_some((end, true))
    })
}

fn address(text: &[char]) -> Option<(usize, bool)> {
    let name = run(text, 0, |c| is_name(c) || matches!(c, '.' | '+' | '-'));
    if name == 0 || text.get(name) != Some(&'@') {
        return None;
    }
    let host = run(text, name + 1, |c| is_name(c) || c == '-');
    if host == name + 1 || text.get(host) != Some(&'.') {
        return None;
    }
    let end = run(text, host + 1, |c| is_name(c) || c == '.');
    (end > host + 1).then(|| (end, is_name(text[name - 1]) && is_name(text[name + 1])))
}

/// Used by the tests of this file only: the pieces as text.
#[cfg(test)]
fn pieces(text: &str) -> Vec<(String, bool)> {
    split(&text.chars().collect::<Vec<_>>())
        .into_iter()
        .map(|t| (t.text.into_iter().collect(), t.is_address))
        .collect()
}

#[test]
fn cuts_a_text() {
    let named = |text: &str, is_address| (text.to_owned(), is_address);
    assert_eq!(
        pieces("eb3at 3ala info@example.com"),
        [
            named("eb3at", false),
            named(" ", false),
            named("3ala", false),
            named(" ", false),
            named("info@example.com", true)
        ]
    );
    assert_eq!(
        pieces("www. @ # a@b"),
        [
            named("www", false),
            named(". ", false),
            named("@", true),
            named(" ", false),
            named("#", true),
            named(" ", false),
            named("a", false),
            named("@b", true)
        ]
    );
    assert_eq!(pieces("www.example.com"), [named("www.example.com", true)]);
    assert!(pieces("").is_empty());
}
