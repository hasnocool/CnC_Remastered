//! Source-faithful TeamTypes records and staged edit semantics.
//!
//! The original editor clones the complete TeamTypes collection when opening
//! TeamTypesDialog. Accepting the dialog replaces the map collection; cancelling
//! discards the private working copy. Game-specific INI serialization remains
//! outside this shared model because TD and RA use different wire schemas.

use rts_core::GameVariant;
use serde::{Deserialize, Serialize};

/// Identity category for the original ITechnoType reference.
///
/// Infantry and unit IDs are scoped to separate catalogs, so the category is
/// retained instead of treating the signed-byte ID as globally unique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechnoTypeKind {
    Infantry,
    Unit,
}

/// Stable editor reference to one catalog entry implementing ITechnoType.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnoTypeRef {
    pub kind: TechnoTypeKind,
    /// Original ITechnoType.ID is a signed byte.
    pub id: i8,
    pub name: String,
}

/// Stable reference to the original HouseType used by TeamType.House.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseTypeRef {
    /// Original HouseType.ID is a signed byte.
    pub id: i8,
    pub name: String,
}

/// One requested techno composition entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamTypeClass {
    /// The original interface reference is nullable until a catalog entry is selected.
    pub techno_type: Option<TechnoTypeRef>,
    /// The source model stores this as byte; the editor clamps edits to 0..=255.
    pub count: u8,
}

/// One mission step in a team's ordered mission sequence.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamTypeMission {
    /// The source model's string property is nullable before selection.
    pub mission: Option<String>,
    /// The source model stores a signed 32-bit argument.
    pub argument: i32,
}

/// Shared editor TeamType record.
///
/// These are editor-model fields, not a common TD/RA serialization schema.
/// TD and RA serializers must continue to encode their own distinct layouts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamType {
    /// Nullable in the original C# model; the dialog rejects empty names on edit.
    pub name: Option<String>,
    pub house: Option<HouseTypeRef>,
    pub is_round_about: bool,
    pub is_learning: bool,
    pub is_suicide: bool,
    pub is_autocreate: bool,
    pub is_mercenary: bool,
    pub recruit_priority: i32,
    pub max_allowed: u8,
    pub init_num: u8,
    pub fear: u8,
    pub is_reinforcable: bool,
    pub is_prebuilt: bool,
    pub origin: i32,
    /// Original TeamType.Trigger defaults to Trigger.None ("None").
    pub trigger: String,
    pub classes: Vec<TeamTypeClass>,
    pub missions: Vec<TeamTypeMission>,
}

impl Default for TeamType {
    fn default() -> Self {
        Self {
            name: None,
            house: None,
            is_round_about: false,
            is_learning: false,
            is_suicide: false,
            is_autocreate: false,
            is_mercenary: false,
            recruit_priority: 0,
            max_allowed: 0,
            init_num: 0,
            fear: 0,
            is_reinforcable: false,
            is_prebuilt: false,
            origin: 0,
            trigger: Self::NONE.to_owned(),
            classes: Vec::new(),
            missions: Vec::new(),
        }
    }
}

impl TeamType {
    pub const NONE: &'static str = "None";

    /// Returns whether this record has the supplied name, ignoring ASCII case.
    ///
    /// The source dialog uses case-insensitive name equality for duplicate checks.
    /// Names are normally restricted to the ASCII game/editor identifier set.
    pub fn name_eq_ignore_ascii_case(&self, candidate: &str) -> bool {
        self.name
            .as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case(candidate))
    }
}

/// Private working copy for a TeamTypesDialog-style edit session.
///
/// Construction deep-clones each TeamType and its nested class/mission vectors.
/// Mutations remain isolated until the edit is committed to a MapDocument.
/// Dropping the value is the cancel operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTypesEdit {
    staged: Vec<TeamType>,
}

impl TeamTypesEdit {
    pub(crate) fn from_source(source: &[TeamType]) -> Self {
        Self {
            staged: source.to_vec(),
        }
    }

    pub fn team_types(&self) -> &[TeamType] {
        &self.staged
    }

    pub fn team_types_mut(&mut self) -> &mut Vec<TeamType> {
        &mut self.staged
    }

    /// Checks the staged records against the source dialog's variant-specific limits.
    /// The transaction remains editable; validation never mutates or rejects data.
    pub fn validate(&self, variant: GameVariant) -> Vec<crate::EditorValidationIssue> {
        crate::validate_team_types(variant, &self.staged)
    }

    pub(crate) fn into_staged(self) -> Vec<TeamType> {
        self.staged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_team() -> TeamType {
        TeamType {
            name: Some("ALPHA".to_owned()),
            house: Some(HouseTypeRef {
                id: 2,
                name: "GoodGuy".to_owned(),
            }),
            classes: vec![TeamTypeClass {
                techno_type: Some(TechnoTypeRef {
                    kind: TechnoTypeKind::Infantry,
                    id: 4,
                    name: "E1".to_owned(),
                }),
                count: 5,
            }],
            missions: vec![TeamTypeMission {
                mission: Some("Attack".to_owned()),
                argument: -12,
            }],
            ..TeamType::default()
        }
    }

    #[test]
    fn default_matches_original_team_type_property_defaults() {
        let team = TeamType::default();
        assert_eq!(team.name, None);
        assert_eq!(team.house, None);
        assert!(!team.is_round_about);
        assert_eq!(team.recruit_priority, 0);
        assert_eq!(team.trigger, "None");
        assert!(team.classes.is_empty());
        assert!(team.missions.is_empty());
    }

    #[test]
    fn team_type_name_comparison_is_case_insensitive() {
        assert!(sample_team().name_eq_ignore_ascii_case("alpha"));
        assert!(!sample_team().name_eq_ignore_ascii_case("bravo"));
        assert!(!TeamType::default().name_eq_ignore_ascii_case("None"));
    }

    #[test]
    fn staged_edit_deep_clones_nested_records() {
        let source = vec![sample_team()];
        let mut edit = TeamTypesEdit::from_source(&source);

        edit.team_types_mut()[0].classes[0].count = 9;
        edit.team_types_mut()[0].missions[0].argument = 77;
        edit.team_types_mut()[0].name = Some("BRAVO".to_owned());

        assert_eq!(source[0].classes[0].count, 5);
        assert_eq!(source[0].missions[0].argument, -12);
        assert_eq!(source[0].name.as_deref(), Some("ALPHA"));
    }

    #[test]
    fn dropping_staged_edit_leaves_source_unchanged() {
        let source = vec![sample_team()];
        {
            let mut edit = TeamTypesEdit::from_source(&source);
            edit.team_types_mut().clear();
        }

        assert_eq!(source.len(), 1);
        assert_eq!(source[0].name.as_deref(), Some("ALPHA"));
    }
}
