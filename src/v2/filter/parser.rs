//! Recursive descent SCIM filter parser.

use crate::v2::{
    error::{FilterError, PathBoundary},
    filter::lexer::{lex, Token, TokenKind},
    CompareOp, Filter, LogicalOperands, ScimError, ScimLimits, ScimPath, ScimValue,
};

/// Parses a SCIM filter with the provided limits.
pub fn parse(input: &str, limits: ScimLimits) -> Result<Filter, ScimError> {
    if input.len() > limits.max_filter_length {
        return Err(FilterError::LengthLimit {
            actual: input.len(),
            maximum: limits.max_filter_length,
        }
        .into());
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
        return Err(grammar(parser.index, "end of filter"));
    }
    Ok(filter)
}

pub(crate) fn parse_value_filter(input: &str, limits: ScimLimits) -> Result<Filter, ScimError> {
    if input.len() > limits.max_filter_length {
        return Err(FilterError::LengthLimit {
            actual: input.len(),
            maximum: limits.max_filter_length,
        }
        .into());
    }
    let tokens = lex(input)?;
    let mut parser = Parser {
        tokens,
        index: 0,
        depth: 0,
        limits,
    };
    let filter = parser.parse_val_or()?;
    if parser.peek().is_some() {
        return Err(grammar(parser.index, "end of value filter"));
    }
    Ok(filter)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    depth: usize,
    limits: ScimLimits,
}

fn grammar(position: usize, expected: &'static str) -> ScimError {
    FilterError::Grammar { position, expected }.into()
}

impl Parser {
    fn parse_chain(
        &mut self,
        operator: &str,
        parse_operand: fn(&mut Self) -> Result<Filter, ScimError>,
        build: fn(LogicalOperands<Filter>) -> Filter,
    ) -> Result<Filter, ScimError> {
        let first = parse_operand(self)?;
        if !self.consume_logical_operator(operator)? {
            return Ok(first);
        }
        let second = parse_operand(self)?;
        let mut rest = Vec::new();
        while self.consume_logical_operator(operator)? {
            rest.push(parse_operand(self)?);
        }
        Ok(build(LogicalOperands::new(first, second, rest)))
    }

    fn parse_or(&mut self) -> Result<Filter, ScimError> {
        self.parse_chain("or", Self::parse_and, Filter::Or)
    }

    fn parse_and(&mut self) -> Result<Filter, ScimError> {
        self.parse_chain("and", Self::parse_not, Filter::And)
    }

    fn parse_not(&mut self) -> Result<Filter, ScimError> {
        if self.consume_not_operator()? {
            self.depth += 1;
            if self.depth > self.limits.max_filter_depth {
                let actual = self.depth;
                self.depth -= 1;
                return Err(FilterError::DepthLimit {
                    actual,
                    maximum: self.limits.max_filter_depth,
                }
                .into());
            }
            let result = (|| {
                if self.consume_token(&TokenKind::LParen) {
                    let inner = self.parse_or()?;
                    self.expect_token(TokenKind::RParen)?;
                    Ok(Filter::Not(Box::new(inner)))
                } else {
                    Err(grammar(self.index, "parenthesized filter after not"))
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
            let actual = self.depth;
            self.depth -= 1;
            return Err(FilterError::DepthLimit {
                actual,
                maximum: self.limits.max_filter_depth,
            }
            .into());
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
        let path = ScimPath::parse_at_boundary(&base, PathBoundary::Filter)
            .map_err(|source| ScimError::from(FilterError::Path { source }))?;

        if self.consume_token(&TokenKind::LBracket) {
            let filter = self.parse_val_or()?;
            self.expect_token(TokenKind::RBracket)?;
            if self.peek_kind() == Some(&TokenKind::Dot) {
                return Err(grammar(self.index, "filter without value-path suffix"));
            }
            return Ok(Filter::ValuePath {
                path,
                filter: Box::new(filter),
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

    fn parse_val_or(&mut self) -> Result<Filter, ScimError> {
        self.parse_chain("or", Self::parse_val_and, Filter::Or)
    }

    fn parse_val_and(&mut self) -> Result<Filter, ScimError> {
        self.parse_chain("and", Self::parse_val_not, Filter::And)
    }

    fn parse_val_not(&mut self) -> Result<Filter, ScimError> {
        if self.consume_not_operator()? {
            self.depth += 1;
            if self.depth > self.limits.max_filter_depth {
                let actual = self.depth;
                self.depth -= 1;
                return Err(FilterError::DepthLimit {
                    actual,
                    maximum: self.limits.max_filter_depth,
                }
                .into());
            }
            let result = (|| {
                if self.consume_token(&TokenKind::LParen) {
                    let inner = self.parse_val_or()?;
                    self.expect_token(TokenKind::RParen)?;
                    Ok(Filter::Not(Box::new(inner)))
                } else {
                    Err(grammar(self.index, "parenthesized value filter after not"))
                }
            })();
            self.depth -= 1;
            return result;
        }
        self.parse_val_primary()
    }

    fn parse_val_primary(&mut self) -> Result<Filter, ScimError> {
        self.depth += 1;
        if self.depth > self.limits.max_filter_depth {
            let actual = self.depth;
            self.depth -= 1;
            return Err(FilterError::DepthLimit {
                actual,
                maximum: self.limits.max_filter_depth,
            }
            .into());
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

    fn parse_val_path_expression(&mut self) -> Result<Filter, ScimError> {
        let path = ScimPath::parse_at_boundary(&self.parse_path_text()?, PathBoundary::Filter)
            .map_err(|source| ScimError::from(FilterError::Path { source }))?;
        if self.consume_token(&TokenKind::LBracket) {
            return Err(grammar(self.index, "non-nested value filter"));
        }

        if self.consume_presence_operator()? {
            return Ok(Filter::Present { path });
        }

        let op = self.next_compare_operator()?;
        let value = self.parse_value()?;
        Ok(Filter::Compare { path, op, value })
    }

    fn parse_path_text(&mut self) -> Result<String, ScimError> {
        let mut text = self
            .next_word()
            .ok_or_else(|| grammar(self.index, "attribute path"))?;
        loop {
            if !self.consume_token(&TokenKind::Dot) {
                break;
            }
            let next = self
                .next_word()
                .ok_or_else(|| grammar(self.index, "path segment after dot"))?;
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
            Some(_) | None => Err(grammar(self.index.saturating_sub(1), "literal value")),
        }
    }

    fn consume_logical_operator(&mut self, expected: &str) -> Result<bool, ScimError> {
        let Some(token) = self.peek() else {
            return Ok(false);
        };
        match &token.kind {
            TokenKind::Word(value) if value.eq_ignore_ascii_case(expected) => {
                if !token.leading_space || !token.trailing_space {
                    return Err(grammar(self.index, "logical operator whitespace"));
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
                    return Err(grammar(self.index, "whitespace after not"));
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
                    return Err(grammar(self.index, "whitespace before pr"));
                }
                self.index += 1;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn next_compare_operator(&mut self) -> Result<CompareOp, ScimError> {
        let Some(token) = self.peek() else {
            return Err(grammar(self.index, "filter operator"));
        };
        let TokenKind::Word(value) = &token.kind else {
            return Err(grammar(self.index, "filter operator"));
        };
        let op = CompareOp::parse(value).ok_or_else(|| {
            ScimError::from(FilterError::UnsupportedOperator {
                position: self.index,
            })
        })?;
        if !token.leading_space || !token.trailing_space {
            return Err(grammar(self.index, "comparison operator whitespace"));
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
            Err(grammar(self.index, token_name(&expected)))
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

const fn token_name(token: &TokenKind) -> &'static str {
    match token {
        TokenKind::Word(_) => "word",
        TokenKind::String(_) => "string",
        TokenKind::Number(_) => "number",
        TokenKind::LParen => "left parenthesis",
        TokenKind::RParen => "right parenthesis",
        TokenKind::LBracket => "left bracket",
        TokenKind::RBracket => "right bracket",
        TokenKind::Dot => "dot",
    }
}
