//! Shared map-editor TeamType records from the pinned C# model.
//!
//! House and techno type object references are stored as stable catalog names.
//! The active game catalog resolves those names at the scenario/inspector
//! boundary, retaining nulls and exact source scalar widths.

use serde::{Deserialize, Serialize};

pub const TEAM_TYPE_NONE: &str = "None";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamTypeClass {
    /// Stable TD/RA ITechnoType catalog name, replacing the C# object reference.
    pub techno_type: Option<String>,
    /// Exact source width: C# byte.
    pub count: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamTypeMission {
    /// Mission label from the selected variant's TeamMissionTypes catalog.
    pub mission: Option<String>,
    /// Exact source width: C# Int32.
    pub argument: i32,
}

/// Team composition and behavior flags shared by TD and RA.
///
/// The C# class uses reference equality for TeamType-to-TeamType equality and
/// case-insensitive matching when compared with a string. Rust does not
/// implement value equality for this record; use matches_name for the latter.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamType {
    pub name: Option<String>,
    /// Stable HouseType catalog name; None preserves a null source reference.
    pub house: Option<String>,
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
    /// The C# property initializes to Trigger.None but remains nullable/settable.
    pub trigger: Option<String>,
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
            trigger: Some(TEAM_TYPE_NONE.to_owned()),
            classes: Vec::new(),
            missions: Vec::new(),
        }
    }
}

impl TeamType {
    pub fn new(name: impl Into<String>, house: impl Into<String>) -> Self {
        Self { name: Some(name.into()), house: Some(house.into()), ..Self::default() }
    }

    /// Implements TeamType.Equals(string) for source UI name checks.
    pub fn matches_name(&self, candidate: &str) -> bool {
        self.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(candidate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_source_initializers() {
        let team = TeamType::default();
        assert_eq!(team.name, None);
        assert_eq!(team.house, None);
        assert_eq!(team.trigger.as_deref(), Some("None"));
        assert!(team.classes.is_empty());
        assert!(team.missions.is_empty());
        assert_eq!(TeamTypeClass::default().count, 0);
        assert_eq!(TeamTypeMission::default().argument, 0);
    }

    #[test]
    fn clone_copies_ordered_composition_and_mission_rows() {
        let mut team = TeamType::new("ALPHA", "GDI");
        team.classes.push(TeamTypeClass { techno_type: Some("HTNK".into()), count: 3 });
        team.missions.push(TeamTypeMission { mission: Some("Attack Base".into()), argument: -17 });
        let mut clone = team.clone();
        clone.classes[0].count = 9;
        clone.missions[0].argument = 42;
        clone.missions[0].mission = Some("Move".into());

        assert_eq!(team.classes[0].count, 3);
        assert_eq!(team.missions[0].argument, -17);
        assert_eq!(team.missions[0].mission.as_deref(), Some("Attack Base"));
        assert_eq!(clone.classes[0].count, 9);
    }

    #[test]
    fn name_matching_is_case_insensitive_and_null_safe() {
        let team = TeamType::new("Alpha", "GDI");
        assert!(team.matches_name("ALPHA"));
        assert!(team.matches_name("alpha"));
        assert!(!team.matches_name("Bravo"));
        assert!(!TeamType::default().matches_name("None"));
    }
}
