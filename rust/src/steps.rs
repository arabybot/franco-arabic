//! What each Latin piece can stand for, and the small words that are written with the next one.

use crate::letters::{is_consonant, is_vowel};
use crate::rules;
use std::collections::HashMap;

/// Arabic letters that a Latin piece can stand for. A lower cost is more usual.
#[derive(Clone)]
pub(crate) struct Reading {
    pub arabic: Vec<char>,
    pub cost: f64,
}

/// A word glued to the front or the back of another one.
pub(crate) struct Affix {
    pub latin: Vec<char>,
    pub arabic: Vec<char>,
    pub cost: f64,
}

/// The tables of rules.rs, ready for use.
pub(crate) struct Rules {
    middle: HashMap<Vec<char>, Vec<Reading>>,
    start: HashMap<Vec<char>, Vec<Reading>>,
    end: HashMap<Vec<char>, Vec<Reading>>,
    pub prefixes: Vec<Affix>,
    pub suffixes: Vec<Affix>,
    /// Fixed spellings that no letter rule reaches.
    pub fix: HashMap<Vec<char>, Vec<char>>,
    long_a: Vec<Reading>,
}

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// "th=ث:0.2|ذ:0.8" is one line.
fn table(text: &str) -> HashMap<Vec<char>, Vec<Reading>> {
    let readings = |list: &str| {
        let one = |reading: &str| {
            reading.split_once(':').map(|(arabic, cost)| Reading {
                arabic: chars(arabic),
                cost: number(cost),
            })
        };
        list.split('|').filter_map(one).collect()
    };
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(latin, list)| (chars(latin), readings(list)))
        .collect()
}

/// "wel:وال:0.3" is one line.
fn affixes(text: &str) -> Vec<Affix> {
    let parts = |line: &str| {
        let mut parts = line.split(':');
        Some(Affix {
            latin: chars(parts.next()?),
            arabic: chars(parts.next()?),
            cost: number(parts.next()?),
        })
    };
    text.lines().filter_map(parts).collect()
}

fn number(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

impl Rules {
    pub fn new() -> Self {
        let long = |arabic: &str, cost| Reading {
            arabic: chars(arabic),
            cost,
        };
        Self {
            middle: table(rules::C),
            start: table(rules::START),
            end: table(rules::END),
            prefixes: affixes(rules::PRE),
            suffixes: affixes(rules::SUF),
            fix: rules::FIX
                .lines()
                .filter_map(|line| line.split_once('='))
                .map(|(latin, arabic)| (chars(latin), chars(arabic)))
                .collect(),
            long_a: vec![long("ا", 0.2), long("", 0.5), long("أ", 0.8)],
        }
    }

    /// Every way to read the next one to three letters, with how many letters each one takes.
    pub fn steps(&self, text: &[char], i: usize, construct: bool) -> Vec<(usize, Vec<Reading>)> {
        let (rest, mut out) = (&text[i..], Vec::with_capacity(5));
        for length in (1..=rest.len().min(3)).rev() {
            let (piece, last) = (&rest[..length], length == rest.len());
            let first = if i == 0 { self.start.get(piece) } else { None };
            let readings = match (self.end.get(piece).filter(|_| last), first) {
                (Some(end), None) => Some(end.clone()),
                (Some(end), Some(start)) => Some([end.as_slice(), start].concat()),
                (None, Some(start)) => Some(start.clone()),
                (None, None) if piece == ['a'] && is_long(rest) => Some(self.long_a.clone()),
                (None, None) => self.middle.get(piece).cloned(),
            };
            if last && i > 1 && matches!(piece, ['e' | 'i' | 'a', 't']) {
                out.push((
                    2,
                    vec![Reading {
                        arabic: vec!['ة'],
                        cost: if construct { 0.05 } else { 0.75 },
                    }],
                ));
            }
            out.extend(readings.map(|readings| (length, readings)));
        }
        if let [a, b, ..] = rest {
            if a == b && !is_vowel(*a) {
                let doubled = |reading: &Reading| Reading {
                    arabic: reading.arabic.clone(),
                    cost: reading.cost - 0.02,
                };
                out.extend(
                    self.middle
                        .get(&rest[..1])
                        .map(|readings| (2, readings.iter().map(doubled).collect())),
                );
            }
        }
        out
    }
}

/// "nazel", "fasel": an a before one consonant and e or i is usually written as a letter.
fn is_long(rest: &[char]) -> bool {
    let open = |after: &[char]| match after {
        ['e' | 'i'] => true,
        ['e' | 'i', next, ..] => is_consonant(*next),
        _ => false,
    };
    match rest {
        [_, 's' | 'k' | 'g' | 't' | 'd', 'h', after @ ..] if open(after) => true,
        [_, one, after @ ..] => is_consonant(*one) && open(after),
        _ => false,
    }
}

/// True for the small words that belong to the next one: el, w, fel …
pub(crate) fn joins(word: &[char]) -> bool {
    let word: String = word.iter().collect();
    rules::JOIN.lines().any(|join| join == word)
}

/// Small words of one Arabic letter. They can stand before another small word: "w el walad".
pub(crate) fn single(word: &str) -> Option<&'static str> {
    Some(match word {
        "w" | "we" | "wa" | "wi" => "و",
        "b" | "be" => "ب",
        "le" => "ل",
        _ => return None,
    })
}

/// The small word that comes after one of those.
pub(crate) fn article(word: &str) -> &'static str {
    match word {
        "el" | "al" | "il" | "l" => "ال",
        "bel" => "بال",
        "fel" => "في ال",
        "lel" => "لل",
        "3al" => "عال",
        _ => "",
    }
}

/// The small words that hold the article.
pub(crate) fn prefix(word: &str) -> &'static str {
    match word {
        "bil" => "بال",
        "lil" => "لل",
        "fil" => "في ال",
        "wel" | "wil" => "وال",
        "mel" | "mil" => "من ال",
        _ => article(word),
    }
}
