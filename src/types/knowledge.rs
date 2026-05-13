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
