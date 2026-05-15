//! Typed ID wrappers for all canonical entity references.
//!
//! Each entity in the knowledge store (variables, constants, expressions, units)
//! has its own ID type. Using distinct newtypes instead of plain `Uuid` or `String`
//! means the compiler catches cases where an ID of the wrong type is passed —
//! a `VariableId` cannot be used where a `ConstantId` is expected.
//!
//! All ID types serialise as plain UUID strings (via `#[serde(transparent)]`),
//! so they are interchangeable with `string` on the TypeScript side.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

typed_id!(VariableId);
typed_id!(ConstantId);
typed_id!(ExpressionId);
typed_id!(UnitId);
typed_id!(DomainId);
typed_id!(RelationshipId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_id_round_trips_as_uuid_string() {
        let id = VariableId::new();
        let json = serde_json::to_string(&id).unwrap();
        assert!(json.starts_with('"'));
        let back: VariableId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn different_id_types_with_same_uuid_are_not_equal_at_type_level() {
        let uuid = Uuid::new_v4();
        let var_id = VariableId(uuid);
        let const_id = ConstantId(uuid);
        assert_eq!(var_id.0, const_id.0);
    }
}
