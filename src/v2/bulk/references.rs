use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde_json::Value;

use crate::v2::{BulkMethod, BulkOperation, ScimError};

pub(super) fn visit<'id>(
    operation: &mut BulkOperation,
    mut lookup: impl FnMut(&str) -> Result<Option<&'id str>, ScimError>,
) -> Result<(), ScimError> {
    if operation.method != BulkMethod::Post {
        if let Some((endpoint, segment)) = operation.path.rsplit_once('/') {
            if let Some(encoded) = replace_segment(segment, &mut lookup)? {
                operation.path = format!("{endpoint}/{encoded}");
            }
        }
    }
    if let Some(data) = &mut operation.data {
        let context = if operation.method == BulkMethod::Patch {
            Context::Patch
        } else {
            Context::Value
        };
        visit_data(data, context, &mut lookup)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Context {
    Value,
    Uri,
    Patch,
    Operations,
    Operation,
    Path,
}

fn visit_data<'id>(
    value: &mut Value,
    context: Context,
    lookup: &mut impl FnMut(&str) -> Result<Option<&'id str>, ScimError>,
) -> Result<(), ScimError> {
    match value {
        Value::String(text) => {
            if matches!(context, Context::Uri) {
                visit_uri(text, lookup)?;
            } else if let Some(id) = text.strip_prefix("bulkId:") {
                if let Some(permanent) = lookup(id)? {
                    *text = permanent.to_owned();
                }
            } else if matches!(context, Context::Path) {
                visit_literals(text, lookup)?;
            }
        }
        Value::Array(items) => {
            for item in items {
                visit_data(
                    item,
                    match context {
                        Context::Operations => Context::Operation,
                        Context::Uri => Context::Uri,
                        _ => Context::Value,
                    },
                    lookup,
                )?;
            }
        }
        Value::Object(fields) => {
            for (key, item) in fields {
                let child = match context {
                    Context::Patch if key.eq_ignore_ascii_case("Operations") => Context::Operations,
                    Context::Operation if key.eq_ignore_ascii_case("path") => Context::Path,
                    _ if key.eq_ignore_ascii_case("$ref") => Context::Uri,
                    _ => Context::Value,
                };
                visit_data(item, child, lookup)?;
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
    Ok(())
}

fn visit_uri<'id>(
    text: &mut String,
    lookup: &mut impl FnMut(&str) -> Result<Option<&'id str>, ScimError>,
) -> Result<(), ScimError> {
    let uri = &text[..text.find(['?', '#']).unwrap_or(text.len())];
    let path = match uri
        .strip_prefix("//")
        .or_else(|| uri.split_once("://").map(|(_, rest)| rest))
    {
        Some(authority) => &authority[authority.find('/').unwrap_or(authority.len())..],
        None => uri,
    };
    let mut start = uri.len() - path.len();
    let mut result = String::new();
    let mut copied = 0;
    for segment in path.split('/') {
        if let Some(encoded) = replace_segment(segment, lookup)? {
            result.push_str(&text[copied..start]);
            result.push_str(&encoded);
            copied = start + segment.len();
        }
        start += segment.len() + 1;
    }
    if copied != 0 {
        result.push_str(&text[copied..]);
        *text = result;
    }
    Ok(())
}

fn replace_segment<'id>(
    segment: &str,
    lookup: &mut impl FnMut(&str) -> Result<Option<&'id str>, ScimError>,
) -> Result<Option<String>, ScimError> {
    const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    let Ok(decoded) = percent_decode_str(segment).decode_utf8() else {
        return Ok(None);
    };
    let Some(id) = decoded.strip_prefix("bulkId:") else {
        return Ok(None);
    };
    Ok(lookup(id)?.map(|permanent| utf8_percent_encode(permanent, SEGMENT).to_string()))
}

fn visit_literals<'id>(
    text: &mut String,
    lookup: &mut impl FnMut(&str) -> Result<Option<&'id str>, ScimError>,
) -> Result<(), ScimError> {
    let mut rest = text.as_str();
    let mut result = String::new();
    let mut copied = 0;
    while let Some(quote) = rest.find('"') {
        rest = &rest[quote..];
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<String>();
        let Some(Ok(literal)) = stream.next() else {
            break;
        };
        let start = text.len() - rest.len();
        rest = &rest[stream.byte_offset()..];
        if let Some(id) = literal.strip_prefix("bulkId:") {
            if let Some(permanent) = lookup(id)? {
                result.push_str(&text[copied..start]);
                result.push_str(&Value::from(permanent).to_string());
                copied = text.len() - rest.len();
            }
        }
    }
    if copied != 0 {
        result.push_str(&text[copied..]);
        *text = result;
    }
    Ok(())
}
