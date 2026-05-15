//! Expression tree evaluator.
//!
//! Two public functions:
//!
//! - [`eval_expr`] — recursively evaluates an [`Expr`] tree to `f64`.
//!   All `Var` nodes must have a binding in the provided map.
//!   `Const` and `ExprRef` nodes are errors — they must be resolved before calling.
//!
//! - [`eval_bool`] — recursively evaluates a [`BoolExpr`] tree to `bool`.
//!   Delegates to `eval_expr` for the numeric children of `Relation` nodes.
//!   `ExprRef` nodes are errors — they must be inlined before calling.
//!
//! ## Operator reference
//!
//! Arithmetic (`BinOp`): `Add` (+), `Sub` (−), `Mul` (×), `Div` (÷), `Mod` (%), `Pow` (^)
//! Relational (`Relation`): `Eq` (=), `Ne` (≠), `Lt` (<), `Gt` (>), `Lte` (≤), `Gte` (≥)
//! Logical (`BoolExpr` variants): `And`, `Or`, `Not`
//!
//! `Eq` uses an epsilon comparison (`(l - r).abs() < f64::EPSILON`) rather than
//! exact equality to account for floating-point rounding.

use std::collections::HashMap;
use crate::error::EvalError;
use crate::types::{
    expr::{BoolExpr, Expr, Op},
    ids::VariableId,
};

/// Evaluate a fully-resolved Expr to f64.
/// All Var nodes must be in bindings. Const and ExprRef nodes are errors.
pub fn eval_expr(expr: &Expr, bindings: &HashMap<VariableId, f64>) -> Result<f64, EvalError> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::Var(id) => bindings
            .get(id)
            .copied()
            .ok_or_else(|| EvalError::UnresolvedVariable(id.clone())),
        Expr::Const(id) => Err(EvalError::UnresolvedConst(id.clone())),
        Expr::ExprRef(id) => Err(EvalError::UnresolvedRef(id.clone())),
        Expr::Neg(inner) => Ok(-eval_expr(inner, bindings)?),
        Expr::BinOp { op, left, right } => {
            let l = eval_expr(left, bindings)?;
            let r = eval_expr(right, bindings)?;
            match op {
                Op::Add => Ok(l + r),
                Op::Sub => Ok(l - r),
                Op::Mul => Ok(l * r),
                Op::Div => {
                    if r == 0.0 {
                        Err(EvalError::DivisionByZero)
                    } else {
                        Ok(l / r)
                    }
                }
                Op::Mod => {
                    if r == 0.0 {
                        Err(EvalError::DivisionByZero)
                    } else {
                        Ok(l % r)
                    }
                }
                Op::Pow => Ok(l.powf(r)),
                other => Err(EvalError::InvalidOperator(format!("{other:?}"))),
            }
        }
    }
}

/// Evaluate a fully-resolved BoolExpr to bool.
pub fn eval_bool(expr: &BoolExpr, bindings: &HashMap<VariableId, f64>) -> Result<bool, EvalError> {
    match expr {
        BoolExpr::Relation { op, left, right } => {
            let l = eval_expr(left, bindings)?;
            let r = eval_expr(right, bindings)?;
            match op {
                Op::Eq  => Ok((l - r).abs() < f64::EPSILON),
                Op::Ne  => Ok((l - r).abs() >= f64::EPSILON),
                Op::Lt  => Ok(l < r),
                Op::Gt  => Ok(l > r),
                Op::Lte => Ok(l <= r),
                Op::Gte => Ok(l >= r),
                other => Err(EvalError::InvalidOperator(format!("{other:?}"))),
            }
        }
        BoolExpr::And(l, r) => Ok(eval_bool(l, bindings)? && eval_bool(r, bindings)?),
        BoolExpr::Or(l, r)  => Ok(eval_bool(l, bindings)? || eval_bool(r, bindings)?),
        BoolExpr::Not(inner) => Ok(!eval_bool(inner, bindings)?),
        BoolExpr::ExprRef(id) => Err(EvalError::UnresolvedRef(id.clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ids::{ConstantId, ExpressionId};

    fn num(v: f64) -> Expr { Expr::Num(v) }

    fn binop(op: Op, l: Expr, r: Expr) -> Expr {
        Expr::BinOp { op, left: Box::new(l), right: Box::new(r) }
    }

    fn relation(op: Op, l: Expr, r: Expr) -> BoolExpr {
        BoolExpr::Relation { op, left: l, right: r }
    }

    #[test]
    fn eval_literal() {
        assert_eq!(eval_expr(&num(7.0), &HashMap::new()).unwrap(), 7.0);
    }

    #[test]
    fn eval_add() {
        let e = binop(Op::Add, num(3.0), num(4.0));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), 7.0);
    }

    #[test]
    fn eval_sub() {
        let e = binop(Op::Sub, num(10.0), num(3.0));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), 7.0);
    }

    #[test]
    fn eval_mul() {
        let e = binop(Op::Mul, num(3.0), num(4.0));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), 12.0);
    }

    #[test]
    fn eval_div() {
        let e = binop(Op::Div, num(10.0), num(2.0));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), 5.0);
    }

    #[test]
    fn eval_div_by_zero_errors() {
        let e = eval_expr(&binop(Op::Div, num(1.0), num(0.0)), &HashMap::new());
        assert!(matches!(e, Err(EvalError::DivisionByZero)));
    }

    #[test]
    fn eval_pow() {
        let e = binop(Op::Pow, num(2.0), num(10.0));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), 1024.0);
    }

    #[test]
    fn eval_neg() {
        let e = Expr::Neg(Box::new(num(3.0)));
        assert_eq!(eval_expr(&e, &HashMap::new()).unwrap(), -3.0);
    }

    #[test]
    fn eval_var_bound() {
        let id = VariableId::new();
        let mut b = HashMap::new();
        b.insert(id.clone(), 5.0);
        assert_eq!(eval_expr(&Expr::Var(id), &b).unwrap(), 5.0);
    }

    #[test]
    fn eval_var_unbound_errors() {
        let e = eval_expr(&Expr::Var(VariableId::new()), &HashMap::new());
        assert!(matches!(e, Err(EvalError::UnresolvedVariable(_))));
    }

    #[test]
    fn eval_const_errors() {
        let e = eval_expr(&Expr::Const(ConstantId::new()), &HashMap::new());
        assert!(matches!(e, Err(EvalError::UnresolvedConst(_))));
    }

    #[test]
    fn eval_exprref_errors() {
        let e = eval_expr(&Expr::ExprRef(ExpressionId::new()), &HashMap::new());
        assert!(matches!(e, Err(EvalError::UnresolvedRef(_))));
    }

    #[test]
    fn eval_bool_eq_true() {
        assert!(eval_bool(&relation(Op::Eq, num(5.0), num(5.0)), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_bool_eq_false() {
        assert!(!eval_bool(&relation(Op::Eq, num(5.0), num(6.0)), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_bool_lte_true() {
        assert!(eval_bool(&relation(Op::Lte, num(3.0), num(5.0)), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_bool_gt_false() {
        assert!(!eval_bool(&relation(Op::Gt, num(3.0), num(5.0)), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_bool_and() {
        let a = Box::new(relation(Op::Lte, num(1.0), num(5.0)));
        let b = Box::new(relation(Op::Gte, num(3.0), num(2.0)));
        assert!(eval_bool(&BoolExpr::And(a, b), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_bool_not() {
        let inner = Box::new(relation(Op::Eq, num(1.0), num(2.0)));
        assert!(eval_bool(&BoolExpr::Not(inner), &HashMap::new()).unwrap());
    }

    #[test]
    fn eval_newtons_second_law() {
        // F = m * a, m=10, a=9.81 → F=98.1
        let m = VariableId::new();
        let a = VariableId::new();
        let expr = binop(Op::Mul, Expr::Var(m.clone()), Expr::Var(a.clone()));
        let mut b = HashMap::new();
        b.insert(m, 10.0);
        b.insert(a, 9.81);
        let result = eval_expr(&expr, &b).unwrap();
        assert!((result - 98.1).abs() < 1e-9);
    }

    #[test]
    fn eval_kinetic_energy() {
        // KE = 0.5 * m * v^2, m=2, v=3 → KE=9.0
        let m = VariableId::new();
        let v = VariableId::new();
        let expr = binop(
            Op::Mul,
            binop(Op::Mul, num(0.5), Expr::Var(m.clone())),
            binop(Op::Pow, Expr::Var(v.clone()), num(2.0)),
        );
        let mut b = HashMap::new();
        b.insert(m, 2.0);
        b.insert(v, 3.0);
        assert!((eval_expr(&expr, &b).unwrap() - 9.0).abs() < 1e-9);
    }
}
