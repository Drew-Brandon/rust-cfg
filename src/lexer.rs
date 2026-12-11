use std::fmt;

use crate::syntax::{Symbol, Token};

/// Converts production's rhs into tokens.

/// Uppercase letters are nonterminals, lowercase letters are terminals, and
/// Arrows separate a production's left and right sides, '|' separates
/// alternatives, and newlines separate production rules.
pub fn lex(input: &str) -> Result<Vec<Token>, LexerError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().enumerate().peekable();

    //Loop through each character in the input string and convert it into a token.
    while let Some((index, ch)) = chars.next() {
        if ch == '-' && matches!(chars.peek(), Some((_, '>'))) {
            chars.next();
            tokens.push(Token::Arrow); 
            continue;
        }

        let token = if ch == '\n' {
            Token::NewLine
        } else if ch.is_whitespace() {
            continue;
        } else if ch == '|' {
            Token::Disjunction
        } else if ch == '_' {
            Token::Empty
        } else if ch.is_uppercase() {
            Token::Symbol(Symbol::Nonterminal(ch))
        } else if ch.is_lowercase() {
            Token::Symbol(Symbol::Terminal(ch))
        } else {
            return Err(LexerError {
                character: ch,
                position: index + 1,
            });
        };

        tokens.push(token);
    }

    Ok(tokens)
}

/// Describes a character that is not valid in expression.
#[derive(Debug, PartialEq, Eq)]
pub struct LexerError {
    character: char,
    position: usize,
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unexpected character {:?} at position {}.",
            self.character, self.position
        )
    }
}

impl std::error::Error for LexerError {}

//some test cases
#[cfg(test)]
mod tests {
    use super::lex;
    use crate::syntax::{Symbol, Token};

    #[test]
    fn tokenizes_multiple_production_rules() {
        let tokens = lex("S->abSba|A\nA->aAa|a").unwrap();

        assert!(matches!(
            tokens.as_slice(),
            [
                Token::Symbol(Symbol::Nonterminal('S')),
                Token::Arrow,
                Token::Symbol(Symbol::Terminal('a')),
                Token::Symbol(Symbol::Terminal('b')),
                Token::Symbol(Symbol::Nonterminal('S')),
                Token::Symbol(Symbol::Terminal('b')),
                Token::Symbol(Symbol::Terminal('a')),
                Token::Disjunction,
                Token::Symbol(Symbol::Nonterminal('A')),
                Token::NewLine,
                Token::Symbol(Symbol::Nonterminal('A')),
                Token::Arrow,
                Token::Symbol(Symbol::Terminal('a')),
                Token::Symbol(Symbol::Nonterminal('A')),
                Token::Symbol(Symbol::Terminal('a')),
                Token::Disjunction,
                Token::Symbol(Symbol::Terminal('a'))
            ]
        ));
    }

    #[test]
    fn tokenizes_symbols_and_disjunctions() {
        let tokens = lex("aSb | f").unwrap();

        assert!(matches!(
            tokens.as_slice(),
            [
                Token::Symbol(Symbol::Terminal('a')),
                Token::Symbol(Symbol::Nonterminal('S')),
                Token::Symbol(Symbol::Terminal('b')),
                Token::Disjunction,
                Token::Symbol(Symbol::Terminal('f'))
            ]
        ));
    }

    #[test]
    fn ignores_whitespace_other_than_newlines() {
        let tokens = lex(" a \t S b ").unwrap();

        assert!(matches!(
            tokens.as_slice(),
            [
                Token::Symbol(Symbol::Terminal('a')),
                Token::Symbol(Symbol::Nonterminal('S')),
                Token::Symbol(Symbol::Terminal('b'))
            ]
        ));
    }

    #[test]
    fn reports_invalid_characters_with_position() {
        let error = match lex("ab - c") {
            Err(error) => error,
            Ok(_) => panic!("expected invalid input to fail"),
        };

        assert_eq!(error.character, '-');
        assert_eq!(error.position, 4);
    }
}