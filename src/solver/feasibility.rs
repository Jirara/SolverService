//! Feasibility checker — evaluates whether a set of constraints can be satisfied.
//!
//! Takes a slice of `BoolExpr` constraints and an optional `point` (a map of
//! variable bindings). Two operating modes:
//!
//! ## With a point
//!
//! Evaluates every constraint at the given point. Reports:
//! - `feasible: true` if all constraints hold at the point
//! - `feasible: false` with a list of violations if any constraint fails
//! - `contains_point: Some(bool)` indicating whether the point is in the feasible region
//!
//! ## Without a point
//!
//! Returns a description of the constraint set. Full LP feasibility detection
//! (finding whether any feasible point exists at all) is deferred — supply a
//! candidate point to check membership.
//!
//! ## Operator reference
//!
//! Relational operators used in constraints:
//! `Lte` (≤), `Gte` (≥), `Lt` (<), `Gt` (>), `Eq` (=), `Ne` (≠)
//!
//! Compound constraints use `And`, `Or`, `Not` from [`BoolExpr`].

use std::collections::HashMap;
use crate::error::SolveError;
use crate::solver::eval::eval_bool;
use crate::types::{expr::BoolExpr, ids::VariableId};

pub struct FeasibilityResult {
    pub feasible: bool,
    pub bounded: Option<bool>,
    pub description: String,
    pub contains_point: Option<bool>,
    pub violations: Vec<String>,
}

/// Check feasibility of a set of constraints.
/// If `point` is supplied: evaluate every constraint at that point and report violations.
/// If no point: describe the constraint set (full LP feasibility detection is deferred).
pub fn check_feasibility(
    constraints: &[&BoolExpr],
    known: &HashMap<VariableId, f64>,
    point: Option<&HashMap<VariableId, f64>>,
) -> Result<FeasibilityResult, SolveError> {
    if let Some(pt) = point {
        let mut bindings = known.clone();
        bindings.extend(pt.iter().map(|(k, v)| (k.clone(), *v)));

        let mut violations = Vec::new();
        for (i, constraint) in constraints.iter().enumerate() {
            match eval_bool(constraint, &bindings) {
                Ok(true) => {}
                Ok(false) => violations.push(format!("constraint[{}] not satisfied", i)),
                Err(e) => return Err(SolveError::Eval(e)),
            }
        }

        let feasible = violations.is_empty();
        return Ok(FeasibilityResult {
            feasible,
            bounded: None,
            description: if feasible {
                "Point satisfies all constraints.".into()
            } else {
                format!("{} constraint(s) violated.", violations.len())
            },
            contains_point: Some(feasible),
            violations,
        });
    }

    // No point — describe without solving
    Ok(FeasibilityResult {
        feasible: true,
        bounded: None,
        description: format!(
            "{} constraint(s) defined. Supply a point to check membership.",
            constraints.len()
        ),
        contains_point: None,
        violations: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::expr::{BoolExpr, Expr, Op};

    fn lte(l: f64, r: f64) -> BoolExpr {
        BoolExpr::Relation { op: Op::Lte, left: Expr::Num(l), right: Expr::Num(r) }
    }

    fn gte(l: f64, r: f64) -> BoolExpr {
        BoolExpr::Relation { op: Op::Gte, left: Expr::Num(l), right: Expr::Num(r) }
    }

    #[test]
    fn point_satisfies_all_constraints() {
        let c1 = lte(100.0, 250.0);
        let c2 = gte(100.0, 0.0);
        let result = check_feasibility(&[&c1, &c2], &HashMap::new(), Some(&HashMap::new())).unwrap();
        assert!(result.feasible);
        assert_eq!(result.contains_point, Some(true));
        assert!(result.violations.is_empty());
    }

    #[test]
    fn point_violates_constraint() {
        let c1 = lte(300.0, 250.0);
        let result = check_feasibility(&[&c1], &HashMap::new(), Some(&HashMap::new())).unwrap();
        assert!(!result.feasible);
        assert_eq!(result.violations.len(), 1);
        assert_eq!(result.contains_point, Some(false));
    }

    #[test]
    fn multiple_violations_all_reported() {
        let c1 = lte(300.0, 250.0);
        let c2 = lte(400.0, 250.0);
        let result = check_feasibility(&[&c1, &c2], &HashMap::new(), Some(&HashMap::new())).unwrap();
        assert_eq!(result.violations.len(), 2);
    }

    #[test]
    fn no_point_returns_description() {
        let c1 = lte(100.0, 250.0);
        let result = check_feasibility(&[&c1], &HashMap::new(), None).unwrap();
        assert!(result.contains_point.is_none());
        assert!(result.description.contains("1 constraint"));
    }

    #[test]
    fn stress_within_yield_strength() {
        let sigma = VariableId::new();
        let yield_s = VariableId::new();
        let constraint = BoolExpr::Relation {
            op: Op::Lte,
            left: Expr::Var(sigma.clone()),
            right: Expr::Var(yield_s.clone()),
        };
        let mut point = HashMap::new();
        point.insert(sigma, 100_000.0);
        point.insert(yield_s, 250_000.0);
        let result = check_feasibility(&[&constraint], &HashMap::new(), Some(&point)).unwrap();
        assert!(result.feasible);
    }

    #[test]
    fn stress_exceeds_yield_strength() {
        let sigma = VariableId::new();
        let yield_s = VariableId::new();
        let constraint = BoolExpr::Relation {
            op: Op::Lte,
            left: Expr::Var(sigma.clone()),
            right: Expr::Var(yield_s.clone()),
        };
        let mut point = HashMap::new();
        point.insert(sigma, 300_000.0);
        point.insert(yield_s, 250_000.0);
        let result = check_feasibility(&[&constraint], &HashMap::new(), Some(&point)).unwrap();
        assert!(!result.feasible);
    }
}
