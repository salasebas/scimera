//! Rules that apply only to a resource sent to a client.

use std::borrow::Cow;

use super::{operation_owned_error, schema_error, ResourceOperation, Validator};
use crate::v2::{
    error::AttributeError, projection::selection::Selection, schema::Schema, SchemaRegistry,
    ScimError,
};

impl Validator<'_> {
    pub(super) fn validate_structure(
        &self,
        value: &serde_json::Value,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        let response = (operation == ResourceOperation::Response)
            .then(|| Selection::without_selectors(value, self.registry));
        self.validate_document(value, response.as_ref())
    }

    pub(crate) fn validate_projected_response(
        &self,
        value: &serde_json::Value,
        selection: &Selection<'_>,
    ) -> Result<(), ScimError> {
        let operation = ResourceOperation::Response;
        self.validate_document(value, Some(selection))
            .map_err(|source| operation_owned_error(operation, source))?;
        self.validate_operation_constraints(value, operation)?;
        match selection.first_unselected(value)? {
            Some(path) => Err(operation_owned_error(
                operation,
                schema_error(AttributeError::Policy {
                    path,
                    rule: "returned".to_owned(),
                }),
            )),
            None => Ok(()),
        }
    }
}

pub(super) fn effective_schema<'s>(
    schema: &'s Schema,
    response: Option<&Selection<'_>>,
) -> Cow<'s, Schema> {
    match response {
        Some(selection) => selection.response_schema(schema),
        None => Cow::Borrowed(schema),
    }
}

pub(super) fn may_omit_extension(
    registry: &SchemaRegistry,
    schema_id: &str,
    response: Option<&Selection<'_>>,
) -> bool {
    let (Some(selection), Some(schema)) = (response, registry.get(schema_id)) else {
        return false;
    };
    let schema = selection.response_schema(schema);
    !schema.attributes.iter().any(|attribute| attribute.required)
}
