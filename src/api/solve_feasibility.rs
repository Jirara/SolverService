use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::AppError;
use crate::solver::feasibility::check_feasibility;
use crate::types::{expr::BoolExpr, ids::VariableId};

#[derive(Debug, Deserialize)]
pub struct Request {
    pub constraints: Vec<BoolExpr>,
    pub bindings: HashMap<VariableId, f64>,
    pub point: Option<HashMap<VariableId, f64>>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub feasible: bool,
    pub bounded: Option<bool>,
    pub description: String,
    pub contains_point: Option<bool>,
    pub violations: Vec<String>,
}

pub async fn handler(
    Json(req): Json<Request>,
) -> Result<Json<Response>, AppError> {
    let refs: Vec<&BoolExpr> = req.constraints.iter().collect();
    let res = check_feasibility(&refs, &req.bindings, req.point.as_ref())?;
    Ok(Json(Response {
        feasible:       res.feasible,
        bounded:        res.bounded,
        description:    res.description,
        contains_point: res.contains_point,
        violations:     res.violations,
    }))
}
