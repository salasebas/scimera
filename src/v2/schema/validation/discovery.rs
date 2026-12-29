//! Rules that apply only to discovery documents.

use std::borrow::Cow;

use super::schema_error;
use crate::v2::{error::AttributeError, schema::Schema, ScimError, SCHEMA_SCHEMA};

/// RFC 7643 section 7 lets only the Schema resource nest a complex attribute,
/// with the same children as `attributes`.
pub(super) fn schema_for_document<'s>(
    schema: &'s Schema,
    value: &serde_json::Value,
) -> Cow<'s, Schema> {
    if schema.id != SCHEMA_SCHEMA || value["id"] != SCHEMA_SCHEMA {
        return Cow::Borrowed(schema);
    }
    let mut schema = schema.clone();
    for attribute in &mut schema.attributes {
        let definitions = attribute.sub_attributes.clone();
        for nested in &mut attribute.sub_attributes {
            if nested.name == "subAttributes" {
                nested.sub_attributes.clone_from(&definitions);
            }
        }
    }
    Cow::Owned(schema)
}

pub(super) fn validate_pagination_numbers(
    value: &serde_json::Value,
    schema_id: &str,
) -> Result<(), ScimError> {
    for name in ["defaultPageSize", "maxPageSize", "cursorTimeout"] {
        let number = &value["pagination"][name];
        if number.is_number() && number.as_u64().is_none_or(|number| number == 0) {
            return Err(schema_error(AttributeError::Policy {
                path: format!("{schema_id}.pagination.{name}"),
                rule: "positive".to_owned(),
            }));
        }
    }
    Ok(())
}
