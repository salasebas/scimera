//! SCIM schema attribute metadata.

use crate::v2::schema::{Mutability, Returned, Uniqueness};

/// SCIM schema attribute type.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AttributeType {
    /// String attribute.
    String,
    /// Boolean attribute.
    Boolean,
    /// Decimal number.
    Decimal,
    /// Integer number.
    Integer,
    /// DateTime string.
    ///
    /// Serializes as `dateTime`. Deserialization also accepts `datetime`, which
    /// `scimera` 0.1.0 and `scim-rs` 0.2.0 wrote.
    #[serde(alias = "datetime")]
    DateTime,
    /// Binary string.
    Binary,
    /// Reference URI.
    Reference,
    /// Complex attribute.
    Complex,
}

/// SCIM schema attribute definition.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaAttribute {
    /// Attribute name.
    pub name: String,
    /// Attribute type.
    #[serde(rename = "type")]
    pub attribute_type: AttributeType,
    /// Whether the attribute is multi-valued.
    pub multi_valued: bool,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the attribute is required.
    pub required: bool,
    /// Canonical values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub canonical_values: Vec<String>,
    /// Whether string comparisons are case-exact.
    pub case_exact: bool,
    /// Mutability characteristic.
    pub mutability: Mutability,
    /// Returned characteristic.
    pub returned: Returned,
    /// Uniqueness characteristic.
    pub uniqueness: Uniqueness,
    /// Sub-attributes for complex values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_attributes: Vec<SchemaAttribute>,
    /// Reference types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_types: Vec<String>,
}

impl SchemaAttribute {
    /// Starts an attribute builder with the RFC 7643 section 2.2 defaults.
    ///
    /// `Reference` and `Binary` attributes start with `case_exact` set, because
    /// sections 2.3.6 and 2.3.7 define both types as case exact.
    #[must_use]
    pub fn builder(
        name: impl Into<String>,
        attribute_type: AttributeType,
    ) -> SchemaAttributeBuilder {
        SchemaAttributeBuilder {
            attribute: Self {
                name: name.into(),
                attribute_type,
                multi_valued: false,
                description: None,
                required: false,
                canonical_values: Vec::new(),
                case_exact: matches!(
                    attribute_type,
                    AttributeType::Reference | AttributeType::Binary
                ),
                mutability: Mutability::ReadWrite,
                returned: Returned::Default,
                uniqueness: Uniqueness::None,
                sub_attributes: Vec::new(),
                reference_types: Vec::new(),
            },
        }
    }

    pub(crate) fn sub_attribute(&self, name: &str) -> Option<&Self> {
        self.sub_attributes
            .iter()
            .find(|sub_attribute| sub_attribute.name == name)
    }
}

/// Builder for [`SchemaAttribute`].
#[derive(Debug)]
pub struct SchemaAttributeBuilder {
    attribute: SchemaAttribute,
}

impl SchemaAttributeBuilder {
    /// Marks attribute as multi-valued.
    #[must_use]
    pub fn multi_valued(mut self, value: bool) -> Self {
        self.attribute.multi_valued = value;
        self
    }

    /// Sets required.
    #[must_use]
    pub fn required(mut self, value: bool) -> Self {
        self.attribute.required = value;
        self
    }

    /// Sets caseExact.
    #[must_use]
    pub fn case_exact(mut self, value: bool) -> Self {
        self.attribute.case_exact = value;
        self
    }

    /// Sets canonical values.
    #[must_use]
    pub fn canonical_values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.attribute.canonical_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Sets mutability.
    #[must_use]
    pub fn mutability(mut self, value: Mutability) -> Self {
        self.attribute.mutability = value;
        self
    }

    /// Sets returned characteristic.
    #[must_use]
    pub fn returned(mut self, value: Returned) -> Self {
        self.attribute.returned = value;
        self
    }

    /// Sets uniqueness.
    #[must_use]
    pub fn uniqueness(mut self, value: Uniqueness) -> Self {
        self.attribute.uniqueness = value;
        self
    }

    /// Adds a sub-attribute.
    #[must_use]
    pub fn sub_attribute(mut self, value: SchemaAttribute) -> Self {
        self.attribute.sub_attributes.push(value);
        self
    }

    /// Adds a reference type.
    #[must_use]
    pub fn reference_type(mut self, value: impl Into<String>) -> Self {
        self.attribute.reference_types.push(value.into());
        self
    }

    /// Builds the attribute.
    #[must_use]
    pub fn build(self) -> SchemaAttribute {
        self.attribute
    }
}
