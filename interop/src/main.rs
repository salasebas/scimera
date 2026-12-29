use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};

use scimera::v2::{
    http::{ScimHttpMethod, ScimRequestTarget as Target, ScimResourceEndpoint as Endpoint},
    ErrorResponse, Meta, Query, ResourceOperation, Scim, ScimError, ScimStatus,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Request {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    body: String,
}

type Response = (u16, Value, Option<(&'static str, String)>);

#[derive(Default)]
struct Server {
    scim: Scim,
    next_id: u64,
    users: BTreeMap<String, Value>,
    groups: BTreeMap<String, Value>,
}

impl Server {
    fn handle(&mut self, base: &str, req: Request) -> Result<Response, ScimError> {
        use ScimHttpMethod::{Delete, Get, Patch, Post, Put};
        let method = match req.method.as_str() {
            "GET" => Get,
            "POST" => Post,
            "PUT" => Put,
            "PATCH" => Patch,
            "DELETE" => Delete,
            _ => return method_not_allowed("GET"),
        };
        let scim = &self.scim;
        let target = scim.http_request(method, &req.path, None)?.target;
        let (endpoint, id) = match target {
            Target::Discovery(kind) if method == Get => {
                let body = match kind {
                    Endpoint::ServiceProviderConfig => json!(scim
                        .service_provider_config()
                        .patch_supported()
                        .filter_supported()
                        .sort_supported()
                        .build()),
                    Endpoint::Schemas => json!(scim.schemas_response()),
                    Endpoint::ResourceTypes => json!(scim.resource_types_response()),
                    _ => return Err(ScimError::not_found(req.path)),
                };
                return Ok((200, body, None));
            }
            Target::Discovery(_) => return method_not_allowed("GET"),
            Target::Resource {
                kind: Endpoint::Schemas,
                id,
            } if method == Get => {
                let schema = scim
                    .registry()
                    .get(&id)
                    .ok_or_else(|| ScimError::not_found(id))?;
                return Ok((200, json!(schema), None));
            }
            Target::Resource {
                kind: Endpoint::ResourceTypes,
                id,
            } if method == Get => {
                let resource = scim
                    .registry()
                    .resource_types()
                    .find(|r| r.id.as_ref() == Some(&id))
                    .ok_or_else(|| ScimError::not_found(id))?;
                return Ok((200, json!(resource), None));
            }
            Target::Resource {
                kind: Endpoint::Schemas | Endpoint::ResourceTypes,
                ..
            } => return method_not_allowed("GET"),
            Target::Search { kind } if method == Post => {
                let query = scim.search(req.body)?;
                return match kind {
                    None => list(query, self.users.values().chain(self.groups.values())),
                    Some(Endpoint::Users) => list(query, self.users.values()),
                    Some(Endpoint::Groups) => list(query, self.groups.values()),
                    _ => Err(ScimError::not_found(req.path)),
                };
            }
            Target::Collection(kind) => (kind, None),
            Target::Resource { kind, id } => (kind, Some(id)),
            _ => return Err(ScimError::not_found(req.path)),
        };
        let (store, meta, path) = match endpoint {
            Endpoint::Users => (&mut self.users, Meta::user(), "Users"),
            Endpoint::Groups => (&mut self.groups, Meta::group(), "Groups"),
            _ => return Err(ScimError::not_found(req.path)),
        };
        let query = scim.query(req.query)?;
        if id.is_none() && method == Get {
            return list(query, store.values());
        }
        let (id, mut document) = if let Some(id) = id {
            let current = store.get(&id).ok_or_else(|| ScimError::not_found(&id))?;
            let document = match method {
                Get => return Ok((200, scim.project(current, query.projection())?, None)),
                Delete => {
                    store.remove(&id);
                    return Ok((204, Value::Null, None));
                }
                Put => scim.replace::<Value>(req.body)?,
                Patch => {
                    let mut updated = current.clone();
                    scim.patch(req.body)?.apply(&mut updated)?;
                    updated
                }
                _ => return method_not_allowed("GET, PUT, PATCH, DELETE"),
            };
            (id, document)
        } else if method == Post {
            let document = scim.create::<Value>(req.body)?;
            self.next_id += 1;
            (self.next_id.to_string(), document)
        } else {
            return method_not_allowed("GET, POST");
        };
        document["id"] = json!(id);
        let location = format!("{base}/{path}/{id}");
        document["meta"] = json!(meta.location(&location));
        if let Some(object) = document.as_object_mut() {
            object.remove("password");
        }
        scim.validate(&document, ResourceOperation::Response)?;
        let body = scim.project(&document, query.projection())?;
        store.insert(id, document);
        if method == Post {
            Ok((201, body, Some(("Location", location))))
        } else {
            Ok((200, body, None))
        }
    }
}

fn list<'a>(
    query: Query,
    resources: impl Iterator<Item = &'a Value>,
) -> Result<Response, ScimError> {
    let matches = query.select(resources.cloned())?;
    let page = query.index_page(100);
    Ok((
        200,
        json!(query.index_response(page.slice(&matches), matches.len())?),
        None,
    ))
}

fn method_not_allowed(allow: &str) -> Result<Response, ScimError> {
    Ok((
        405,
        json!(ErrorResponse::new(
            ScimStatus::try_from(405)?,
            None,
            "Method not allowed"
        )),
        Some(("Allow", allow.to_owned())),
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::args().nth(1).ok_or("missing base URL")?;
    let mut server = Server::default();
    for line in io::stdin().lock().lines() {
        let request = serde_json::from_str(&line?)?;
        let response = server.handle(&base, request).unwrap_or_else(|error| {
            (
                error.status().as_u16(),
                json!(error.to_error_response()),
                None,
            )
        });
        println!("{}", serde_json::to_string(&response)?);
    }
    Ok(())
}
