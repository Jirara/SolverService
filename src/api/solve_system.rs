//! POST /solve/system — solve a system of linear equations for unknown variables.
//!
//! Accepts a list of BoolExpr equations (each must be Relation { op: Eq }),
//! a map of already-known variable bindings, and a list of unknown VariableIds.
//! Returns a solution map { VariableId -> f64 }.
//!
//! Equations must be linear — non-linear expressions return 422 non_linear.
//! Need exactly as many equations as unknowns — fewer returns 422 underdetermined.
//! Singular systems (no unique solution) return 422 no_solution.
//!
//! Request:  { "equations": [<BoolExpr>, ...], "bindings": {...}, "unknowns": ["<uuid>", ...] }
//! Response: { "solution": { "<uuid>": <f64>, ... } }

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
