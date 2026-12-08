//! Source-faithful trigger records and ordered collection edit semantics.
//!
//! The upstream TriggerDialog edits a deep-cloned working list. MainForm applies
//! accepted edits to an ObservableCollection using three distinct passes:
//! remove names absent from the staged list, add genuinely new names, then
//! replace same-name records by adding the new record BEFORE removing the old
//! record. The order is significant because Map's collection-change handler
//! clears dangling Building.Trigger references.

use rts_core::GameVariant;
use serde::{Deserialize, Serialize};

/// Original enum spelling and numeric values are retained for compatibility.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerPersistantType {
    #[default]
    Volatile,
    SemiPersistant,
    Persistant,
    /// Preserves an unknown source enum value instead of normalizing it.
    Other(i32),
}

impl TriggerPersistantType {
    pub const fn from_raw(value: i32) -> Self {
        match value {
            0 => Self::Volatile,
            1 => Self::SemiPersistant,
            2 => Self::Persistant,
            other => Self::Other(other),
        }
    }

    pub const fn raw(self) -> i32 {
        match self {
            Self::Volatile => 0,
            Self::SemiPersistant => 1,
            Self::Persistant => 2,
            Self::Other(value) => value,
        }
    }
}

/// Event-combination mode used by the original editor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerMultiStyleType {
    #[default]
    Only,
    And,
    Or,
    Linked,
    /// Preserves an unknown source enum value instead of normalizing it.
    Other(i32),
}

impl TriggerMultiStyleType {
    pub const fn from_raw(value: i32) -> Self {
        match value {
            0 => Self::Only,
            1 => Self::And,
            2 => Self::Or,
            3 => Self::Linked,
            other => Self::Other(other),
        }
    }

    pub const fn raw(self) -> i32 {
        match self {
            Self::Only => 0,
            Self::And => 1,
            Self::Or => 2,
            Self::Linked => 3,
            Self::Other(value) => value,
        }
    }
}

/// One trigger event record. The source uses a signed 64-bit data field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerEvent {
    pub event_type: Option<String>,
    pub team: Option<String>,
    pub data: i64,
}

impl TriggerEvent {
    pub const NONE: &'static str = "None";
}

impl Default for TriggerEvent {
    fn default() -> Self {
        Self {
            event_type: Some("None".to_owned()),
            team: None,
            data: 0,
        }
    }
}

/// One trigger action record. The source uses a signed 64-bit data field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerAction {
    pub action_type: Option<String>,
    pub trigger: Option<String>,
    pub team: Option<String>,
    pub data: i64,
}

impl TriggerAction {
    pub const NONE: &'static str = "None";
}

impl Default for TriggerAction {
    fn default() -> Self {
        Self {
            action_type: Some("None".to_owned()),
            trigger: None,
            team: None,
            data: 0,
        }
    }
}

/// Shared editor trigger record; TD and RA serializers remain variant-specific.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trigger {
    pub name: Option<String>,
    pub persistant_type: TriggerPersistantType,
    pub house: Option<String>,
    pub event_control: TriggerMultiStyleType,
    pub event1: TriggerEvent,
    pub event2: TriggerEvent,
    pub action1: TriggerAction,
    pub action2: TriggerAction,
}

impl Trigger {
    pub const NONE: &'static str = "None";
}

impl Default for Trigger {
    fn default() -> Self {
        Self {
            name: None,
            persistant_type: TriggerPersistantType::Volatile,
            house: None,
            event_control: TriggerMultiStyleType::Only,
            event1: TriggerEvent::default(),
            event2: TriggerEvent::default(),
            action1: TriggerAction::default(),
            action2: TriggerAction::default(),
        }
    }
}

impl Trigger {
    /// The dialog rejects duplicate names without regard to ASCII case.
    pub fn name_eq_ignore_ascii_case(&self, candidate: &str) -> bool {
        self.name
            .as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case(candidate))
    }

    /// MainForm's LINQ joins use the default case-sensitive string comparer.
    /// The edit reconciliation therefore intentionally uses exact name keys.
    pub fn has_exact_name(&self, candidate: &str) -> bool {
        self.name.as_deref() == Some(candidate)
    }
}

/// Applies Map.Triggers_CollectionChanged cleanup to a batch of building
/// trigger-name properties. The source compares names case-sensitively and
/// replaces every non-empty dangling reference with Trigger.None.
pub fn clear_dangling_building_trigger_references(
    building_triggers: &mut [String],
    current_triggers: &[Trigger],
) -> usize {
    let mut cleared = 0;
    for building_trigger in building_triggers {
        if !building_trigger.is_empty()
            && !current_triggers
                .iter()
                .any(|trigger| trigger.name.as_deref() == Some(building_trigger.as_str()))
        {
            *building_trigger = Trigger::NONE.to_owned();
            cleared += 1;
        }
    }
    cleared
}

/// Private working copy for a TriggersDialog-style edit session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggersEdit {
    staged: Vec<Trigger>,
}

impl TriggersEdit {
    pub(crate) fn from_source(source: &[Trigger]) -> Self {
        Self {
            staged: source.to_vec(),
        }
    }

    pub fn triggers(&self) -> &[Trigger] {
        &self.staged
    }

    pub fn triggers_mut(&mut self) -> &mut Vec<Trigger> {
        &mut self.staged
    }

    /// Checks the staged records against the source dialog's variant-specific limits.
    /// The transaction remains editable; validation never mutates or rejects data.
    pub fn validate(&self, variant: GameVariant) -> Vec<crate::EditorValidationIssue> {
        crate::validate_triggers(variant, &self.staged)
    }

    pub(crate) fn into_staged(self) -> Vec<Trigger> {
        self.staged
    }
}

/// One ObservableCollection-style notification in the exact source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggerCollectionChange {
    Added(Trigger),
    Removed { trigger: Trigger, original_index: usize },
}

impl TriggerCollectionChange {
    pub fn trigger(&self) -> &Trigger {
        match self {
            Self::Added(trigger) => trigger,
            Self::Removed { trigger, .. } => trigger,
        }
    }

    pub const fn is_addition(&self) -> bool {
        matches!(self, Self::Added(_))
    }
}

/// Ordered change sequence equivalent to the three MainForm LINQ passes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TriggerCollectionDelta {
    changes: Vec<TriggerCollectionChange>,
}

impl TriggerCollectionDelta {
    pub fn changes(&self) -> &[TriggerCollectionChange] {
        &self.changes
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    pub(crate) fn between(current: &[Trigger], staged: &[Trigger]) -> Self {
        // Source uses LINQ joins over string names. Dialog validation prevents
        // duplicate names (case-insensitively); unnamed legacy records are
        // treated as unmatched because they are not valid dialog entries.
        let exact_match = |left: &Trigger, right: &Trigger| {
            match (left.name.as_deref(), right.name.as_deref()) {
                (Some(left), Some(right)) => left == right,
                _ => false,
            }
        };

        let mut changes = Vec::new();

        // Pass 1: remove old triggers whose exact names do not occur in staged.
        for (original_index, old) in current.iter().enumerate() {
            if !staged.iter().any(|new| exact_match(old, new)) {
                changes.push(TriggerCollectionChange::Removed {
                    trigger: old.clone(),
                    original_index,
                });
            }
        }

        // Pass 2: add staged triggers whose exact names did not exist before.
        for new in staged {
            if !current.iter().any(|old| exact_match(old, new)) {
                changes.push(TriggerCollectionChange::Added(new.clone()));
            }
        }

        // Pass 3: same-name replacements. Add first, then remove the old item.
        // Map's collection-change observer consequently still sees a matching
        // name while processing the removal event and retains building links.
        for (original_index, old) in current.iter().enumerate() {
            for new in staged.iter().filter(|new| exact_match(old, new)) {
                changes.push(TriggerCollectionChange::Added(new.clone()));
                changes.push(TriggerCollectionChange::Removed {
                    trigger: old.clone(),
                    original_index,
                });
            }
        }

        Self { changes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(name: &str, data: i64) -> Trigger {
        let mut value = Trigger {
            name: Some(name.to_owned()),
            ..Trigger::default()
        };
        value.event1.data = data;
        value.action1.data = data + 1;
        value
    }

    #[test]
    fn building_trigger_cleanup_uses_exact_name_matching_and_none_fallback() {
        let current = vec![trigger("Alpha", 0)];
        let mut references = vec![
            "Alpha".to_owned(),
            "ALPHA".to_owned(),
            "MISSING".to_owned(),
            String::new(),
        ];
        let cleared = clear_dangling_building_trigger_references(&mut references, &current);
        assert_eq!(cleared, 2);
        assert_eq!(
            references,
            vec![
                "Alpha".to_owned(),
                Trigger::NONE.to_owned(),
                Trigger::NONE.to_owned(),
                String::new(),
            ]
        );
    }

    #[test]
    fn defaults_match_source_trigger_and_nested_record_defaults() {
        let value = Trigger::default();
        assert_eq!(value.persistant_type, TriggerPersistantType::Volatile);
        assert_eq!(value.event_control, TriggerMultiStyleType::Only);
        assert_eq!(value.event1.event_type.as_deref(), Some("None"));
        assert_eq!(value.event2.event_type.as_deref(), Some("None"));
        assert_eq!(value.action1.action_type.as_deref(), Some("None"));
        assert_eq!(value.action2.action_type.as_deref(), Some("None"));
        assert_eq!(value.event1.data, 0);
        assert_eq!(value.action1.data, 0);
    }

    #[test]
    fn unknown_source_enum_values_round_trip_without_normalization() {
        assert_eq!(TriggerPersistantType::from_raw(91).raw(), 91);
        assert_eq!(TriggerMultiStyleType::from_raw(-7).raw(), -7);
        assert_eq!(
            TriggerPersistantType::from_raw(91),
            TriggerPersistantType::Other(91),
        );
    }

    #[test]
    fn trigger_name_validation_is_case_insensitive() {
        assert!(trigger("ALPHA", 0).name_eq_ignore_ascii_case("alpha"));
        assert!(!trigger("ALPHA", 0).name_eq_ignore_ascii_case("bravo"));
    }

    #[test]
    fn staged_edit_deep_clones_all_nested_records() {
        let current = vec![trigger("ALPHA", 4)];
        let mut edit = TriggersEdit::from_source(&current);
        edit.triggers_mut()[0].event1.data = 90;
        edit.triggers_mut()[0].action2.team = Some("TEAM1".to_owned());

        assert_eq!(current[0].event1.data, 4);
        assert_eq!(current[0].action2.team, None);
    }

    #[test]
    fn replacement_delta_adds_new_before_removing_old() {
        let current = vec![trigger("ALPHA", 1)];
        let staged = vec![trigger("ALPHA", 2)];
        let delta = TriggerCollectionDelta::between(&current, &staged);

        assert_eq!(delta.changes.len(), 2);
        assert!(matches!(&delta.changes[0], TriggerCollectionChange::Added(_)));
        assert!(matches!(&delta.changes[1], TriggerCollectionChange::Removed { .. }));
        assert_eq!(delta.changes[0].trigger().event1.data, 2);
        assert_eq!(delta.changes[1].trigger().event1.data, 1);
    }

    #[test]
    fn delta_preserves_source_three_pass_order() {
        let current = vec![trigger("DELETE", 1), trigger("REPLACE", 2), trigger("KEEP", 3)];
        let staged = vec![trigger("ADD", 4), trigger("REPLACE", 5), trigger("KEEP", 6)];
        let delta = TriggerCollectionDelta::between(&current, &staged);

        assert_eq!(delta.changes.len(), 6);
        assert!(matches!(&delta.changes[0], TriggerCollectionChange::Removed { trigger: t, .. } if t.name.as_deref() == Some("DELETE")));
        assert!(matches!(&delta.changes[1], TriggerCollectionChange::Added(t) if t.name.as_deref() == Some("ADD")));
        assert!(matches!(&delta.changes[2], TriggerCollectionChange::Added(t) if t.name.as_deref() == Some("REPLACE")));
        assert!(matches!(&delta.changes[3], TriggerCollectionChange::Removed { trigger: t, .. } if t.name.as_deref() == Some("REPLACE")));
        assert!(matches!(&delta.changes[4], TriggerCollectionChange::Added(t) if t.name.as_deref() == Some("KEEP")));
        assert!(matches!(&delta.changes[4], TriggerCollectionChange::Added(t) if t.event1.data == 6));
        assert!(matches!(&delta.changes[5], TriggerCollectionChange::Removed { trigger: t, original_index: 2 } if t.name.as_deref() == Some("KEEP")));
    }

    #[test]
    fn exact_name_reconciliation_matches_mainform_case_sensitive_join() {
        let current = vec![trigger("Alpha", 1)];
        let staged = vec![trigger("ALPHA", 2)];
        let delta = TriggerCollectionDelta::between(&current, &staged);

        assert_eq!(delta.changes.len(), 2);
        assert!(matches!(&delta.changes[0], TriggerCollectionChange::Removed { .. }));
        assert!(matches!(&delta.changes[1], TriggerCollectionChange::Added(_)));
    }
}
