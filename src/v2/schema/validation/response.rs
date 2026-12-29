//! Rules that apply only to a resource sent to a client.
//!
//! A response may lack a required attribute that its projection removes, and must
//! not hold one that the projection does not select.

use super::{operation_owned_error, schema_error, ResourceOperation, Validator};
use crate::v2::{
    error::{AttributeError, SensitiveError, SensitiveRule},
    projection::selection::Selection,
    schema::SchemaAttribute,
    SchemaRegistry, ScimError, User, CORE_USER_SCHEMA,
};

impl Validator<'_> {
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

pub(super) fn validate_user_operation_constraints(
    value: &User,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    match operation {
        ResourceOperation::CreateRequest
        | ResourceOperation::ReplaceRequest
        | ResourceOperation::PatchResult => Ok(()),
        ResourceOperation::Response => {
            if value.password.is_some() {
                return Err(schema_error(SensitiveError::Policy {
                    path: format!("{CORE_USER_SCHEMA}.password"),
                    rule: SensitiveRule::WriteOnly,
                    operation,
                }));
            }
            Ok(())
        }
    }
}

pub(super) struct Position<'a> {
    selection: &'a Selection<'a>,
    location: Vec<String>,
}

impl<'a> Position<'a> {
    pub(super) fn new(selection: &'a Selection<'a>, extension: Option<&str>) -> Self {
        Self {
            selection,
            location: extension.map(ToOwned::to_owned).into_iter().collect(),
        }
    }

    pub(super) fn child(&self, name: &str) -> Self {
        let mut location = self.location.clone();
        location.push(name.to_owned());
        Self {
            selection: self.selection,
            location,
        }
    }
}

pub(super) fn must_be_present(
    attribute: &SchemaAttribute,
    parent: Option<&Position<'_>>,
) -> Result<bool, ScimError> {
    if !attribute.required {
        return Ok(false);
    }
    let Some(position) = parent.map(|parent| parent.child(&attribute.name)) else {
        return Ok(true);
    };
    let withheld = position
        .selection
        .withholds(attribute, &position.location)?;
    Ok(!withheld)
}

pub(super) fn extension_must_be_present(
    registry: &SchemaRegistry,
    schema_id: &str,
    selection: Option<&Selection<'_>>,
) -> Result<bool, ScimError> {
    let (Some(selection), Some(schema)) = (selection, registry.get(schema_id)) else {
        return Ok(true);
    };
    let position = Position::new(selection, Some(schema_id));
    for attribute in &schema.attributes {
        if must_be_present(attribute, Some(&position))? {
            return Ok(true);
        }
    }
    Ok(false)
}
