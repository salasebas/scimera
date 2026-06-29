//! Small lexer for SCIM filter syntax.

use crate::v2::ScimError;

/// Filter token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// Identifier/path/operator.
    Word(String),
    /// String literal.
    String(String),
    /// Numeric literal.
    Number(f64),
    /// Left parenthesis.
    LParen,
    /// Right parenthesis.
    RParen,
    /// Left bracket.
    LBracket,
    /// Right bracket.
    RBracket,
    /// Dot after a value-path bracket.
    Dot,
}

/// Lexes a filter string.
pub fn lex(input: &str) -> Result<Vec<Token>, ScimError> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();
    while let Some((_, ch)) = chars.peek().copied() {
        match ch {
            ' ' | '\t' | '\r' | '\n' => {
                chars.next();
            }
            '(' => {
                chars.next();
                tokens.push(Token::LParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RParen);
            }
            '[' => {
                chars.next();
                tokens.push(Token::LBracket);
            }
            ']' => {
                chars.next();
                tokens.push(Token::RBracket);
            }
            '.' => {
                chars.next();
                tokens.push(Token::Dot);
            }
            '"' => tokens.push(Token::String(read_string(&mut chars)?)),
            '-' | '0'..='9' => tokens.push(read_number_or_word(&mut chars)?),
            _ => tokens.push(read_word(&mut chars)),
        }
    }
    Ok(tokens)
}

fn read_string<I>(chars: &mut std::iter::Peekable<I>) -> Result<String, ScimError>
where
    I: Iterator<Item = (usize, char)>,
{
    let mut raw = String::from("\"");
    chars.next();
    let mut escaped = false;
    for (_, ch) in chars.by_ref() {
        raw.push(ch);
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return serde_json::from_str::<String>(&raw).map_err(|error| {
                ScimError::invalid_filter(format!("invalid string literal: {error}"))
            });
        }
    }
    Err(ScimError::invalid_filter("unterminated string literal"))
}

fn read_number_or_word<I>(chars: &mut std::iter::Peekable<I>) -> Result<Token, ScimError>
where
    I: Iterator<Item = (usize, char)>,
{
    let word = read_number_word_text(chars);
    if word
        .chars()
        .all(|ch| matches!(ch, '-' | '+' | '.' | 'e' | 'E' | '0'..='9'))
    {
        let number = word
            .parse::<f64>()
            .map_err(|_| ScimError::invalid_filter(format!("invalid number literal: {word}")))?;
        Ok(Token::Number(number))
    } else {
        Ok(Token::Word(word))
    }
}

fn read_number_word_text<I>(chars: &mut std::iter::Peekable<I>) -> String
where
    I: Iterator<Item = (usize, char)>,
{
    let mut value = String::new();
    while let Some((_, ch)) = chars.peek().copied() {
        if ch.is_whitespace() || matches!(ch, '(' | ')' | '[' | ']' | '"') {
            break;
        }
        value.push(ch);
        chars.next();
    }
    value
}

fn read_word<I>(chars: &mut std::iter::Peekable<I>) -> Token
where
    I: Iterator<Item = (usize, char)>,
{
    Token::Word(read_word_text(chars))
}

fn read_word_text<I>(chars: &mut std::iter::Peekable<I>) -> String
where
    I: Iterator<Item = (usize, char)>,
{
    let mut value = String::new();
    while let Some((_, ch)) = chars.peek().copied() {
        if ch.is_whitespace() || matches!(ch, '(' | ')' | '[' | ']' | '"') {
            break;
        }
        if ch == '.' {
            break;
        }
        value.push(ch);
        chars.next();
    }
    value
}
