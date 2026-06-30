//! Compatibility normalization for real-world SCIM payloads.

use serde_json::Value;

use crate::v2::CompatibilityProfile;

const MULTI_VALUED_ATTRIBUTES: &[&str] = &[
    "emails",
    "phoneNumbers",
    "ims",
    "photos",
    "addresses",
    "groups",
    "entitlements",
    "roles",
    "x509Certificates",
    "members",
];

const PRIMARY_ATTRIBUTES: &[&str] = &[
    "emails",
    "phoneNumbers",
    "ims",
    "photos",
    "addresses",
    "entitlements",
    "roles",
    "x509Certificates",
];

/// Normalizes a resource JSON value for a compatibility profile.
pub fn normalize_resource_for_profile(value: &mut Value, profile: &CompatibilityProfile) {
    match profile {
        CompatibilityProfile::StrictRfc => {}
        CompatibilityProfile::Okta => crate::v2::compat::okta::normalize(value),
        CompatibilityProfile::MicrosoftEntra => crate::v2::compat::entra::normalize(value),
        CompatibilityProfile::GoogleWorkspace => crate::v2::compat::google::normalize(value),
        CompatibilityProfile::OneLogin => crate::v2::compat::onelogin::normalize(value),
        CompatibilityProfile::Custom(_) => normalize_null_multi_valued_attributes(value),
    }
}

pub(super) fn normalize_null_multi_valued_attributes(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    for attribute in MULTI_VALUED_ATTRIBUTES {
        if object.get(*attribute).is_some_and(Value::is_null) {
            object.insert((*attribute).to_owned(), Value::Array(Vec::new()));
        }
    }
}

pub(super) fn normalize_string_primary_values(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    for attribute in PRIMARY_ATTRIBUTES {
        let Some(Value::Array(values)) = object.get_mut(*attribute) else {
            continue;
        };
        for item in values {
            let Some(item) = item.as_object_mut() else {
                continue;
            };
            let Some(primary) = item.get_mut("primary") else {
                continue;
            };
            if let Some(value) = primary.as_str().and_then(parse_bool_string) {
                *primary = Value::Bool(value);
            }
        }
    }
}

fn parse_bool_string(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}
