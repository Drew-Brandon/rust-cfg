mod lexer;
mod parser;
mod syntax;

use std::io::{self, BufRead};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the system that allows users to enter in and test context free languages.
fn run() -> Result<(), String> {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let mut input = String::new();

    eprintln!("Enter one production rule per line (e.g. S->aSb|ab). Submit with an empty line. You can also use \'_\' to represent empty strings.");

    for line in lines.by_ref() {
        let line = line.unwrap();

        if line.trim().is_empty() {
            break;
        }

        input.push_str(&line);
        input.push('\n');
    }

    let input = input.trim();

    let tokens = lexer::lex(input).map_err(|error| format!("Lexer error: {error}"))?;
    let grammar = parser::parse(&tokens).map_err(|error| format!("Parser error: {error}"))?;

    eprintln!("Enter the string to check.");

    for line in lines {

        let candidate = line.unwrap();

        if grammar.matches(&candidate) {
        println!("{candidate:?} belongs to the language.");
        } else {
        println!("{candidate:?} does not belong to the language.");
        }
    }

    Ok(())
}
