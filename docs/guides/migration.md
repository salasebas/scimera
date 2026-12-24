# Migrating to `Scim`

> **Purpose and ownership:** this guide maps every removed or renamed public
> call to its replacement. It covers the change that introduced `Scim`; wire
> formats, error statuses, and default limits stay the same.

The old API took schemas and limits in each call, so an adapter could parse a
request with one configuration and apply it with another. `Scim` holds both.
Build it once and parse every request with it.

```rust
// Before
let request = PatchRequest::from_json_str(body)?;
PatchApplier::new()
    .limits(limits)
    .schema_registry(registry)
    .apply_validated_to_user(&mut user, request)?;

// After
let scim = Scim::new(registry).with_limits(limits);
scim.patch(body)?.apply(&mut user)?;
```

## Changes in behavior

Check these before you replace names.

| Change | What to do |
|---|---|
| Custom `ScimLimits` now also bound filters inside PATCH paths, `/.search` bodies, and response pages. The old API used the defaults there. | Check that your custom limits suit those paths |
| The short methods `registry.validate_user` and `registry.validator()` were tolerant. `Scim::create`, `replace`, and `validate` are strict. | Use `validate_tolerant` for the old rules plus the operation check |
| Every validation names a `ResourceOperation`, so it checks read-only and write-only attributes. | Pass the operation that matches the message |
| `Patch::apply` always runs on a checked message. `apply_json`, `apply_to_user`, and `apply_to_group` accepted a message without `schemas`. | Add `schemas` to the message |
| `schema_free::apply_patch` takes only JSON. | For a typed resource, convert it with `to_json_value` first |
| `Query::index_response` projects every resource, so each one needs `schemas`. `ListResponse::page` did not read them. | Keep `schemas` on stored resources |
| `query_tolerant` and `search_tolerant` accept only a malformed filter. Every other error is a structured `ScimError`. | Remove separate validation calls |
| `Bulk::finish` fails with 500 when a step has no recorded outcome. | Record every step |
| `Filter`, `PatchPath`, `PatchRequest`, `BulkRequest`, and `SearchRequest` no longer implement `Deserialize`. | Parse them with `Scim`, or a `Filter` or `PatchPath` with `str::parse` |

## Imports

Import from `scimera::v2`. The crate root no longer reexports `ResourceKind` and
the schema URNs, and paths such as `v2::filter::ast::Filter` or
`v2::user::Email` are private. The public modules are `error`, `http`,
`security_event`, `schema_free`, and `testkit`.

## Resources and schemas

| Before | After |
|---|---|
| `User::from_json_slice(body)?`, then `validate_user_for_operation(&user, CreateRequest)?` in strict mode | `scim.create::<User>(body)?` |
| The same with `ReplaceRequest` | `scim.replace::<User>(body)?` |
| `validator().mode(Strict).validate_*_for_operation(&value, operation)` | `scim.validate(&value, operation)` |
| `validator().validate_*`, `registry.validate_*`, free `validate_*` functions | `scim.validate_tolerant(&value, operation)` |
| `from_json_str`, `from_json_slice`, or `from_json_value` on a resource or response | `decode_unvalidated::<T>(body)` |
| `AnyResource::from_value`, `into_value` | `AnyResource::try_from`, `to_json_value` |
| `SchemaRegistry::new()` | `SchemaRegistry::empty()` |
| `register_extension` | `register_schema` |
| `register_extension_for_resource(core, schema, false)` or `true` | `register_optional_extension(core, schema)` or `register_required_extension(core, schema)` |
| `ExtensionRegistry` | `SchemaRegistry` |
| `registry.schemas_list_response()` | `scim.schemas_response()` |
| `ResourceType::standard_list_response()` | `scim.resource_types_response()` |
| `ResourceType::standard()` | `ResourceType::user()`, `ResourceType::group()` |
| `ServiceProviderConfig::from_limits(limits)` | `scim.service_provider_config().build()` |
| `UserBuilder::email("a@b.c")`, `email_attr(email)` | `work_email("a@b.c")`, `email(email)` |
| `GroupBuilder::member("id")`, `member_attr(member)` | `user_member("id")`, `member(member)` |
| `validate_email_identity(&user)` | `canonical_email_identity(&user)` |
| `ResourceTypeName`, `SchemaUrn`, `DynamicExtension`, `canonical_values::contains` | Removed. No API accepted them |

## Filters, search, and projection

| Before | After |
|---|---|
| `Filter::parse_with_limits(text, limits)?` | `scim.filter(text)?` |
| `Filter::parse(text)?` | `text.parse::<Filter>()?` |
| `filter.evaluate_user_with_registry(&user, &registry)?` | `scim.matches(&filter, &user)?` |
| `filter.evaluate_json(&value)?` | `schema_free::matches(&filter, &value)?` |
| `filter.compile_to_query_expr()`, `QueryExpr` | Match on `Filter`, which has the same shape |
| `QueryOperator` | `CompareOp` |
| `ListQuery::from_pairs(pairs)?` | `scim.query(pairs)?` |
| `SearchRequest::from_json_slice(body)?` | `scim.search(body)?` |
| `TolerantListQuery`, `TolerantSearchRequest`, `MaybeFilter` | `scim.query_tolerant(pairs)?`, `scim.search_tolerant(body)?` |
| `query.index_page(25, limits)` | `query.index_page(25)` |
| `query.page(method, 25, limits)?` | `query.page(method, 25)?` |
| `query.reject_excess_count(limits)?` | `query.reject_excess_count()?` |
| `query.count`, `query.cursor` | `query.count()`, `query.cursor()` |
| `page.start_index`, `page.count` | `page.start_index()`, `page.count()` |
| `query.sort_spec()?`, `query.projection()?` | `query.sort()`, `query.projection()` |
| `sort.sort_json_values_with_registry(&mut values, &registry)?` | `query.select(values)?` |
| `sort_json_values(&mut values, &sort)?` | `schema_free::sort(&mut values, &sort)?` |
| `ListResponse::page(items, total, start)?` | `query.index_response(&items, total)?` |
| `ListResponse::new(items)` with cursor setters | `query.cursor_response(&items, PageCursors { .. })?` |
| `Projection::from_query(attributes, excluded)?` | `scim.projection(pairs)?` |
| `projection.apply_to_user_with_registry(&user, &registry)?` | `scim.project(&user, &projection)?` |
| `projection.apply_json(&value)?` | `schema_free::project(&value, &projection)?` |

## PATCH and Bulk

| Before | After |
|---|---|
| `PatchRequest::from_json_str(body)?` | `scim.patch(body)?` |
| `PatchApplier::apply_validated_to_user(&mut user, request)?` | `patch.apply(&mut user)?` |
| `PatchApplier::schema_free().apply_json(&mut value, request)?` | `schema_free::apply_patch(&patch, &mut value)?` |
| `path.base`, `path.filter`, `path.sub_attr` | `path.base()`, `path.filter()`, `path.sub_attribute()` |
| `BulkRequest::from_json_slice_with_limits(body, limits)?`, then `BulkPlanner` | `scim.bulk(body)?` |
| `BulkRequest::from_json_str_tolerant(body)?` | `scim.bulk_tolerant(body)?` |
| `plan.operations()`, `plan.dependencies()` | `bulk.next_step()`, `step.operation()`, `step.references()` |
| `BulkOperationResponse { .. }` for a success | `BulkSuccess::created(url)`, `ok(url)`, or `no_content(url)` |
| `BulkOperationResponse { .. }` for a failure | `BulkFailure::from(error)`, or `?` in a function that returns it |
| `plan.should_stop_after_errors(..)` | `next_step` returns `None` |
| `plan.try_build_response(responses)?` | `bulk.finish()?` |

`PatchRequest`, `BulkRequest`, and `SearchRequest` stay as messages that a
client builds and sends.

## Errors, HTTP, and events

| Before | After |
|---|---|
| `ErrorResponse::from(&error)` | `error.to_error_response()` |
| `ErrorResponse::try_new(status, ..)` | `ErrorResponse::new(ScimStatus::try_from(status)?, ..)` |
| `ScimStatus::try_from_u16(status)`, `ScimType::parse(text)` | `ScimStatus::try_from(status)`, `text.parse::<ScimType>()` |
| `ScimError::from(ServiceError::NotFound { .. })` | `ScimError::not_found("User")` |
| `ETag::new(..)` | `ETag::strong(..)` or `ETag::weak(..)` |
| `ScimHttpRequest::from_parts(method, path, query)?` | `scim.http_request(method, path, Some(query))?` |
| `evaluate_conditional_headers(method, if_match, if_none_match, current)?` | `ConditionalHeaders { if_match, if_none_match }.evaluate(method, current)?` |
| `validate_scim_json_content_type(value)?` | `validate_request_content_type(ScimHttpMethod::Post, Some(value))?` |
| `ScimHttpResponse`, `scim_json_content_type()`, header-name constants | Build the response with your framework and `SCIM_JSON_CONTENT_TYPE` |
| `preference.is_async_requested()` | `preference.respond_async` |
| `normalize_resource_for_profile(&mut value, &profile)`, `ScimConfig` | `profile.normalize(&mut value)` |
| `v2::SecurityEventClaims`, `v2::SCIM_EVENT_URI_*` | `v2::security_event::SecurityEventClaims`, `v2::security_event::SCIM_EVENT_URI_*` |
| `from_json_*_raw`, `from_uri_value_raw` | `from_json_*_unvalidated`, `from_uri_value_unvalidated` |

## What stays the same

The DTO fields, `ScimLimits`, `ScimError` and its reason types, `ETag`,
`CompatibilityProfile`, `ServiceProviderConfig`, and the schema builders keep
their names. The `scim-rs` package still forwards every feature.

## Related reference

- [Public API reference](../reference/public-api/README.md)
- [Runnable examples](../../examples/README.md)
- [Public API design rules](../contributing/public-api-design.md)
