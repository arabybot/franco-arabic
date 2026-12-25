//! The Latin letters as people type them.

pub(crate) fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// a to z, 0 to 9
pub(crate) fn is_latin(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit()
}

/// A letter or a digit that stands for a consonant.
pub(crate) fn is_consonant(c: char) -> bool {
    (c.is_ascii_lowercase() && !is_vowel(c)) || matches!(c, '2'..='9')
}

/// Lower case, and the letters of scholarly transcription as people type them in chat.
pub(crate) fn clean(text: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.iter().flat_map(|c| c.to_lowercase()) {
        let plain = match c {
            'ḥ' => '7',
            'ṣ' => '9',
            'ṭ' => '6',
            'é' | 'è' | 'ê' => 'e',
            'á' | 'à' | 'â' | 'ā' => 'a',
            'í' | 'î' | 'ī' => 'i',
            'ó' | 'ô' | 'ō' => 'o',
            'ú' | 'û' | 'ū' => 'u',
            'ç' => 's',
            '’' | '‘' | '`' | '´' => '\'',
            'ḍ' | 'ẓ' => {
                out.push(if c == 'ḍ' { '9' } else { '6' });
                '\''
            }
            _ => c,
        };
        out.push(plain);
    }
    out
}

/// "yaaaa" to "yaa", "habibbbb" to "habib".
pub(crate) fn squeeze(text: &[char]) -> Vec<char> {
    let (mut out, mut i) = (Vec::with_capacity(text.len()), 0);
    while i < text.len() {
        let c = text[i];
        let length = text[i..].iter().take_while(|&&next| next == c).count();
        let long = length > 2 && (c.is_ascii_lowercase() || matches!(c, '2'..='9'));
        let kept = match (long, is_vowel(c)) {
            (false, _) => length,
            (true, true) => 2,
            (true, false) => 1,
        };
        out.extend(std::iter::repeat(c).take(kept));
        i += length;
    }
    out
}

/// "eshshams", "ennas": the length of the doubled sound after the vowel, where the article took the sound of the next letter.
pub(crate) fn assimilated(text: &[char]) -> Option<usize> {
    match text {
        ['e' | 'i' | 'a', a @ ('s' | 't' | 'd'), 'h', b, 'h', ..] if a == b => Some(2),
        ['e' | 'i' | 'a', a, b, ..] if a == b && "sdtrzn6945".contains(*a) => Some(1),
        _ => None,
    }
}
