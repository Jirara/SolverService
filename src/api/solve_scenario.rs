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
