//! Discovery responses built from the configured registry and limits.

use crate::v2::{ListResponse, ResourceType, Schema, Scim, ServiceProviderConfigBuilder};

impl Scim {
    /// Builds the `/Schemas` response from the registered schemas.
    #[must_use]
    pub fn schemas_response(&self) -> ListResponse<Schema> {
        ListResponse::complete(self.registry().schemas().cloned().collect())
    }

    /// Builds the `/ResourceTypes` response from the registered resource types.
    #[must_use]
    pub fn resource_types_response(&self) -> ListResponse<ResourceType> {
        ListResponse::complete(self.registry().resource_types().cloned().collect())
    }

    /// Starts the `/ServiceProviderConfig` response.
    ///
    /// It advertises nothing until you enable what the service implements.
    /// Bulk and filter support carry the limits that this value enforces.
    ///
    /// ```
    /// use scimera::v2::{AuthenticationScheme, Scim};
    ///
    /// let scim = Scim::default();
    /// let config = scim
    ///     .service_provider_config()
    ///     .patch_supported()
    ///     .filter_supported()
    ///     .authentication_scheme(AuthenticationScheme::oauth_bearer())
    ///     .build();
    ///
    /// assert_eq!(config.filter.max_results, scim.limits().max_search_results);
    /// assert!(!config.bulk.supported);
    /// ```
    #[must_use]
    pub fn service_provider_config(&self) -> ServiceProviderConfigBuilder {
        ServiceProviderConfigBuilder::new(self.limits())
    }
}
