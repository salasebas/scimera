use crate::v2::{
    error::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase},
    ScimError, SCIM_JSON_CONTENT_TYPE,
};

const JSON: &str = "application/json";

/// Whether the adapter received a request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyPresence {
    /// The request has no body.
    Absent,
    /// The request has a body, regardless of its HTTP method.
    Present,
}

/// Checks the declared media type only when the request has a body.
///
/// An absent header defaults to SCIM JSON. Both JSON types require UTF-8.
/// The adapter bounds the header and validates the payload separately.
/// See [the HTTP example](negotiate_scim_media_type#examples) for both headers.
///
/// # Errors
///
/// Invalid header bytes or missing parameter assignments return 400. Unsupported types or parameters return 415.
pub fn validate_request_content_type(
    body: BodyPresence,
    content_type: Option<&str>,
) -> Result<(), ScimError> {
    let (BodyPresence::Present, Some(value)) = (body, content_type) else {
        return Ok(());
    };
    check_header(value, HttpHeader::ContentType)?;
    let mut parts = value.split(';');
    let media_type = parts.next().unwrap_or_default().trim();
    if !media_type.eq_ignore_ascii_case(SCIM_JSON_CONTENT_TYPE)
        && !media_type.eq_ignore_ascii_case(JSON)
    {
        return Err(HttpError::UnsupportedMediaType.into());
    }
    for parameter in parts.map(str::trim).filter(|p| !p.is_empty()) {
        let (name, value) = parameter
            .split_once('=')
            .ok_or_else(|| invalid_field(HttpField::ContentTypeParameter))?;
        if !is_utf8(name, value) {
            return Err(HttpError::UnsupportedMediaType.into());
        }
    }
    Ok(())
}

/// Selects the response `Content-Type` from a bounded, combined `Accept` header.
///
/// Pass `None` for an absent header. Absence and positive ties favor SCIM JSON.
/// Each type takes the highest quality among its most specific matching ranges.
///
/// # Examples
///
/// With the `http` feature enabled, validate the request and select the response type independently.
///
/// ```
/// use scimera::v2::http::{negotiate_scim_media_type, validate_request_content_type, BodyPresence};
///
/// validate_request_content_type(BodyPresence::Present, Some("application/scim+json"))?;
/// let selected = negotiate_scim_media_type(Some("application/scim+json;q=0, */*"))?;
/// assert_eq!(selected, "application/json");
/// # Ok::<(), scimera::v2::ScimError>(())
/// ```
///
/// # Errors
///
/// Invalid header bytes, unclosed quotes, and invalid or repeated weights return 400. No match returns 406.
pub fn negotiate_scim_media_type(accept: Option<&str>) -> Result<&'static str, ScimError> {
    let Some(value) = accept else {
        return Ok(SCIM_JSON_CONTENT_TYPE);
    };
    check_header(value, HttpHeader::Accept)?;
    let mut scim = Preference::default();
    let mut json = Preference::default();
    for item in split_unquoted(value, ',') {
        let item = item?;
        if item.is_empty() {
            continue;
        }
        let mut parts = split_unquoted(item, ';');
        let range = parts.next().transpose()?.unwrap_or_default();
        let mut quality = None;
        let mut charset = false;
        let mut supported = true;
        for parameter in parts {
            let parameter = parameter?;
            if parameter.is_empty() {
                continue;
            }
            let (name, value) = parameter.split_once('=').unwrap_or((parameter, ""));
            if name.trim().eq_ignore_ascii_case("q") {
                if quality.is_some() {
                    return Err(invalid_field(HttpField::AcceptQuality));
                }
                quality = Some(parse_accept_q(value.trim())?);
            } else if quality.is_none() {
                supported &= is_utf8(name, value);
                charset = true;
            }
        }
        if supported {
            let weight = quality.unwrap_or(1.0);
            scim.consider(SCIM_JSON_CONTENT_TYPE, range, charset, weight);
            json.consider(JSON, range, charset, weight);
        }
    }
    if json.quality > scim.quality {
        Ok(JSON)
    } else if scim.quality > 0.0 {
        Ok(SCIM_JSON_CONTENT_TYPE)
    } else {
        Err(HttpError::NotAcceptable.into())
    }
}

#[derive(Default)]
struct Preference {
    specificity: (u8, bool),
    quality: f32,
}

impl Preference {
    fn consider(&mut self, media_type: &str, range: &str, charset: bool, quality: f32) {
        let rank = if range.eq_ignore_ascii_case(media_type) {
            3
        } else if range.eq_ignore_ascii_case("application/*") {
            2
        } else if range == "*/*" {
            1
        } else {
            return;
        };
        let specificity = (rank, charset);
        if (specificity, quality) > (self.specificity, self.quality) {
            *self = Self {
                specificity,
                quality,
            };
        }
    }
}

fn check_header(value: &str, header: HttpHeader) -> Result<(), ScimError> {
    http::HeaderValue::from_str(value).map_err(|source| HttpError::HeaderValue {
        header,
        phase: HttpPhase::Parse,
        origin: HttpOrigin::Request,
        source,
    })?;
    Ok(())
}

fn invalid_field(field: HttpField) -> ScimError {
    HttpError::InvalidField {
        field,
        phase: HttpPhase::Parse,
        origin: HttpOrigin::Request,
    }
    .into()
}

fn split_unquoted(
    mut value: &str,
    separator: char,
) -> impl Iterator<Item = Result<&str, ScimError>> {
    std::iter::from_fn(move || {
        if value.is_empty() {
            return None;
        }
        let mut quoted = false;
        let mut chars = value.char_indices();
        while let Some((index, ch)) = chars.next() {
            match ch {
                '\\' if quoted => {
                    chars.next();
                }
                '"' => quoted = !quoted,
                _ if !quoted && ch == separator => {
                    let part = &value[..index];
                    value = chars.as_str();
                    return Some(Ok(part.trim()));
                }
                _ => {}
            }
        }
        let last = std::mem::take(&mut value);
        Some(if quoted {
            Err(invalid_field(HttpField::AcceptRange))
        } else {
            Ok(last.trim())
        })
    })
}

fn is_utf8(name: &str, value: &str) -> bool {
    if !name.trim().eq_ignore_ascii_case("charset") {
        return false;
    }
    let value = value.trim();
    let Some(quoted) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return value.eq_ignore_ascii_case("utf-8");
    };
    let mut bytes = quoted.bytes();
    for expected in b"utf-8" {
        let actual = match bytes.next() {
            Some(b'\\') => bytes.next(),
            other => other,
        };
        if !actual.is_some_and(|byte| byte.eq_ignore_ascii_case(expected)) {
            return false;
        }
    }
    bytes.next().is_none()
}

fn parse_accept_q(value: &str) -> Result<f32, ScimError> {
    let q = value.parse::<f32>().map_err(|source| HttpError::Float {
        field: HttpField::AcceptQuality,
        phase: HttpPhase::Parse,
        origin: HttpOrigin::Request,
        source,
    })?;
    if (0.0..=1.0).contains(&q) {
        Ok(q)
    } else {
        Err(HttpError::InvalidField {
            field: HttpField::AcceptQuality,
            phase: HttpPhase::Validate,
            origin: HttpOrigin::Request,
        }
        .into())
    }
}
