# Run the examples

Run `cargo run --example apply_patch` from the repository root. Replace
`apply_patch` with any file stem below. The examples use local data and
check results with assertions. A successful run can be silent.

| Task | Examples |
| --- | --- |
| Build and validate a user | [create_user](create_user.rs), [validate_user](validate_user.rs), [extension_registry](extension_registry.rs) |
| Search | [parse_filter](parse_filter.rs), [evaluate_filter](evaluate_filter.rs), [translate_filter](translate_filter.rs), [search_and_pagination](search_and_pagination.rs) |
| Shape a response | [project_resource](project_resource.rs), [build_error](build_error.rs) |
| Update resources | [apply_patch](apply_patch.rs), [run_bulk](run_bulk.rs) |
| Read decoded event data | [security_event](security_event.rs) |

For [HTTP helpers](http_helpers.rs), run
`cargo run --features http --example http_helpers`. See the
[support matrix](../docs/support-matrix.md) for adapter responsibilities.
