use scim_v2::filter as other;
use scimera::v2 as scimera;

/// Filter tree shared by both libraries, with chains of one operator flattened.
#[derive(Debug, PartialEq)]
pub enum Tree {
    Present(String),
    Compare {
        path: String,
        op: String,
        json_value: String,
    },
    ValuePath {
        path: String,
        filter: Box<Tree>,
        sub_attribute: Option<String>,
    },
    Not(Box<Tree>),
    And(Vec<Tree>),
    Or(Vec<Tree>),
}

impl Tree {
    fn and(operands: impl IntoIterator<Item = Self>) -> Self {
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Self::And(nested) => flat.extend(nested),
                other => flat.push(other),
            }
        }
        Self::And(flat)
    }

    fn or(operands: impl IntoIterator<Item = Self>) -> Self {
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Self::Or(nested) => flat.extend(nested),
                other => flat.push(other),
            }
        }
        Self::Or(flat)
    }
}

impl From<&scimera::Filter> for Tree {
    fn from(filter: &scimera::Filter) -> Self {
        match filter {
            scimera::Filter::Present { path } => Self::Present(path.to_string()),
            scimera::Filter::Compare { path, op, value } => Self::Compare {
                path: path.to_string(),
                op: op.to_string(),
                json_value: value.to_string(),
            },
            scimera::Filter::ValuePath {
                path,
                filter,
                sub_attr,
            } => Self::ValuePath {
                path: path.to_string(),
                filter: Box::new(filter.as_ref().into()),
                sub_attribute: sub_attr.clone(),
            },
            scimera::Filter::Not(inner) => Self::Not(Box::new(inner.as_ref().into())),
            scimera::Filter::And(left, right) => {
                Self::and([left.as_ref().into(), right.as_ref().into()])
            }
            scimera::Filter::Or(left, right) => {
                Self::or([left.as_ref().into(), right.as_ref().into()])
            }
        }
    }
}

impl From<&other::Filter> for Tree {
    fn from(filter: &other::Filter) -> Self {
        match filter {
            other::Filter::Attr(expression) => expression.into(),
            other::Filter::ValuePath(other::ValuePath { attr, filter }) => Self::ValuePath {
                path: attr.to_string(),
                filter: Box::new(filter.as_ref().into()),
                sub_attribute: None,
            },
            other::Filter::Not(inner) => Self::Not(Box::new(inner.as_ref().into())),
            other::Filter::And(operands) => Self::and(operands.iter().map(Self::from)),
            other::Filter::Or(operands) => Self::or(operands.iter().map(Self::from)),
        }
    }
}

impl From<&other::ValFilter> for Tree {
    fn from(filter: &other::ValFilter) -> Self {
        match filter {
            other::ValFilter::Attr(expression) => expression.into(),
            other::ValFilter::Not(inner) => Self::Not(Box::new(inner.as_ref().into())),
            other::ValFilter::And(operands) => Self::and(operands.iter().map(Self::from)),
            other::ValFilter::Or(operands) => Self::or(operands.iter().map(Self::from)),
        }
    }
}

impl From<&other::AttrExp> for Tree {
    fn from(expression: &other::AttrExp) -> Self {
        match expression {
            other::AttrExp::Present(path) => Self::Present(path.to_string()),
            other::AttrExp::Comparison(path, op, value) => Self::Compare {
                path: path.to_string(),
                op: op.to_string(),
                json_value: value.to_string(),
            },
        }
    }
}
