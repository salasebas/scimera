//! User builder.

use crate::v2::{
    enterprise_user::EnterpriseUser,
    user::{Email, Name, User},
    ScimError,
};

/// Builder for [`User`].
#[derive(Debug, Default)]
pub struct UserBuilder {
    user: User,
}

impl UserBuilder {
    /// Sets the id.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.user.id = Some(id.into());
        self
    }

    /// Sets the external id.
    #[must_use]
    pub fn external_id(mut self, external_id: impl Into<String>) -> Self {
        self.user.external_id = Some(external_id.into());
        self
    }

    /// Sets the userName attribute.
    #[must_use]
    pub fn user_name(mut self, user_name: impl Into<String>) -> Self {
        self.user.user_name = Some(user_name.into());
        self
    }

    /// Sets whether the user is active.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.user.active = Some(active);
        self
    }

    /// Sets a structured name.
    #[must_use]
    pub fn name(mut self, name: Name) -> Self {
        self.user.name = Some(name);
        self
    }

    /// Sets display name.
    #[must_use]
    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.user.display_name = Some(display_name.into());
        self
    }

    /// Adds a work email with `value`.
    #[must_use]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.user.emails.push(Email {
            value: Some(value.into()),
            type_: Some("work".to_owned()),
            primary: None,
            display: None,
        });
        self
    }

    /// Adds an email object.
    #[must_use]
    pub fn email_attr(mut self, email: Email) -> Self {
        self.user.emails.push(email);
        self
    }

    /// Adds the EnterpriseUser extension.
    #[must_use]
    pub fn enterprise_user(mut self, extension: EnterpriseUser) -> Self {
        let value = serde_json::to_value(extension).unwrap_or(serde_json::Value::Null);
        let urn = crate::v2::ENTERPRISE_USER_SCHEMA.to_owned();
        if !self.user.schemas.iter().any(|schema| schema == &urn) {
            self.user.schemas.push(urn.clone());
        }
        self.user.extensions.insert(urn, value);
        self
    }

    /// Adds an arbitrary extension object.
    pub fn extension(
        mut self,
        urn: impl Into<String>,
        value: serde_json::Value,
    ) -> Result<Self, ScimError> {
        self.user.set_extension(urn, value)?;
        Ok(self)
    }

    /// Builds the user.
    pub fn build(self) -> Result<User, ScimError> {
        Ok(self.user)
    }
}
