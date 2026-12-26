//! Execution of one Bulk request.

use serde_json::Value;

use crate::v2::{
    bulk::{planner::Plan, references},
    error::{BulkError, InternalError, OperationContext, OperationPhase, SchemaError},
    redaction::Redacted,
    resource::json,
    BulkMethod, BulkOperation, BulkOperationResponse, BulkRequest, BulkResponse, ETag,
    ErrorResponse, Patch, Resource, ResourceOperation, Scim, ScimError,
};

/// A checked Bulk request, bound to the [`Scim`] that parsed it.
///
/// Execute the steps in the order that [`Self::next_step`] returns them. A
/// cycle runs as a group. Reserve ids before writing its members.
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
    operations: Vec<BulkOperation>,
    plan: Plan,
    error_limit: Option<usize>,
    started: usize,
    failures: usize,
    outcomes: Vec<BulkOperationResponse>,
    fault: Option<ScimError>,
}

impl Bulk {
    fn new(scim: &Scim, mut request: BulkRequest) -> Result<Self, ScimError> {
        let plan = Plan::new(&mut request.operations)?;
        Ok(Self {
            scim: scim.clone(),
            plan,
            operations: request.operations,
            error_limit: request.fail_on_errors.map(|limit| limit.max(1)),
            started: 0,
            failures: 0,
            outcomes: Vec::new(),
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
        if self.fault.is_some() || self.stopped() || self.started != self.outcomes.len() {
            return None;
        }
        let index = *self.plan.order.get(self.started)?;
        self.started += 1;
        Some(BulkStep { bulk: self, index })
    }

    /// Builds the response, with one entry for each recorded step.
    ///
    /// Entries follow the execution order.
    ///
    /// # Errors
    ///
    /// Returns a server error when a planned operation has no outcome, or when
    /// an outcome has a status that does not fit it.
    pub fn finish(self) -> Result<BulkResponse, ScimError> {
        let stopped = self.stopped();
        if let Some(fault) = self.fault {
            return Err(fault);
        }
        if !stopped && self.outcomes.len() != self.plan.order.len() {
            return Err(response_fault(
                self.outcomes.len(),
                "",
                "a planned Bulk operation has no recorded outcome",
            ));
        }
        Ok(BulkResponse::new(self.outcomes))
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
        self.operation().method
    }

    /// Returns the operation.
    #[must_use]
    pub fn operation(&self) -> &BulkOperation {
        &self.bulk.operations[self.index]
    }

    /// Returns the bulk ids that the path or the data refers to.
    ///
    /// Includes [`Self::deferred_references`]. Earlier operations may have failed.
    #[must_use]
    pub fn references(&self) -> &[String] {
        &self.bulk.plan.references[self.index]
    }

    /// Lists the referenced POST ids that still need a reservation in this cycle.
    #[must_use]
    pub fn deferred_references(&self) -> &[String] {
        &self.bulk.plan.deferred[self.index]
    }

    /// Returns all operations in this cycle in execution order, or an empty iterator.
    ///
    /// Each pair contains the original request index and the current operation.
    /// On the first step, reserve ids for the group or stage the writes privately.
    /// Commit the links before reporting success.
    pub fn cycle(&self) -> impl Iterator<Item = (usize, &BulkOperation)> {
        self.bulk
            .plan
            .cycle(self.index)
            .iter()
            .map(|&index| (index, &self.bulk.operations[index]))
    }

    /// Replaces references in the path and data before you read the operation.
    ///
    /// Supply the permanent id for each referenced POST, including ids reserved
    /// for circular references. Pass raw ids. URI segments and PATCH literals
    /// are escaped separately. The operation changes only if every lookup succeeds.
    ///
    /// # Errors
    ///
    /// A missing mapping returns a conflict. An invalid permanent id is a
    /// server error.
    pub fn resolve_references<'id>(
        &mut self,
        mut lookup: impl FnMut(&str) -> Option<&'id str>,
    ) -> Result<(), ScimError> {
        if self.references().is_empty() {
            return Ok(());
        }
        let mut operation = self.operation().clone();
        let mut resolved = std::collections::HashMap::new();
        references::visit(&mut operation, |id| {
            if let Some(permanent) = resolved.get(id) {
                return Ok(Some(*permanent));
            }
            let permanent = lookup(id).ok_or_else(|| {
                if self
                    .deferred_references()
                    .iter()
                    .any(|deferred| deferred == id)
                {
                    BulkError::DependencyCycle {
                        indices: self.bulk.plan.cycle(self.index).to_vec(),
                    }
                } else {
                    BulkError::UnresolvedReference { index: self.index }
                }
            })?;
            if matches!(permanent, "" | "." | ".." | ".search") || permanent.contains("bulkId") {
                return Err(InternalError::Invariant {
                    diagnostic: "invalid permanent Bulk resource id".to_owned(),
                }
                .into());
            }
            resolved.insert(id.to_owned(), permanent);
            Ok(Some(permanent))
        })?;
        self.bulk.operations[self.index] = operation;
        Ok(())
    }

    /// Returns the operation data, to replace its references.
    #[must_use]
    pub fn data_mut(&mut self) -> Option<&mut Value> {
        self.bulk.operations[self.index].data.as_mut()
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
        let failed = outcome.is_err();
        match response(self.bulk.outcomes.len(), self.operation(), outcome) {
            Ok(response) => {
                self.bulk.failures += usize::from(failed);
                self.bulk.outcomes.push(response);
            }
            Err(fault) => self.bulk.fault = Some(fault),
        }
    }

    fn data(&self, expected: BulkMethod) -> Result<&Value, ScimError> {
        if self.method() != expected {
            return Err(response_fault(
                self.bulk.outcomes.len(),
                self.method().as_str(),
                "the adapter read a Bulk operation as another method",
            ));
        }
        self.operation().data.as_ref().ok_or_else(|| {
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
    /// Another status stops the request and makes [`Bulk::finish`] fail. Prefer [`Self::created`],
    /// [`Self::ok`], and [`Self::no_content`], which also set the location.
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

    /// Sets the response body. SCIM needs one only for failures.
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
    position: usize,
    operation: &BulkOperation,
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
            failure.location,
            failure.version.map(|version| version.to_string()),
            Some(failure.error.to_json_value()?),
        ),
    };
    let response = BulkOperationResponse {
        method: operation.method.as_str().to_owned(),
        bulk_id: operation.bulk_id.clone(),
        version,
        location,
        status,
        response,
    };
    response.validate_at(position)?;
    if response
        .status
        .parse::<u16>()
        .is_ok_and(|status| status >= 400)
        != failed
    {
        return Err(response_fault(
            position,
            operation.method.as_str(),
            "a Bulk outcome has a status of the other kind",
        ));
    }
    Ok(response)
}

fn response_fault(position: usize, method: &'static str, diagnostic: &str) -> ScimError {
    BulkError::ResponseValidation {
        context: OperationContext::new(position, method)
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
    /// The payload limit is checked before the body is decoded.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not a valid BulkRequest message,
    /// exceeds a limit, or refers to a missing POST `bulkId`.
    pub fn bulk(&self, body: impl AsRef<[u8]>) -> Result<Bulk, ScimError> {
        Bulk::new(self, BulkRequest::from_slice(body.as_ref(), self)?)
    }

    /// Parses a Bulk request like [`Self::bulk`] and accepts a body without
    /// `schemas`.
    ///
    /// # Errors
    ///
    /// Returns an error for every other deviation that [`Self::bulk`] rejects.
    pub fn bulk_tolerant(&self, body: impl AsRef<[u8]>) -> Result<Bulk, ScimError> {
        let request = BulkRequest::from_slice_tolerant(body.as_ref(), self)?;
        Bulk::new(self, request)
    }
}
