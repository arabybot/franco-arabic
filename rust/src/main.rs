//! `franco-arabic "ana 3ayez a3raf el se3r"`, or `franco-arabic < chat.txt`

use std::io::{Read, Write};
use std::process::ExitCode;

const HELP: &str = "franco-arabic [--options] \"text in Franco Arabic\"
franco-arabic [--options] < file.txt
--options shows the other spellings of every word";

fn main() -> ExitCode {
    let mut options = false;
    let mut words = Vec::new();
    for arg in std::env::args_os().skip(1) {
        let arg = arg.to_string_lossy().into_owned();
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("franco-arabic {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--options" => options = true,
            _ => words.push(arg),
        }
    }
    let mut text = words.join(" ");
    if text.is_empty() {
        let mut bytes = Vec::new();
        if let Err(error) = std::io::stdin().lock().read_to_end(&mut bytes) {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
        text = String::from_utf8_lossy(&bytes).into_owned();
    }

    let mut out = if options {
        list(&text)
    } else {
        franco_arabic::convert(&text)
    };
    if !out.ends_with('\n') {
        out.push('\n');
    }
    let mut stdout = std::io::stdout().lock();
    // `| head` closes the pipe early, and that is not a failure.
    match stdout
        .write_all(out.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

/// One line for every word: what was typed, and the spellings that fit.
fn list(text: &str) -> String {
    let mut out = String::new();
    for piece in franco_arabic::parse(text)
        .iter()
        .filter(|piece| !piece.options.is_empty())
    {
        let spelling = |word: &franco_arabic::Spelling| {
            format!("{}{}", word.text, if word.known { "" } else { " (guess)" })
        };
        let spellings: Vec<String> = piece.options.iter().map(spelling).collect();
        out += &format!("{}\t{}\n", piece.source, spellings.join(" | "));
    }
    out
}
