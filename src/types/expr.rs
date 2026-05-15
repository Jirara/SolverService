//! Expression tree types — the mathematical representation used throughout the solver.
//!
//! Two tree types cover the full range of mathematical expressions:
//!
//! - [`Expr`] — a numeric expression; evaluates to `f64`.
//!   Leaves: `Num` (literal), `Var` (variable by canonical ID), `Const` (constant by canonical ID).
//!   Branches: `BinOp` (arithmetic), `Neg` (unary minus), `ExprRef` (named expression reference).
//!
//! - [`BoolExpr`] — a boolean expression; evaluates to `bool`.
//!   Leaves: `ExprRef` (reference to a boolean-rooted named expression).
//!   Branches: `Relation` (comparison of two `Expr`), `And`, `Or`, `Not`.
//!
//! [`Op`] is a single unified enum covering all three operator categories:
//!   - Arithmetic: `Add`, `Sub`, `Mul`, `Div`, `Mod`, `Pow`
//!   - Relational: `Eq` (=), `Ne` (≠), `Lt` (<), `Gt` (>), `Lte` (≤), `Gte` (≥)
//!   - Logical:    `And`, `Or`, `Not`
//!
//! In practice each operator is only valid in one context — arithmetic ops in `BinOp`,
//! relational ops in `Relation`, logical ops in the `And`/`Or`/`Not` variants —
//! but they share one enum to avoid three separate types at every call site.
//!
//! ## Serde format
//!
//! Both enums use `#[serde(tag = "t", content = "v")]`, producing compact JSON:
//! ```json
//! { "t": "Num", "v": 42.0 }
//! { "t": "Var", "v": "uuid-string" }
//! { "t": "BinOp", "v": { "op": "add", "left": {...}, "right": {...} } }
//! { "t": "Relation", "v": { "op": "lte", "left": {...}, "right": {...} } }
//! ```
//!
//! `ExprRef` nodes must be resolved (inlined) before the solver is called.
//! `Const` nodes must be substituted with their numeric value before the solver is called.
//! A fully resolved tree contains only `Num`, `Var`, `BinOp`, and `Neg` nodes.

use serde::{Deserialize, Serialize};
use crate::types::ids::{ConstantId, ExpressionId, VariableId};

/// A numeric expression. Evaluates to f64.
/// After resolution there are no ExprRef or Const nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "v")]
pub enum Expr {
    /// Literal numeric value — for coefficients, exponents, inline constants
    Num(f64),
    /// Canonical variable reference — resolved from bindings at solve time
    Var(VariableId),
    /// Canonical constant reference — must be substituted before solving
    Const(ConstantId),
    /// Arithmetic combination
    BinOp {
        op: Op,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// Unary negation
    Neg(Box<Expr>),
    /// Reference to a named expression — must be inlined before solving
    ExprRef(ExpressionId),
}

/// A boolean expression. Evaluates to bool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "v")]
pub enum BoolExpr {
    /// Relational comparison between two numeric expressions
    Relation {
        op: Op,
        left: Expr,
        right: Expr,
    },
    And(Box<BoolExpr>, Box<BoolExpr>),
    Or(Box<BoolExpr>, Box<BoolExpr>),
    Not(Box<BoolExpr>),
    /// Reference to a named expression whose root is a BoolExpr
    ExprRef(ExpressionId),
}

/// Unified operator duck type.
/// Arithmetic ops valid in Expr::BinOp.
/// Relational ops valid in BoolExpr::Relation.
/// Logical ops structurally encoded in BoolExpr variants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    // Arithmetic
    Add, Sub, Mul, Div, Mod, Pow,
    // Relational
    Eq, Ne, Lt, Gt, Lte, Gte,
    // Logical
    And, Or, Not,
}

/// Root type stored in the knowledge base.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "expr")]
pub enum StoredExpr {
    Numeric(Expr),
    Boolean(BoolExpr),
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn num(v: f64) -> Expr { Expr::Num(v) }

    fn var(u: &str) -> Expr {
        Expr::Var(VariableId(Uuid::parse_str(u).unwrap()))
    }

    #[test]
    fn num_round_trips() {
        let e = num(42.0);
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(json, r#"{"t":"Num","v":42.0}"#);
        let back: Expr = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }

    #[test]
    fn binop_round_trips() {
        let e = Expr::BinOp {
            op: Op::Mul,
            left: Box::new(num(0.5)),
            right: Box::new(num(9.0)),
        };
        let json = serde_json::to_string(&e).unwrap();
        let back: Expr = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }

    #[test]
    fn relation_round_trips() {
        let e = BoolExpr::Relation {
            op: Op::Lte,
            left: num(100.0),
            right: num(250.0),
        };
        let json = serde_json::to_string(&e).unwrap();
        let back: BoolExpr = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }

    #[test]
    fn stored_expr_numeric_round_trips() {
        let e = StoredExpr::Numeric(num(1.0));
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains(r#""kind":"Numeric""#));
        let back: StoredExpr = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, StoredExpr::Numeric(_)));
    }

    #[test]
    fn var_round_trips() {
        let uuid = "550e8400-e29b-41d4-a716-446655440000";
        let e = var(uuid);
        let json = serde_json::to_string(&e).unwrap();
        let back: Expr = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }
}
