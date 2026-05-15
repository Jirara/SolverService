//! POST /solve/scenario — evaluate a batch of expressions against hypothetical bindings.
//!
//! Each expression is tagged with a caller-provided id string. Both numeric
//! expressions ("what is KE?") and boolean constraints ("is stress <= yield?") 
//! can be mixed in one request.
//!
//! Never returns an HTTP error for evaluation failures — failures are recorded
//! per-entry as violation strings so a mixed batch always returns 200 with
//! per-expression results.
//!
//! Request:  { "expressions": [{ "id": str, "expr": <SolverExpr> }, ...], "bindings": {...} }
//! Response: { "results": [{ "id": str, "holds": bool, "value"?: f64, "violation"?: str }] }

use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::AppError;
use crate::solver::scenario::{evaluate_scenario, ScenarioEntry, ScenarioResult};
use crate::types::ids::VariableId;

#[derive(Debug, Deserialize)]
pub struct Request {
    pub expressions: Vec<ScenarioEntry>,
    pub bindings: HashMap<VariableId, f64>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub results: Vec<ScenarioResult>,
}

pub async fn handler(
    Json(req): Json<Request>,
) -> Result<Json<Response>, AppError> {
    let results = evaluate_scenario(&req.expressions, &req.bindings);
    Ok(Json(Response { results }))
}
