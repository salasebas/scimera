use scimera::v2::{*, http::*};
use serde_json::{json, Value};
type R<T> = Result<T, ScimError>;
fn s<T: std::fmt::Debug>(l: &str, r: R<T>) { match r { Ok(v) => { let mut t = format!("{v:?}"); if t.len() > 330 { t = t.chars().take(330).collect(); } println!("{l}: OK {t}") } Err(e) => println!("{l}: ERR {} {:?} {e}", e.status(), e.scim_type()) } }
const U: &str = CORE_USER_SCHEMA; const G: &str = CORE_GROUP_SCHEMA; const E: &str = ENTERPRISE_USER_SCHEMA;
fn pt(a: &PatchApplier, v: &Value, op: Value) -> R<Value> { let mut t = v.clone(); let p = PatchRequest::from_json_value(json!({"schemas":["urn:ietf:params:scim:api:messages:2.0:PatchOp"],"Operations":[op]}))?; a.apply_validated_json(&mut t, p)?; Ok(t) }
fn f(x: &str, v: &Value, r: Option<&SchemaRegistry>) -> R<bool> { let q = Filter::parse(x)?; match r { Some(r) => q.evaluate_json_with_registry(v, r), None => q.evaluate_json(v) } }
fn bulk(ops: Value) -> R<Vec<String>> { let r = BulkRequest::from_json_value(json!({"schemas":["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],"Operations":ops}))?; Ok(BulkPlanner::new(r).resolve_dependencies()?.operations().iter().map(|o| format!("{} {}", o.method.as_str(), o.path)).collect()) }
fn main() {
  let r = SchemaRegistry::scim_v2(); let a = PatchApplier::new(); let fr = PatchApplier::schema_free();
  let u = json!({"schemas":[U,E],"id":"u","userName":"JOSÉ","nickName":"Old","name":{"familyName":"F","givenName":"G"},"emails":[{"value":"a@example.com","type":"work","primary":true}],E:{"department":"zeta","manager":{"value":"1","displayName":"Boss"}}});
  let g = json!({"schemas":[G],"id":"g","displayName":"G","members":[{"value":"m1","type":"User"}]});
  println!("-- lifecycle");
  s("create readOnly id", r.validator().validate_resource_for_operation(&json!({"schemas":[U],"id":"x","userName":"a"}), ResourceOperation::CreateRequest));
  s("projected strict response", r.validator().mode(ValidationMode::Strict).validate_resource_for_operation(&json!({"schemas":[U],"id":"x","displayName":"a"}), ResourceOperation::Response));
  println!("-- leak");
  let leak = json!({"schemas":[U],"id":"x","userName":"a","Password":"S"});
  s("lax response Password", r.validator().validate_resource_for_operation(&leak, ResourceOperation::Response));
  s("project Password", Projection::default().apply_json_with_registry(&leak, &r));
  s("lax response empty schemas+password", r.validator().validate_resource_for_operation(&json!({"schemas":[],"password":"p"}), ResourceOperation::Response));
  println!("-- names");
  s("proj username", Projection::from_query(Some("username"), None).and_then(|p| p.apply_json_with_registry(&u, &r)));
  s("excl EMAILS free", Projection::from_query(None, Some("EMAILS")).and_then(|p| p.apply_json(&json!({"id":"x","emails":[1]}))));
  s("patch nickname reg", pt(&a, &u, json!({"op":"add","value":{"nickname":"Babs"}})));
  s("patch department unq", pt(&a, &u, json!({"op":"replace","path":"department","value":"new"})));
  s("filter department unq", f("department eq \"zeta\"", &u, Some(&r)));
  s("group w/ enterprise", pt(&a, &g, json!({"op":"add","path":format!("{E}:employeeNumber"),"value":"1"})));
  println!("-- mixed");
  s("filter userName on group", f("userName eq \"x\"", &g, Some(&r)));
  s("and order", f("meta.resourceType eq \"User\" and userName eq \"x\"", &g, Some(&r)));
  s("sort mixed", SortSpec::new("userName", SortOrder::Ascending).and_then(|q| q.sort_json_values_with_registry(&mut [g.clone(), u.clone()], &r)));
  s("Fig4 projection group", Projection::from_query(Some("displayName,userName"), None).and_then(|p| p.apply_json_with_registry(&g, &r)));
  println!("-- filter");
  for x in ["not(title pr)", "emails co \"example.com\"", "userName eq \"josé\"", "userName eq \"n\" and active gt true", "title pr"] { s(x, f(x, &u, Some(&r))); }
  s("emails co free", f("emails co \"example.com\"", &u, None));
  let ut = json!({"schemas":[U],"title":"","nickName":null}); s("pr empty", f("title pr", &ut, Some(&r))); s("nick eq null (null)", f("nickName eq null", &ut, Some(&r))); s("nick eq null (absent)", f("nickName eq null", &json!({"schemas":[U]}), Some(&r)));
  s("bigint", f("n eq 9007199254740992", &json!({"n":9007199254740993i64}), None));
  println!("-- patch");
  s("replace name", pt(&a, &u, json!({"op":"replace","path":"name","value":{"familyName":"New"}})).map(|v| v["name"].clone()));
  s("replace members", pt(&a, &g, json!({"op":"replace","path":"members","value":[{"value":"m2"}]})));
  s("remove userName", pt(&a, &u, json!({"op":"remove","path":"userName"})).map(|v| v.get("userName").cloned()));
  s("remove nopath", pt(&a, &u, json!({"op":"remove"})));
  s("remove miss", pt(&a, &g, json!({"op":"remove","path":"members[value eq \"zz\"]"})));
  s("add dup member", pt(&a, &g, json!({"op":"add","path":"members","value":[{"value":"m1","type":"User"}]})).map(|v| v["members"].clone()));
  s("add emails.value", pt(&a, &u, json!({"op":"add","path":"emails.value","value":"x"})));
  s("replace null", pt(&a, &u, json!({"op":"replace","path":"nickName","value":null})));
  s("free 2nd primary", pt(&fr, &u, json!({"op":"add","path":"emails","value":[{"value":"b","primary":true}]})).map(|v| v["emails"].clone()));
  let mut tu = User::from_json_value(json!({"schemas":[U],"userName":"a","password":"pw"})).unwrap();
  let p = PatchRequest::from_json_value(json!({"schemas":["urn:ietf:params:scim:api:messages:2.0:PatchOp"],"Operations":[{"op":"add","path":"title","value":"t"}]})).unwrap();
  s("typed", a.apply_validated_to_user(&mut tu, p)); println!("password kept={}", tu.password.is_some());
  println!("-- bulk");
  s("cycle", bulk(json!([{"method":"POST","path":"/Groups","bulkId":"q","data":{"schemas":[G],"displayName":"A","members":[{"type":"Group","value":"bulkId:y"}]}},{"method":"POST","path":"/Groups","bulkId":"y","data":{"schemas":[G],"displayName":"B","members":[{"type":"Group","value":"bulkId:q"}]}}])));
  s("custom", bulk(json!([{"method":"DELETE","path":"/Devices/1"}]))); s("schemas", bulk(json!([{"method":"POST","path":"/Schemas","bulkId":"a","data":{}}])));
  s("prose", bulk(json!([{"method":"POST","path":"/Users","bulkId":"a","data":{"displayName":"about bulkId:foo syntax"}}])));
  s("order", bulk(json!([{"method":"POST","path":"/Groups","bulkId":"g","data":{"members":[{"value":"bulkId:n"}]}},{"method":"DELETE","path":"/Users/old"},{"method":"POST","path":"/Users","bulkId":"n","data":{"userName":"alice"}}])));
  println!("-- http/list");
  let q = |m, p: &str, x: Option<&str>| ScimHttpRequest::from_parts(m, p, x.map(str::to_owned));
  s("encoded", q(ScimHttpMethod::Get, "/Users", Some("filter=userName%20eq%20%22a%22"))); s("v2", q(ScimHttpMethod::Get, "/v2/Users", None)); s("root", q(ScimHttpMethod::Get, "/", None)); s("me", q(ScimHttpMethod::Get, "/Me", Some("startIndex=x")));
  let lr = "urn:ietf:params:scim:api:messages:2.0:ListResponse";
  s("list no ipp", ListResponse::<Value>::from_json_value(json!({"schemas":[lr],"totalResults":1,"Resources":[{}]})).map(|_| ())); s("list zero", ListResponse::<Value>::from_json_value(json!({"schemas":[lr],"totalResults":0})).map(|_| ()));
  s("list 201", ListResponse::new(vec![json!({}); 201]).validate());
  println!("-- cond/err");
  let w = etag::ETag::parse("W/\"v\"").unwrap(); let c = etag::ETag::strong("a,b").unwrap();
  s("weak", evaluate_conditional_headers(ScimHttpMethod::Put, Some("W/\"v\""), None, Some(&w))); s("comma", evaluate_conditional_headers(ScimHttpMethod::Put, Some("\"a,b\""), None, Some(&c)));
  s("mixed", evaluate_conditional_headers(ScimHttpMethod::Put, Some("\"stale\", *"), None, Some(&w)));
  s("resp password", r.validator().validate_resource_for_operation(&json!({"schemas":[U],"userName":"a","password":"p"}), ResourceOperation::Response));
  s("accept", validate_scim_accept("application/scim+json;q=0, */*")); s("ct quoted", validate_scim_json_content_type("application/scim+json; charset=\"utf-8\""));
  s("prefer", ScimAsyncPreference::parse(Some("wait=10, wait=20"))); s("prefer q", ScimAsyncPreference::parse(Some("foo=\"a, respond-async, b\"")));
  println!("-- discovery");
  println!("dt={}", serde_json::to_value(AttributeType::DateTime).unwrap()); println!("datetime tokens={}", serde_json::to_string(&r.schemas_list_response()).unwrap().matches("\"datetime\"").count());
  println!("rfc token={:?}", serde_json::from_value::<AttributeType>(json!("dateTime")).is_err());
  println!("spc={}", serde_json::to_string(&ServiceProviderConfig::default()).unwrap());
}
