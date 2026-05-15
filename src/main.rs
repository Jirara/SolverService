//! Solver Service — stateless Rust/Axum HTTP service for mathematical computation.
//!
//! Receives fully-resolved expression trees from the TypeScript resolution pipeline
//! and returns computed results. Has no database connection — all ExprRef and Const
//! nodes must be resolved by the caller before any endpoint is invoked.
//!
//! ## Endpoints
//!
//! | Method | Path                | Purpose                                      |
//! |--------|---------------------|----------------------------------------------|
//! | GET    | /health             | Liveness check                               |
//! | POST   | /solve/expr         | Evaluate a single numeric expression         |
//! | POST   | /solve/system       | Solve a system of linear equations           |
//! | POST   | /solve/feasibility  | Check constraint satisfaction at a point     |
//! | POST   | /solve/scenario     | Evaluate a batch of expressions              |
//!
//! ## Error format
//!
//! All 4xx responses use `{ "error": "snake_case_code", "detail": "human message" }`.
//! Mathematical failures (underdetermined, no solution, non-linear) are 422.
//! Infrastructure failures are 500.
//!
//! ## Running
//!
//! ```bash
//! PORT=4000 cargo run
//! ```

mod error;
mod types;
mod solver;
mod api;

use axum::{routing::{get, post}, Router, Json};
use chrono::Utc;
use serde_json::{json, Value};

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "timestamp": Utc::now().to_rfc3339() }))
}

pub fn build_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/solve/expr",        post(api::solve_expr::handler))
        .route("/solve/system",      post(api::solve_system::handler))
        .route("/solve/feasibility", post(api::solve_feasibility::handler))
        .route("/solve/scenario",    post(api::solve_scenario::handler))
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "4000".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("[solver] Listening on http://{addr}");
    axum::serve(listener, build_router()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;
    use serde_json::json;
    use uuid::Uuid;

    fn server() -> TestServer {
        TestServer::new(build_router())
    }

    // ── /health ────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn health_returns_ok() {
        let response: axum_test::TestResponse = server().get("/health").await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["status"], "ok");
        assert!(body["timestamp"].is_string());
    }

    // ── /solve/expr ────────────────────────────────────────────────────────

    #[tokio::test]
    async fn solve_expr_literal() {
        let response: axum_test::TestResponse = server()
            .post("/solve/expr")
            .json(&json!({ "expr": { "t": "Num", "v": 42.0 }, "bindings": {} }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert!((body["result"].as_f64().unwrap() - 42.0).abs() < 1e-9);
    }

    #[tokio::test]
    async fn solve_expr_binop_add() {
        let response: axum_test::TestResponse = server()
            .post("/solve/expr")
            .json(&json!({
                "expr": { "t": "BinOp", "v": {
                    "op": "add",
                    "left":  { "t": "Num", "v": 3.0 },
                    "right": { "t": "Num", "v": 4.0 }
                }},
                "bindings": {}
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert!((body["result"].as_f64().unwrap() - 7.0).abs() < 1e-9);
    }

    #[tokio::test]
    async fn solve_expr_bound_variable() {
        let var_id = Uuid::new_v4().to_string();
        let response: axum_test::TestResponse = server()
            .post("/solve/expr")
            .json(&json!({
                "expr": { "t": "Var", "v": var_id },
                "bindings": { var_id: 99.0 }
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert!((body["result"].as_f64().unwrap() - 99.0).abs() < 1e-9);
    }

    #[tokio::test]
    async fn solve_expr_unbound_var_returns_422() {
        let var_id = Uuid::new_v4().to_string();
        let response: axum_test::TestResponse = server()
            .post("/solve/expr")
            .json(&json!({ "expr": { "t": "Var", "v": var_id }, "bindings": {} }))
            .await;
        response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["error"], "unresolved_variable");
    }

    #[tokio::test]
    async fn solve_expr_division_by_zero_returns_422() {
        let response: axum_test::TestResponse = server()
            .post("/solve/expr")
            .json(&json!({
                "expr": { "t": "BinOp", "v": {
                    "op": "div",
                    "left":  { "t": "Num", "v": 1.0 },
                    "right": { "t": "Num", "v": 0.0 }
                }},
                "bindings": {}
            }))
            .await;
        response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["error"], "division_by_zero");
    }

    // ── /solve/system ──────────────────────────────────────────────────────
    // x + y = 5, x - y = 1  →  x=3, y=2

    #[tokio::test]
    async fn solve_system_two_by_two() {
        let x = Uuid::new_v4().to_string();
        let y = Uuid::new_v4().to_string();
        let response: axum_test::TestResponse = server()
            .post("/solve/system")
            .json(&json!({
                "equations": [
                    { "t": "Relation", "v": { "op": "eq",
                        "left":  { "t": "BinOp", "v": { "op": "add", "left": { "t": "Var", "v": x }, "right": { "t": "Var", "v": y } } },
                        "right": { "t": "Num", "v": 5.0 } }},
                    { "t": "Relation", "v": { "op": "eq",
                        "left":  { "t": "BinOp", "v": { "op": "sub", "left": { "t": "Var", "v": x }, "right": { "t": "Var", "v": y } } },
                        "right": { "t": "Num", "v": 1.0 } }}
                ],
                "bindings": {},
                "unknowns": [x, y]
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert!((body["solution"][&x].as_f64().unwrap() - 3.0).abs() < 1e-9);
        assert!((body["solution"][&y].as_f64().unwrap() - 2.0).abs() < 1e-9);
    }

    #[tokio::test]
    async fn solve_system_underdetermined_returns_422() {
        let x = Uuid::new_v4().to_string();
        let y = Uuid::new_v4().to_string();
        let response: axum_test::TestResponse = server()
            .post("/solve/system")
            .json(&json!({
                "equations": [
                    { "t": "Relation", "v": { "op": "eq",
                        "left": { "t": "BinOp", "v": { "op": "add", "left": { "t": "Var", "v": x }, "right": { "t": "Var", "v": y } } },
                        "right": { "t": "Num", "v": 5.0 } }}
                ],
                "bindings": {},
                "unknowns": [x, y]
            }))
            .await;
        response.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["error"], "underdetermined");
    }

    // ── /solve/feasibility ─────────────────────────────────────────────────

    #[tokio::test]
    async fn feasibility_point_within_constraints() {
        let response: axum_test::TestResponse = server()
            .post("/solve/feasibility")
            .json(&json!({
                "constraints": [
                    { "t": "Relation", "v": { "op": "lte", "left": { "t": "Num", "v": 100.0 }, "right": { "t": "Num", "v": 250.0 } }}
                ],
                "bindings": {},
                "point": {}
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["feasible"], true);
        assert_eq!(body["contains_point"], true);
    }

    #[tokio::test]
    async fn feasibility_point_violates_constraint() {
        let response: axum_test::TestResponse = server()
            .post("/solve/feasibility")
            .json(&json!({
                "constraints": [
                    { "t": "Relation", "v": { "op": "lte", "left": { "t": "Num", "v": 300.0 }, "right": { "t": "Num", "v": 250.0 } }}
                ],
                "bindings": {},
                "point": {}
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["feasible"], false);
        assert_eq!(body["violations"].as_array().unwrap().len(), 1);
    }

    // ── /solve/scenario ────────────────────────────────────────────────────

    #[tokio::test]
    async fn scenario_mixed_expressions() {
        let response: axum_test::TestResponse = server()
            .post("/solve/scenario")
            .json(&json!({
                "expressions": [
                    { "id": "ke", "expr": { "kind": "Numeric", "expr": { "t": "Num", "v": 98.1 } } },
                    { "id": "ok", "expr": { "kind": "Boolean", "expr": {
                        "t": "Relation", "v": { "op": "lte",
                            "left":  { "t": "Num", "v": 98.1 },
                            "right": { "t": "Num", "v": 500.0 }
                        }
                    }}}
                ],
                "bindings": {}
            }))
            .await;
        response.assert_status_ok();
        let body = response.json::<serde_json::Value>();
        let results = body["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["id"], "ke");
        assert_eq!(results[0]["holds"], true);
        assert_eq!(results[1]["id"], "ok");
        assert_eq!(results[1]["holds"], true);
    }
}
