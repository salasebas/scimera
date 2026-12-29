//! Value comparison that filters and sorting share.

use std::cmp::Ordering;

use serde_json::{Number, Value};
use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime};

use crate::v2::schema::{AttributeType, SchemaAttribute};

/// Tests whether a value leaves its attribute unassigned (RFC 7643 §2.5).
pub(crate) fn is_unassigned(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Array(values) => values.iter().all(Value::is_null),
        _ => false,
    }
}

/// Returns the value that an item of a list has when it omits the member at `path`.
///
/// RFC 7643 §2.4 assumes an unspecified `primary` to be false. A schema can
/// define `primary` with another type, and then it has no default.
pub(crate) fn omitted_member(
    attribute: Option<&SchemaAttribute>,
    path: &[String],
) -> &'static Value {
    let is_primary = path
        .last()
        .is_some_and(|name| name.eq_ignore_ascii_case("primary"))
        && attribute.is_none_or(|attribute| {
            attribute.attribute_type == AttributeType::Boolean && !attribute.multi_valued
        });
    if is_primary {
        &Value::Bool(false)
    } else {
        &Value::Null
    }
}

/// Tests whether strings at the JSON path `components` compare with case.
///
/// Without a schema, the standard attributes keep their standard rule.
pub(crate) fn is_case_exact(attribute: Option<&SchemaAttribute>, components: &[String]) -> bool {
    match attribute {
        Some(attribute) => {
            attribute.case_exact
                || matches!(
                    attribute.attribute_type,
                    AttributeType::Binary | AttributeType::Reference
                )
        }
        None => is_standard_case_exact(components),
    }
}

fn is_standard_case_exact(components: &[String]) -> bool {
    let components = components
        .iter()
        .map(|component| component.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let names = components.iter().map(String::as_str).collect::<Vec<_>>();
    matches!(
        names.as_slice(),
        ["schemas" | "id" | "externalid" | "password" | "profileurl"]
            | ["meta", ..]
            | [
                "groups" | "members" | "photos" | "x509certificates",
                "value"
            ]
            | [_, "manager", "value"]
    )
}

/// Orders two JSON numbers by their exact value.
///
/// Returns `None` for a number outside the range of `f64`, which only the
/// `arbitrary_precision` feature of `serde_json` keeps.
pub(crate) fn compare_numbers(left: &Number, right: &Number) -> Option<Ordering> {
    match (integer(left), integer(right)) {
        (Some(left), Some(right)) => Some(left.cmp(&right)),
        (Some(left), None) => compare_integer_to_float(left, right.as_f64()?),
        (None, Some(right)) => {
            compare_integer_to_float(right, left.as_f64()?).map(Ordering::reverse)
        }
        (None, None) => left.as_f64()?.partial_cmp(&right.as_f64()?),
    }
}

fn integer(number: &Number) -> Option<i128> {
    number
        .as_i64()
        .map(i128::from)
        .or_else(|| number.as_u64().map(i128::from))
}

fn compare_integer_to_float(integer: i128, float: f64) -> Option<Ordering> {
    let whole = float.trunc();
    match integer.cmp(&(whole as i128)) {
        Ordering::Equal => whole.partial_cmp(&float),
        ordering => Some(ordering),
    }
}

/// An `xsd:dateTime` value, which can omit its time zone (RFC 7643 §2.3.5).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DateTime {
    timeline: Timeline,
    zoned: bool,
}

/// Nanoseconds since the Unix epoch, reading a missing time zone as UTC, then
/// the digits of the fraction of a second without trailing zeros.
type Timeline = (i128, String);

impl DateTime {
    pub(crate) fn parse(text: &str) -> Result<Self, time::error::Parse> {
        let (text, fraction) = split_fraction(text);
        let (text, days) = match text.split_once("T24:00:00") {
            Some((date, zone)) if fraction.is_empty() => (format!("{date}T00:00:00{zone}"), 1),
            _ => (text, 0),
        };
        let (value, zoned) = match OffsetDateTime::parse(&text, &Rfc3339) {
            Ok(value) => (value, true),
            Err(error) => match OffsetDateTime::parse(&format!("{text}Z"), &Rfc3339) {
                Ok(value) => (value, false),
                Err(_) => return Err(error),
            },
        };
        let nanoseconds = value.unix_timestamp_nanos() + Duration::days(days).whole_nanoseconds();
        Ok(Self {
            timeline: (nanoseconds, fraction),
            zoned,
        })
    }

    /// Position in the total order that sorting needs.
    ///
    /// It never contradicts [`PartialOrd`], which filters use.
    pub(crate) const fn timeline(&self) -> &Timeline {
        &self.timeline
    }
}

fn split_fraction(text: &str) -> (String, String) {
    const SECONDS_END: usize = "2025-01-01T00:00:00".len();
    if let Some((seconds, rest)) = text.split_once('.') {
        let zone = rest.trim_start_matches(|digit: char| digit.is_ascii_digit());
        let fraction = &rest[..rest.len() - zone.len()];
        if seconds.len() == SECONDS_END && !fraction.is_empty() && !zone.contains('.') {
            return (
                format!("{seconds}{zone}"),
                fraction.trim_end_matches('0').to_owned(),
            );
        }
    }
    (text.to_owned(), String::new())
}

/// The order of XSD 1.1 Part 2 §3.3.7: a missing time zone can be any offset up
/// to 14 hours, so nearby values with and without one are incomparable.
impl PartialOrd for DateTime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        const MAX_OFFSET: i128 = Duration::hours(14).whole_nanoseconds();
        let ordering = self.timeline.cmp(&other.timeline);
        if self.zoned == other.zoned {
            return Some(ordering);
        }
        let (earlier, later) = if ordering.is_lt() {
            (&self.timeline, &other.timeline)
        } else {
            (&other.timeline, &self.timeline)
        };
        ((earlier.0 + MAX_OFFSET, &earlier.1) < (later.0, &later.1)).then_some(ordering)
    }
}
