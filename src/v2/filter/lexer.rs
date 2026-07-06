//! Small lexer for SCIM filter syntax.

use crate::v2::ScimError;

/// Filter token.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) leading_space: bool,
    pub(crate) trailing_space: bool,
}

/// Filter token kind.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// Identifier/path/operator.
    Word(String),
    /// String literal.
    String(String),
    /// Numeric literal.
    Number(serde_json::Number),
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
    let mut leading_space = false;
    while let Some((_, ch)) = chars.peek().copied() {
        match ch {
            ch if ch.is_whitespace() => {
                chars.next();
                leading_space = true;
            }
            '(' => {
                chars.next();
                push_token(&mut tokens, TokenKind::LParen, leading_space, &mut chars);
                leading_space = false;
            }
            ')' => {
                chars.next();
                push_token(&mut tokens, TokenKind::RParen, leading_space, &mut chars);
                leading_space = false;
            }
            '[' => {
                chars.next();
                push_token(&mut tokens, TokenKind::LBracket, leading_space, &mut chars);
                leading_space = false;
            }
            ']' => {
                chars.next();
                push_token(&mut tokens, TokenKind::RBracket, leading_space, &mut chars);
                leading_space = false;
            }
            '.' => {
                chars.next();
                push_token(&mut tokens, TokenKind::Dot, leading_space, &mut chars);
                leading_space = false;
            }
            '"' => {
                let token = TokenKind::String(read_string(&mut chars)?);
                push_token(&mut tokens, token, leading_space, &mut chars);
                leading_space = false;
            }
            '-' | '0'..='9' => {
                let token = read_number_or_word(&mut chars)?;
                push_token(&mut tokens, token, leading_space, &mut chars);
                leading_space = false;
            }
            _ => {
                let token = read_word(&mut chars);
                push_token(&mut tokens, token, leading_space, &mut chars);
                leading_space = false;
            }
        }
    }
    Ok(tokens)
}

fn push_token<I>(
    tokens: &mut Vec<Token>,
    kind: TokenKind,
    leading_space: bool,
    chars: &mut std::iter::Peekable<I>,
) where
    I: Iterator<Item = (usize, char)>,
{
    let trailing_space = chars.peek().is_some_and(|(_, ch)| ch.is_whitespace());
    tokens.push(Token {
        kind,
        leading_space,
        trailing_space,
    });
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

fn read_number_or_word<I>(chars: &mut std::iter::Peekable<I>) -> Result<TokenKind, ScimError>
where
    I: Iterator<Item = (usize, char)>,
{
    let word = read_number_word_text(chars);
    if word
        .chars()
        .all(|ch| matches!(ch, '-' | '+' | '.' | 'e' | 'E' | '0'..='9'))
    {
        let number = serde_json::from_str::<serde_json::Number>(&word)
            .map_err(|_| ScimError::invalid_filter(format!("invalid number literal: {word}")))?;
        Ok(TokenKind::Number(number))
    } else {
        Ok(TokenKind::Word(word))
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

fn read_word<I>(chars: &mut std::iter::Peekable<I>) -> TokenKind
where
    I: Iterator<Item = (usize, char)>,
{
    TokenKind::Word(read_word_text(chars))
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
