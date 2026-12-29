//! Preparation of attribute strings before comparison (RFC 7644 sections 5 and
//! 7.8).

mod precis;

use std::{borrow::Cow, fmt};

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};

use crate::v2::{
    error::{FilterError, ResourceError},
    redaction::Redacted,
    schema::{AttributeType, SchemaAttribute},
    SchemaRegistry, Scim, ScimError, ScimPath, CORE_USER_SCHEMA,
};

const USER_NAME: &str = "userName";
const PASSWORD: &str = "password";

/// How the strings of one attribute are prepared before comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StringPreparation {
    UserName,
    Password,
    CaseInsensitive,
    CaseExact,
    Unchanged,
}

impl StringPreparation {
    /// `schema` defines the attribute. `path` runs from its top-level attribute
    /// to the compared one. `None` means that the type has no text to compare.
    pub(crate) fn for_attribute(schema: &str, path: &[&SchemaAttribute]) -> Option<Self> {
        let (attribute, parents) = path.split_last()?;
        let is_core_user_attribute = |name: &str| {
            parents.is_empty()
                && schema == CORE_USER_SCHEMA
                && attribute.name.eq_ignore_ascii_case(name)
        };
        match attribute.attribute_type {
            AttributeType::String if is_core_user_attribute(USER_NAME) => Some(Self::UserName),
            AttributeType::String if is_core_user_attribute(PASSWORD) => Some(Self::Password),
            AttributeType::String if attribute.case_exact => Some(Self::CaseExact),
            AttributeType::String => Some(Self::CaseInsensitive),
            AttributeType::Reference | AttributeType::Binary => Some(Self::Unchanged),
            AttributeType::Boolean
            | AttributeType::Decimal
            | AttributeType::Integer
            | AttributeType::DateTime
            | AttributeType::Complex => None,
        }
    }

    /// Returns the text to compare. Every string has one.
    pub(crate) fn key(self, value: &str) -> Cow<'_, str> {
        match self {
            Self::UserName => Cow::Owned(user_name_key(value)),
            Self::Password => {
                precis::enforce_password(value).map_or(Cow::Borrowed(value), Cow::Owned)
            }
            Self::CaseInsensitive => Cow::Owned(fold_case(value)),
            Self::CaseExact => ComposingNormalizerBorrowed::new_nfc().normalize(value),
            Self::Unchanged => Cow::Borrowed(value),
        }
    }
}

/// A rejected name keeps its own spelling when its mapped form is a valid name,
/// so it never shares the key of an accepted one.
fn user_name_key(value: &str) -> String {
    if let Ok(prepared) = precis::enforce_user_name(value) {
        return prepared;
    }
    let mapped = precis::map_user_name(value);
    if precis::enforce_user_name(&mapped).is_ok() {
        value.to_owned()
    } else {
        mapped
    }
}

fn fold_case(value: &str) -> String {
    let case_mapper = CaseMapperBorrowed::new();
    let folded = DecomposingNormalizerBorrowed::new_nfd()
        .normalize_iter(value.chars())
        .map(|c| case_mapper.simple_fold(c));
    ComposingNormalizerBorrowed::new_nfc()
        .normalize_iter(folded)
        .collect()
}

/// A `userName` prepared for lookup and uniqueness checks.
///
/// It holds the result of the `UsernameCaseMapped` profile of
/// [RFC 7613 section 3.2](https://www.rfc-editor.org/rfc/rfc7613#section-3.2),
/// which [RFC 7644 section 5](https://www.rfc-editor.org/rfc/rfc7644#section-5)
/// requires. Two names are the same when their prepared forms are equal. The
/// order is by code point, which is Scimera policy.
///
/// Store it next to the submitted `userName`, not in place of it. Recompute
/// stored values when a Scimera release moves to a new Unicode version.
///
/// ```
/// use scimera::v2::PreparedUserName;
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// assert_eq!(PreparedUserName::new("JOSÉ")?, PreparedUserName::new("josé")?);
/// assert!(PreparedUserName::new("josé ").is_err());
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PreparedUserName(String);

impl PreparedUserName {
    /// Prepares `user_name`.
    ///
    /// Runs of spaces between the parts of a name are kept. The length has no
    /// limit here and the cost is linear in it. Bound the body in the transport.
    ///
    /// # Errors
    ///
    /// Returns [`ResourceError::InvalidValue`] when the profile rejects the
    /// name. It rejects an empty name, a leading or trailing space, symbols,
    /// controls, unassigned code points, and mixed text directions within one
    /// part. The error does not contain the name.
    pub fn new(user_name: &str) -> Result<Self, ScimError> {
        precis::enforce_user_name(user_name)
            .map(Self)
            .map_err(|_| rejected(USER_NAME))
    }

    /// Returns the prepared name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the prepared name as an owned string.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// A clear-text `password` prepared for hashing or for a password check.
///
/// It holds the result of the `OpaqueString` profile of
/// [RFC 7613 section 4.2](https://www.rfc-editor.org/rfc/rfc7613#section-4.2),
/// which [RFC 7643 section 4.1.1](https://www.rfc-editor.org/rfc/rfc7643#section-4.1.1)
/// requires before a password is hashed or compared. Case, width, and the number
/// of spaces are kept.
///
/// Pass it to your password hash, both when you store a password and when you
/// check one. Debug output hides it.
///
/// ```
/// use scimera::v2::PreparedPassword;
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let password = PreparedPassword::new("correct\u{a0}horse")?;
/// assert_eq!(password.as_str(), "correct horse");
/// # Ok(())
/// # }
/// ```
pub struct PreparedPassword(String);

impl PreparedPassword {
    /// Prepares `password`.
    ///
    /// The length has no limit here and the cost is linear in it. Bound the body
    /// in the transport.
    ///
    /// # Errors
    ///
    /// Returns [`ResourceError::InvalidValue`] when the profile rejects the
    /// password. It rejects an empty password, controls, private use code
    /// points, and unassigned ones. Reject the write, or treat a password check
    /// as failed. The error does not contain the password.
    pub fn new(password: &str) -> Result<Self, ScimError> {
        precis::enforce_password(password)
            .map(Self)
            .map_err(|_| rejected(PASSWORD))
    }

    /// Returns the prepared password in clear text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PreparedPassword {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("PreparedPassword")
            .field(&Redacted)
            .finish()
    }
}

fn rejected(attribute: &str) -> ScimError {
    ResourceError::InvalidValue {
        path: attribute.to_owned(),
    }
    .into()
}

impl Scim {
    /// Returns the text to compare for one `value` of the attribute at `path`.
    ///
    /// Compute it for both sides. Compare the keys for equality, for substrings,
    /// and by code point for order. `schema` is the URN of the schema that
    /// defines the attribute. A `path` that carries a URN uses that one instead.
    ///
    /// | Attribute | Key |
    /// |---|---|
    /// | `userName` of the core User | The [`PreparedUserName`] text. A name that the profile rejects gets a key that no accepted name has |
    /// | String with `caseExact` false | Case folded and composed (NFC) |
    /// | String with `caseExact` true | Composed (NFC) |
    /// | Reference or Binary | Unchanged, whatever `caseExact` says |
    ///
    /// The case folding and the order are Scimera policy, because the RFCs name
    /// no algorithm. Accents count, `ß` differs from `ss`, and `é` sorts after
    /// `z`.
    ///
    /// Every value has a key, so this is not a validity check. Use
    /// [`PreparedUserName::new`] before you store a name. Recompute stored keys
    /// when a Scimera release moves to a new Unicode version.
    ///
    /// ```
    /// use scimera::v2::{Scim, ScimPath, CORE_USER_SCHEMA};
    ///
    /// # fn main() -> Result<(), scimera::v2::ScimError> {
    /// let scim = Scim::default();
    /// let family_name = ScimPath::parse("name.familyName")?;
    /// let key = |value| scim.comparison_key(CORE_USER_SCHEMA, &family_name, value);
    ///
    /// assert_eq!(key("ΝΙΚΟΣ")?, key("νικος")?);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`FilterError::UnknownAttribute`] when the schema does not define
    /// the attribute, and [`FilterError::AttributeTypeMismatch`] when it has no
    /// text to compare. For a complex attribute, name the sub-attribute, such as
    /// `emails.value`. `password` also fails, because its clear text must not
    /// reach a query. Use [`PreparedPassword`] for password checks.
    pub fn comparison_key<'a>(
        &self,
        schema: &str,
        path: &ScimPath,
        value: &'a str,
    ) -> Result<Cow<'a, str>, ScimError> {
        let (schema, attributes) = attributes_along_path(self.registry(), schema, path)
            .ok_or_else(|| FilterError::UnknownAttribute {
                path: path.to_string(),
            })?;
        match StringPreparation::for_attribute(schema, &attributes) {
            Some(StringPreparation::Password) => Err(not_comparable(path, "password")),
            Some(preparation) => Ok(preparation.key(value)),
            None => Err(not_comparable(path, "attribute without text")),
        }
    }
}

fn not_comparable(path: &ScimPath, actual: &'static str) -> ScimError {
    FilterError::AttributeTypeMismatch {
        path: path.to_string(),
        expected: "String, Reference, or Binary attribute",
        actual,
    }
    .into()
}

/// Matches attribute names without case, as RFC 7643 section 2.1 requires.
fn attributes_along_path<'a>(
    registry: &'a SchemaRegistry,
    schema: &str,
    path: &ScimPath,
) -> Option<(&'a str, Vec<&'a SchemaAttribute>)> {
    let components = path.schema_components();
    let (schema, names) = match components.split_first() {
        Some((urn, names)) if path.is_schema_qualified() => (urn.as_str(), names),
        _ => (schema, components.as_slice()),
    };
    let schema = registry.get(schema)?;
    let mut candidates = schema.attributes.as_slice();
    let mut attributes = Vec::with_capacity(names.len());
    for name in names {
        let attribute = candidates
            .iter()
            .find(|attribute| attribute.name.eq_ignore_ascii_case(name))?;
        candidates = &attribute.sub_attributes;
        attributes.push(attribute);
    }
    Some((&schema.id, attributes))
}

#[cfg(test)]
mod tests {
    use super::{precis, StringPreparation};

    fn assert_keys_are_stable_and_disjoint(first: u32, last: u32) {
        for c in (first..=last).filter_map(char::from_u32) {
            for value in [format!("{c}"), format!("a{c}"), format!("{c}\u{301}")] {
                let key = StringPreparation::UserName.key(&value);
                if let Ok(prepared) = precis::enforce_user_name(&value) {
                    assert_eq!(prepared, key, "{value:?}");
                    assert_eq!(precis::enforce_user_name(&key), Ok(prepared), "{value:?}");
                } else if key != value {
                    assert!(precis::enforce_user_name(&key).is_err(), "{value:?}");
                }
                if let Ok(prepared) = precis::enforce_password(&value) {
                    assert_eq!(
                        precis::enforce_password(&prepared),
                        Ok(prepared),
                        "{value:?}"
                    );
                }
                let folded = StringPreparation::CaseInsensitive.key(&value);
                if folded != value {
                    assert_eq!(
                        StringPreparation::CaseInsensitive.key(&folded),
                        folded,
                        "{value:?}"
                    );
                }
            }
        }
    }

    macro_rules! sweep {
        ($($name:ident: $first:literal, $last:literal;)*) => {
            $(#[test]
            fn $name() {
                assert_keys_are_stable_and_disjoint($first, $last);
            })*
        };
    }

    sweep! {
        start_of_plane_0: 0x0, 0x7FFF;
        end_of_plane_0: 0x8000, 0xFFFF;
        start_of_plane_1: 0x1_0000, 0x1_7FFF;
        end_of_plane_1: 0x1_8000, 0x1_FFFF;
        start_of_plane_2: 0x2_0000, 0x2_7FFF;
        end_of_plane_2: 0x2_8000, 0x2_FFFF;
        start_of_plane_3: 0x3_0000, 0x3_7FFF;
        end_of_plane_3: 0x3_8000, 0x3_FFFF;
        planes_4_and_5: 0x4_0000, 0x5_FFFF;
        planes_6_and_7: 0x6_0000, 0x7_FFFF;
        planes_8_and_9: 0x8_0000, 0x9_FFFF;
        planes_10_and_11: 0xA_0000, 0xB_FFFF;
        planes_12_and_13: 0xC_0000, 0xD_FFFF;
        planes_14_and_15: 0xE_0000, 0xF_FFFF;
        plane_16: 0x10_0000, 0x10_FFFF;
    }

    #[test]
    fn a_password_key_is_the_prepared_password_or_the_value() {
        assert_eq!(StringPreparation::Password.key("a\u{A0}B"), "a B");
        assert_eq!(StringPreparation::Password.key("a\u{A0}\t"), "a\u{A0}\t");
    }
}
