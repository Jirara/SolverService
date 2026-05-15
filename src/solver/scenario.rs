//! Scenario evaluator — evaluates a batch of expressions against a variable binding map.
//!
//! Used to test hypothetical variable assignments against a set of expressions —
//! both numeric ("what is KE given these values?") and boolean ("does stress ≤ yield?").
//! Each expression is tagged with a caller-provided `id` string so results can be
//! matched back to the inputs.
//!
//! Unlike the other solvers, this never returns an error. Evaluation failures
//! (unresolved variables, division by zero) are captured per-entry as `violation`
//! strings rather than propagating as `Result` errors. This allows a mixed batch
//! of valid and invalid expressions to be evaluated in one call.
//!
//! ## Input format
//!
//! Each [`ScenarioEntry`] contains:
//! - `id` — caller-assigned string identifier
//! - `expr` — a [`SolverExpr`] which is either `Numeric(Expr)` or `Boolean(BoolExpr)`
//!
//! Serialised as: `{ "id": "ke", "expr": { "kind": "Numeric", "expr": { "t": "Num", "v": 9.0 } } }`

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::solver::eval::{eval_bool, eval_expr};
use crate::types::{
    expr::{BoolExpr, Expr},
    ids::VariableId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "expr")]
pub enum SolverExpr {
    Numeric(Expr),
    Boolean(BoolExpr),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioEntry {
    pub id: String,
    pub expr: SolverExpr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResult {
    pub id: String,
    pub holds: bool,
    pub value: Option<f64>,
    pub violation: Option<String>,
}

/// Evaluate each expression in `entries` against `bindings`.
/// Never fails — evaluation errors are recorded as violations.
pub fn evaluate_scenario(
    entries: &[ScenarioEntry],
    bindings: &HashMap<VariableId, f64>,
) -> Vec<ScenarioResult> {
    entries
        .iter()
        .map(|entry| match &entry.expr {
            SolverExpr::Numeric(expr) => match eval_expr(expr, bindings) {
                Ok(v) => ScenarioResult {
                    id: entry.id.clone(),
                    holds: true,
                    value: Some(v),
                    violation: None,
                },
                Err(e) => ScenarioResult {
                    id: entry.id.clone(),
                    holds: false,
                    value: None,
                    violation: Some(e.to_string()),
                },
            },
            SolverExpr::Boolean(expr) => match eval_bool(expr, bindings) {
                Ok(true) => ScenarioResult {
                    id: entry.id.clone(),
                    holds: true,
                    value: None,
                    violation: None,
                },
                Ok(false) => ScenarioResult {
                    id: entry.id.clone(),
                    holds: false,
                    value: None,
                    violation: Some("constraint not satisfied".into()),
                },
                Err(e) => ScenarioResult {
                    id: entry.id.clone(),
                    holds: false,
                    value: None,
                    violation: Some(e.to_string()),
                },
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::expr::Op;

    fn num(v: f64) -> Expr { Expr::Num(v) }

    fn entry(id: &str, expr: SolverExpr) -> ScenarioEntry {
        ScenarioEntry { id: id.into(), expr }
    }

    #[test]
    fn numeric_entry_returns_value() {
        let results = evaluate_scenario(
            &[entry("ke", SolverExpr::Numeric(num(98.1)))],
            &HashMap::new(),
        );
        assert_eq!(results[0].id, "ke");
        assert!(results[0].holds);
        assert!((results[0].value.unwrap() - 98.1).abs() < 1e-9);
    }

    #[test]
    fn boolean_entry_holds_true() {
        let expr = SolverExpr::Boolean(BoolExpr::Relation {
            op: Op::Lte,
            left: num(100.0),
            right: num(250.0),
        });
        let results = evaluate_scenario(&[entry("c1", expr)], &HashMap::new());
        assert!(results[0].holds);
        assert!(results[0].violation.is_none());
    }

    #[test]
    fn boolean_entry_holds_false_records_violation() {
        let expr = SolverExpr::Boolean(BoolExpr::Relation {
            op: Op::Gt,
            left: num(10.0),
            right: num(250.0),
        });
        let results = evaluate_scenario(&[entry("c2", expr)], &HashMap::new());
        assert!(!results[0].holds);
        assert!(results[0].violation.is_some());
    }

    #[test]
    fn unresolved_variable_recorded_as_violation_not_panic() {
        let id = VariableId::new();
        let results = evaluate_scenario(
            &[entry("bad", SolverExpr::Numeric(Expr::Var(id)))],
            &HashMap::new(),
        );
        assert!(!results[0].holds);
        assert!(results[0].violation.as_ref().unwrap().contains("unresolved variable"));
    }

    #[test]
    fn multiple_entries_all_evaluated() {
        let entries = vec![
            entry("a", SolverExpr::Numeric(num(1.0))),
            entry("b", SolverExpr::Numeric(num(2.0))),
            entry("c", SolverExpr::Numeric(num(3.0))),
        ];
        let results = evaluate_scenario(&entries, &HashMap::new());
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| r.holds));
        assert_eq!(results[1].value.unwrap(), 2.0);
    }

    #[test]
    fn mixed_pass_and_fail() {
        let entries = vec![
            entry("pass", SolverExpr::Boolean(BoolExpr::Relation {
                op: Op::Lt, left: num(1.0), right: num(2.0),
            })),
            entry("fail", SolverExpr::Boolean(BoolExpr::Relation {
                op: Op::Gt, left: num(1.0), right: num(2.0),
            })),
        ];
        let results = evaluate_scenario(&entries, &HashMap::new());
        assert!(results[0].holds);
        assert!(!results[1].holds);
    }
}
