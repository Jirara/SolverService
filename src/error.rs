//! Error types for the solver service.
//!
//! Three levels of error:
//!
//! - [`EvalError`] — produced during expression tree evaluation. Covers unresolved
//!   nodes (variables not in bindings, constants not yet substituted, ExprRef not
//!   yet inlined) and arithmetic errors (division by zero, wrong operator category).
//!
//! - [`SolveError`] — produced by the solver modules. Wraps `EvalError` and adds
//!   solver-specific failures: non-linear expressions, underdetermined systems,
//!   no solution, unresolved references.
//!
//! - [`AppError`] — the Axum-compatible HTTP error response. Converts a `SolveError`
//!   into a 422 Unprocessable Entity response with a machine-readable `error` code
//!   and a human-readable `detail` string:
//!   ```json
//!   { "error": "unresolved_variable", "detail": "unresolved variable: <uuid>" }
//!   ```

use thiserror::Error;
use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use crate::types::ids::{ConstantId, ExpressionId, VariableId};

#[derive(Debug, Error)]
pub enum EvalError {
    #[error("unresolved variable: {0}")]
    UnresolvedVariable(VariableId),
    #[error("unresolved constant (substitute before eval): {0}")]
    UnresolvedConst(ConstantId),
    #[error("unresolved expression reference (inline before eval): {0}")]
    UnresolvedRef(ExpressionId),
    #[error("division by zero")]
    DivisionByZero,
    #[error("operator {0} is not valid in this expression context")]
    InvalidOperator(String),
}

#[derive(Debug, Error)]
pub enum SolveError {
    #[error("eval error: {0}")]
    Eval(#[from] EvalError),
    #[error("non-linear expression: {0}")]
    NonLinear(String),
    #[error("expected an equality relation (op: eq), got something else")]
    NotAnEquation,
    #[error("underdetermined: need {needed} equations for {needed} unknowns, found {found}")]
    Underdetermined { needed: usize, found: usize },
    #[error("no solution exists for this system")]
    NoSolution,
    #[error("expression contains unresolved references — resolve before calling solver")]
    UnresolvedReference,
    #[error("operator {0} is not valid in this context")]
    InvalidOperator(String),
}

/// Axum-compatible error response
#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub code: &'static str,
    pub detail: String,
}

impl AppError {
    pub fn unprocessable(code: &'static str, detail: impl ToString) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code,
            detail: detail.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "error": self.code, "detail": self.detail })),
        )
            .into_response()
    }
}

impl From<SolveError> for AppError {
    fn from(e: SolveError) -> Self {
        let code = match &e {
            SolveError::Eval(EvalError::UnresolvedVariable(_)) => "unresolved_variable",
            SolveError::Eval(EvalError::UnresolvedConst(_))    => "unresolved_const",
            SolveError::Eval(EvalError::UnresolvedRef(_))      => "unresolved_ref",
            SolveError::Eval(EvalError::DivisionByZero)        => "division_by_zero",
            SolveError::Eval(EvalError::InvalidOperator(_))    => "invalid_operator",
            SolveError::NonLinear(_)                           => "non_linear",
            SolveError::NotAnEquation                          => "not_an_equation",
            SolveError::Underdetermined { .. }                 => "underdetermined",
            SolveError::NoSolution                             => "no_solution",
            SolveError::UnresolvedReference                    => "unresolved_reference",
            SolveError::InvalidOperator(_)                     => "invalid_operator",
        };
        Self::unprocessable(code, e)
    }
}
