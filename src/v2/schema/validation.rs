//! Schema-driven validation entrypoints.

use crate::v2::{
    enterprise_user,
    error::{
        AttributeError, ExtensionError, JsonValueKind, MutabilityError, MutabilityRule,
        SchemaError, SchemaSetError, SensitiveError, SensitiveRule,
    },
    group,
    schema::{protected::protected_values, AttributeType, Mutability, Schema, SchemaAttribute},
    user, ETag, Group, SchemaRegistry, ScimError, User, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
};

fn schema_error(reason: impl Into<SchemaError>) -> ScimError {
    ScimError::from(reason.into())
}

fn operation_owned_error(operation: ResourceOperation, source: ScimError) -> ScimError {
    match operation {
        ResourceOperation::CreateRequest | ResourceOperation::ReplaceRequest => source,
        ResourceOperation::PatchResult | ResourceOperation::Response => {
            SchemaError::ServerResource {
                operation,
                source: Box::new(source),
            }
            .into()
        }
    }
}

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
            return Err(schema_error(SchemaSetError::MissingRequired {
                expected: crate::v2::CORE_USER_SCHEMA.to_owned(),
            }));
        }
        user::validation::validate_user(value, matches!(self.mode, ValidationMode::Strict))?;
        if matches!(self.mode, ValidationMode::Strict) {
            if let Some(enterprise_user) = value.enterprise_user() {
                enterprise_user::validation::validate_enterprise_user(enterprise_user)?;
            }
        }
        if value.extensions.contains_key(ENTERPRISE_USER_SCHEMA) {
            return Err(schema_error(ExtensionError::TypedContainerRequired {
                schema: ENTERPRISE_USER_SCHEMA.to_owned(),
                path: "User.enterprise_user".to_owned(),
            }));
        }
        for urn in value.extensions.keys() {
            if urn.starts_with("urn:") && !self.registry.contains(urn) {
                return Err(schema_error(ExtensionError::Unknown {
                    schema: urn.clone(),
                }));
            }
            if urn.starts_with("urn:") && !value.schemas.iter().any(|schema| schema == urn) {
                return Err(schema_error(ExtensionError::UndeclaredData {
                    schema: urn.clone(),
                }));
            }
        }
        let value = serde_json::to_value(value).map_err(|source| {
            ScimError::from(SchemaError::Serialization {
                target: "User".to_owned(),
                source: source.into(),
            })
        })?;
        self.validate_resource(&value)
    }

    /// Validates a user resource for a specific request/response boundary.
    ///
    /// Both modes require a registered top-level resource schema in `schemas`.
    /// PATCH-result and response checks match protected attribute names in any
    /// letter case.
    pub fn validate_user_for_operation(
        &self,
        value: &User,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_user(value)
            .map_err(|source| operation_owned_error(operation, source))?;
        validate_user_operation_constraints(value, operation)?;
        let value = serde_json::to_value(value).map_err(|source| {
            ScimError::from(SchemaError::Serialization {
                target: "User".to_owned(),
                source: source.into(),
            })
        })?;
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
            return Err(schema_error(SchemaSetError::MissingRequired {
                expected: crate::v2::CORE_GROUP_SCHEMA.to_owned(),
            }));
        }
        group::validation::validate_group(value, matches!(self.mode, ValidationMode::Strict))?;
        let value = serde_json::to_value(value).map_err(|source| {
            ScimError::from(SchemaError::Serialization {
                target: "Group".to_owned(),
                source: source.into(),
            })
        })?;
        self.validate_resource(&value)
    }

    /// Validates a group resource for a specific request/response boundary.
    ///
    /// Both modes require a registered top-level resource schema in `schemas`.
    /// PATCH-result and response checks match protected attribute names in any
    /// letter case.
    pub fn validate_group_for_operation(
        &self,
        value: &Group,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_group(value)
            .map_err(|source| operation_owned_error(operation, source))?;
        let value = serde_json::to_value(value).map_err(|source| {
            ScimError::from(SchemaError::Serialization {
                target: "Group".to_owned(),
                source: source.into(),
            })
        })?;
        self.validate_operation_constraints(&value, operation)
    }

    /// Validates a generic JSON resource by inspecting its schemas array.
    pub fn validate_resource(&self, value: &serde_json::Value) -> Result<(), ScimError> {
        let resource = value.as_object().ok_or_else(|| {
            schema_error(SchemaError::ResourceShape {
                expected: JsonValueKind::Object,
                actual: JsonValueKind::of(value),
            })
        })?;
        let schemas_value = value
            .get("schemas")
            .ok_or_else(|| schema_error(SchemaSetError::Missing))?;
        let schemas = schemas_value.as_array().ok_or_else(|| {
            schema_error(SchemaSetError::WrongType {
                actual: JsonValueKind::of(schemas_value),
            })
        })?;
        let mut schema_ids = Vec::with_capacity(schemas.len());
        for (index, schema) in schemas.iter().enumerate() {
            let schema = schema.as_str().ok_or_else(|| {
                schema_error(SchemaSetError::EntryType {
                    index,
                    actual: JsonValueKind::of(schema),
                })
            })?;
            if !self.registry.contains(schema) {
                return Err(schema_error(SchemaSetError::Unknown {
                    schema: schema.to_owned(),
                }));
            }
            schema_ids.push(schema);
        }
        if matches!(self.mode, ValidationMode::Strict) {
            validate_schema_set(self.registry, &schema_ids)?;
            validate_declared_extensions(self.registry, &schema_ids, resource)?;
        }

        for key in resource.keys().filter(|key| key.starts_with("urn:")) {
            if !schema_ids.iter().any(|schema| schema == key) {
                return Err(schema_error(ExtensionError::UndeclaredData {
                    schema: key.clone(),
                }));
            }
            if self.registry.is_top_level_resource_schema(key) {
                return Err(schema_error(ExtensionError::TopLevelObject {
                    schema: key.clone(),
                }));
            }
        }

        let mut allowed_top_level = std::collections::BTreeSet::new();
        for schema_id in &schema_ids {
            let schema = self.registry.get(schema_id).ok_or_else(|| {
                schema_error(SchemaError::RegistryFault {
                    subject: (*schema_id).to_owned(),
                })
            })?;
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
                    let path = schema_ids
                        .iter()
                        .copied()
                        .find(|schema_id| self.registry.is_top_level_resource_schema(schema_id))
                        .map_or_else(|| key.clone(), |schema_id| format!("{schema_id}.{key}"));
                    return Err(schema_error(AttributeError::Unknown { path }));
                }
            }
        }
        Ok(())
    }

    /// Validates a generic JSON resource for a specific request/response boundary.
    ///
    /// Both modes require a registered top-level resource schema in `schemas`.
    /// PATCH-result and response checks match protected attribute names in any
    /// letter case.
    pub fn validate_resource_for_operation(
        &self,
        value: &serde_json::Value,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        self.validate_resource(value)
            .map_err(|source| operation_owned_error(operation, source))?;
        self.validate_operation_constraints(value, operation)
    }

    fn validate_schemas(&self, schemas: &[String]) -> Result<(), ScimError> {
        if matches!(self.mode, ValidationMode::Strict) && schemas.is_empty() {
            return Err(schema_error(SchemaSetError::Missing));
        }
        let mut seen = std::collections::BTreeSet::new();
        for schema in schemas {
            if schema.starts_with("urn:") && !self.registry.contains(schema) {
                return Err(schema_error(SchemaSetError::Unknown {
                    schema: schema.clone(),
                }));
            }
            if matches!(self.mode, ValidationMode::Strict) && !seen.insert(schema.as_str()) {
                return Err(schema_error(SchemaSetError::Duplicate {
                    schema: schema.clone(),
                }));
            }
        }
        Ok(())
    }

    fn validate_operation_constraints(
        &self,
        value: &serde_json::Value,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        let resource = value.as_object().ok_or_else(|| {
            schema_error(SchemaError::ResourceShape {
                expected: JsonValueKind::Object,
                actual: JsonValueKind::of(value),
            })
        })?;
        let schema_ids = resource_schema_ids(value)?;
        if !schema_ids
            .iter()
            .any(|schema_id| self.registry.is_top_level_resource_schema(schema_id))
        {
            return Err(operation_owned_error(
                operation,
                schema_error(SchemaSetError::MissingTopLevel),
            ));
        }

        match operation {
            ResourceOperation::CreateRequest | ResourceOperation::ReplaceRequest => {
                self.reject_read_only_values(value, resource, &schema_ids, operation)
            }
            ResourceOperation::PatchResult | ResourceOperation::Response => {
                let protected = protected_values(resource, &schema_ids, self.registry)
                    .into_iter()
                    .find(|entry| !entry.value.is_null());
                match protected {
                    Some(entry) => Err(schema_error(SensitiveError::Policy {
                        path: entry.path,
                        rule: entry.rule,
                        operation,
                    })),
                    None => Ok(()),
                }
            }
        }
    }

    fn reject_read_only_values(
        &self,
        value: &serde_json::Value,
        resource: &serde_json::Map<String, serde_json::Value>,
        schema_ids: &[&str],
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        for schema_id in schema_ids.iter().copied() {
            let schema = self.registry.get(schema_id).ok_or_else(|| {
                schema_error(SchemaError::RegistryFault {
                    subject: schema_id.to_owned(),
                })
            })?;
            if self.registry.is_top_level_resource_schema(schema_id) {
                reject_read_only_in_object(schema, value, schema_id, operation)?;
            } else if let Some(extension_value) = resource.get(schema_id) {
                reject_read_only_in_object(schema, extension_value, schema_id, operation)?;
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

fn resource_schema_ids(value: &serde_json::Value) -> Result<Vec<&str>, ScimError> {
    let schemas_value = value
        .get("schemas")
        .ok_or_else(|| schema_error(SchemaSetError::Missing))?;
    let schemas = schemas_value.as_array().ok_or_else(|| {
        schema_error(SchemaSetError::WrongType {
            actual: JsonValueKind::of(schemas_value),
        })
    })?;
    schemas
        .iter()
        .enumerate()
        .map(|(index, schema)| {
            schema.as_str().ok_or_else(|| {
                schema_error(SchemaSetError::EntryType {
                    index,
                    actual: JsonValueKind::of(schema),
                })
            })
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
        "id" | "externalId" => Err(schema_error(AttributeError::Type {
            path: attribute.to_owned(),
            expected: JsonValueKind::String,
            actual: JsonValueKind::of(value),
        })),
        "schemas" => Err(schema_error(AttributeError::Type {
            path: attribute.to_owned(),
            expected: JsonValueKind::Array,
            actual: JsonValueKind::of(value),
        })),
        "meta" => Err(schema_error(AttributeError::Type {
            path: attribute.to_owned(),
            expected: JsonValueKind::Object,
            actual: JsonValueKind::of(value),
        })),
        _ => Ok(()),
    }
}

fn reject_read_only_in_object(
    schema: &Schema,
    value: &serde_json::Value,
    schema_id: &str,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    let object = value.as_object().ok_or_else(|| {
        schema_error(AttributeError::Type {
            path: schema_id.to_owned(),
            expected: JsonValueKind::Object,
            actual: JsonValueKind::of(value),
        })
    })?;

    for attribute in &schema.attributes {
        let Some(value) = object.get(&attribute.name).filter(|value| !value.is_null()) else {
            continue;
        };
        reject_read_only_attribute(
            attribute,
            value,
            &format!("{schema_id}.{}", attribute.name),
            operation,
        )?;
    }
    Ok(())
}

fn reject_read_only_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
    operation: ResourceOperation,
) -> Result<(), ScimError> {
    if attribute.mutability == Mutability::ReadOnly {
        return Err(schema_error(MutabilityError::Operation {
            path: path.to_owned(),
            rule: MutabilityRule::ReadOnly,
            operation,
        }));
    }

    if attribute.attribute_type != AttributeType::Complex {
        return Ok(());
    }

    if attribute.multi_valued {
        let Some(values) = value.as_array() else {
            return Ok(());
        };
        for item in values {
            reject_read_only_sub_attributes(attribute, item, path, operation)?;
        }
    } else {
        reject_read_only_sub_attributes(attribute, value, path, operation)?;
    }
    Ok(())
}

fn reject_read_only_sub_attributes(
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
        reject_read_only_attribute(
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
            return Err(schema_error(SchemaSetError::Duplicate {
                schema: (*schema_id).to_owned(),
            }));
        }
    }

    let top_level_schemas = schema_ids
        .iter()
        .copied()
        .filter(|schema_id| registry.is_top_level_resource_schema(schema_id))
        .collect::<Vec<_>>();

    if top_level_schemas.is_empty() {
        return Err(schema_error(SchemaSetError::MissingTopLevel));
    }
    if top_level_schemas.len() > 1 {
        return Err(schema_error(SchemaSetError::AmbiguousTopLevel {
            schemas: top_level_schemas
                .into_iter()
                .map(ToOwned::to_owned)
                .collect(),
        }));
    }
    if schema_ids.contains(&crate::v2::ENTERPRISE_USER_SCHEMA)
        && !schema_ids.contains(&crate::v2::CORE_USER_SCHEMA)
    {
        return Err(schema_error(ExtensionError::MissingCoreSchema {
            extension_schema: crate::v2::ENTERPRISE_USER_SCHEMA.to_owned(),
            core_schema: crate::v2::CORE_USER_SCHEMA.to_owned(),
        }));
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
            return Err(schema_error(ExtensionError::MissingObject {
                schema: (*schema_id).to_owned(),
            }));
        }
    }

    let Some(top_level_schema) = top_level_schema else {
        return Ok(());
    };

    for extension_schema_id in &extension_schema_ids {
        if !registry.resource_type_allows_extension(top_level_schema, extension_schema_id) {
            return Err(schema_error(ExtensionError::WrongApplicability {
                resource_schema: top_level_schema.to_owned(),
                extension_schema: (*extension_schema_id).to_owned(),
            }));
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
            return Err(schema_error(ExtensionError::MissingRequiredSchema {
                resource_schema: top_level_schema.to_owned(),
                extension_schema: extension.schema.clone(),
            }));
        }
        if !resource.contains_key(&extension.schema) {
            return Err(schema_error(ExtensionError::MissingObject {
                schema: extension.schema.clone(),
            }));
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
        schema_error(AttributeError::Type {
            path: schema_id.to_owned(),
            expected: JsonValueKind::Object,
            actual: JsonValueKind::of(value),
        })
    })?;

    for attribute in &schema.attributes {
        let path = format!("{schema_id}.{}", attribute.name);
        match object.get(&attribute.name) {
            Some(value) if !value.is_null() => validate_attribute(attribute, value, &path)?,
            Some(_) | None if enforce_required && attribute.required => {
                return Err(schema_error(AttributeError::MissingRequired { path }));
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
                return Err(schema_error(AttributeError::Unknown {
                    path: format!("{schema_id}.{key}"),
                }));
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

    ETag::parse(version).map_err(|source| {
        schema_error(AttributeError::ETag {
            path: format!("{schema_id}.meta.version"),
            source: Box::new(source),
        })
    })?;
    Ok(())
}

fn validate_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
) -> Result<(), ScimError> {
    if attribute.multi_valued {
        let values = value.as_array().ok_or_else(|| {
            schema_error(AttributeError::Cardinality {
                path: path.to_owned(),
                multi_valued: true,
                actual: JsonValueKind::of(value),
            })
        })?;
        let mut primary_count = 0usize;
        for item in values {
            validate_single_attribute(attribute, item, path)?;
            if item
                .get("primary")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
            {
                primary_count += 1;
            }
        }
        if primary_count > 1 {
            return Err(schema_error(AttributeError::PrimaryCardinality {
                path: path.to_owned(),
                maximum: 1,
                actual: primary_count,
            }));
        }
    } else {
        validate_single_attribute(attribute, value, path)?;
    }
    Ok(())
}

fn validate_single_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
) -> Result<(), ScimError> {
    match attribute.attribute_type {
        AttributeType::String | AttributeType::Reference => {
            let value = value.as_str().ok_or_else(|| {
                schema_error(AttributeError::Type {
                    path: path.to_owned(),
                    expected: JsonValueKind::String,
                    actual: JsonValueKind::of(value),
                })
            })?;
            validate_canonical(attribute, value, path)?;
        }
        AttributeType::Binary => {
            let value = value.as_str().ok_or_else(|| {
                schema_error(AttributeError::Type {
                    path: path.to_owned(),
                    expected: JsonValueKind::String,
                    actual: JsonValueKind::of(value),
                })
            })?;
            validate_base64(value, path)?;
            validate_canonical(attribute, value, path)?;
        }
        AttributeType::Boolean => {
            if !value.is_boolean() {
                return Err(schema_error(AttributeError::Type {
                    path: path.to_owned(),
                    expected: JsonValueKind::Boolean,
                    actual: JsonValueKind::of(value),
                }));
            }
        }
        AttributeType::Decimal => {
            if !value.is_number() {
                return Err(schema_error(AttributeError::Type {
                    path: path.to_owned(),
                    expected: JsonValueKind::Number,
                    actual: JsonValueKind::of(value),
                }));
            }
        }
        AttributeType::Integer => {
            if value.as_i64().is_none() && value.as_u64().is_none() {
                return Err(schema_error(AttributeError::Integer {
                    path: path.to_owned(),
                }));
            }
        }
        AttributeType::DateTime => {
            let value = value.as_str().ok_or_else(|| {
                schema_error(AttributeError::Type {
                    path: path.to_owned(),
                    expected: JsonValueKind::String,
                    actual: JsonValueKind::of(value),
                })
            })?;
            time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
                .map_err(|source| {
                    schema_error(AttributeError::DateTime {
                        path: path.to_owned(),
                        source,
                    })
                })?;
        }
        AttributeType::Complex => validate_complex_attribute(attribute, value, path)?,
    }
    Ok(())
}

fn validate_complex_attribute(
    attribute: &SchemaAttribute,
    value: &serde_json::Value,
    path: &str,
) -> Result<(), ScimError> {
    let object = value.as_object().ok_or_else(|| {
        schema_error(AttributeError::Type {
            path: path.to_owned(),
            expected: JsonValueKind::Object,
            actual: JsonValueKind::of(value),
        })
    })?;

    for sub_attribute in &attribute.sub_attributes {
        let sub_path = format!("{path}.{}", sub_attribute.name);
        match object.get(&sub_attribute.name) {
            Some(value) if !value.is_null() => {
                validate_attribute(sub_attribute, value, &sub_path)?;
            }
            Some(_) | None if sub_attribute.required => {
                return Err(schema_error(AttributeError::MissingRequired {
                    path: sub_path,
                }));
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
                return Err(schema_error(AttributeError::Unknown {
                    path: format!("{path}.{key}"),
                }));
            }
        }
    }

    Ok(())
}

fn validate_canonical(
    attribute: &SchemaAttribute,
    value: &str,
    path: &str,
) -> Result<(), ScimError> {
    if !attribute.canonical_values.is_empty() && !matches_canonical_value(attribute, value) {
        return Err(schema_error(AttributeError::CanonicalValue {
            path: path.to_owned(),
        }));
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

fn validate_base64(value: &str, path: &str) -> Result<(), ScimError> {
    if is_base64_or_base64url(value) {
        return Ok(());
    }
    Err(schema_error(AttributeError::Base64 {
        path: path.to_owned(),
    }))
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
