//! Reads one word: every word of the list that its letters can spell, scored by how usual the letters and the word are.

use crate::letters::{assimilated, clean, squeeze};
use crate::steps::{Affix, Rules};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Clone)]
pub(crate) struct Found {
    pub text: Vec<char>,
    pub score: f64,
    pub known: bool,
}

pub(crate) struct Reader {
    rules: Rules,
    /// All words one after another, sorted.
    letters: Vec<char>,
    /// Where each word begins in `letters`. The last one is where the words end.
    starts: Vec<usize>,
    weights: Vec<f64>,
    follows: Follows,
}

struct Match {
    text: Vec<char>,
    cost: f64,
    weight: f64,
}

/// The rows of the word list that begin with what has been read so far.
#[derive(Clone, Copy)]
struct Rows {
    cost: f64,
    low: usize,
    high: usize,
}

const AL: [char; 2] = ['ا', 'ل'];

impl Reader {
    pub fn new(words: &str) -> Self {
        let mut this = Self {
            rules: Rules::new(),
            letters: Vec::new(),
            starts: vec![0],
            weights: Vec::new(),
            follows: Follows::default(),
        };
        for line in words.lines() {
            let mut word: Vec<char> = line.chars().collect();
            let Some(weight) = word.pop().filter(|_| !word.is_empty()) else {
                continue;
            };
            this.follows.learn(&word);
            this.letters.append(&mut word);
            this.starts.push(this.letters.len());
            this.weights
                .push((f64::from(u32::from(weight)) - 97.0) * 0.22 + 1.2);
        }
        this
    }

    /// The best spellings of a word, best first. There is always one.
    pub fn read(&self, raw: &[char], limit: usize, construct: bool) -> Vec<Found> {
        let whole = squeeze(&clean(raw));
        let start = whole.iter().take_while(|&&c| c == '\'').count();
        let end = whole
            .iter()
            .rposition(|&c| c != '\'')
            .map_or(start, |last| last + 1);
        let word = &whole[start..end];
        if word.is_empty() {
            return vec![Found {
                text: raw.to_vec(),
                score: 0.0,
                known: true,
            }];
        }
        let mut best = Ordered::default();
        if let Some(fixed) = self.rules.fix.get(word) {
            best.put(fixed.clone(), 99.0, |old, new| new > old);
        }
        self.read_form(word, 0.0, construct, &mut best);
        if let Some(sound) = assimilated(word).filter(|_| word.len() > 5) {
            self.read_form(
                &[&['e', 'l'][..], &word[1 + sound..]].concat(),
                0.1,
                construct,
                &mut best,
            );
        }

        let plain = self.spell(word);
        let is_new = best.get(&plain).map_or(true, |&score| score == 0.0);
        let mut list: Vec<Found> = best
            .sorted(|a, b| b.total_cmp(a))
            .into_iter()
            .map(|(text, score)| Found {
                text,
                score,
                known: true,
            })
            .collect();
        if list.first().map_or(true, |first| first.score < -1.6) {
            list.insert(
                0,
                Found {
                    text: plain,
                    score: 0.0,
                    known: false,
                },
            );
        } else if is_new {
            list.insert(
                list.len().min(limit - 1),
                Found {
                    text: plain,
                    score: -9.0,
                    known: false,
                },
            );
        }
        list.truncate(limit);
        list
    }

    /// One way to write the word, with every small word that can be glued to its front.
    fn read_form(&self, form: &[char], extra: f64, construct: bool, best: &mut Ordered<f64>) {
        for prefix in &self.rules.prefixes {
            let (glued, article) = (!prefix.arabic.is_empty(), prefix.arabic == AL);
            if !prefix.latin.is_empty()
                && (!form.starts_with(&prefix.latin) || form.len() < prefix.latin.len() + 2)
            {
                continue;
            }
            if extra > 0.0 && !article {
                continue;
            }
            for found in self.lookup(form, prefix.latin.len(), construct) {
                if glued && found.text.len() < 2
                    || found.text.starts_with(&AL) && prefix.arabic.ends_with(&AL)
                {
                    continue;
                }
                let mut score = found.weight * 0.62 - (found.cost + prefix.cost + extra) * 1.75;
                if glued && !article {
                    score -= 0.35;
                }
                best.put(
                    [prefix.arabic.as_slice(), &found.text].concat(),
                    score,
                    |old, new| new > old,
                );
            }
        }
    }

    /// Every word of the list that the Latin letters after `from` can spell.
    fn lookup(&self, word: &[char], from: usize, construct: bool) -> Vec<Match> {
        let part = &word[from..];
        let mut at: Vec<Ordered<Rows>> = Vec::new();
        at.resize_with(part.len() + 1, Ordered::default);
        at[0].put(
            Vec::new(),
            Rows {
                cost: 0.0,
                low: 0,
                high: self.weights.len(),
            },
            |_, _| true,
        );
        for i in 0..part.len() {
            if at[i].is_empty() {
                continue;
            }
            let steps = self.rules.steps(part, i, construct);
            // Too many to follow them all: the ninety best.
            for (before, rows) in at[i].best(90, |a, b| a.cost.total_cmp(&b.cost)) {
                for (length, readings) in &steps {
                    for reading in readings {
                        let next = [before.as_slice(), &reading.arabic].concat();
                        if next.is_empty() && i + length == part.len() {
                            continue;
                        }
                        let mut reached = Rows {
                            cost: rows.cost + reading.cost,
                            ..rows
                        };
                        if !reading.arabic.is_empty() {
                            reached.low = self.first(&next, rows.low, rows.high);
                            let mut after = next.clone();
                            if let Some(last) = after.last_mut() {
                                *last = char::from_u32(u32::from(*last) + 1).unwrap_or(char::MAX);
                            }
                            reached.high = self.first(&after, reached.low, rows.high);
                            if reached.low >= reached.high {
                                continue;
                            }
                        }
                        at[i + length].put(next, reached, |old, new| new.cost < old.cost);
                    }
                }
            }
        }

        let mut found = Vec::new();
        let nothing = [Affix {
            latin: Vec::new(),
            arabic: Vec::new(),
            cost: 0.0,
        }];
        for (i, words) in at.iter().enumerate().skip(1) {
            let whole = i == part.len();
            let endings: Vec<&Affix> = if whole {
                nothing.iter().collect()
            } else {
                self.rules
                    .suffixes
                    .iter()
                    .filter(|suffix| suffix.latin == part[i..])
                    .collect()
            };
            if endings.is_empty() {
                continue;
            }
            for (word, rows) in words.iter().filter(|(word, _)| !word.is_empty()) {
                let mut weight = self.weight(word);
                if let ([stem @ .., 'ت'], false, true) = (word.as_slice(), whole, weight == 0.0) {
                    weight = self.weight(&[stem, &['ة']].concat()) - 0.3; // maktabty = مكتبة + ي
                }
                if weight <= 0.0 || !whole && (word.len() < 2 || word.last() == Some(&'ة')) {
                    continue;
                }
                for ending in &endings {
                    let cost = rows.cost + ending.cost + if whole { 0.0 } else { 0.35 };
                    found.push(Match {
                        text: [word.as_slice(), &ending.arabic].concat(),
                        cost,
                        weight,
                    });
                }
            }
        }
        found
    }

    /// Letters only, for names and words the list does not have.
    pub fn spell(&self, word: &[char]) -> Vec<char> {
        let mut at: Vec<Ordered<f64>> = Vec::new();
        at.resize_with(word.len() + 1, Ordered::default);
        at[0].put(Vec::new(), 0.0, |_, _| true);
        for i in 0..word.len() {
            if at[i].is_empty() {
                continue;
            }
            let steps = self.rules.steps(word, i, false);
            for (before, so_far) in at[i].sorted(f64::total_cmp).into_iter().take(14) {
                for (length, readings) in &steps {
                    for reading in readings {
                        let (mut out, mut cost) = (before.clone(), so_far + reading.cost * 2.3);
                        for &letter in &reading.arabic {
                            cost -= self.follows.after(&out, letter) * 0.5;
                            out.push(letter);
                        }
                        if i + length == word.len() {
                            cost -= self.follows.after(&out, '$') * 0.5;
                            if out.is_empty() {
                                continue;
                            }
                        }
                        at[i + length].put(out, cost, |old, new| new < old);
                    }
                }
            }
        }
        at[word.len()]
            .sorted(f64::total_cmp)
            .into_iter()
            .next()
            .map_or_else(|| word.to_vec(), |(text, _)| text)
    }

    fn word(&self, row: usize) -> &[char] {
        &self.letters[self.starts[row]..self.starts[row + 1]]
    }

    /// The first row at or after `word`.
    fn first(&self, word: &[char], mut low: usize, mut high: usize) -> usize {
        while low < high {
            let middle = (low + high) / 2;
            if self.word(middle) < word {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// How common a word is, or 0 when the list does not have it.
    fn weight(&self, word: &[char]) -> f64 {
        let row = self.first(word, 0, self.weights.len());
        if row < self.weights.len() && self.word(row) == word {
            self.weights[row]
        } else {
            0.0
        }
    }
}

/// How usual one letter is after the two before it, counted in the word list.
#[derive(Default)]
struct Follows {
    pairs: HashMap<[char; 2], f64>,
    triples: HashMap<[char; 3], f64>,
}

impl Follows {
    fn learn(&mut self, word: &[char]) {
        let (mut a, mut b) = ('^', '^');
        for &c in word.iter().chain(&['$']) {
            *self.pairs.entry([a, b]).or_default() += 1.0;
            *self.triples.entry([a, b, c]).or_default() += 1.0;
            (a, b) = (b, c);
        }
    }

    fn after(&self, before: &[char], letter: char) -> f64 {
        let (a, b) = match before {
            [.., a, b] => (*a, *b),
            [b] => ('^', *b),
            [] => ('^', '^'),
        };
        let count = |found: Option<&f64>| found.copied().unwrap_or(0.0);
        ((count(self.triples.get(&[a, b, letter])) + 0.4) / (count(self.pairs.get(&[a, b])) + 16.0))
            .ln()
    }
}

/// A map that keeps the order things were added in, so that equal scores come out the same way every time.
struct Ordered<Value> {
    index: HashMap<Vec<char>, usize>,
    all: Vec<(Vec<char>, Value)>,
}

impl<Value> Default for Ordered<Value> {
    fn default() -> Self {
        Self {
            index: HashMap::new(),
            all: Vec::new(),
        }
    }
}

impl<Value: Copy> Ordered<Value> {
    fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    fn iter(&self) -> impl Iterator<Item = &(Vec<char>, Value)> {
        self.all.iter()
    }

    fn get(&self, text: &[char]) -> Option<&Value> {
        self.index.get(text).map(|&at| &self.all[at].1)
    }

    /// Adds a text, or changes its value when the new one is better.
    fn put(&mut self, text: Vec<char>, value: Value, better: impl Fn(&Value, &Value) -> bool) {
        if let Some(&at) = self.index.get(&text) {
            if better(&self.all[at].1, &value) {
                self.all[at].1 = value;
            }
            return;
        }
        self.index.insert(text.clone(), self.all.len());
        self.all.push((text, value));
    }

    fn sorted(&self, order: impl Fn(&Value, &Value) -> Ordering) -> Vec<(Vec<char>, Value)> {
        let mut all = self.all.clone();
        all.sort_by(|a, b| order(&a.1, &b.1));
        all
    }

    /// Everything in its own order, or only the best when there is too much.
    fn best(
        &self,
        most: usize,
        order: impl Fn(&Value, &Value) -> Ordering,
    ) -> Vec<(Vec<char>, Value)> {
        if self.all.len() <= most {
            return self.all.clone();
        }
        let mut all = self.sorted(order);
        all.truncate(most);
        all
    }
}
