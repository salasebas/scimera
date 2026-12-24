//! JSON failure source without rejected values.

use std::fmt::{self, Display, Formatter};

use serde_json::error::Category;

/// A JSON failure that keeps its category and position but not its message.
///
/// `serde_json` messages can quote the rejected value, and custom
/// `Deserialize` and `Serialize` implementations can put any text in them, so
/// neither this type nor its source chain exposes the original error.
///
/// ```
/// use scimera::v2::error::RedactedJsonError;
/// use serde_json::error::Category;
///
/// let result = serde_json::from_str::<bool>(r#""secret""#).map_err(RedactedJsonError::from);
///
/// assert!(matches!(
///     result,
///     Err(error) if error.category() == Category::Data
///         && error.to_string() == "invalid JSON data at line 1 column 8"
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

    /// Returns the one-based input line, when the failure came from JSON text.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        self.position.map(|position| position.line)
    }

    /// Returns the input column, when the failure came from JSON text.
    ///
    /// Column 0 means that the failure is at the start of the line.
    #[must_use]
    pub fn column(&self) -> Option<usize> {
        self.position.map(|position| position.column)
    }
}

impl From<serde_json::Error> for RedactedJsonError {
    fn from(error: serde_json::Error) -> Self {
        Self {
            category: error.classify(),
            position: (error.line() > 0).then(|| Position {
                line: error.line(),
                column: error.column(),
            }),
        }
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
