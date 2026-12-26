use iri_string::{
    percent_encode::{decode::decode_whatwg_bytes, PercentEncodedForUri},
    spec::IriSpec,
    types::IriReferenceStr,
    validate,
};
use serde_json::Value;

use crate::v2::{
    error::PathError,
    filter::lexer::{lex, TokenKind},
    resource::json,
    BulkMethod, BulkOperation, ScimError, ScimLimits,
};

fn placeholder(value: &str) -> Option<&str> {
    value.strip_prefix("bulkId:").filter(|id| !id.is_empty())
}

pub(super) fn resource_key(path: &str) -> Result<(&str, String), ScimError> {
    let invalid = || PathError::Malformed {
        diagnostic: "invalid Bulk resource id".into(),
    };
    let (endpoint, segment) = path.rsplit_once('/').ok_or_else(invalid)?;
    validate::path_segment::<IriSpec>(segment).map_err(|_| invalid())?;
    let id = decode_whatwg_bytes(segment.as_bytes())
        .into_string()
        .map_err(|_| invalid())?;
    if matches!(id.as_str(), "" | "." | ".." | ".search") {
        return Err(invalid().into());
    }
    Ok((endpoint, id))
}

pub(super) fn visit<'a>(
    operation: &mut BulkOperation,
    limits: ScimLimits,
    mut resolve: impl FnMut(&str) -> Option<&'a str>,
) -> Result<(), ScimError> {
    if operation.method != BulkMethod::Post {
        let (endpoint, id) = resource_key(&operation.path)?;
        if let Some(replacement) = placeholder(&id).and_then(&mut resolve) {
            operation.path = format!(
                "{endpoint}/{}",
                PercentEncodedForUri::unreserve(replacement)
            );
        }
    }
    let Some(data) = &mut operation.data else {
        return Ok(());
    };
    if operation.method != BulkMethod::Patch {
        visit_data(data, false, &mut resolve);
        return Ok(());
    }
    if let Some(ops) = data.get_mut("Operations").and_then(Value::as_array_mut) {
        for op in ops {
            let uri = match op.get_mut("path") {
                Some(Value::String(path)) => patch_path(path, limits, &mut resolve)?,
                _ => false,
            };
            if let Some(value) = op.get_mut("value") {
                visit_data(value, uri, &mut resolve);
            }
        }
    }
    Ok(())
}

fn visit_data<'a>(value: &mut Value, uri: bool, resolve: &mut impl FnMut(&str) -> Option<&'a str>) {
    match value {
        Value::String(text) => replace_value(text, uri, resolve),
        Value::Array(items) => {
            for item in items {
                visit_data(item, uri, resolve);
            }
        }
        Value::Object(fields) => {
            for (key, field) in fields {
                visit_data(field, key.eq_ignore_ascii_case("$ref"), resolve);
            }
        }
        _ => {}
    }
}

fn replace_value<'a>(
    text: &mut String,
    uri: bool,
    resolve: &mut impl FnMut(&str) -> Option<&'a str>,
) {
    if let Some(id) = placeholder(text) {
        if let Some(replacement) = resolve(id) {
            *text = if uri {
                PercentEncodedForUri::unreserve(replacement).to_string()
            } else {
                replacement.to_owned()
            };
        }
    } else if uri {
        let Ok(reference) = IriReferenceStr::new(text.as_str()) else {
            return;
        };
        let end = text.find(['?', '#']).unwrap_or(text.len());
        let path = reference.path_str();
        let mut offset = end - path.len();
        let mut output = String::new();
        let mut copied = 0;
        for segment in path.split('/') {
            if let Ok(decoded) = decode_whatwg_bytes(segment.as_bytes()).into_string() {
                if let Some(replacement) = placeholder(&decoded).and_then(&mut *resolve) {
                    output.push_str(&text[copied..offset]);
                    output.push_str(&PercentEncodedForUri::unreserve(replacement).to_string());
                    copied = offset + segment.len();
                }
            }
            offset += segment.len() + 1;
        }
        if copied != 0 {
            output.push_str(&text[copied..]);
            *text = output;
        }
    }
}

fn patch_path<'a>(
    text: &mut String,
    limits: ScimLimits,
    resolve: &mut impl FnMut(&str) -> Option<&'a str>,
) -> Result<bool, ScimError> {
    let uri = text
        .trim_end()
        .rsplit(['.', ':'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("$ref"));
    let (Some(open), Some(close)) = (text.find('['), text.rfind(']')) else {
        return Ok(uri);
    };
    if close <= open || close - open - 1 > limits.max_filter_length {
        return Ok(uri);
    }
    let Ok(tokens) = lex(&text[open + 1..=close]) else {
        return Ok(uri);
    };
    let mut output = String::new();
    let mut copied = 0;
    for window in tokens.windows(4) {
        let (TokenKind::Word(name), TokenKind::String(value)) = (&window[0].kind, &window[2].kind)
        else {
            continue;
        };
        let mut literal = value.clone();
        replace_value(&mut literal, name.eq_ignore_ascii_case("$ref"), resolve);
        if literal != *value {
            let start = open + 1 + window[2].position;
            let end = open + 1 + window[3].position;
            output.push_str(&text[copied..start]);
            output.push_str(&json::to_json_string(&literal)?);
            copied = text[..end].trim_end().len();
        }
    }
    if copied != 0 {
        output.push_str(&text[copied..]);
        *text = output;
    }
    Ok(uri)
}
