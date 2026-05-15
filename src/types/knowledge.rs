//! Knowledge store types — the entities stored in the mathematical world model.
//!
//! These types are used by the TypeScript resolution pipeline to prepare expression
//! trees before calling the solver. The solver itself does not query the knowledge
//! store — all references must be resolved by the caller before any solver endpoint
//! is invoked.
//!
//! ## Key types
//!
//! - [`NamedExpression`] — a stored, reusable mathematical structure. May be a
//!   sub-expression (`½mv²`), a full equation (`KE = ½mv²`), or a constraint.
//!   The root of `expr` determines which: `StoredExpr::Numeric` for sub-expressions,
//!   `StoredExpr::Boolean` for equations and constraints.
//!
//! - [`Variable`] — a canonical named quantity. Every `Var` node in an expression
//!   tree holds a `VariableId` that references one of these records. The canonical
//!   unit determines what unit all input bindings must be converted to before solving.
//!
//! - [`Constant`] — a named physical or mathematical constant with a fixed value
//!   (e.g. gravitational acceleration `g = 9.81 m/s²`). `Const` nodes in expression
//!   trees are replaced with `Num(constant.value)` during the resolution step.
//!
//! - [`Unit`] / [`UnitConversion`] — unit definitions and conversion factors.
//!   Conversion formula: `canonical_value = input_value * factor + offset`.
//!   The offset is non-zero only for affine scales (e.g. Celsius ↔ Fahrenheit).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::types::{
    expr::StoredExpr,
    ids::{ConstantId, DomainId, ExpressionId, RelationshipId, UnitId, VariableId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedExpression {
    pub id: ExpressionId,
    pub name: String,
    pub display: String,
    pub description: Option<String>,
    pub domain_id: Option<DomainId>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub expr: StoredExpr,
    pub variable_ids: Vec<VariableId>,
    pub is_primitive: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variable {
    pub id: VariableId,
    pub name: String,
    pub symbol: String,
    pub description: Option<String>,
    pub canonical_unit_id: Option<UnitId>,
    pub domain_id: Option<DomainId>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constant {
    pub id: ConstantId,
    pub name: String,
    pub symbol: String,
    pub value: f64,
    pub unit_id: Option<UnitId>,
    pub domain_id: Option<DomainId>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub name: String,
    pub symbol: String,
    pub dimension: String,
}

/// canonical_value = input * factor + offset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitConversion {
    pub from_unit: UnitId,
    pub to_unit: UnitId,
    pub factor: f64,
    pub offset: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: RelationshipId,
    pub source_id: ExpressionId,
    pub target_id: ExpressionId,
    pub relationship_type: String,
    pub category: RelationshipCategory,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipCategory {
    Mathematical,
    Spatial,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{expr::{Expr, StoredExpr}, ids::VariableId};
    use uuid::Uuid;

    #[test]
    fn named_expression_round_trips() {
        let ne = NamedExpression {
            id: ExpressionId::new(),
            name: "test_expr".into(),
            display: "x".into(),
            description: None,
            domain_id: None,
            category: None,
            tags: vec!["test".into()],
            expr: StoredExpr::Numeric(Expr::Var(VariableId(Uuid::new_v4()))),
            variable_ids: vec![],
            is_primitive: false,
            created_at: Utc::now(),
        };
        let json = serde_json::to_string(&ne).unwrap();
        let back: NamedExpression = serde_json::from_str(&json).unwrap();
        assert_eq!(ne.name, back.name);
    }

    #[test]
    fn relationship_category_serialises_snake_case() {
        let json = serde_json::to_string(&RelationshipCategory::Mathematical).unwrap();
        assert_eq!(json, r#""mathematical""#);
    }
}
