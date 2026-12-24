//! Message schema checks.

use crate::v2::{error::SchemaSetError, ScimError};

pub(crate) fn validate_message_schema(
    schemas: &[String],
    expected: &str,
    message_name: &str,
) -> Result<(), ScimError> {
    if schemas.len() == 1 && schemas[0] == expected {
        return Ok(());
    }

    Err(
        crate::v2::error::SchemaError::from(SchemaSetError::MessageMismatch {
            message: message_name.to_owned(),
            expected: expected.to_owned(),
        })
        .into(),
    )
}
