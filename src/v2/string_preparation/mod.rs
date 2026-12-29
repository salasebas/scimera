//! Preparation of attribute strings before comparison (RFC 7644 sections 5 and
//! 7.8).

mod precis;

use std::{borrow::Cow, fmt};

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};

use crate::v2::{
    error::{FilterError, ResourceError},
    filter::evaluate::attribute_type_name,
    redaction::Redacted,
    schema::{AttributeType, SchemaAttribute},
    SchemaRegistry, Scim, ScimError, ScimPath, CORE_USER_SCHEMA,
};

const USER_NAME: &str = "userName";
const PASSWORD: &str = "password";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StringPreparation {
    UserName,
    Password,
    CaseInsensitive,
    CaseExact,
    Unchanged,
}

impl StringPreparation {
    pub(crate) fn for_core_user_attribute(attribute: &SchemaAttribute) -> Option<Self> {
        if attribute.name.eq_ignore_ascii_case(PASSWORD) {
            return Some(Self::Password);
        }
        if attribute.name.eq_ignore_ascii_case(USER_NAME)
            && attribute.attribute_type == AttributeType::String
        {
            return Some(Self::UserName);
        }
        Self::for_attribute(attribute)
    }

    pub(crate) const fn for_attribute(attribute: &SchemaAttribute) -> Option<Self> {
        match attribute.attribute_type {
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

    pub(crate) fn key(self, value: &str) -> Cow<'_, str> {
        if value.is_ascii() {
            return match self {
                Self::UserName | Self::CaseInsensitive => Cow::Owned(value.to_ascii_lowercase()),
                Self::Password | Self::CaseExact | Self::Unchanged => Cow::Borrowed(value),
            };
        }
        self.unicode_key(value)
    }

    fn unicode_key(self, value: &str) -> Cow<'_, str> {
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
/// [RFC 7644 section 5](https://www.rfc-editor.org/rfc/rfc7644#section-5) requires
/// the username rules of RFC 7613 before names are compared. Scimera uses the
/// `UsernameCaseMapped` profile of
/// [section 3.2](https://www.rfc-editor.org/rfc/rfc7613#section-3.2), because
/// `userName` ignores case. Two names are the same when their prepared forms are
/// equal. The order is by code point, which is Scimera policy.
///
/// Store it next to the submitted `userName`, not in place of it. Recompute
/// stored values when the `icu_*` crates in your lockfile move to a new Unicode
/// version, which `cargo update` can do.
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
    /// name. It rejects an empty name, a leading or trailing space, controls,
    /// unassigned code points, and mixed text directions within one part. It also
    /// rejects most symbols, punctuation, and invisible code points outside ASCII.
    /// The error does not contain the name.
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
/// [RFC 7613 section 4.2](https://www.rfc-editor.org/rfc/rfc7613#section-4.2).
/// [RFC 7644 section 5](https://www.rfc-editor.org/rfc/rfc7644#section-5) requires
/// this preparation before a comparison, and
/// [RFC 7643 section 4.1.1](https://www.rfc-editor.org/rfc/rfc7643#section-4.1.1)
/// recommends it before hashing. Case, width, and the number of spaces are kept.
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
    /// password. It rejects an empty password, controls, private use and
    /// unassigned code points, and most invisible ones, such as the joiners in
    /// some emoji. Reject the write, or treat a password check as failed. The
    /// error does not contain the password.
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
    /// when the `icu_*` crates in your lockfile move to a new Unicode version,
    /// which `cargo update` can do.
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
    /// Returns [`FilterError::UnknownAttribute`] when the schema is not registered
    /// or does not define the attribute, and [`FilterError::AttributeTypeMismatch`] when it has no
    /// text to compare. For a complex attribute, name the sub-attribute, such as
    /// `emails.value`. `password` also fails, because its clear text must not
    /// reach a query. Use [`PreparedPassword`] for password checks.
    pub fn comparison_key<'a>(
        &self,
        schema: &str,
        path: &ScimPath,
        value: &'a str,
    ) -> Result<Cow<'a, str>, ScimError> {
        Ok(self.preparation_for_path(schema, path)?.key(value))
    }

    pub(crate) fn preparation_for_path(
        &self,
        schema: &str,
        path: &ScimPath,
    ) -> Result<StringPreparation, ScimError> {
        let unknown_attribute = || FilterError::UnknownAttribute {
            path: path.to_string(),
        };
        let (schema, attributes) =
            attributes_along_path(self.registry(), schema, path).ok_or_else(unknown_attribute)?;
        let attribute = *attributes.last().ok_or_else(unknown_attribute)?;
        let preparation = if attributes.len() == 1 && schema == CORE_USER_SCHEMA {
            StringPreparation::for_core_user_attribute(attribute)
        } else {
            StringPreparation::for_attribute(attribute)
        };
        let expected = match preparation {
            Some(StringPreparation::Password) => "attribute other than password",
            Some(preparation) => return Ok(preparation),
            None => "string, reference, or binary",
        };
        Err(FilterError::AttributeTypeMismatch {
            path: path.to_string(),
            expected,
            actual: attribute_type_name(attribute.attribute_type),
        }
        .into())
    }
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
        unassigned_planes: 0x4_0000, 0x4_00FF;
        plane_14: 0xE_0000, 0xE_FFFF;
        private_use_planes: 0xF_FF00, 0x10_00FF;
    }

    #[test]
    fn ascii_text_has_the_key_of_the_full_rules() {
        let ascii = || (0..=0x7F_u8).map(char::from);
        let pairs = ascii().flat_map(|first| ascii().map(move |second| format!("{first}{second}")));
        for value in pairs.chain([String::new(), "Foo  Bar".to_owned(), " A b ".to_owned()]) {
            for preparation in [
                StringPreparation::UserName,
                StringPreparation::Password,
                StringPreparation::CaseInsensitive,
                StringPreparation::CaseExact,
                StringPreparation::Unchanged,
            ] {
                assert_eq!(
                    preparation.key(&value),
                    preparation.unicode_key(&value),
                    "{preparation:?} {value:?}"
                );
            }
        }
    }

    #[test]
    fn a_password_key_is_the_prepared_password_or_the_value() {
        assert_eq!(StringPreparation::Password.key("a\u{A0}B"), "a B");
        assert_eq!(StringPreparation::Password.key("a\u{A0}\t"), "a\u{A0}\t");
    }
}
