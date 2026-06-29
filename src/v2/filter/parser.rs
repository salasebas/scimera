//! Recursive descent SCIM filter parser.

use crate::v2::{
    filter::lexer::{lex, Token},
    CompareOp, Filter, ScimError, ScimLimits, ScimPath, ScimValue,
};

/// Parses a SCIM filter with the provided limits.
pub fn parse(input: &str, limits: ScimLimits) -> Result<Filter, ScimError> {
    if input.len() > limits.max_filter_length {
        return Err(ScimError::invalid_filter("filter exceeds maximum length"));
    }
    let tokens = lex(input)?;
    let mut parser = Parser {
        tokens,
        index: 0,
        depth: 0,
        limits,
    };
    let filter = parser.parse_or()?;
    if parser.peek().is_some() {
        return Err(ScimError::invalid_filter(
            "unexpected trailing filter tokens",
        ));
    }
    Ok(filter)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    depth: usize,
    limits: ScimLimits,
}

impl Parser {
    fn parse_or(&mut self) -> Result<Filter, ScimError> {
        let mut left = self.parse_and()?;
        while self.consume_word("or") {
            let right = self.parse_and()?;
            left = Filter::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Filter, ScimError> {
        let mut left = self.parse_not()?;
        while self.consume_word("and") {
            let right = self.parse_not()?;
            left = Filter::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Filter, ScimError> {
        if self.consume_word("not") {
            self.depth += 1;
            if self.depth > self.limits.max_filter_depth {
                self.depth -= 1;
                return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
            }
            let result = (|| {
                if self.consume_token(&Token::LParen) {
                    let inner = self.parse_or()?;
                    self.expect_token(Token::RParen)?;
                    Ok(Filter::Not(Box::new(inner)))
                } else {
                    Err(ScimError::invalid_filter(
                        "not operator requires a parenthesized filter",
                    ))
                }
            })();
            self.depth -= 1;
            return result;
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Filter, ScimError> {
        self.depth += 1;
        if self.depth > self.limits.max_filter_depth {
            return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
        }

        let result = if self.consume_token(&Token::LParen) {
            let inner = self.parse_or()?;
            self.expect_token(Token::RParen)?;
            Ok(inner)
        } else {
            self.parse_path_expression()
        };
        self.depth -= 1;
        result
    }

    fn parse_path_expression(&mut self) -> Result<Filter, ScimError> {
        let base = self.parse_path_text()?;
        let path = ScimPath::parse(&base)?;

        if self.consume_token(&Token::LBracket) {
            let filter = self.parse_or()?;
            self.expect_token(Token::RBracket)?;
            let sub_attr = if self.consume_token(&Token::Dot) {
                Some(ScimPath::parse_sub_attribute(&self.parse_path_text()?)?)
            } else {
                None
            };
            if let Some(sub_attr) = &sub_attr {
                if self.consume_word("pr") {
                    return Ok(Filter::ValuePath {
                        path,
                        filter: Box::new(Filter::And(
                            Box::new(filter),
                            Box::new(Filter::Present {
                                path: ScimPath::parse(sub_attr)?,
                            }),
                        )),
                        sub_attr: None,
                    });
                }
                if let Some(Token::Word(word)) = self.peek().cloned() {
                    if let Some(op) = CompareOp::parse(&word) {
                        self.index += 1;
                        let value = self.parse_value()?;
                        return Ok(Filter::ValuePath {
                            path,
                            filter: Box::new(Filter::And(
                                Box::new(filter),
                                Box::new(Filter::Compare {
                                    path: ScimPath::parse(sub_attr)?,
                                    op,
                                    value,
                                }),
                            )),
                            sub_attr: None,
                        });
                    }
                }
            }
            return Ok(Filter::ValuePath {
                path,
                filter: Box::new(filter),
                sub_attr,
            });
        }

        if self.consume_word("pr") {
            return Ok(Filter::Present { path });
        }

        let op = match self.next_word() {
            Some(word) => CompareOp::parse(&word).ok_or_else(|| {
                ScimError::invalid_filter(format!("unsupported operator: {word}"))
            })?,
            None => return Err(ScimError::invalid_filter("missing filter operator")),
        };
        let value = self.parse_value()?;
        Ok(Filter::Compare { path, op, value })
    }

    fn parse_path_text(&mut self) -> Result<String, ScimError> {
        let mut text = self
            .next_word()
            .ok_or_else(|| ScimError::invalid_filter("expected attribute path"))?;
        loop {
            if !self.consume_token(&Token::Dot) {
                break;
            }
            let next = self
                .next_word()
                .ok_or_else(|| ScimError::invalid_filter("expected path segment after dot"))?;
            text.push('.');
            text.push_str(&next);
        }
        Ok(text)
    }

    fn parse_value(&mut self) -> Result<ScimValue, ScimError> {
        match self.next() {
            Some(Token::String(value)) => Ok(ScimValue::String(value)),
            Some(Token::Number(value)) => Ok(ScimValue::Number(value)),
            Some(Token::Word(value)) if value.eq_ignore_ascii_case("true") => {
                Ok(ScimValue::Bool(true))
            }
            Some(Token::Word(value)) if value.eq_ignore_ascii_case("false") => {
                Ok(ScimValue::Bool(false))
            }
            Some(Token::Word(value)) if value.eq_ignore_ascii_case("null") => Ok(ScimValue::Null),
            Some(other) => Err(ScimError::invalid_filter(format!(
                "expected literal value, found {other:?}"
            ))),
            None => Err(ScimError::invalid_filter("expected literal value")),
        }
    }

    fn consume_word(&mut self, expected: &str) -> bool {
        match self.peek() {
            Some(Token::Word(value)) if value.eq_ignore_ascii_case(expected) => {
                self.index += 1;
                true
            }
            _ => false,
        }
    }

    fn next_word(&mut self) -> Option<String> {
        match self.next() {
            Some(Token::Word(value)) => Some(value),
            _ => None,
        }
    }

    fn consume_token(&mut self, expected: &Token) -> bool {
        if self.peek() == Some(expected) {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn expect_token(&mut self, expected: Token) -> Result<(), ScimError> {
        if self.consume_token(&expected) {
            Ok(())
        } else {
            Err(ScimError::invalid_filter(format!(
                "expected token {expected:?}"
            )))
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.index)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.index).cloned();
        if token.is_some() {
            self.index += 1;
        }
        token
    }
}
