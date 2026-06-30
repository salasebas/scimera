//! EnterpriseUser extension body.

use crate::v2::enterprise_user::Manager;

/// Standard EnterpriseUser extension.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseUser {
    /// Employee number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_number: Option<String>,
    /// Cost center.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center: Option<String>,
    /// Organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Division.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub division: Option<String>,
    /// Department.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,
    /// Manager reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<Manager>,
}

impl EnterpriseUser {
    /// Starts an EnterpriseUser builder.
    #[must_use]
    pub fn builder() -> EnterpriseUserBuilder {
        EnterpriseUserBuilder::default()
    }

    /// Parses an EnterpriseUser extension from a JSON string without running validation.
    pub fn from_json_str(input: &str) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses an EnterpriseUser extension from JSON bytes without running validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses an EnterpriseUser extension from a JSON value without running validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this EnterpriseUser extension to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this EnterpriseUser extension to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }
}

/// Builder for [`EnterpriseUser`].
#[derive(Debug, Default)]
pub struct EnterpriseUserBuilder {
    extension: EnterpriseUser,
}

impl EnterpriseUserBuilder {
    /// Sets employeeNumber.
    #[must_use]
    pub fn employee_number(mut self, value: impl Into<String>) -> Self {
        self.extension.employee_number = Some(value.into());
        self
    }

    /// Sets costCenter.
    #[must_use]
    pub fn cost_center(mut self, value: impl Into<String>) -> Self {
        self.extension.cost_center = Some(value.into());
        self
    }

    /// Sets organization.
    #[must_use]
    pub fn organization(mut self, value: impl Into<String>) -> Self {
        self.extension.organization = Some(value.into());
        self
    }

    /// Sets division.
    #[must_use]
    pub fn division(mut self, value: impl Into<String>) -> Self {
        self.extension.division = Some(value.into());
        self
    }

    /// Sets department.
    #[must_use]
    pub fn department(mut self, value: impl Into<String>) -> Self {
        self.extension.department = Some(value.into());
        self
    }

    /// Sets manager.
    #[must_use]
    pub fn manager(mut self, manager: Manager) -> Self {
        self.extension.manager = Some(manager);
        self
    }

    /// Builds the extension.
    #[must_use]
    pub fn build(self) -> EnterpriseUser {
        self.extension
    }
}
