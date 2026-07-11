//! Schema-driven validation entrypoints.

use crate::v2::{
    enterprise_user, group,
    schema::{AttributeType, Mutability, Returned, Schema, SchemaAttribute},
    user, ETag, Group, SchemaRegistry, ScimError, User, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
};

/// Validation mode.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ValidationMode {
    /// Accept common real-world payloads.
    Lax,
    /// Enforce standard required fields and registered schemas.
    Strict,
}

/// Boundary-specific resource validation context.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ResourceOperation {
    /// Client resource body submitted to create a resource.
    CreateRequest,
    /// Client resource body submitted to replace a resource.
    ReplaceRequest,
    /// Resource after applying a PATCH request.
    PatchResult,
    /// Resource being returned to a SCIM client.
    Response,
}

/// Validator bound to a [`SchemaRegistry`].
#[derive(Debug, Clone)]
pub struct Validator<'a> {
    registry: &'a SchemaRegistry,
    mode: ValidationMode,
}

impl<'a> Validator<'a> {
    /// Creates a validator.
    #[must_use]
    pub fn new(registry: &'a SchemaRegistry) -> Self {
        Self {
            registry,
            mode: ValidationMode::Lax,
        }
    }

    /// Sets validation mode.
    #[must_use]
    pub fn mode(mut self, mode: ValidationMode) -> Self {
        self.mode = mode;
        self
    }

    /// Validates a user resource.
    pub fn validate_user(&self, value: &User) -> Result<(), ScimError> {
        self.validate_schemas(&value.schemas)?;
        if matches!(self.mode, ValidationMode::Strict)
            && !value
                .schemas
                .iter()
                .any(|schema| schema == crate::v2::CORE_USER_SCHEMA)
        {
            return Err(ScimError::invalid_value(
                "User.schemas must include the core User schema",
            ));
        }
        user::validation::validate_user(value, matches!(self.mode, ValidationMode::Strict))?;
        if matches!(self.mode, ValidationMode::Strict) {
            if let Some(enterprise_user) = value.enterprise_user() {
                enterprise_user::validation::validate_enterprise_user(enterprise_user)?;
            }
        }
        if value.extensions.contains_key(ENTERPRISE_USER_SCHEMA) {
            return Err(ScimError::invalid_value(
                "EnterpriseUser extension must use User.enterprise_user",
            ));
        }
        for urn in value.extensions.keys() {
            if urn.starts_with("urn:") && !self.registry.contains(urn) {
                return Err(ScimError::invalid_value(format!(
                    "unknown extension schema: {urn}"
                )));
            }
            if urn.starts_with("urn:") && !value.schemas.iter().any(|schema| schema == urn) {
                return Err(ScimError::invalid_value(format!(
                    "extension data requires schema URN in schemas: {urn}"
                )));
            }
        }
        let value = serde_json::to_value(value)
            .map_err(|error| ScimError::internal(format!("failed to serialize user: {error}")))?;
        self.validate_resource(&value)
    }

    /// Validates a user resource for a specific request/response boundary.
    pub fn validate_user_for_operation(
        &self,
        value: &User,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_user(value)?;
        validate_user_operation_constraints(value, operation)?;
        let value = serde_json::to_value(value)
            .map_err(|error| ScimError::internal(format!("failed to serialize user: {error}")))?;
        self.validate_operation_constraints(&value, operation)
    }

    /// Validates a group resource.
    pub fn validate_group(&self, value: &Group) -> Result<(), ScimError> {
        self.validate_schemas(&value.schemas)?;
        if matches!(self.mode, ValidationMode::Strict)
            && !value
                .schemas
                .iter()
                .any(|schema| schema == crate::v2::CORE_GROUP_SCHEMA)
        {
            return Err(ScimError::invalid_value(
                "Group.schemas must include the core Group schema",
            ));
        }
        group::validation::validate_group(value, matches!(self.mode, ValidationMode::Strict))?;
        let value = serde_json::to_value(value)
            .map_err(|error| ScimError::internal(format!("failed to serialize group: {error}")))?;
        self.validate_resource(&value)
    }

    /// Validates a group resource for a specific request/response boundary.
    pub fn validate_group_for_operation(
        &self,
        value: &Group,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_group(value)?;
        let value = serde_json::to_value(value)
            .map_err(|error| ScimError::internal(format!("failed to serialize group: {error}")))?;
        self.validate_operation_constraints(&value, operation)
    }

    /// Validates a generic JSON resource by inspecting its schemas array.
    pub fn validate_resource(&self, value: &serde_json::Value) -> Result<(), ScimError> {
        let resource = value
            .as_object()
            .ok_or_else(|| ScimError::invalid_value("resource must be a JSON object"))?;
        let schemas = value
            .get("schemas")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| ScimError::invalid_value("resource schemas array is required"))?;
        let mut schema_ids = Vec::with_capacity(schemas.len());
        for schema in schemas {
            let schema = schema
                .as_str()
                .ok_or_else(|| ScimError::invalid_value("schemas entries must be strings"))?;
            if !self.registry.contains(schema) {
                return Err(ScimError::invalid_value(format!(
                    "unknown schema: {schema}"
                )));
            }
            schema_ids.push(schema);
        }
        if matches!(self.mode, ValidationMode::Strict) {
            validate_schema_set(self.registry, &schema_ids)?;
            validate_declared_extensions(self.registry, &schema_ids, resource)?;
        }

        for key in resource.keys().filter(|key| key.starts_with("urn:")) {
            if !schema_ids.iter().any(|schema| schema == key) {
                return Err(ScimError::invalid_value(format!(
                    "extension data requires schema URN in schemas: {key}"
                )));
            }
            if self.registry.is_top_level_resource_schema(key) {
                return Err(ScimError::invalid_value(format!(
                    "top-level resource schema must use top-level attributes, not a schema URN object: {key}"
                )));
            }
        }

        let mut allowed_top_level = std::collections::BTreeSet::new();
        for schema_id in &schema_ids {
            let schema = self
                .registry
                .get(schema_id)
                .ok_or_else(|| ScimError::invalid_value(format!("unknown schema: {schema_id}")))?;
            if self.registry.is_top_level_resource_schema(schema_id) {
                validate_schema_object(
                    schema,
                    value,
                    schema_id,
                    matches!(self.mode, ValidationMode::Strict),
                    false,
                )?;
                validate_meta_version(value, schema_id)?;
                allowed_top_level.extend(
                    schema
                        .attributes
                        .iter()
                        .map(|attribute| attribute.name.clone()),
                );
            } else if let Some(extension_value) = value.get(*schema_id) {
                validate_schema_object(
                    schema,
                    extension_value,
                    schema_id,
                    matches!(self.mode, ValidationMode::Strict),
                    matches!(self.mode, ValidationMode::Strict),
                )?;
                allowed_top_level.insert((*schema_id).to_owned());
            }
        }

        if matches!(self.mode, ValidationMode::Strict) {
            let accepts_discovery_common_attributes =
                schema_ids.iter().copied().any(is_discovery_schema);
            for key in resource.keys() {
                if key.starts_with("urn:") {
                    continue;
                }
                if accepts_discovery_common_attributes && is_common_resource_attribute(key) {
                    if let Some(value) = resource.get(key) {
                        validate_common_resource_attribute(key, value)?;
                    }
                    continue;
                }
                if !allowed_top_level.contains(key) {
                    return Err(ScimError::invalid_value(format!(
                        "unknown attribute for registered schemas: {key}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Validates a generic JSON resource for a specific request/response boundary.
    pub fn validate_resource_for_operation(
        &self,
        value: &serde_json::Value,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_resource(value)?;
        self.validate_operation_constraints(value, operation)
    }

    fn validate_schemas(&self, schemas: &[String]) -> Result<(), ScimError> {
        if matches!(self.mode, ValidationMode::Strict) && schemas.is_empty() {
            return Err(ScimError::invalid_value("schemas array is required"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for schema in schemas {
            if schema.starts_with("urn:") && !self.registry.contains(schema) {
                return Err(ScimError::invalid_value(format!(
                    "unknown schema: {schema}"
                )));
            }
            if matches!(self.mode, ValidationMode::Strict) && !seen.insert(schema.as_str()) {
                return Err(ScimError::invalid_value(format!(
                    "schemas array contains duplicate schema URI: {schema}"
                )));
            }
        }
        Ok(())
    }

    fn validate_operation_constraints(
        &self,
        value: &serde_json::Value,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        let resource = value
            .as_object()
            .ok_or_else(|| ScimError::invalid_value("resource must be a JSON object"))?;
        let schema_ids = resource_schema_ids(value)?;

        for schema_id in schema_ids {
            let schema = self
                .registry
                .get(schema_id)
                .ok_or_else(|| ScimError::invalid_value(format!("unknown schema: {schema_id}")))?;
            if self.registry.is_top_level_resource_schema(schema_id) {
                validate_schema_operation_object(schema, value, schema_id, operation)?;
            } else if let Some(extension_value) = resource.get(schema_id) {
                validate_schema_operation_object(schema, extension_value, schema_id, operation)?;
            }
        }
        Ok(())
    }
}

fn validate_user_operation_constraints(
    value: &User,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    match operation {
        ResourceOperation::CreateRequest | ResourceOperation::ReplaceRequest => Ok(()),
        ResourceOperation::PatchResult | ResourceOperation::Response => {
            if value.password.is_some() {
                return Err(ScimError::sensitive(format!(
                    "{CORE_USER_SCHEMA}.password must not be returned in a {operation:?}"
                )));
            }
            Ok(())
        }
    }
}

fn resource_schema_ids(value: &serde_json::Value) -> Result<Vec<&str>, ScimError> {
    let schemas = value
        .get("schemas")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| ScimError::invalid_value("resource schemas array is required"))?;
    schemas
        .iter()
        .map(|schema| {
            schema
                .as_str()
                .ok_or_else(|| ScimError::invalid_value("schemas entries must be strings"))
        })
        .collect()
}

fn is_discovery_schema(schema_id: &str) -> bool {
    matches!(
        schema_id,
        crate::v2::SCHEMA_SCHEMA
            | crate::v2::RESOURCE_TYPE_SCHEMA
            | crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA
    )
}

fn is_common_resource_attribute(attribute: &str) -> bool {
    matches!(attribute, "id" | "externalId" | "schemas" | "meta")
}

fn validate_common_resource_attribute(
    attribute: &str,
    value: &serde_json::Value,
) -> Result<(), ScimError> {
    match attribute {
        "id" | "externalId" if value.is_string() => Ok(()),
        "schemas" if value.is_array() => Ok(()),
        "meta" if value.is_object() => Ok(()),
        "id" | "externalId" => Err(ScimError::invalid_value(format!(
            "common attribute {attribute} must be a string"
        ))),
        "schemas" => Err(ScimError::invalid_value(
            "common attribute schemas must be an array",
        )),
        "meta" => Err(ScimError::invalid_value(
            "common attribute meta must be an object",
        )),
        _ => Ok(()),
    }
}

fn validate_schema_operation_object(
    schema: &Schema,
    value: &serde_json::Value,
    schema_id: &str,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    let object = value.as_object().ok_or_else(|| {
        ScimError::invalid_value(format!("schema {schema_id} must validate a JSON object"))
    })?;

    for attribute in &schema.attributes {
        let Some(value) = object.get(&attribute.name).filter(|value| !value.is_null()) else {
            continue;
        };
        validate_attribute_for_operation(
            attribute,
            value,
            &format!("{schema_id}.{}", attribute.name),
            operation,
        )?;
    }
    Ok(())
}

fn validate_attribute_for_operation(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    match operation {
        ResourceOperation::CreateRequest | ResourceOperation::ReplaceRequest => {
            if attribute.mutability == Mutability::ReadOnly {
                return Err(ScimError::mutability(format!(
                    "{path} is readOnly and cannot be supplied in a {operation:?}"
                )));
            }
        }
        ResourceOperation::PatchResult | ResourceOperation::Response => {
            if attribute.mutability == Mutability::WriteOnly
                || attribute.returned == Returned::Never
            {
                return Err(ScimError::sensitive(format!(
                    "{path} must not be returned in a {operation:?}"
                )));
            }
        }
    }

    if attribute.attribute_type != AttributeType::Complex {
        return Ok(());
    }

    if attribute.multi_valued {
        let Some(values) = value.as_array() else {
            return Ok(());
        };
        for item in values {
            validate_complex_attribute_for_operation(attribute, item, path, operation)?;
        }
    } else {
        validate_complex_attribute_for_operation(attribute, value, path, operation)?;
    }
    Ok(())
}

fn validate_complex_attribute_for_operation(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    let Some(object) = value.as_object() else {
        return Ok(());
    };

    for sub_attribute in &attribute.sub_attributes {
        let Some(value) = object
            .get(&sub_attribute.name)
            .filter(|value| !value.is_null())
        else {
            continue;
        };
        validate_attribute_for_operation(
            sub_attribute,
            value,
            &format!("{path}.{}", sub_attribute.name),
            operation,
        )?;
    }
    Ok(())
}

fn validate_schema_set(registry: &SchemaRegistry, schema_ids: &[&str]) -> Result<(), ScimError> {
    let mut seen = std::collections::BTreeSet::new();
    for schema_id in schema_ids {
        if !seen.insert(*schema_id) {
            return Err(ScimError::invalid_value(format!(
                "schemas array contains duplicate schema URI: {schema_id}"
            )));
        }
    }

    let top_level_schemas = schema_ids
        .iter()
        .copied()
        .filter(|schema_id| registry.is_top_level_resource_schema(schema_id))
        .collect::<Vec<_>>();

    if top_level_schemas.is_empty() {
        return Err(ScimError::invalid_value(
            "schemas array must include a top-level resource schema",
        ));
    }
    if top_level_schemas.len() > 1 {
        return Err(ScimError::invalid_value(format!(
            "schemas array must not include multiple top-level resource schemas: {}",
            top_level_schemas.join(", ")
        )));
    }
    if schema_ids.contains(&crate::v2::ENTERPRISE_USER_SCHEMA)
        && !schema_ids.contains(&crate::v2::CORE_USER_SCHEMA)
    {
        return Err(ScimError::invalid_value(
            "EnterpriseUser extension requires the core User schema",
        ));
    }
    Ok(())
}

fn validate_declared_extensions(
    registry: &SchemaRegistry,
    schema_ids: &[&str],
    resource: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), ScimError> {
    let top_level_schema = schema_ids
        .iter()
        .copied()
        .find(|schema_id| registry.is_top_level_resource_schema(schema_id));

    let extension_schema_ids = schema_ids
        .iter()
        .copied()
        .filter(|schema_id| !registry.is_top_level_resource_schema(schema_id))
        .collect::<Vec<_>>();

    for schema_id in &extension_schema_ids {
        if !resource.contains_key(*schema_id) {
            return Err(ScimError::invalid_value(format!(
                "schemas declares extension but extension object is missing: {schema_id}"
            )));
        }
    }

    let Some(top_level_schema) = top_level_schema else {
        return Ok(());
    };

    for extension_schema_id in &extension_schema_ids {
        if !registry.resource_type_allows_extension(top_level_schema, extension_schema_id) {
            return Err(ScimError::invalid_value(format!(
                "resource type {top_level_schema} does not allow schema extension: {extension_schema_id}"
            )));
        }
    }

    let Some(resource_type) = registry.resource_type_for_schema(top_level_schema) else {
        return Ok(());
    };

    for extension in resource_type
        .schema_extensions
        .iter()
        .filter(|extension| extension.required)
    {
        if !schema_ids.contains(&extension.schema.as_str()) {
            return Err(ScimError::invalid_value(format!(
                "resource type {} requires schema extension: {}",
                resource_type.name, extension.schema
            )));
        }
        if !resource.contains_key(&extension.schema) {
            return Err(ScimError::invalid_value(format!(
                "resource type {} requires extension object: {}",
                resource_type.name, extension.schema
            )));
        }
    }

    Ok(())
}

fn validate_schema_object(
    schema: &Schema,
    value: &serde_json::Value,
    schema_id: &str,
    enforce_required: bool,
    reject_unknown: bool,
) -> Result<(), ScimError> {
    let object = value.as_object().ok_or_else(|| {
        ScimError::invalid_value(format!("schema {schema_id} must validate a JSON object"))
    })?;

    for attribute in &schema.attributes {
        match object.get(&attribute.name) {
            Some(value) if !value.is_null() => validate_attribute(attribute, value, schema_id)?,
            Some(_) | None if enforce_required && attribute.required => {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{} is required",
                    attribute.name
                )));
            }
            Some(_) | None => {}
        }
    }

    if reject_unknown {
        for key in object.keys() {
            if !schema
                .attributes
                .iter()
                .any(|attribute| attribute.name == *key)
            {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id} contains unknown attribute: {key}"
                )));
            }
        }
    }

    Ok(())
}

fn validate_meta_version(value: &serde_json::Value, schema_id: &str) -> Result<(), ScimError> {
    let Some(version) = value
        .get("meta")
        .and_then(serde_json::Value::as_object)
        .and_then(|meta| meta.get("version"))
        .filter(|version| !version.is_null())
    else {
        return Ok(());
    };

    let Some(version) = version.as_str() else {
        return Ok(());
    };

    ETag::parse(version).map_err(|_| {
        ScimError::invalid_value(format!("{schema_id}.meta.version must be a valid ETag"))
    })?;
    Ok(())
}

fn validate_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    schema_id: &str,
) -> Result<(), ScimError> {
    if attribute.multi_valued {
        let values = value.as_array().ok_or_else(|| {
            ScimError::invalid_value(format!("{schema_id}.{} must be an array", attribute.name))
        })?;
        let mut primary_count = 0usize;
        for item in values {
            validate_single_attribute(attribute, item, schema_id)?;
            if item
                .get("primary")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
            {
                primary_count += 1;
            }
        }
        if primary_count > 1 {
            return Err(ScimError::invalid_value(format!(
                "{schema_id}.{} may contain at most one primary value",
                attribute.name
            )));
        }
    } else {
        validate_single_attribute(attribute, value, schema_id)?;
    }
    Ok(())
}

fn validate_single_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    schema_id: &str,
) -> Result<(), ScimError> {
    match attribute.attribute_type {
        AttributeType::String | AttributeType::Reference => {
            let value = value.as_str().ok_or_else(|| {
                ScimError::invalid_value(format!("{schema_id}.{} must be a string", attribute.name))
            })?;
            validate_canonical(attribute, value, schema_id)?;
        }
        AttributeType::Binary => {
            let value = value.as_str().ok_or_else(|| {
                ScimError::invalid_value(format!(
                    "{schema_id}.{} must be a base64 string",
                    attribute.name
                ))
            })?;
            validate_base64(value, attribute, schema_id)?;
            validate_canonical(attribute, value, schema_id)?;
        }
        AttributeType::Boolean => {
            if !value.is_boolean() {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{} must be a boolean",
                    attribute.name
                )));
            }
        }
        AttributeType::Decimal => {
            if !value.is_number() {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{} must be a number",
                    attribute.name
                )));
            }
        }
        AttributeType::Integer => {
            if value.as_i64().is_none() && value.as_u64().is_none() {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{} must be an integer",
                    attribute.name
                )));
            }
        }
        AttributeType::DateTime => {
            let value = value.as_str().ok_or_else(|| {
                ScimError::invalid_value(format!(
                    "{schema_id}.{} must be an RFC3339 date-time string",
                    attribute.name
                ))
            })?;
            time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
                .map_err(|_| {
                    ScimError::invalid_value(format!(
                        "{schema_id}.{} must be an RFC3339 date-time string",
                        attribute.name
                    ))
                })?;
        }
        AttributeType::Complex => validate_complex_attribute(attribute, value, schema_id)?,
    }
    Ok(())
}

fn validate_complex_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    schema_id: &str,
) -> Result<(), ScimError> {
    let object = value.as_object().ok_or_else(|| {
        ScimError::invalid_value(format!("{schema_id}.{} must be an object", attribute.name))
    })?;

    for sub_attribute in &attribute.sub_attributes {
        match object.get(&sub_attribute.name) {
            Some(value) if !value.is_null() => {
                validate_attribute(sub_attribute, value, schema_id)?;
            }
            Some(_) | None if sub_attribute.required => {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{}.{} is required",
                    attribute.name, sub_attribute.name
                )));
            }
            Some(_) | None => {}
        }
    }

    if !attribute.sub_attributes.is_empty() {
        for key in object.keys() {
            if !attribute
                .sub_attributes
                .iter()
                .any(|sub_attribute| sub_attribute.name == *key)
            {
                return Err(ScimError::invalid_value(format!(
                    "{schema_id}.{} contains unknown sub-attribute: {key}",
                    attribute.name
                )));
            }
        }
    }

    Ok(())
}

fn validate_canonical(
    attribute: &SchemaAttribute,
    value: &str,
    schema_id: &str,
) -> Result<(), ScimError> {
    if !attribute.canonical_values.is_empty() && !matches_canonical_value(attribute, value) {
        return Err(ScimError::invalid_value(format!(
            "{schema_id}.{} has non-canonical value: {value}",
            attribute.name
        )));
    }
    Ok(())
}

fn matches_canonical_value(attribute: &SchemaAttribute, value: &str) -> bool {
    attribute.canonical_values.iter().any(|candidate| {
        if attribute.case_exact {
            candidate == value
        } else {
            candidate.eq_ignore_ascii_case(value)
        }
    })
}

fn validate_base64(
    value: &str,
    attribute: &SchemaAttribute,
    schema_id: &str,
) -> Result<(), ScimError> {
    if is_base64_or_base64url(value) {
        return Ok(());
    }
    Err(ScimError::invalid_value(format!(
        "{schema_id}.{} must be base64 encoded",
        attribute.name
    )))
}

pub(crate) fn is_base64_or_base64url(value: &str) -> bool {
    let mut padding_started = false;
    let mut padding_count = 0usize;
    let mut data_count = 0usize;
    let mut has_standard_chars = false;
    let mut has_url_safe_chars = false;

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => {
                if padding_started {
                    return false;
                }
                data_count += 1;
            }
            b'+' | b'/' => {
                if padding_started {
                    return false;
                }
                has_standard_chars = true;
                data_count += 1;
            }
            b'-' | b'_' => {
                if padding_started {
                    return false;
                }
                has_url_safe_chars = true;
                data_count += 1;
            }
            b'=' => {
                padding_started = true;
                padding_count += 1;
                if padding_count > 2 {
                    return false;
                }
            }
            _ => return false,
        }
    }

    if has_standard_chars && has_url_safe_chars {
        return false;
    }
    if padding_count > 0 && !value.len().is_multiple_of(4) {
        return false;
    }
    data_count % 4 != 1
}
