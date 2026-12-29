# Migrating to `Scim`

> **Purpose and ownership:** this guide maps every removed or renamed public
> call to its replacement. It covers the change that introduced `Scim`. Default
> limits stay the same. "Changes in behavior" lists what differs at run time.

The old API took schemas and limits in each call, so an adapter could parse a
request with one configuration and apply it with another. `Scim` holds the
schemas and the limits. Build it once and parse every request with it.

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
| `ConditionalHeaders::evaluate` now tests resource existence for `*`. | Import `scimera::v2::http::CurrentResource`. Replace `Some(&tag)` with `CurrentResource::Tagged(&tag)`. Replace `None` with `CurrentResource::Missing` or `CurrentResource::Untagged`. Only the latter matches [the wildcard](http-and-etag.md#check-a-resource-version). |
| Custom `ScimLimits` now also bound filters inside PATCH paths, `/.search` bodies, and pages built by `Query`. The old API used the defaults there. | Check that your custom limits suit those paths |
| `ServiceProviderConfig::default()` advertises nothing. It used to advertise PATCH, Bulk, filters, sorting, and ETags. | Build the document with `scim.service_provider_config()` and enable what the service implements |
| `register_resource_type` rejects a type that repeats the `schema`, `name`, `endpoint`, or `id` of another one. | Give each type its own values. The same `name` and `schema` still update a type |
| `register_schema` rejects `urn:ietf:params:scim:api:` schemas. | Do not register protocol messages. RFC 7644 keeps them out of `/Schemas` |
| JSON Schema export no longer turns canonical values into an `enum`, because RFC 7643 only suggests them. | Read `x-scim-canonicalValues` |
| The short methods `registry.validate_user` and `registry.validator()` were tolerant. `Scim::create`, `replace`, and `validate` are strict. | Use `validate_tolerant` for the old rules plus the operation check |
| Every validation names a `ResourceOperation`, so it checks read-only and write-only attributes. | Pass the operation that matches the message. Remove `id` and other read-only values from a request before you validate it. |
| `Patch::apply` always runs on a checked message. `apply_json`, `apply_to_user`, and `apply_to_group` accepted a message without `schemas` or with empty `Operations`. | Send a valid PatchOp message |
| A remove without `path` now returns `noTarget`. An empty path still returns `invalidPath`. | Handle the two errors separately |
| A filtered remove that looks for an extension list at a missing top-level key now returns `invalidPath` instead of `noTarget`. | Prefix the path with the extension URN |
| Removing a required value now fails with `mutability`, even before a later add. | Replace the value in one operation |
| A remove filter that matches no records now succeeds. Later operations run. An absent list still returns `noTarget` without a registry. | Compare the resource before and after PATCH to detect changes |
| PATCH `replace` keeps the sub-attributes that a complex value omits. It used to delete them. | Send `null` for each sub-attribute you want to clear |
| `display` in group `members` is `immutable`. | Remove the member and add it again to change its `display` |
| `null` in a PATCH add or replace removes the key, and fails with `mutability` on a required attribute. | Do not expect `null` in the stored JSON |
| `schema_free::apply_patch` takes only JSON. | For a typed resource, convert it with `to_json_value` first |
| `Patch::apply` keeps `User.password`, and `PatchResult` accepts passwords and other values that must not be returned. | Validate with `Response`, not `PatchResult`, before you return a resource |
| An add skips a value that the attribute already contains. [Validation and semantics](patch.md#validation-and-semantics) lists the rules. | Use a filtered path to edit a stored value |
| `schema_free::apply_patch` rejects extension writes and marks one value as `primary`. | Register the extension and use `Patch::apply` |
| `Query::index_response` projects every resource, so each one needs `schemas`. `ListResponse::page` did not read them. | Keep `schemas` on stored resources |
| `query_tolerant` and `search_tolerant` accept only a malformed filter. Every other error is a structured `ScimError`. | Remove separate validation calls |
| `index_response` and `cursor_response` fail with 500 when the page has more resources than the client's `count`. | Load at most the count that `index_page` or `page` returns |
| `index_response` fails with 500 if a nonempty page extends past `totalResults`. | Read the page and total from the same snapshot |
| `cursor_response` rejects an empty `nextCursor`. | Use `None` on the last page |
| `cursor_response` omits `startIndex`, because a cursor page has no index position. `ListResponse::new` set it to 1 even with cursors. | Check clients that read `startIndex` from cursor pages |
| `Bulk::finish` fails with 500 when a step has no recorded outcome, or got a success with an error status. No other step starts after such an outcome. | Record every step, and record failures as `BulkFailure` |
| `Filter`, `PatchPath`, `PatchOp`, `PatchOperation`, `PatchRequest`, `BulkRequest`, and `SearchRequest` no longer implement `Deserialize`. | Parse the message with `Scim`, or a `Filter` or `PatchPath` with `str::parse` |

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
| `validator().validate_*`, `registry.validate_*`, `validate_user(&user, false)`, `validate_group(&group, false)` | `scim.validate_tolerant(&value, operation)` |
| `validate_user(&user, true)`, `validate_group(&group, true)`, `validate_enterprise_user(&enterprise)` | `scim.validate(&value, operation)` on the User or Group |
| `from_json_str` or `from_json_slice` on a resource or response | `decode_unvalidated::<T>(body)` |
| `from_json_value(value)` on a resource or response | `serde_json::from_value::<T>(value)`. Its error can contain rejected values, so do not log it |
| `AnyResource::from_value`, `into_value` | `AnyResource::try_from`, `to_json_value` |
| `SchemaRegistry::new()` | `SchemaRegistry::empty()` |
| `register_extension` | `register_schema` |
| `register_extension_for_resource(core, schema, false)` or `true` | `register_optional_extension(core, schema)` or `register_required_extension(core, schema)` |
| `ExtensionRegistry` | `SchemaRegistry` |
| `registry.schemas_list_response()` | `scim.schemas_response()` |
| `ResourceType::standard_list_response()` | `scim.resource_types_response()` |
| `schema.name`, `resource_type.id` as `String` | `Option<String>`, because RFC 7643 lets a provider omit them |
| `PaginationConfig` page sizes and cursor timeout as `usize` | `NonZeroUsize`, because RFC 9865 requires positive integers |
| `security_events.async_request` as `SecurityEventsAsyncRequest` | `Option<SecurityEventsAsyncRequest>`. `SecurityEventsConfig::default().event_uri(uri)` publishes only event URIs |
| `ResourceType::standard()` | `ResourceType::user()`, `ResourceType::group()` |
| `ServiceProviderConfig::from_limits(limits)`, `BulkConfig::from_limits`, builder `bulk_from_limits` and `filter_from_limits` | `scim.service_provider_config()` with `bulk_supported()` and `filter_supported()`, which use the limits of `scim` |
| `bulk_supported(max_operations, max_payload_size)`, `filter_supported(max_results)` | Set the limits with `Scim::with_limits`, then call `bulk_supported()` and `filter_supported()` |
| `ServiceProviderConfig::builder()`, which advertised PATCH, Bulk, filters, sorting, and ETags | `scim.service_provider_config()`, which advertises nothing. Call `patch_supported()`, `bulk_supported()`, `filter_supported()`, `sort_supported()`, and `etag_supported()` for what the service implements |
| `UserBuilder::email("a@b.c")`, `email_attr(email)` | `work_email("a@b.c")`, `email(email)` |
| `GroupBuilder::member("id")`, `member_attr(member)` | `user_member("id")`, `member(member)` |
| `validate_email_identity(&user)` | `canonical_email_identity(&user)` |

## Filters, search, and projection

| Before | After |
|---|---|
| `Filter::parse_with_limits(text, limits)?` | `scim.filter(text)?` |
| `Filter::parse(text)?` | `text.parse::<Filter>()?` |
| `Filter::from_json_*` | Decode the JSON string, then `scim.filter(&text)?` |
| `invalid_filter.raw`, `invalid_filter.error` | `invalid_filter.raw()`, `invalid_filter.error()` |
| `filter.evaluate_user_with_registry(&user, &registry)?` | `scim.matches(&filter, &user)?` |
| `filter.evaluate_json_with_registry(&value, &registry)?` | `scim.matches(&filter, &value)?` |
| `filter.evaluate_json(&value)?` | `schema_free::matches(&filter, &value)?` |
| `filter.compile_to_query_expr()`, `QueryExpr` | Match on `Filter`. One `Filter::Compare { path, op, value }` replaces the variant for each comparison |
| `QueryOperator` | `CompareOp` |
| Free `compile_mapped_filter(&filter, mappings)` | `filter.compile_mapped_filter(mappings)` |
| `ListQuery::from_pairs(pairs)?` | `scim.query(pairs)?` |
| `ListQuery::from_json_*` | `scim.search(body)?`, which also checks the SearchRequest schema when `schemas` is present |
| `SearchRequest::from_json_slice(body)?` | `scim.search(body)?` |
| `TolerantListQuery`, `TolerantSearchRequest`, `MaybeFilter` | `scim.query_tolerant(pairs)?`, `scim.search_tolerant(body)?` |
| `query.index_page(25, limits)` | `query.index_page(25)` |
| `query.page(method, 25, limits)?` | `query.page(method, 25)?` |
| `query.reject_excess_count(limits)?` | `query.reject_excess_count()?` |
| `query.count`, `query.cursor` | `query.count()`, `query.cursor()` |
| `page.start_index`, `page.count` | `page.start_index()`, `page.count()` |
| `query.sort_spec()?`, `query.projection()?` | `query.sort()`, `query.projection()` |
| `sort.sort_json_values_with_registry(&mut values, &registry)?` | `let values = query.select(values)?`, which also applies the filter |
| `sort_json_values(&mut values, &sort)?` | `schema_free::sort(&mut values, &sort)?` |
| `ListResponse::page(items, total, start)?` | `query.index_response(&items, total)?` |
| `ListResponse::new(items)` with cursor setters | `query.cursor_response(&items, PageCursors { .. })?` |
| `Pagination::new`, `Pagination::with_max_count` | `query.index_page(default)`. It raises `startIndex` to 1 and reduces `count`, where the constructors failed. To refuse a large `count`, call `query.reject_excess_count()?` first. To refuse a zero index, check it before you call `scim.query` |
| `SortSpec::from_options` | `query.sort()`, from the `sortBy` and `sortOrder` that the client sent |
| `Projection::from_query(attributes, excluded)?` | `scim.projection(pairs)?` |
| `projection.apply_to_user_with_registry(&user, &registry)?` | `scim.project(&user, &projection)?` |
| `projection.apply_json_with_registry(&value, &registry)?` | `scim.project(&value, &projection)?` |
| `projection.apply_json(&value)?` | `schema_free::project(&value, &projection)?`. It cannot see the `returned` rules of your extensions |

## PATCH and Bulk

| Before | After |
|---|---|
| `PatchRequest::from_json_str(body)?` | `scim.patch(body)?` |
| `PatchApplier::apply_validated_to_user(&mut user, request)?` | `patch.apply(&mut user)?` |
| `PatchApplier::schema_free().apply_json(&mut value, request)?` | `schema_free::apply_patch(&patch, &mut value)?` |
| `path.base`, `path.filter`, `path.sub_attr` | `path.base()`, `path.filter()`, `path.sub_attribute()` |
| `BulkRequest::from_json_slice_with_limits(body, limits)?`, then `BulkPlanner` | `scim.bulk(body)?` |
| `BulkRequest::from_json_str_tolerant(body)?` | `scim.bulk_tolerant(body)?` |
| `BulkPlanner` setters `max_operations` and `max_payload_size` | `ScimLimits::max_bulk_operations` and `max_bulk_payload_size` |
| `BulkPlanner::payload_size_bytes(size)` | `scim.bulk(body)` measures the original request bytes |
| `plan.operations()`, `plan.dependencies()` | `bulk.next_step()`, `step.operation()`, `step.references()` |
| Manually edit `step.data_mut()` and parse the target path | Call `step.resolve_references(\|id\| ids.get(id).cloned())?` before executing the step |
| Reject a cycle at parse time | Try to reserve `step.deferred_references()` and record a failed lookup as 409 |
| Raw spaces or malformed percent escapes in Bulk resource ids | Percent-encode the id as one UTF-8 path segment |
| Reference a `bulkId` on PUT, PATCH, or DELETE | Reference a POST instead. Other methods do not supply permanent ids and references to them return `UnknownBulkId` |
| Hard-coded Bulk endpoints | Register custom resource types and send discovery requests separately |
| `BulkOperationResponse { .. }` for a success | `BulkSuccess::created(url)`, `ok(url)`, or `no_content(url)` |
| `BulkOperationResponse { .. }` for a failure | `BulkFailure::from(error)`, or `?` in a function that returns it |
| `plan.should_stop_after_errors(..)` | `next_step` returns `None` |
| `plan.try_build_response(responses)?` | `bulk.finish()?` |

`PatchRequest`, `BulkRequest`, and `SearchRequest` stay as messages that a
client builds and sends. `SearchRequest::validate` stays. To check one of the
others before you send it, replace `message.validate()?` with
`scim.patch(message.to_json_string()?)?` or `scim.bulk(..)`.

## Errors, HTTP, and events

| Before | After |
|---|---|
| `ErrorResponse::from(&error)` | `error.to_error_response()` |
| `ErrorResponse::try_new(status, ..)` | `ErrorResponse::new(ScimStatus::try_from(status)?, ..)` |
| `ScimStatus::try_from_u16(status)`, `ScimType::parse(text)` | `ScimStatus::try_from(status)`, `text.parse::<ScimType>()` |
| `ScimError::from(ServiceError::NotFound { .. })` | `ScimError::not_found("User")` |
| `ETag::new(..)` | `ETag::strong(..)` or `ETag::weak(..)` |
| Free `parse_etag(text)?`, `weak_sha256(&value)?` | `ETag::parse(text)?`, `ETag::weak_sha256(&value)?` |
| `invalid_filter.into_scim_error()` | `ScimError::from(invalid_filter)` |
| `ScimHttpRequest::from_parts(method, path, query)?` | `scim.http_request(method, path, query.as_deref())?`, where `query` is the old `Option<String>` |
| `evaluate_conditional_headers(method, if_match, if_none_match, Some(&tag))?` | `ConditionalHeaders { if_match, if_none_match }.evaluate(method, CurrentResource::Tagged(&tag))?` |
| `validate_scim_json_content_type(value)?` | `validate_request_content_type(BodyPresence::Present, Some(value))?` |
| `validate_request_content_type(method, content_type)?` | Pass `BodyPresence::Present` or `BodyPresence::Absent` instead of the method. See [media types](http-and-etag.md#media-types) for the new defaults. |
| `validate_scim_accept(value)?` | Use `negotiate_scim_media_type(Some(value))?` as the response `Content-Type`. Pass `None` if the header is absent. |
| `ScimHttpResponse`, `scim_json_content_type()`, header-name constants | Build the response with your framework and the negotiated type |
| `preference.is_async_requested()` | `preference.respond_async` |
| `ScimAsyncPreference::from_header_value(value)?` | `ScimAsyncPreference::from_headers(headers)?`, or `parse` with the header text |
| `normalize_resource_for_profile(&mut value, &profile)`, `ScimConfig` | `profile.normalize(&mut value)` |
| `v2::SecurityEventClaims`, `v2::SCIM_EVENT_URI_*` | `v2::security_event::SecurityEventClaims`, `v2::security_event::SCIM_EVENT_URI_*` |
| `from_json_*_raw`, `from_uri_value_raw` | `from_json_*_unvalidated`, `from_uri_value_unvalidated` |

## Other removals

`Scim` holds the limits and the registry and accepts every resource type. A
`_with_limits`, `_with_registry`, `_to_user`, or `_to_group` variant of a call
in the tables therefore moves to the `Scim` replacement. Never move a
`_with_registry` call to `schema_free`. That module does not know which
extension attributes must stay out of a response.

| Removed | Reason or replacement |
|---|---|
| `ResourceTypeName`, `SchemaUrn`, `DynamicExtension`, `ExtensionContainer`, `canonical_values::contains`, `validate_extension_urns` | No API accepted them, or they only called another public item |
| `ResourceType::user_with_required_enterprise_extension` | Call `register_required_extension` on the registry |
| `SchemaRegistry::attribute_for_path` | Internal path resolution. `registry.get(urn)` still returns the schema |
| `QueryValueTransform` | No API accepted it |
| `InvalidFilter::new` | `scim.query_tolerant` and `scim.search_tolerant` create it |
| `validate_primary_count` | Schema validation checks it, and so does `validate_email_values` for emails |
| `SCIM_EVENT_URI_PREFIX` and its `FEED`, `PROVISIONING`, and `MISC` variants | No API used them. The URI of each event stays |
| `v2::ConformanceCase`, `v2::ConformanceCaseKind` | Import them from `v2::testkit` |

## What stays the same

The DTO fields, `ScimLimits`, `ScimError` and its reason types, `ETag`,
`CompatibilityProfile`, `ServiceProviderConfig`, and the schema builders keep
their names. The `scim-rs` package still forwards every feature.

## Related reference

- [Public API reference](../reference/public-api/README.md)
- [Runnable examples](../../examples/README.md)
- [Public API design rules](../contributing/public-api-design.md)
