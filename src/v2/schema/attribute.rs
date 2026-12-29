//! SCIM schema attribute metadata.

use serde::de::{
    value::MapAccessDeserializer, DeserializeSeed, IntoDeserializer, MapAccess, Visitor,
};

use crate::v2::schema::{Mutability, Returned, Uniqueness};

/// SCIM schema attribute type.
///
/// Deserialization ignores case, as RFC 7643 section 7 asks.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Serialize)]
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
    DateTime,
    /// Binary string.
    Binary,
    /// Reference URI.
    Reference,
    /// Complex attribute.
    Complex,
}

impl<'de> serde::Deserialize<'de> for AttributeType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        match value.to_ascii_lowercase().as_str() {
            "string" => Ok(Self::String),
            "boolean" => Ok(Self::Boolean),
            "decimal" => Ok(Self::Decimal),
            "integer" => Ok(Self::Integer),
            "datetime" => Ok(Self::DateTime),
            "binary" => Ok(Self::Binary),
            "reference" => Ok(Self::Reference),
            "complex" => Ok(Self::Complex),
            _ => Err(serde::de::Error::unknown_variant(
                &value,
                &[
                    "string",
                    "boolean",
                    "decimal",
                    "integer",
                    "dateTime",
                    "binary",
                    "reference",
                    "complex",
                ],
            )),
        }
    }
}

/// SCIM schema attribute definition.
///
/// Deserialization ignores case in member names, as RFC 7643 section 2.1 asks,
/// and gives an omitted characteristic the default that [`Self::builder`] uses.
/// Serialization omits `caseExact` and `uniqueness` from
/// a complex attribute, which has neither (RFC 7643 section 2.3.8).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(into = "AttributeDocument")]
pub struct SchemaAttribute {
    /// Attribute name.
    pub name: String,
    /// Attribute type.
    pub attribute_type: AttributeType,
    /// Whether the attribute is multi-valued.
    pub multi_valued: bool,
    /// Optional description.
    pub description: Option<String>,
    /// Whether the attribute is required.
    pub required: bool,
    /// Canonical values.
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
    pub sub_attributes: Vec<SchemaAttribute>,
    /// Reference types.
    pub reference_types: Vec<String>,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AttributeDocument {
    name: String,
    #[serde(rename = "type")]
    attribute_type: Option<AttributeType>,
    multi_valued: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    canonical_values: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    case_exact: Option<bool>,
    mutability: Option<Mutability>,
    returned: Option<Returned>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uniqueness: Option<Uniqueness>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sub_attributes: Option<Vec<SchemaAttribute>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reference_types: Option<Vec<String>>,
}

const MEMBER_NAMES: [&str; 12] = [
    "name",
    "type",
    "multiValued",
    "description",
    "required",
    "canonicalValues",
    "caseExact",
    "mutability",
    "returned",
    "uniqueness",
    "subAttributes",
    "referenceTypes",
];

struct AnyCaseMembers<A>(A);

impl<'de, A: MapAccess<'de>> MapAccess<'de> for AnyCaseMembers<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        let Some(name) = self.0.next_key::<String>()? else {
            return Ok(None);
        };
        let name = MEMBER_NAMES
            .into_iter()
            .find(|member| member.eq_ignore_ascii_case(&name))
            .unwrap_or(&name);
        seed.deserialize(name.into_deserializer()).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.0.next_value_seed(seed)
    }
}

impl<'de> serde::Deserialize<'de> for SchemaAttribute {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AttributeVisitor;

        impl<'de> Visitor<'de> for AttributeVisitor {
            type Value = SchemaAttribute;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a SCIM attribute definition")
            }

            fn visit_map<A: MapAccess<'de>>(self, members: A) -> Result<Self::Value, A::Error> {
                let members = MapAccessDeserializer::new(AnyCaseMembers(members));
                <AttributeDocument as serde::Deserialize>::deserialize(members)
                    .map(SchemaAttribute::from)
            }
        }

        deserializer.deserialize_map(AttributeVisitor)
    }
}

impl From<AttributeDocument> for SchemaAttribute {
    fn from(document: AttributeDocument) -> Self {
        let attribute_type = document.attribute_type.unwrap_or(AttributeType::String);
        let default = Self::builder(document.name, attribute_type).build();
        Self {
            multi_valued: document.multi_valued,
            description: document.description,
            required: document.required.unwrap_or(default.required),
            canonical_values: document.canonical_values.unwrap_or_default(),
            case_exact: document.case_exact.unwrap_or(default.case_exact),
            mutability: document.mutability.unwrap_or(default.mutability),
            returned: document.returned.unwrap_or(default.returned),
            uniqueness: document.uniqueness.unwrap_or(default.uniqueness),
            sub_attributes: document.sub_attributes.unwrap_or_default(),
            reference_types: document.reference_types.unwrap_or_default(),
            ..default
        }
    }
}

impl From<SchemaAttribute> for AttributeDocument {
    fn from(attribute: SchemaAttribute) -> Self {
        let is_simple = attribute.attribute_type != AttributeType::Complex;
        Self {
            name: attribute.name,
            attribute_type: Some(attribute.attribute_type),
            multi_valued: attribute.multi_valued,
            description: attribute.description,
            required: Some(attribute.required),
            canonical_values: assigned(attribute.canonical_values),
            case_exact: is_simple.then_some(attribute.case_exact),
            mutability: Some(attribute.mutability),
            returned: Some(attribute.returned),
            uniqueness: is_simple.then_some(attribute.uniqueness),
            sub_attributes: assigned(attribute.sub_attributes),
            reference_types: assigned(attribute.reference_types),
        }
    }
}

fn assigned<T>(values: Vec<T>) -> Option<Vec<T>> {
    (!values.is_empty()).then_some(values)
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

    /// Sets the human-readable description.
    ///
    /// RFC 7643 section 7 asks a service provider to describe each attribute.
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.attribute.description = Some(value.into());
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
