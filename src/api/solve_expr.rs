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
