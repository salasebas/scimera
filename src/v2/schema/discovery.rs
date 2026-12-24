//! Discovery responses built from the configured registry and limits.

use crate::v2::{
    ListResponse, ResourceType, Schema, Scim, ServiceProviderConfig, ServiceProviderConfigBuilder,
};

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

    /// Starts the `/ServiceProviderConfig` response with the Bulk and filter
    /// limits that this value enforces.
    ///
    /// The other capabilities come from [`ServiceProviderConfig::default`],
    /// which advertises PATCH, Bulk, filter, sort, and ETag. Turn off what the
    /// service does not implement.
    #[must_use]
    pub fn service_provider_config(&self) -> ServiceProviderConfigBuilder {
        let limits = self.limits();
        ServiceProviderConfig::builder()
            .bulk_supported(limits.max_bulk_operations, limits.max_bulk_payload_size)
            .filter_supported(limits.max_search_results)
    }
}
