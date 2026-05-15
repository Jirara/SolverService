//! POST /solve/expr — evaluate a single fully-resolved numeric expression.
//!
//! Accepts an Expr tree and a map of { VariableId -> f64 } bindings.
//! Returns the computed f64 result.
//!
//! All Var nodes must have a binding. Const and ExprRef nodes must be
//! resolved before calling — rejected with 422 unresolved_const / unresolved_ref.
//!
//! Request:  { "expr": <Expr>, "bindings": { "<uuid>": <f64>, ... } }
//! Response: { "result": <f64> }
//! Errors:   422 with { "error": "<code>", "detail": "<message>" }

use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::AppError;
use crate::solver::eval::eval_expr;
use crate::types::{expr::Expr, ids::VariableId};

#[derive(Debug, Deserialize)]
pub struct Request {
    pub expr: Expr,
    pub bindings: HashMap<VariableId, f64>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub result: f64,
}

pub async fn handler(
    Json(req): Json<Request>,
) -> Result<Json<Response>, AppError> {
    let result = eval_expr(&req.expr, &req.bindings)
        .map_err(|e| AppError::from(crate::error::SolveError::Eval(e)))?;
    Ok(Json(Response { result }))
}
