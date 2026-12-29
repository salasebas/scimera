//! Execution of one Bulk request.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::v2::{
    bulk::{base_url::BaseUrl, planner::Plan, references, request::ReceivedRequest},
    error::{
        BulkError, InternalError, OperationContext, OperationPhase, SchemaError, ServiceError,
    },
    redaction::Redacted,
    resource::json,
    BulkMethod, BulkOperation, BulkOperationResponse, BulkResponse, ETag, ErrorResponse, Patch,
    Resource, ResourceOperation, Scim, ScimError,
};

/// A checked Bulk request, bound to the [`Scim`] that parsed it.
///
/// Execute the steps in the order that [`Self::next_step`] returns them. Use
/// [`BulkStep::deferred_references`] to identify circular dependencies.
///
/// An operation that cannot run, for example because of its path, gets no step.
/// Its error is in the response and counts toward `failOnErrors`.
///
/// ```
/// use scimera::v2::{BulkFailure, BulkStep, BulkSuccess, Scim, User};
///
/// fn execute(step: &BulkStep<'_>) -> Result<BulkSuccess, BulkFailure> {
///     let user: User = step.create()?;
///     let id = user.user_name.unwrap_or_default();
///     Ok(BulkSuccess::created(format!("https://example.com/v2/Users/{id}")))
/// }
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let mut bulk = Scim::default().bulk(
///     r#"{
///         "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
///         "Operations": [{
///             "method": "POST", "path": "/Users", "bulkId": "a",
///             "data": {
///                 "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
///                 "userName": "ada"
///             }
///         }]
///     }"#,
///     "https://example.com/v2",
/// )?;
/// while let Some(step) = bulk.next_step() {
///     let outcome = execute(&step);
///     step.record(outcome);
/// }
/// let response = bulk.finish()?;
/// assert_eq!(response.operations[0].status, "201");
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Bulk {
    scim: Scim,
    base_url: BaseUrl,
    operations: Vec<Option<Result<BulkOperation, BulkOperationResponse>>>,
    rejections: Vec<ScimError>,
    plan: Plan,
    error_limit: Option<usize>,
    started: usize,
    failures: usize,
    outcomes: BTreeMap<usize, BulkOperationResponse>,
    fault: Option<ScimError>,
}

impl Bulk {
    fn new(
        scim: &Scim,
        base_url: BaseUrl,
        mut request: ReceivedRequest,
    ) -> Result<Self, ScimError> {
        let plan = Plan::new(&mut request.operations, scim.limits())?;
        let mut operations = Vec::with_capacity(request.operations.len());
        let mut rejections = Vec::new();
        for (index, entry) in request.operations.into_iter().enumerate() {
            operations.push(Some(match entry {
                Ok(operation) => Ok(operation),
                Err(rejected) => {
                    let failure = rejected.error.to_error_response().into();
                    rejections.push(rejected.error);
                    Err(response(
                        index,
                        &rejected.method,
                        rejected.bulk_id,
                        &rejected.path,
                        &base_url,
                        Err(failure),
                    )?)
                }
            }));
        }
        Ok(Self {
            scim: scim.clone(),
            plan,
            base_url,
            operations,
            rejections,
            error_limit: request.fail_on_errors.map(|limit| limit.max(1)),
            started: 0,
            failures: 0,
            outcomes: BTreeMap::new(),
            fault: None,
        })
    }

    /// Returns the next operation to execute.
    ///
    /// Returns `None` after the last operation or after `failOnErrors`
    /// failures. It also returns `None` when the previous step was dropped
    /// without [`BulkStep::record`] or got an outcome that does not fit it. In
    /// those cases [`Self::finish`] fails.
    pub fn next_step(&mut self) -> Option<BulkStep<'_>> {
        while self.fault.is_none() && !self.stopped() && self.started == self.outcomes.len() {
            let index = *self.plan.order.get(self.started)?;
            let received = self.operations.get_mut(index)?.take()?;
            self.started += 1;
            match received {
                Ok(operation) => {
                    return Some(BulkStep {
                        bulk: self,
                        index,
                        operation,
                        resolved: false,
                    })
                }
                Err(rejected) => self.report(index, rejected),
            }
        }
        None
    }

    /// Returns why each rejected operation cannot run, for example for a log.
    ///
    /// The error context holds the zero-based position in the request. The
    /// response reports these errors, up to the `failOnErrors` limit.
    #[must_use]
    pub fn rejections(&self) -> &[ScimError] {
        &self.rejections
    }

    /// Builds the response, with one entry for each processed operation.
    ///
    /// Entries follow the request order, which can differ from the execution
    /// order. Operations that `failOnErrors` stopped have no entry.
    ///
    /// # Errors
    ///
    /// Returns a server error when a planned operation has no outcome, or when
    /// an outcome does not fit it, for example a created resource without a
    /// location.
    pub fn finish(mut self) -> Result<BulkResponse, ScimError> {
        let unfinished = self.next_step().is_some();
        if let Some(fault) = self.fault {
            return Err(fault);
        }
        if unfinished || self.started != self.outcomes.len() {
            return Err(response_fault(
                self.plan.order[self.outcomes.len()],
                "",
                "a planned Bulk operation has no recorded outcome",
            ));
        }
        Ok(BulkResponse::new(self.outcomes.into_values().collect()))
    }

    fn report(&mut self, index: usize, response: BulkOperationResponse) {
        self.failures += usize::from(response.is_failure());
        self.outcomes.insert(index, response);
    }

    fn stopped(&self) -> bool {
        self.error_limit.is_some_and(|limit| self.failures >= limit)
    }
}

/// One operation of a [`Bulk`] request.
///
/// The step borrows its request, so the next operation cannot start before
/// this one has an outcome.
#[derive(Debug)]
pub struct BulkStep<'b> {
    bulk: &'b mut Bulk,
    index: usize,
    operation: BulkOperation,
    resolved: bool,
}

impl BulkStep<'_> {
    /// Returns the zero-based position of the operation in the request.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// Returns the operation method.
    #[must_use]
    pub fn method(&self) -> BulkMethod {
        self.operation.method
    }

    /// Returns the operation.
    #[must_use]
    pub const fn operation(&self) -> &BulkOperation {
        &self.operation
    }

    /// Returns the bulk ids that the path or the data refers to.
    ///
    /// These are the original, distinct POST ids, even after substitution.
    /// An earlier POST can have failed.
    #[must_use]
    pub fn references(&self) -> &[String] {
        &self.bulk.plan.references[self.index]
    }

    /// Returns the ids of pending POST operations, including self-references.
    ///
    /// Reserve permanent ids for these references before writing the cycle.
    /// The adapter owns transaction boundaries and rollback.
    #[must_use]
    pub fn deferred_references(&self) -> &[String] {
        &self.bulk.plan.deferred[self.index]
    }

    /// Replaces references in the operation path, data, and PATCH filters.
    ///
    /// Supply the permanent id for each distinct POST id. For example,
    /// `step.resolve_references(|id| created.get(id).cloned())?`.
    /// A successful call takes effect once. A failed call leaves the operation unchanged.
    ///
    /// # Errors
    ///
    /// Returns 409 when a lookup fails, including a failed attempt to reserve
    /// an id for a cycle. Invalid permanent ids are adapter errors.
    pub fn resolve_references(
        &mut self,
        mut lookup: impl FnMut(&str) -> Option<String>,
    ) -> Result<(), ScimError> {
        if self.resolved || self.references().is_empty() {
            return Ok(());
        }
        let mut ids = HashMap::new();
        for id in self.references() {
            let Some(permanent) = lookup(id) else {
                if self.deferred_references().contains(id) {
                    return Err(BulkError::DependencyCycle {
                        indices: self.bulk.plan.cycle(self.index).to_vec(),
                    }
                    .into());
                }
                return Err(ServiceError::Conflict {
                    resource: "Bulk dependency".into(),
                }
                .into());
            };
            if permanent.trim().is_empty()
                || matches!(permanent.as_str(), "." | ".." | ".search")
                || permanent.starts_with("bulkId:")
            {
                return Err(InternalError::Invariant {
                    diagnostic: "invalid permanent Bulk resource id".into(),
                }
                .into());
            }
            ids.insert(id.as_str(), permanent);
        }
        let mut operation = self.operation.clone();
        references::visit(&mut operation, self.bulk.scim.limits(), |id| {
            ids.get(id).map(String::as_str)
        })?;
        self.operation = operation;
        self.resolved = true;
        Ok(())
    }

    /// Returns the operation data for adapter-specific edits after substitution.
    #[must_use]
    pub fn data_mut(&mut self) -> Option<&mut Value> {
        self.operation.data.as_mut()
    }

    /// Reads the data of a POST operation like [`Scim::create`].
    ///
    /// # Errors
    ///
    /// Returns an error when there is no data or it is not a valid new
    /// resource, and a server error when the operation has another method.
    pub fn create<T: Resource>(&self) -> Result<T, ScimError> {
        self.resource(BulkMethod::Post, ResourceOperation::CreateRequest)
    }

    /// Reads the data of a PUT operation like [`Scim::replace`].
    ///
    /// # Errors
    ///
    /// Returns an error when there is no data or it is not a valid replacement,
    /// and a server error when the operation has another method.
    pub fn replace<T: Resource>(&self) -> Result<T, ScimError> {
        self.resource(BulkMethod::Put, ResourceOperation::ReplaceRequest)
    }

    /// Reads the data of a PATCH operation like [`Scim::patch`].
    ///
    /// # Errors
    ///
    /// Returns an error when there is no data or it is not a valid PatchOp
    /// message, and a server error when the operation has another method.
    pub fn patch(&self) -> Result<Patch, ScimError> {
        self.bulk
            .scim
            .patch_document(self.data(BulkMethod::Patch)?.clone())
    }

    /// Records the outcome and ends the step.
    ///
    /// The response takes its method and `bulkId` from the request. An outcome
    /// that does not fit the operation ends the request: no other step starts
    /// and [`Bulk::finish`] returns the server error.
    pub fn record(self, outcome: Result<BulkSuccess, BulkFailure>) {
        let BulkOperation {
            method,
            bulk_id,
            path,
            ..
        } = self.operation;
        match response(
            self.index,
            method.as_str(),
            bulk_id,
            &path,
            &self.bulk.base_url,
            outcome,
        ) {
            Ok(response) => self.bulk.report(self.index, response),
            Err(fault) => self.bulk.fault = Some(fault),
        }
    }

    fn data(&self, expected: BulkMethod) -> Result<&Value, ScimError> {
        if self.method() != expected {
            return Err(response_fault(
                self.index,
                self.method().as_str(),
                "the adapter read a Bulk operation as another method",
            ));
        }
        self.operation.data.as_ref().ok_or_else(|| {
            SchemaError::InvalidValue {
                path: "Operations.data".to_owned(),
            }
            .into()
        })
    }

    fn resource<T: Resource>(
        &self,
        method: BulkMethod,
        operation: ResourceOperation,
    ) -> Result<T, ScimError> {
        let resource = json::from_json_value(self.data(method)?.clone())?;
        self.bulk.scim.validate(&resource, operation)?;
        Ok(resource)
    }
}

/// A completed Bulk operation.
///
/// `Debug` redacts the response body, which can hold resource data.
#[derive(Clone, PartialEq)]
pub struct BulkSuccess {
    status: u16,
    location: Option<String>,
    version: Option<ETag>,
    response: Option<Value>,
}

impl BulkSuccess {
    /// Reports any status from 100 to 399.
    ///
    /// Another status stops the request and makes [`Bulk::finish`] fail. So do a
    /// missing [`Self::location`] and a status outside 200 to 299 without a
    /// [`Self::response`]. Prefer [`Self::created`], [`Self::ok`], and
    /// [`Self::no_content`], which also set the location.
    #[must_use]
    pub const fn new(status: u16) -> Self {
        Self {
            status,
            location: None,
            version: None,
            response: None,
        }
    }

    /// Reports 201 for a created resource at `location`.
    #[must_use]
    pub fn created(location: impl Into<String>) -> Self {
        Self::new(201).location(location)
    }

    /// Reports 200 for the changed resource at `location`.
    #[must_use]
    pub fn ok(location: impl Into<String>) -> Self {
        Self::new(200).location(location)
    }

    /// Reports 204 for the changed or deleted resource at `location`.
    #[must_use]
    pub fn no_content(location: impl Into<String>) -> Self {
        Self::new(204).location(location)
    }

    /// Sets the resource location.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Sets the resource version.
    #[must_use]
    pub fn version(mut self, version: ETag) -> Self {
        self.version = Some(version);
        self
    }

    /// Sets the response body. Required for a status outside 200 to 299.
    #[must_use]
    pub fn response(mut self, response: Value) -> Self {
        self.response = Some(response);
        self
    }
}

impl std::fmt::Debug for BulkSuccess {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            status,
            location,
            version,
            response,
        } = self;
        formatter
            .debug_struct("BulkSuccess")
            .field("status", status)
            .field("location", location)
            .field("version", version)
            .field("response", &response.as_ref().map(|_| Redacted))
            .finish()
    }
}

/// A failed Bulk operation.
///
/// It converts from [`ScimError`] and [`ErrorResponse`], so `?` reports the
/// failure of one operation without ending the request.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkFailure {
    error: Box<ErrorResponse>,
    location: Option<String>,
    version: Option<ETag>,
}

impl BulkFailure {
    /// Sets the location of an existing resource. A failed create has none.
    ///
    /// Without it, a failed PUT, PATCH, or DELETE uses the base URL and the
    /// operation path.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Sets the current version of an existing resource, for example after a
    /// failed precondition.
    #[must_use]
    pub fn version(mut self, version: ETag) -> Self {
        self.version = Some(version);
        self
    }
}

impl From<ErrorResponse> for BulkFailure {
    fn from(error: ErrorResponse) -> Self {
        Self {
            error: Box::new(error),
            location: None,
            version: None,
        }
    }
}

impl From<ScimError> for BulkFailure {
    fn from(error: ScimError) -> Self {
        error.to_error_response().into()
    }
}

fn response(
    index: usize,
    method: &str,
    bulk_id: Option<String>,
    path: &str,
    base_url: &BaseUrl,
    outcome: Result<BulkSuccess, BulkFailure>,
) -> Result<BulkOperationResponse, ScimError> {
    let failed = outcome.is_err();
    let (status, location, version, response) = match outcome {
        Ok(success) => (
            success.status.to_string(),
            success.location,
            success.version.map(|version| version.to_string()),
            success.response,
        ),
        Err(failure) => (
            failure.error.status.clone(),
            failure.location.or_else(|| base_url.target(method, path)),
            failure.version.map(|version| version.to_string()),
            Some(failure.error.to_json_value()?),
        ),
    };
    let response = BulkOperationResponse {
        method: method.to_owned(),
        bulk_id,
        version,
        location,
        status,
        response,
    };
    response.validate_at(index)?;
    if response.is_failure() != failed {
        return Err(response_fault(
            index,
            method,
            "a Bulk outcome has a status of the other kind",
        ));
    }
    Ok(response)
}

fn response_fault(index: usize, method: &str, diagnostic: &str) -> ScimError {
    BulkError::ResponseValidation {
        context: OperationContext::new(index, method)
            .with_phase(OperationPhase::ResponseValidation),
        source: Box::new(
            InternalError::Invariant {
                diagnostic: diagnostic.to_owned(),
            }
            .into(),
        ),
    }
    .into()
}

impl Scim {
    /// Parses a Bulk request body and orders its operations.
    ///
    /// The payload limit is checked before the body is decoded. `base_url` is the
    /// absolute URL of your service root, such as `https://example.com/scim/v2`.
    /// The response needs it to locate the target of a failed operation.
    ///
    /// # Errors
    ///
    /// Returns an error when:
    ///
    /// - the body is not a UTF-8 JSON object
    /// - `schemas`, `failOnErrors`, or `Operations` is invalid
    /// - an entry is not an object with a non-empty `method`
    /// - two operations have the same `bulkId`
    /// - the request exceeds a limit
    ///
    /// Any other fault in the body rejects only its operation. See
    /// [`Bulk::rejections`]. Returns a server error for an invalid `base_url`.
    pub fn bulk(
        &self,
        body: impl AsRef<[u8]>,
        base_url: impl AsRef<str>,
    ) -> Result<Bulk, ScimError> {
        let base_url = BaseUrl::parse(base_url.as_ref())?;
        let request = ReceivedRequest::from_slice(body.as_ref(), self)?;
        Bulk::new(self, base_url, request)
    }

    /// Parses a Bulk request like [`Self::bulk`] and accepts a body without
    /// `schemas`.
    ///
    /// # Errors
    ///
    /// Returns an error for every other deviation that [`Self::bulk`] rejects.
    pub fn bulk_tolerant(
        &self,
        body: impl AsRef<[u8]>,
        base_url: impl AsRef<str>,
    ) -> Result<Bulk, ScimError> {
        let base_url = BaseUrl::parse(base_url.as_ref())?;
        let request = ReceivedRequest::from_slice_tolerant(body.as_ref(), self)?;
        Bulk::new(self, base_url, request)
    }
}
