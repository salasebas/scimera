//! JSON failure source without rejected values.

use std::fmt::{self, Display, Formatter};

use serde_json::error::Category;

/// A JSON failure without its message, which can quote the rejected value.
///
/// Custom `Deserialize` and `Serialize` implementations can put any text in a
/// `serde_json` message, so neither this type nor its source chain exposes the
/// original error. The position is kept only for [`Category::Syntax`] and
/// [`Category::Eof`]: for [`Category::Data`], `serde_json` can read the line
/// and column from the message text, which can hold rejected input.
///
/// ```
/// use scimera::v2::error::RedactedJsonError;
/// use serde_json::error::Category;
///
/// let result = serde_json::from_str::<bool>("secret").map_err(RedactedJsonError::from);
///
/// assert!(matches!(
///     result,
///     Err(error) if error.category() == Category::Syntax
///         && error.to_string() == "invalid JSON syntax at line 1 column 1"
/// ));
/// ```
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct RedactedJsonError {
    category: Category,
    position: Option<Position>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Position {
    line: usize,
    column: usize,
}

impl RedactedJsonError {
    /// Returns the kind of JSON failure.
    #[must_use]
    pub const fn category(&self) -> Category {
        self.category
    }

    /// Returns the one-based input line of a syntax or end-of-input failure.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        self.position.map(|position| position.line)
    }

    /// Returns the input column of a syntax or end-of-input failure.
    ///
    /// Column 0 means that the failure is at the start of the line.
    #[must_use]
    pub fn column(&self) -> Option<usize> {
        self.position.map(|position| position.column)
    }
}

impl From<serde_json::Error> for RedactedJsonError {
    fn from(error: serde_json::Error) -> Self {
        let category = error.classify();
        let position = match category {
            Category::Syntax | Category::Eof if error.line() > 0 => Some(Position {
                line: error.line(),
                column: error.column(),
            }),
            Category::Syntax | Category::Eof | Category::Data | Category::Io => None,
        };
        Self { category, position }
    }
}

impl Display for RedactedJsonError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self.category {
            Category::Io => "JSON I/O failure",
            Category::Syntax => "invalid JSON syntax",
            Category::Data => "invalid JSON data",
            Category::Eof => "unexpected end of JSON input",
        })?;
        if let Some(Position { line, column }) = self.position {
            write!(formatter, " at line {line} column {column}")?;
        }
        Ok(())
    }
}

impl std::error::Error for RedactedJsonError {}
