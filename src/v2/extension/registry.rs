//! Extension registry.

use crate::v2::{Schema, SchemaRegistry, ScimError};

/// Registry for extension schema definitions.
#[derive(Debug, Clone, Default)]
pub struct ExtensionRegistry {
    registry: SchemaRegistry,
}

impl ExtensionRegistry {
    /// Creates a registry containing standard SCIM schemas.
    #[must_use]
    pub fn scim_v2() -> Self {
        Self {
            registry: SchemaRegistry::scim_v2(),
        }
    }

    /// Registers an extension schema.
    pub fn register(&mut self, schema: Schema) -> Result<(), ScimError> {
        self.registry.register_extension(schema)
    }

    /// Registers an extension schema and attaches it to a resource type.
    ///
    /// This delegates to [`SchemaRegistry::register_extension_for_resource`].
    pub fn register_extension_for_resource(
        &mut self,
        core_schema: &str,
        schema: Schema,
        required: bool,
    ) -> Result<(), ScimError> {
        self.registry
            .register_extension_for_resource(core_schema, schema, required)
    }

    /// Returns true when an extension is registered.
    #[must_use]
    pub fn contains(&self, urn: &str) -> bool {
        self.registry.contains(urn)
    }

    /// Returns the underlying schema registry.
    #[must_use]
    pub fn schema_registry(&self) -> &SchemaRegistry {
        &self.registry
    }
}
