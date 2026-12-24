//! ETag hash helpers.

use sha2::{Digest, Sha256};

use crate::v2::{error::ETagError, ETag, ScimError};

/// Builds a weak SHA-256 ETag from canonical serde JSON bytes.
pub(super) fn weak_sha256<T: serde::Serialize>(value: &T) -> Result<ETag, ScimError> {
    let bytes = serde_json::to_vec(value).map_err(|source| ETagError::Hash {
        source: source.into(),
    })?;
    let digest = Sha256::digest(bytes);
    ETag::weak(encode_lower_hex(&digest))
}

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX_DIGITS[(byte >> 4) as usize] as char);
        encoded.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }
    encoded
}
