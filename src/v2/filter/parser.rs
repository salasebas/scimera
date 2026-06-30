//! Recursive descent SCIM filter parser.

use crate::v2::{
    filter::{
        ast::ValFilter,
        lexer::{lex, Token, TokenKind},
    },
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
    if filter_depth(&filter) > limits.max_filter_depth {
        return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
    }
    Ok(filter)
}

pub(crate) fn parse_value_filter(input: &str, limits: ScimLimits) -> Result<Filter, ScimError> {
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
    let filter: Filter = parser.parse_val_or()?.into();
    if parser.peek().is_some() {
        return Err(ScimError::invalid_filter(
            "unexpected trailing filter tokens",
        ));
    }
    if filter_depth(&filter) > limits.max_filter_depth {
        return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
    }
    Ok(filter)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    depth: usize,
    limits: ScimLimits,
}

fn filter_depth(filter: &Filter) -> usize {
    match filter {
        Filter::Compare { .. } | Filter::Present { .. } => 1,
        Filter::And(left, right) | Filter::Or(left, right) => {
            1 + filter_depth(left).max(filter_depth(right))
        }
        Filter::Not(inner) => 1 + filter_depth(inner),
        Filter::ValuePath { filter, .. } => 1 + filter_depth(filter),
    }
}

impl Parser {
    fn parse_or(&mut self) -> Result<Filter, ScimError> {
        let mut left = self.parse_and()?;
        while self.consume_logical_operator("or")? {
            let right = self.parse_and()?;
            left = Filter::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Filter, ScimError> {
        let mut left = self.parse_not()?;
        while self.consume_logical_operator("and")? {
            let right = self.parse_not()?;
            left = Filter::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Filter, ScimError> {
        if self.consume_not_operator()? {
            self.depth += 1;
            if self.depth > self.limits.max_filter_depth {
                self.depth -= 1;
                return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
            }
            let result = (|| {
                if self.consume_token(&TokenKind::LParen) {
                    let inner = self.parse_or()?;
                    self.expect_token(TokenKind::RParen)?;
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
            self.depth -= 1;
            return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
        }

        let result = if self.consume_token(&TokenKind::LParen) {
            let inner = self.parse_or()?;
            self.expect_token(TokenKind::RParen)?;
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

        if self.consume_token(&TokenKind::LBracket) {
            let filter = self.parse_val_or()?;
            self.expect_token(TokenKind::RBracket)?;
            if self.peek_kind() == Some(&TokenKind::Dot) {
                return Err(ScimError::invalid_filter(
                    "value-path suffixes are only valid in PATCH paths",
                ));
            }
            return Ok(Filter::ValuePath {
                path,
                filter: Box::new(filter.into()),
                sub_attr: None,
            });
        }

        if self.consume_presence_operator()? {
            return Ok(Filter::Present { path });
        }

        let op = self.next_compare_operator()?;
        let value = self.parse_value()?;
        Ok(Filter::Compare { path, op, value })
    }

    fn parse_val_or(&mut self) -> Result<ValFilter, ScimError> {
        let mut left = self.parse_val_and()?;
        while self.consume_logical_operator("or")? {
            let right = self.parse_val_and()?;
            left = ValFilter::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_val_and(&mut self) -> Result<ValFilter, ScimError> {
        let mut left = self.parse_val_not()?;
        while self.consume_logical_operator("and")? {
            let right = self.parse_val_not()?;
            left = ValFilter::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_val_not(&mut self) -> Result<ValFilter, ScimError> {
        if self.consume_not_operator()? {
            self.depth += 1;
            if self.depth > self.limits.max_filter_depth {
                self.depth -= 1;
                return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
            }
            let result = (|| {
                if self.consume_token(&TokenKind::LParen) {
                    let inner = self.parse_val_or()?;
                    self.expect_token(TokenKind::RParen)?;
                    Ok(ValFilter::Not(Box::new(inner)))
                } else {
                    Err(ScimError::invalid_filter(
                        "not operator requires a parenthesized filter",
                    ))
                }
            })();
            self.depth -= 1;
            return result;
        }
        self.parse_val_primary()
    }

    fn parse_val_primary(&mut self) -> Result<ValFilter, ScimError> {
        self.depth += 1;
        if self.depth > self.limits.max_filter_depth {
            self.depth -= 1;
            return Err(ScimError::invalid_filter("filter exceeds maximum depth"));
        }

        let result = if self.consume_token(&TokenKind::LParen) {
            let inner = self.parse_val_or()?;
            self.expect_token(TokenKind::RParen)?;
            Ok(inner)
        } else {
            self.parse_val_path_expression()
        };
        self.depth -= 1;
        result
    }

    fn parse_val_path_expression(&mut self) -> Result<ValFilter, ScimError> {
        let path = ScimPath::parse(&self.parse_path_text()?)?;
        if self.consume_token(&TokenKind::LBracket) {
            return Err(ScimError::invalid_filter(
                "nested value-path filters are not valid inside value filters",
            ));
        }

        if self.consume_presence_operator()? {
            return Ok(ValFilter::Present { path });
        }

        let op = self.next_compare_operator()?;
        let value = self.parse_value()?;
        Ok(ValFilter::Compare { path, op, value })
    }

    fn parse_path_text(&mut self) -> Result<String, ScimError> {
        let mut text = self
            .next_word()
            .ok_or_else(|| ScimError::invalid_filter("expected attribute path"))?;
        loop {
            if !self.consume_token(&TokenKind::Dot) {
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
            Some(TokenKind::String(value)) => Ok(ScimValue::String(value)),
            Some(TokenKind::Number(value)) => Ok(ScimValue::Number(value)),
            Some(TokenKind::Word(value)) if value == "true" => Ok(ScimValue::Bool(true)),
            Some(TokenKind::Word(value)) if value == "false" => Ok(ScimValue::Bool(false)),
            Some(TokenKind::Word(value)) if value == "null" => Ok(ScimValue::Null),
            Some(other) => Err(ScimError::invalid_filter(format!(
                "expected literal value, found {other:?}"
            ))),
            None => Err(ScimError::invalid_filter("expected literal value")),
        }
    }

    fn consume_logical_operator(&mut self, expected: &str) -> Result<bool, ScimError> {
        let Some(token) = self.peek() else {
            return Ok(false);
        };
        match &token.kind {
            TokenKind::Word(value) if value.eq_ignore_ascii_case(expected) => {
                if !token.leading_space || !token.trailing_space {
                    return Err(ScimError::invalid_filter(format!(
                        "{expected} operator requires surrounding whitespace"
                    )));
                }
                self.index += 1;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn consume_not_operator(&mut self) -> Result<bool, ScimError> {
        let Some(token) = self.peek() else {
            return Ok(false);
        };
        match &token.kind {
            TokenKind::Word(value) if value.eq_ignore_ascii_case("not") => {
                if !token.trailing_space {
                    return Err(ScimError::invalid_filter(
                        "not operator requires whitespace before its parenthesized filter",
                    ));
                }
                self.index += 1;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn consume_presence_operator(&mut self) -> Result<bool, ScimError> {
        let Some(token) = self.peek() else {
            return Ok(false);
        };
        match &token.kind {
            TokenKind::Word(value) if value.eq_ignore_ascii_case("pr") => {
                if !token.leading_space {
                    return Err(ScimError::invalid_filter(
                        "presence operator requires leading whitespace",
                    ));
                }
                self.index += 1;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn next_compare_operator(&mut self) -> Result<CompareOp, ScimError> {
        let Some(token) = self.peek() else {
            return Err(ScimError::invalid_filter("missing filter operator"));
        };
        let TokenKind::Word(value) = &token.kind else {
            return Err(ScimError::invalid_filter("missing filter operator"));
        };
        let op = CompareOp::parse(value)
            .ok_or_else(|| ScimError::invalid_filter(format!("unsupported operator: {value}")))?;
        if !token.leading_space || !token.trailing_space {
            return Err(ScimError::invalid_filter(format!(
                "{op} operator requires surrounding whitespace"
            )));
        }
        self.index += 1;
        Ok(op)
    }

    fn next_word(&mut self) -> Option<String> {
        match self.next() {
            Some(TokenKind::Word(value)) => Some(value),
            _ => None,
        }
    }

    fn consume_token(&mut self, expected: &TokenKind) -> bool {
        if self.peek_kind() == Some(expected) {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn expect_token(&mut self, expected: TokenKind) -> Result<(), ScimError> {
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

    fn peek_kind(&self) -> Option<&TokenKind> {
        self.peek().map(|token| &token.kind)
    }

    fn next(&mut self) -> Option<TokenKind> {
        let token = self.tokens.get(self.index).map(|token| token.kind.clone());
        if token.is_some() {
            self.index += 1;
        }
        token
    }
}
