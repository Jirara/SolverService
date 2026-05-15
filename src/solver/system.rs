//! Linear system solver using LU decomposition.
//!
//! Solves a system of linear equations `Ax = b` for a set of unknown variables,
//! given a list of `BoolExpr::Relation { op: Eq, .. }` equations and a map of
//! already-known variable values.
//!
//! ## Algorithm
//!
//! Each equation is reduced to a [`LinearForm`]: a map of `{ VariableId → coefficient }`
//! plus a constant term, representing `Σ(coef×var) + constant = 0`.
//! The first `n` equations (where `n` = number of unknowns) are assembled into
//! an `n×n` coefficient matrix `A` and right-hand side vector `b`.
//! `nalgebra`'s LU decomposition solves `Ax = b`.
//!
//! ## Limitations
//!
//! - Linear equations only. Non-linear expressions (variable × variable, variable^n
//!   where n ≠ 1) return [`SolveError::NonLinear`].
//! - Exactly `n` equations are used for `n` unknowns. Additional equations are ignored.
//!   Contradictory overdetermined systems are not detected — the first `n` equations win.
//! - Singular matrices (no unique solution) return [`SolveError::NoSolution`].

use std::collections::HashMap;
use crate::error::SolveError;
use crate::types::{
    expr::{BoolExpr, Expr, Op},
    ids::VariableId,
};

/// A linear expression: Σ(coefficient × variable) + constant = 0
#[derive(Debug, Clone)]
struct LinearForm {
    coefficients: HashMap<VariableId, f64>,
    constant: f64,
}

impl LinearForm {
    fn of_const(v: f64) -> Self {
        Self { coefficients: HashMap::new(), constant: v }
    }

    fn of_var(id: VariableId) -> Self {
        let mut c = HashMap::new();
        c.insert(id, 1.0);
        Self { coefficients: c, constant: 0.0 }
    }

    fn has_vars(&self) -> bool {
        !self.coefficients.is_empty()
    }

    fn add(mut self, other: Self) -> Self {
        for (id, coef) in other.coefficients {
            *self.coefficients.entry(id).or_insert(0.0) += coef;
        }
        self.constant += other.constant;
        self
    }

    fn sub(self, other: Self) -> Self {
        let negated = Self {
            coefficients: other.coefficients.into_iter().map(|(k, v)| (k, -v)).collect(),
            constant: -other.constant,
        };
        self.add(negated)
    }

    fn scale(mut self, factor: f64) -> Self {
        for v in self.coefficients.values_mut() {
            *v *= factor;
        }
        self.constant *= factor;
        self
    }
}

fn extract_linear(
    expr: &Expr,
    known: &HashMap<VariableId, f64>,
) -> Result<LinearForm, SolveError> {
    match expr {
        Expr::Num(n) => Ok(LinearForm::of_const(*n)),
        Expr::Var(id) => {
            if let Some(&val) = known.get(id) {
                Ok(LinearForm::of_const(val))
            } else {
                Ok(LinearForm::of_var(id.clone()))
            }
        }
        Expr::Const(_) | Expr::ExprRef(_) => Err(SolveError::UnresolvedReference),
        Expr::Neg(inner) => Ok(extract_linear(inner, known)?.scale(-1.0)),
        Expr::BinOp { op, left, right } => {
            let l = extract_linear(left, known)?;
            let r = extract_linear(right, known)?;
            match op {
                Op::Add => Ok(l.add(r)),
                Op::Sub => Ok(l.sub(r)),
                Op::Mul => {
                    if !l.has_vars() {
                        Ok(r.scale(l.constant))
                    } else if !r.has_vars() {
                        Ok(l.scale(r.constant))
                    } else {
                        Err(SolveError::NonLinear("variable × variable".into()))
                    }
                }
                Op::Div => {
                    if !r.has_vars() && r.constant != 0.0 {
                        Ok(l.scale(1.0 / r.constant))
                    } else {
                        Err(SolveError::NonLinear("division by variable or zero".into()))
                    }
                }
                Op::Pow => {
                    if !r.has_vars() && r.constant == 1.0 {
                        Ok(l) // x^1 = x
                    } else if !l.has_vars() && !r.has_vars() {
                        Ok(LinearForm::of_const(l.constant.powf(r.constant)))
                    } else {
                        Err(SolveError::NonLinear("power expression".into()))
                    }
                }
                other => Err(SolveError::InvalidOperator(format!("{other:?}"))),
            }
        }
    }
}

pub struct SystemSolution {
    pub values: HashMap<VariableId, f64>,
}

/// Solve a system of linear equations for `unknowns`.
/// Each equation must be BoolExpr::Relation { op: Eq, .. }.
/// `known` contains already-determined variable values.
pub fn solve_system(
    equations: &[&BoolExpr],
    known: &HashMap<VariableId, f64>,
    unknowns: &[VariableId],
) -> Result<SystemSolution, SolveError> {
    if unknowns.is_empty() {
        return Ok(SystemSolution { values: HashMap::new() });
    }
    let n = unknowns.len();

    // Extract linear form: lhs - rhs = 0 for each equation
    let mut rows: Vec<LinearForm> = Vec::new();
    for eq in equations {
        match eq {
            BoolExpr::Relation { op: Op::Eq, left, right } => {
                let l = extract_linear(left, known)?;
                let r = extract_linear(right, known)?;
                rows.push(l.sub(r));
            }
            _ => return Err(SolveError::NotAnEquation),
        }
    }

    if rows.len() < n {
        return Err(SolveError::Underdetermined { needed: n, found: rows.len() });
    }

    // Build n×n matrix A and rhs vector b (use first n rows)
    let mut a_data = vec![0.0f64; n * n];
    let mut b_data = vec![0.0f64; n];

    for (row, lf) in rows.iter().take(n).enumerate() {
        // Σ(coef * var) + constant = 0  →  Σ(coef * var) = -constant
        b_data[row] = -lf.constant;
        for (col, uid) in unknowns.iter().enumerate() {
            a_data[row * n + col] = *lf.coefficients.get(uid).unwrap_or(&0.0);
        }
    }

    let matrix = nalgebra::DMatrix::from_row_slice(n, n, &a_data);
    let rhs = nalgebra::DVector::from_vec(b_data);

    matrix
        .lu()
        .solve(&rhs)
        .map(|sol| {
            let values = unknowns
                .iter()
                .enumerate()
                .map(|(i, id)| (id.clone(), sol[i]))
                .collect();
            SystemSolution { values }
        })
        .ok_or(SolveError::NoSolution)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::expr::{BoolExpr, Expr, Op};

    fn num(v: f64) -> Expr { Expr::Num(v) }
    fn var(id: &VariableId) -> Expr { Expr::Var(id.clone()) }

    fn add(l: Expr, r: Expr) -> Expr {
        Expr::BinOp { op: Op::Add, left: Box::new(l), right: Box::new(r) }
    }
    fn sub(l: Expr, r: Expr) -> Expr {
        Expr::BinOp { op: Op::Sub, left: Box::new(l), right: Box::new(r) }
    }
    fn mul(l: Expr, r: Expr) -> Expr {
        Expr::BinOp { op: Op::Mul, left: Box::new(l), right: Box::new(r) }
    }
    fn eq(l: Expr, r: Expr) -> BoolExpr {
        BoolExpr::Relation { op: Op::Eq, left: l, right: r }
    }

    // x + y = 5, x - y = 1  →  x=3, y=2
    #[test]
    fn two_equations_two_unknowns() {
        let x = VariableId::new();
        let y = VariableId::new();
        let eq1 = eq(add(var(&x), var(&y)), num(5.0));
        let eq2 = eq(sub(var(&x), var(&y)), num(1.0));
        let sol = solve_system(&[&eq1, &eq2], &HashMap::new(), &[x.clone(), y.clone()]).unwrap();
        assert!((sol.values[&x] - 3.0).abs() < 1e-9, "x should be 3, got {}", sol.values[&x]);
        assert!((sol.values[&y] - 2.0).abs() < 1e-9, "y should be 2, got {}", sol.values[&y]);
    }

    // F = m * a, m=10 a=2 known → solve for F=20
    #[test]
    fn solve_with_known_values() {
        let f = VariableId::new();
        let m = VariableId::new();
        let a = VariableId::new();
        let equation = eq(var(&f), mul(var(&m), var(&a)));
        let mut known = HashMap::new();
        known.insert(m, 10.0);
        known.insert(a, 2.0);
        let sol = solve_system(&[&equation], &known, &[f.clone()]).unwrap();
        assert!((sol.values[&f] - 20.0).abs() < 1e-9);
    }

    // KE = 0.5 * m * v^2 is non-linear — should error
    #[test]
    fn nonlinear_returns_error() {
        let ke = VariableId::new();
        let m = VariableId::new();
        let v = VariableId::new();
        // KE = 0.5 * m * v^2  — v^2 is non-linear
        let expr = eq(
            var(&ke),
            mul(
                mul(num(0.5), var(&m)),
                Expr::BinOp { op: Op::Pow, left: Box::new(var(&v)), right: Box::new(num(2.0)) },
            ),
        );
        // v is unknown — v^2 is non-linear
        let result = solve_system(&[&expr], &HashMap::new(), &[ke, v]);
        assert!(matches!(result, Err(SolveError::NonLinear(_))));
    }

    #[test]
    fn underdetermined_returns_error() {
        let x = VariableId::new();
        let y = VariableId::new();
        let eq1 = eq(add(var(&x), var(&y)), num(5.0));
        let result = solve_system(&[&eq1], &HashMap::new(), &[x, y]);
        assert!(matches!(result, Err(SolveError::Underdetermined { needed: 2, found: 1 })));
    }

    #[test]
    fn non_equation_returns_error() {
        let x = VariableId::new();
        let not_eq = BoolExpr::Relation { op: Op::Lte, left: var(&x), right: num(5.0) };
        let result = solve_system(&[&not_eq], &HashMap::new(), &[x]);
        assert!(matches!(result, Err(SolveError::NotAnEquation)));
    }

    #[test]
    fn empty_unknowns_returns_empty_solution() {
        let sol = solve_system(&[], &HashMap::new(), &[]).unwrap();
        assert!(sol.values.is_empty());
    }
}
