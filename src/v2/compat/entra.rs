//! Microsoft Entra compatibility hooks.

use serde_json::Value;

pub(super) fn normalize(value: &mut Value) {
    super::normalization::normalize_null_multi_valued_attributes(value);
    super::normalization::normalize_string_primary_values(value);
}
