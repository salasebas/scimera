//! Placeholders for values that diagnostics must not print.

use std::fmt::{self, Debug, Formatter};

use serde_json::Value;

pub(crate) struct Redacted;

impl Debug for Redacted {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("[REDACTED]")
    }
}

pub(crate) struct RedactedMap<'a, M>(pub(crate) &'a M);

impl<'a, M> Debug for RedactedMap<'a, M>
where
    &'a M: IntoIterator<Item = (&'a String, &'a Value)>,
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_map()
            .entries(self.0.into_iter().map(|(key, _)| (key, Redacted)))
            .finish()
    }
}
