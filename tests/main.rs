//! One binary for every integration test, so the library links once.

mod any_resource;
mod attribute_names;
mod bulk;
mod bulk_planning;
mod comparison;
mod conformance_corpus;
mod error_responses;
mod etag;
mod filter_bare_multi_valued;
mod filter_evaluator;
mod filter_parser;
mod filter_properties;
mod http_conditional;
mod http_header_properties;
mod http_request;
mod json_schema;
mod list_query;
mod list_response;
mod patch_add;
mod patch_applier;
mod patch_json;
mod patch_path_properties;
mod patch_remove;
mod patch_replace;
mod patch_schema_extensions;
mod patch_schema_immutable;
mod patch_schema_paths;
mod patch_support;
mod patch_typed;
mod projection;
mod projection_properties;
mod public_api;
mod query_mapping;
mod resource_kind;
mod rfc_examples;
mod schema_registry;
mod scim;
mod scim_v2_patch_fixtures;
mod security_event;
mod sensitive_output;
mod serde_roundtrip;
mod sorting;
mod string_comparison;
mod string_preparation;
mod validation;
mod vendor_fixtures;
mod write_response;

#[test]
fn every_test_file_is_a_module() -> Result<(), Box<dyn std::error::Error>> {
    let declared = include_str!("main.rs");
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests"))? {
        let path = entry?.path();
        let stem = path.file_stem().and_then(|stem| stem.to_str());
        let module = stem.ok_or("test file name is not UTF-8")?;
        assert!(
            module == "main" || declared.contains(&format!("\nmod {module};\n")),
            "add `mod {module};` to tests/main.rs, or its tests never run"
        );
    }
    Ok(())
}
