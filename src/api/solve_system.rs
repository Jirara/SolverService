use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::AppError;
use crate::solver::system::solve_system;
use crate::types::{expr::BoolExpr, ids::VariableId};

#[derive(Debug, Deserialize)]
pub struct Request {
    pub equations: Vec<BoolExpr>,
    pub bindings: HashMap<VariableId, f64>,
    pub unknowns: Vec<VariableId>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub solution: HashMap<VariableId, f64>,
}

pub async fn handler(
    Json(req): Json<Request>,
) -> Result<Json<Response>, AppError> {
    let eq_refs: Vec<&BoolExpr> = req.equations.iter().collect();
    let sol = solve_system(&eq_refs, &req.bindings, &req.unknowns)?;
    Ok(Json(Response { solution: sol.values }))
}
