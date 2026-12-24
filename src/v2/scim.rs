//! The configured SCIM entry point.

use std::sync::Arc;

use crate::v2::{SchemaRegistry, ScimLimits};

/// A schema registry and protocol limits, shared by every SCIM operation.
///
/// Build one value when the service starts and parse every request with it.
/// [`Patch`](crate::v2::Patch), [`Query`](crate::v2::Query), and
/// [`Bulk`](crate::v2::Bulk) keep the configuration that parsed them, so a
/// later step cannot fall back to the standard schemas or the default limits.
///
/// `Scim` is immutable. Clones share the registry, so they are cheap. It
/// performs no I/O: the caller authenticates, authorizes, and stores.
///
/// ```
/// use scimera::v2::{Scim, User};
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let scim = Scim::default();
/// let mut user: User = scim.create(
///     r#"{"schemas":["urn:ietf:params:scim:schemas:core:2.0:User"],"userName":"ada"}"#,
/// )?;
///
/// scim.patch(
///     r#"{
///         "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
///         "Operations": [{"op": "replace", "path": "active", "value": false}]
///     }"#,
/// )?
/// .apply(&mut user)?;
///
/// assert_eq!(user.active, Some(false));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Scim {
    registry: Arc<SchemaRegistry>,
    limits: ScimLimits,
}

impl Scim {
    /// Uses `registry` with [`ScimLimits::default`].
    ///
    /// [`Scim::default`] uses the standard SCIM schemas.
    #[must_use]
    pub fn new(registry: SchemaRegistry) -> Self {
        Self {
            registry: Arc::new(registry),
            limits: ScimLimits::default(),
        }
    }

    /// Replaces the protocol limits.
    #[must_use]
    pub const fn with_limits(mut self, limits: ScimLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Returns the schema registry.
    #[must_use]
    pub fn registry(&self) -> &SchemaRegistry {
        &self.registry
    }

    /// Returns the protocol limits.
    #[must_use]
    pub const fn limits(&self) -> ScimLimits {
        self.limits
    }
}
