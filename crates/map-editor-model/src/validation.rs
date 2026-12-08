//! Variant-specific validation rules recovered from TeamTypesDialog and TriggersDialog.
//!
//! These checks model the editor's name/count constraints. They deliberately do
//! not validate catalog membership or INI wire-format fields; those require the
//! game-specific plugin registries and serializers.

use rts_core::GameVariant;

use crate::{TeamType, Trigger};

pub const MAX_TEAM_TYPES: usize = 60;
pub const TD_TEAM_TYPE_NAME_MAX_UTF16: usize = 8;
pub const RA_TEAM_TYPE_NAME_MAX_UTF16: usize = 23;
pub const TD_TRIGGER_COUNT_MAX: usize = 80;
pub const RA_TRIGGER_COUNT_MAX: usize = 200;
pub const TD_TRIGGER_NAME_MAX_UTF16: usize = 4;
pub const RA_TRIGGER_NAME_MAX_UTF16: usize = 23;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorRecordKind {
    TeamType,
    Trigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorValidationCode {
    CollectionLimitExceeded,
    EmptyName,
    NameTooLong,
    DuplicateName,
    TooManyClassRows,
    TooManyMissionRows,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorValidationIssue {
    pub record_kind: EditorRecordKind,
    /// Zero-based collection index. For a collection-wide limit this is None.
    pub record_index: Option<usize>,
    pub code: EditorValidationCode,
}

impl EditorValidationIssue {
    const fn collection(record_kind: EditorRecordKind) -> Self {
        Self {
            record_kind,
            record_index: None,
            code: EditorValidationCode::CollectionLimitExceeded,
        }
    }

    const fn record(
        record_kind: EditorRecordKind,
        record_index: usize,
        code: EditorValidationCode,
    ) -> Self {
        Self {
            record_kind,
            record_index: Some(record_index),
            code,
        }
    }
}

/// Validates the collection/name/row limits enforced by TeamTypesDialog.
///
/// The source dialog permits at most 60 teams, limits names to 8 UTF-16 code
/// units in TD and 23 in RA, limits each team to five class rows and twenty
/// mission rows, and rejects empty or case-insensitively duplicate names.
pub fn validate_team_types(
    variant: GameVariant,
    team_types: &[TeamType],
) -> Vec<EditorValidationIssue> {
    let mut issues = Vec::new();
    if team_types.len() > MAX_TEAM_TYPES {
        issues.push(EditorValidationIssue::collection(EditorRecordKind::TeamType));
    }

    let max_name_length = match variant {
        GameVariant::TiberianDawn => TD_TEAM_TYPE_NAME_MAX_UTF16,
        GameVariant::RedAlert => RA_TEAM_TYPE_NAME_MAX_UTF16,
    };

    for (index, team) in team_types.iter().enumerate() {
        validate_name(
            &mut issues,
            EditorRecordKind::TeamType,
            index,
            team.name.as_deref(),
            max_name_length,
            team_types
                .iter()
                .enumerate()
                .any(|(other_index, other)| {
                    other_index != index
                        && names_equal_ascii_ignore_case(
                            team.name.as_deref(),
                            other.name.as_deref(),
                        )
                }),
        );

        if team.classes.len() > 5 {
            issues.push(EditorValidationIssue::record(
                EditorRecordKind::TeamType,
                index,
                EditorValidationCode::TooManyClassRows,
            ));
        }
        if team.missions.len() > 20 {
            issues.push(EditorValidationIssue::record(
                EditorRecordKind::TeamType,
                index,
                EditorValidationCode::TooManyMissionRows,
            ));
        }
    }

    issues
}

/// Validates the collection/name limits enforced by TriggersDialog.
///
/// TD permits 80 triggers with four-character names; RA permits 200 triggers
/// with 23-character names. Empty and case-insensitively duplicate names are
/// rejected by the dialog.
pub fn validate_triggers(
    variant: GameVariant,
    triggers: &[Trigger],
) -> Vec<EditorValidationIssue> {
    let mut issues = Vec::new();
    let (max_count, max_name_length) = match variant {
        GameVariant::TiberianDawn => (TD_TRIGGER_COUNT_MAX, TD_TRIGGER_NAME_MAX_UTF16),
        GameVariant::RedAlert => (RA_TRIGGER_COUNT_MAX, RA_TRIGGER_NAME_MAX_UTF16),
    };

    if triggers.len() > max_count {
        issues.push(EditorValidationIssue::collection(EditorRecordKind::Trigger));
    }

    for (index, trigger) in triggers.iter().enumerate() {
        validate_name(
            &mut issues,
            EditorRecordKind::Trigger,
            index,
            trigger.name.as_deref(),
            max_name_length,
            triggers
                .iter()
                .enumerate()
                .any(|(other_index, other)| {
                    other_index != index
                        && names_equal_ordinal_ignore_case(
                            trigger.name.as_deref(),
                            other.name.as_deref(),
                        )
                }),
        );
    }

    issues
}

fn validate_name(
    issues: &mut Vec<EditorValidationIssue>,
    kind: EditorRecordKind,
    index: usize,
    name: Option<&str>,
    max_length: usize,
    duplicate: bool,
) {
    match name {
        None | Some("") => issues.push(EditorValidationIssue::record(
            kind,
            index,
            EditorValidationCode::EmptyName,
        )),
        Some(value) if value.encode_utf16().count() > max_length => {
            issues.push(EditorValidationIssue::record(
                kind,
                index,
                EditorValidationCode::NameTooLong,
            ));
        }
        Some(_) => {}
    }

    if duplicate {
        issues.push(EditorValidationIssue::record(
            kind,
            index,
            EditorValidationCode::DuplicateName,
        ));
    }
}

/// The source uses .NET OrdinalIgnoreCase. This implementation currently
/// matches its behavior for the ASCII game/editor identifier alphabet; exact
/// non-ASCII ordinal folding remains an explicit parity gap.
fn names_equal_ascii_ignore_case(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => left.eq_ignore_ascii_case(right),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TeamType, Trigger};

    fn team(name: &str) -> TeamType {
        TeamType {
            name: Some(name.to_owned()),
            ..TeamType::default()
        }
    }

    fn trigger(name: &str) -> Trigger {
        Trigger {
            name: Some(name.to_owned()),
            ..Trigger::default()
        }
    }

    fn has_issue(
        issues: &[EditorValidationIssue],
        index: Option<usize>,
        code: EditorValidationCode,
    ) -> bool {
        issues
            .iter()
            .any(|issue| issue.record_index == index && issue.code == code)
    }

    #[test]
    fn team_type_name_limits_are_variant_specific() {
        assert!(validate_team_types(GameVariant::TiberianDawn, &[team("12345678")]).is_empty());
        assert!(has_issue(
            &validate_team_types(GameVariant::TiberianDawn, &[team("123456789")]),
            Some(0),
            EditorValidationCode::NameTooLong,
        ));
        assert!(validate_team_types(GameVariant::RedAlert, &[team("12345678901234567890123")]).is_empty());
    }

    #[test]
    fn team_type_empty_and_duplicate_names_are_rejected() {
        let teams = vec![team("ALPHA"), team("alpha"), TeamType::default()];
        let issues = validate_team_types(GameVariant::RedAlert, &teams);
        assert!(has_issue(&issues, Some(0), EditorValidationCode::DuplicateName));
        assert!(has_issue(&issues, Some(1), EditorValidationCode::DuplicateName));
        assert!(has_issue(&issues, Some(2), EditorValidationCode::EmptyName));
    }

    #[test]
    fn team_type_nested_row_limits_are_enforced() {
        let mut value = team("ALPHA");
        value.classes.resize(6, Default::default());
        value.missions.resize(21, Default::default());
        let issues = validate_team_types(GameVariant::RedAlert, &[value]);
        assert!(has_issue(&issues, Some(0), EditorValidationCode::TooManyClassRows));
        assert!(has_issue(&issues, Some(0), EditorValidationCode::TooManyMissionRows));
    }

    #[test]
    fn team_type_collection_limit_is_enforced() {
        let teams = (0..61).map(|index| team(&format!("T{index}"))).collect::<Vec<_>>();
        assert!(has_issue(
            &validate_team_types(GameVariant::RedAlert, &teams),
            None,
            EditorValidationCode::CollectionLimitExceeded,
        ));
    }

    #[test]
    fn trigger_count_and_name_limits_are_variant_specific() {
        assert!(validate_triggers(GameVariant::TiberianDawn, &[trigger("ABCD")]).is_empty());
        assert!(has_issue(
            &validate_triggers(GameVariant::TiberianDawn, &[trigger("ABCDE")]),
            Some(0),
            EditorValidationCode::NameTooLong,
        ));
        assert!(validate_triggers(GameVariant::RedAlert, &[trigger("12345678901234567890123")]).is_empty());

        let triggers = (0..81).map(|index| trigger(&format!("T{index}"))).collect::<Vec<_>>();
        assert!(has_issue(
            &validate_triggers(GameVariant::TiberianDawn, &triggers),
            None,
            EditorValidationCode::CollectionLimitExceeded,
        ));
    }

    #[test]
    fn red_alert_trigger_collection_limit_is_two_hundred() {
        let values = (0..201)
            .map(|index| trigger(&format!("TR{index:03}")))
            .collect::<Vec<_>>();
        assert!(has_issue(
            &validate_triggers(GameVariant::RedAlert, &values),
            None,
            EditorValidationCode::CollectionLimitExceeded,
        ));
    }

    #[test]
    fn trigger_empty_and_duplicate_names_are_rejected() {
        let values = vec![trigger("ALPHA"), trigger("alpha"), Trigger::default()];
        let issues = validate_triggers(GameVariant::RedAlert, &values);
        assert!(has_issue(&issues, Some(0), EditorValidationCode::DuplicateName));
        assert!(has_issue(&issues, Some(1), EditorValidationCode::DuplicateName));
        assert!(has_issue(&issues, Some(2), EditorValidationCode::EmptyName));
    }

    #[test]
    fn name_length_counts_utf16_code_units_like_dotnet_string_length() {
        // A supplementary character occupies two UTF-16 code units.
        let value = team("1234567😀");
        assert!(has_issue(
            &validate_team_types(GameVariant::TiberianDawn, &[value]),
            Some(0),
            EditorValidationCode::NameTooLong,
        ));
    }
}
