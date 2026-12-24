//! User validation helpers.

use crate::v2::{error::AttributeError, ScimError, User};

fn attribute_error(reason: AttributeError) -> ScimError {
    crate::v2::error::SchemaError::from(reason).into()
}

/// Validates that at most one item in a multi-valued attribute is primary.
fn validate_primary_count<'a, T>(
    values: impl IntoIterator<Item = &'a T>,
    primary: impl Fn(&T) -> Option<bool>,
    attribute: &str,
) -> Result<(), ScimError>
where
    T: 'a,
{
    let primary_count = values
        .into_iter()
        .filter(|value| primary(value).unwrap_or(false))
        .count();
    if primary_count > 1 {
        return Err(attribute_error(AttributeError::PrimaryCardinality {
            path: attribute.to_owned(),
            maximum: 1,
            actual: primary_count,
        }));
    }
    Ok(())
}

/// Performs lightweight User validation.
pub(crate) fn validate_user(user: &User, require_user_name: bool) -> Result<(), ScimError> {
    if require_user_name && user.user_name.as_deref().is_none_or(str::is_empty) {
        return Err(attribute_error(AttributeError::MissingRequired {
            path: "User.userName".to_owned(),
        }));
    }
    validate_primary_count(&user.emails, |value| value.primary, "emails")?;
    validate_primary_count(&user.phone_numbers, |value| value.primary, "phoneNumbers")?;
    validate_primary_count(&user.ims, |value| value.primary, "ims")?;
    validate_primary_count(&user.photos, |value| value.primary, "photos")?;
    validate_primary_count(&user.addresses, |value| value.primary, "addresses")?;
    validate_primary_count(&user.entitlements, |value| value.primary, "entitlements")?;
    validate_primary_count(&user.roles, |value| value.primary, "roles")?;
    validate_primary_count(
        &user.x509_certificates,
        |value| value.primary,
        "x509Certificates",
    )?;

    if require_user_name {
        validate_type_values(
            user.emails
                .iter()
                .filter_map(|value| value.type_.as_deref()),
            &["work", "home", "other"],
            "emails.type",
        )?;
        validate_type_values(
            user.phone_numbers
                .iter()
                .filter_map(|value| value.type_.as_deref()),
            &["work", "home", "mobile", "fax", "pager", "other"],
            "phoneNumbers.type",
        )?;
        validate_type_values(
            user.photos
                .iter()
                .filter_map(|value| value.type_.as_deref()),
            &["photo", "thumbnail"],
            "photos.type",
        )?;
        validate_type_values(
            user.addresses
                .iter()
                .filter_map(|value| value.type_.as_deref()),
            &["work", "home", "other"],
            "addresses.type",
        )?;
    }

    Ok(())
}

/// Returns true when a string is usable as a simple email address.
///
/// This is intentionally a pragmatic provisioning policy helper, not a full
/// RFC 5322 validator and not a global SCIM requirement.
#[must_use]
pub fn is_usable_email_address(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() || value.contains(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
}

/// Checks that every email of a User has a usable address and that at most one
/// is primary.
///
/// Schema validation does not apply this rule. Use it when your product
/// provisions by email.
///
/// # Errors
///
/// Returns an error for the first email without a usable address, or when more
/// than one email is primary.
pub fn validate_email_values(user: &User) -> Result<(), ScimError> {
    validate_primary_count(&user.emails, |value| value.primary, "emails")?;
    for email in &user.emails {
        let Some(value) = email.value.as_deref() else {
            return Err(attribute_error(AttributeError::MissingRequired {
                path: "emails.value".to_owned(),
            }));
        };
        if !is_usable_email_address(value) {
            return Err(attribute_error(AttributeError::Policy {
                path: "emails.value".to_owned(),
                rule: "usableEmailAddress".to_owned(),
            }));
        }
    }
    Ok(())
}

/// Returns the canonical lowercased email identity for a User.
///
/// Selection order matches common provisioning adapters: primary email, first
/// email, then `userName`. The selected value must be a usable email address.
pub fn canonical_email_identity(user: &User) -> Result<String, ScimError> {
    let user_name = user
        .user_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            attribute_error(AttributeError::MissingRequired {
                path: "userName".to_owned(),
            })
        })?;
    validate_email_values(user)?;

    let selected = user
        .emails
        .iter()
        .find(|email| email.primary.unwrap_or(false))
        .and_then(|email| email.value.as_deref())
        .or_else(|| user.emails.first().and_then(|email| email.value.as_deref()))
        .unwrap_or(user_name)
        .trim();

    if !is_usable_email_address(selected) {
        return Err(attribute_error(AttributeError::Policy {
            path: "userName|emails.value".to_owned(),
            rule: "resolvesToUsableEmailAddress".to_owned(),
        }));
    }
    Ok(selected.to_ascii_lowercase())
}

fn validate_type_values<'a>(
    values: impl IntoIterator<Item = &'a str>,
    canonical: &[&str],
    attribute: &str,
) -> Result<(), ScimError> {
    for value in values {
        if !canonical.contains(&value) {
            return Err(attribute_error(AttributeError::CanonicalValue {
                path: attribute.to_owned(),
            }));
        }
    }
    Ok(())
}
