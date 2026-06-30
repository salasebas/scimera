//! SCIM User resource.

use indexmap::IndexMap;

use crate::v2::{
    constants::{CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA},
    user::{
        Address, Email, Entitlement, Im, Name, PhoneNumber, Photo, Role, UserBuilder,
        X509Certificate,
    },
    Meta,
};

/// User group membership reference returned on User resources.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMembership {
    /// Group identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Reference URI.
    #[serde(rename = "$ref", skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
    /// Display value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Membership type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// SCIM 2.0 User resource.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// Schema URNs active on this resource.
    pub schemas: Vec<String>,
    /// Server-assigned identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Client-assigned external id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// User name.
    #[serde(rename = "userName", skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Structured name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Nickname.
    #[serde(rename = "nickName", skip_serializing_if = "Option::is_none")]
    pub nick_name: Option<String>,
    /// Profile URL.
    #[serde(rename = "profileUrl", skip_serializing_if = "Option::is_none")]
    pub profile_url: Option<String>,
    /// Title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// User type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_type: Option<String>,
    /// Preferred language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_language: Option<String>,
    /// Locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Active flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Write-only password accepted on input and omitted from serialized responses.
    #[serde(skip_serializing)]
    pub password: Option<String>,
    /// Email addresses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emails: Vec<Email>,
    /// Phone numbers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phone_numbers: Vec<PhoneNumber>,
    /// Instant messaging handles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ims: Vec<Im>,
    /// Photos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photos: Vec<Photo>,
    /// Addresses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<Address>,
    /// Groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<GroupMembership>,
    /// Entitlements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entitlements: Vec<Entitlement>,
    /// Roles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<Role>,
    /// X.509 certificates.
    #[serde(
        rename = "x509Certificates",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub x509_certificates: Vec<X509Certificate>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Extension containers and unknown top-level fields.
    #[serde(flatten, default, skip_serializing_if = "IndexMap::is_empty")]
    pub extensions: IndexMap<String, serde_json::Value>,
}

impl Default for User {
    fn default() -> Self {
        Self {
            schemas: vec![CORE_USER_SCHEMA.to_owned()],
            id: None,
            external_id: None,
            user_name: None,
            name: None,
            display_name: None,
            nick_name: None,
            profile_url: None,
            title: None,
            user_type: None,
            preferred_language: None,
            locale: None,
            timezone: None,
            active: None,
            password: None,
            emails: Vec::new(),
            phone_numbers: Vec::new(),
            ims: Vec::new(),
            photos: Vec::new(),
            addresses: Vec::new(),
            groups: Vec::new(),
            entitlements: Vec::new(),
            roles: Vec::new(),
            x509_certificates: Vec::new(),
            meta: None,
            extensions: IndexMap::new(),
        }
    }
}

impl User {
    /// Starts a User builder.
    #[must_use]
    pub fn builder() -> UserBuilder {
        UserBuilder::default()
    }

    /// Returns the user id.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns the userName attribute.
    #[must_use]
    pub fn user_name(&self) -> Option<&str> {
        self.user_name.as_deref()
    }

    /// Adds an extension container to this resource.
    pub fn set_extension(
        &mut self,
        urn: impl Into<String>,
        value: serde_json::Value,
    ) -> Result<(), crate::v2::ScimError> {
        let urn = urn.into();
        if !self.schemas.iter().any(|schema| schema == &urn) {
            self.schemas.push(urn.clone());
        }
        self.extensions.insert(urn, value);
        Ok(())
    }

    /// Returns the standard EnterpriseUser extension when present.
    pub fn enterprise_user(
        &self,
    ) -> Result<Option<crate::v2::enterprise_user::EnterpriseUser>, crate::v2::ScimError> {
        self.extensions
            .get(ENTERPRISE_USER_SCHEMA)
            .map(|value| {
                serde_json::from_value(value.clone()).map_err(|error| {
                    crate::v2::ScimError::invalid_value(format!(
                        "invalid EnterpriseUser extension: {error}"
                    ))
                })
            })
            .transpose()
    }
}
