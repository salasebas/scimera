//! SCIM User resource.

use indexmap::IndexMap;

use crate::v2::user::{
    Address, Email, Entitlement, Im, Name, PhoneNumber, Photo, Role, UserBuilder, X509Certificate,
};
use crate::v2::{
    constants::{CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA},
    enterprise_user::EnterpriseUser,
    redaction::Redacted,
    ExternalId, Meta, ScimId,
};

/// User group membership reference returned on User resources.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMembership {
    /// Group identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ScimId>,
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
///
/// `Debug` redacts `password` and every value in `extensions`.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// Schema URNs active on this resource.
    pub schemas: Vec<String>,
    /// Server-assigned identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ScimId>,
    /// Client-assigned external id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<ExternalId>,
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
    /// Standard EnterpriseUser extension.
    #[serde(
        rename = "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User",
        skip_serializing_if = "Option::is_none"
    )]
    pub enterprise_user: Option<EnterpriseUser>,
    /// Custom extension containers and unknown top-level fields.
    #[serde(
        flatten,
        default,
        serialize_with = "serialize_custom_extensions",
        skip_serializing_if = "custom_extensions_is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

impl std::fmt::Debug for User {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            schemas,
            id,
            external_id,
            user_name,
            name,
            display_name,
            nick_name,
            profile_url,
            title,
            user_type,
            preferred_language,
            locale,
            timezone,
            active,
            password,
            emails,
            phone_numbers,
            ims,
            photos,
            addresses,
            groups,
            entitlements,
            roles,
            x509_certificates,
            meta,
            enterprise_user,
            extensions,
        } = self;
        formatter
            .debug_struct("User")
            .field("schemas", schemas)
            .field("id", id)
            .field("external_id", external_id)
            .field("user_name", user_name)
            .field("name", name)
            .field("display_name", display_name)
            .field("nick_name", nick_name)
            .field("profile_url", profile_url)
            .field("title", title)
            .field("user_type", user_type)
            .field("preferred_language", preferred_language)
            .field("locale", locale)
            .field("timezone", timezone)
            .field("active", active)
            .field("password", &password.as_ref().map(|_| Redacted))
            .field("emails", emails)
            .field("phone_numbers", phone_numbers)
            .field("ims", ims)
            .field("photos", photos)
            .field("addresses", addresses)
            .field("groups", groups)
            .field("entitlements", entitlements)
            .field("roles", roles)
            .field("x509_certificates", x509_certificates)
            .field("meta", meta)
            .field("enterprise_user", enterprise_user)
            .field("extensions", &RedactedExtensions(extensions))
            .finish()
    }
}

struct RedactedExtensions<'a>(&'a IndexMap<String, serde_json::Value>);

impl std::fmt::Debug for RedactedExtensions<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_map()
            .entries(self.0.keys().map(|key| (key, Redacted)))
            .finish()
    }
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
            enterprise_user: None,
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

    /// Parses a User from a JSON string without running schema validation.
    pub fn from_json_str(input: &str) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a User from JSON bytes without running schema validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a User from a JSON value without running schema validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this User to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this User to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Returns the user id.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_ref().map(ScimId::as_str)
    }

    /// Returns the externalId attribute.
    #[must_use]
    pub fn external_id(&self) -> Option<&str> {
        self.external_id.as_ref().map(ExternalId::as_str)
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
        if urn == ENTERPRISE_USER_SCHEMA {
            let extension = serde_json::from_value(value).map_err(|source| {
                crate::v2::ScimError::from(crate::v2::error::SchemaError::from(
                    crate::v2::error::ExtensionError::Decode {
                        schema: ENTERPRISE_USER_SCHEMA.to_owned(),
                        source,
                    },
                ))
            })?;
            self.set_enterprise_user(extension);
            return Ok(());
        }
        if !self.schemas.iter().any(|schema| schema == &urn) {
            self.schemas.push(urn.clone());
        }
        self.extensions.insert(urn, value);
        Ok(())
    }

    /// Returns a custom extension container by schema URN.
    #[must_use]
    pub fn extension(&self, urn: &str) -> Option<&serde_json::Value> {
        self.extensions.get(urn)
    }

    /// Removes an extension container by schema URN.
    pub fn remove_extension(&mut self, urn: &str) -> Option<serde_json::Value> {
        if urn == ENTERPRISE_USER_SCHEMA {
            let typed_extension = self
                .enterprise_user
                .take()
                .and_then(|extension| serde_json::to_value(extension).ok());
            let raw_extension = self.extensions.shift_remove(ENTERPRISE_USER_SCHEMA);
            self.schemas
                .retain(|schema| schema != ENTERPRISE_USER_SCHEMA);
            return typed_extension.or(raw_extension);
        }
        self.schemas.retain(|schema| schema != urn);
        self.extensions.shift_remove(urn)
    }

    /// Returns the standard EnterpriseUser extension when present.
    #[must_use]
    pub fn enterprise_user(&self) -> Option<&EnterpriseUser> {
        self.enterprise_user.as_ref()
    }

    /// Returns a mutable standard EnterpriseUser extension when present.
    #[must_use]
    pub fn enterprise_user_mut(&mut self) -> Option<&mut EnterpriseUser> {
        self.enterprise_user.as_mut()
    }

    /// Sets the standard EnterpriseUser extension.
    pub fn set_enterprise_user(&mut self, extension: EnterpriseUser) {
        let urn = ENTERPRISE_USER_SCHEMA.to_owned();
        if !self.schemas.iter().any(|schema| schema == &urn) {
            self.schemas.push(urn);
        }
        self.enterprise_user = Some(extension);
        self.extensions.shift_remove(ENTERPRISE_USER_SCHEMA);
    }

    /// Removes the standard EnterpriseUser extension.
    pub fn clear_enterprise_user(&mut self) {
        self.enterprise_user = None;
        self.extensions.shift_remove(ENTERPRISE_USER_SCHEMA);
        self.schemas
            .retain(|schema| schema != ENTERPRISE_USER_SCHEMA);
    }
}

fn custom_extensions_is_empty(extensions: &IndexMap<String, serde_json::Value>) -> bool {
    extensions
        .keys()
        .all(|schema| schema == ENTERPRISE_USER_SCHEMA)
}

fn serialize_custom_extensions<S>(
    extensions: &IndexMap<String, serde_json::Value>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    use serde::ser::SerializeMap;

    let count = extensions
        .keys()
        .filter(|schema| schema.as_str() != ENTERPRISE_USER_SCHEMA)
        .count();
    let mut map = serializer.serialize_map(Some(count))?;
    for (schema, value) in extensions
        .iter()
        .filter(|(schema, _)| schema.as_str() != ENTERPRISE_USER_SCHEMA)
    {
        map.serialize_entry(schema, value)?;
    }
    map.end()
}
