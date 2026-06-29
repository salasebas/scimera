//! ETag hash helpers.

use sha2::{Digest, Sha256};

use crate::v2::{ETag, ScimError};

/// Builds a weak SHA-256 ETag from canonical serde JSON bytes.
pub fn weak_sha256<T: serde::Serialize>(value: &T) -> Result<ETag, ScimError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| ScimError::internal(format!("failed to serialize resource: {error}")))?;
    let digest = Sha256::digest(bytes);
    Ok(ETag::weak(format!("{digest:x}")))
}
