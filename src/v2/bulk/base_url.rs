use iri_string::{
    percent_encode::PercentEncodedForUri,
    types::{IriStr, UriAbsoluteStr},
};

use crate::v2::{error::InternalError, BulkMethod, ScimError};

#[derive(Debug)]
pub(super) struct BaseUrl(String);

impl BaseUrl {
    pub(super) fn parse(text: &str) -> Result<Self, ScimError> {
        let valid = UriAbsoluteStr::new(text).is_ok_and(|url| {
            url.authority_components()
                .is_some_and(|authority| !authority.host().is_empty())
                && url.query_str().is_none()
        });
        if !valid {
            return Err(InternalError::Invariant {
                diagnostic: "the Bulk base URL is not an absolute URL without a query".to_owned(),
            }
            .into());
        }
        Ok(Self(text.trim_end_matches('/').to_owned()))
    }

    pub(super) fn target(&self, method: &str, path: &str) -> Option<String> {
        if method == BulkMethod::Post.as_str() {
            return None;
        }
        let path = path.strip_prefix('/').unwrap_or(path);
        let url = format!("{}/{path}", self.0);
        Some(match IriStr::new(&url) {
            Ok(url) => url.encode_to_uri().to_string(),
            Err(_) => format!("{}/{}", self.0, PercentEncodedForUri::from_path(path)),
        })
    }
}
