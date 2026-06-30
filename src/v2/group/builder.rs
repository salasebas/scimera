//! Group builder.

use crate::v2::{group::Member, ExternalId, Group, ScimError, ScimId};

/// Builder for [`Group`].
#[derive(Debug, Default)]
pub struct GroupBuilder {
    group: Group,
}

impl GroupBuilder {
    /// Sets the id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ScimId>) -> Self {
        self.group.id = Some(id.into());
        self
    }

    /// Sets the external id.
    #[must_use]
    pub fn external_id(mut self, external_id: impl Into<ExternalId>) -> Self {
        self.group.external_id = Some(external_id.into());
        self
    }

    /// Sets displayName.
    #[must_use]
    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.group.display_name = Some(display_name.into());
        self
    }

    /// Adds a member by value.
    #[must_use]
    pub fn member(mut self, value: impl Into<ScimId>) -> Self {
        self.group.members.push(Member {
            value: Some(value.into()),
            ref_: None,
            display: None,
            type_: Some("User".to_owned()),
        });
        self
    }

    /// Adds a member object.
    #[must_use]
    pub fn member_attr(mut self, member: Member) -> Self {
        self.group.members.push(member);
        self
    }

    /// Builds the group.
    pub fn build(self) -> Result<Group, ScimError> {
        Ok(self.group)
    }
}
