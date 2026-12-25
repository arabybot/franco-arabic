//! cases.json holds what franco.js answers. Both engines have to agree to the letter, second choices and scores included.

use franco_arabic::{convert, parse, shared, FrancoArabic};

fn cases() -> Vec<serde_json::Value> {
    serde_json::from_str(include_str!("cases.json")).unwrap()
}

#[test]
fn same_as_javascript() {
    let cases = cases();
    assert!(cases.len() > 300);
    let (mut wrong, mut compared) = (Vec::new(), 0);
    for case in &cases {
        let from = case["in"].as_str().unwrap();
        let (mine, right) = (convert(from), case["out"].as_str().unwrap());
        if mine != right {
            wrong.push(format!("{from}\n  mine {mine}\n  JS   {right}"));
        }
        let Some(words) = case["options"].as_array() else {
            continue;
        };
        let pieces = parse(from);
        let mine: Vec<_> = pieces
            .iter()
            .filter(|piece| !piece.options.is_empty())
            .collect();
        assert_eq!(mine.len(), words.len(), "{from}");
        for (piece, right) in mine.iter().zip(words) {
            let right = right.as_array().unwrap();
            let same = piece.options.len() == right.len()
                && piece.options.iter().zip(right).all(|(a, b)| {
                    a.text == b[0].as_str().unwrap()
                        && a.known == (b[1] == 1)
                        && (a.score - b[2].as_f64().unwrap()).abs() < 0.00001
                });
            if !same {
                wrong.push(format!(
                    "{from}: {}\n  mine {:?}\n  JS   {right:?}",
                    piece.source, piece.options
                ));
            }
            compared += right.len();
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(20)].join("\n")
    );
    assert!(compared > 500);
}

#[test]
fn nothing_is_lost() {
    for case in cases() {
        let from = case["in"].as_str().unwrap();
        assert_eq!(
            parse(from)
                .iter()
                .map(|piece| piece.source.as_str())
                .collect::<String>(),
            from
        );
    }
}

#[test]
fn own_word_list() {
    assert_eq!(
        FrancoArabic::with_word_list("قمرz\nكمرa").convert("2amar"),
        "قمر"
    );
    assert!(!FrancoArabic::with_word_list("").spellings("ba7r", 5)[0].known);
}

#[test]
fn limits() {
    assert!(shared().spellings("matar", 0).is_empty());
    assert_eq!(shared().spellings("matar", 1).len(), 1);
    assert_eq!(shared().spellings("", 5).len(), 1);
    assert_eq!(convert(""), "");
}

#[test]
fn many_threads() {
    let work = || (0..20).for_each(|_| assert_eq!(convert("sba7 el 5er"), "صباح الخير"));
    let threads: Vec<_> = (0..8).map(|_| std::thread::spawn(work)).collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

/// Cut in every way and joined with odd signs, no text may make it panic.
#[test]
fn any_input() {
    for case in cases().iter().step_by(23) {
        let signs: Vec<char> = case["in"].as_str().unwrap().chars().collect();
        for cut in (0..signs.len()).step_by(3) {
            let text: String = signs[cut..]
                .iter()
                .chain(&['-', '\'', '@', '7', '\''])
                .chain(&signs[..cut])
                .collect();
            convert(&text);
        }
    }
    let odd = [
        "-",
        "'",
        "''",
        "$",
        "$$$$",
        "\0",
        "😀",
        "el -",
        "el '",
        "w el",
        "w el ",
        "w el -",
        "l '",
        "b el $",
        "el İ",
        "\u{212A}",
        "ḍḍḍḍ ẓ",
        "www.",
        "http://",
        "a@b.",
        "-@a.b",
        "@",
        "٣ayez",
    ];
    for text in odd {
        convert(text);
    }
    convert(&"a".repeat(3000));
    convert(&"sh7al ".repeat(200));
}
