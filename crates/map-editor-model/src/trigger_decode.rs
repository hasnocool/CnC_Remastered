//! Variant-specific trigger INI record readers.
//!
//! TD accepts five or more fields and reads one event/action. RA requires
//! exactly eighteen fields, resolves catalog indexes, repairs legacy union
//! payloads, and resolves team/trigger references after all trigger records load.

use crate::{
    HouseTypeRef, TeamType, Trigger, TriggerAction, TriggerEvent,
    TriggerMultiStyleType, TriggerPersistantType,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerDecodeDiagnostic {
    pub record_index: usize,
    pub name: String,
    pub expected: &'static str,
    pub actual_tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggerDecodeError {
    InvalidNumber {
        record_index: usize,
        token_index: usize,
        value: String,
    },
    EmptyFallbackCatalog {
        record_index: usize,
        catalog: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTriggers {
    pub triggers: Vec<Trigger>,
    pub diagnostics: Vec<TriggerDecodeDiagnostic>,
}

/// RA event types whose legacy union payload is masked to one byte.
pub const RA_LEGACY_EVENT_LOW_BYTE_TYPES: &[&str] = &[
    "TEVENT_THIEVED",
    "TEVENT_PLAYER_ENTERED",
    "TEVENT_CROSS_HORIZONTAL",
    "TEVENT_CROSS_VERTICAL",
    "TEVENT_ENTERS_ZONE",
    "TEVENT_HOUSE_DISCOVERED",
    "TEVENT_BUILDINGS_DESTROYED",
    "TEVENT_UNITS_DESTROYED",
    "TEVENT_ALL_DESTROYED",
    "TEVENT_LOW_POWER",
    "TEVENT_BUILDING_EXISTS",
    "TEVENT_BUILD",
    "TEVENT_BUILD_UNIT",
    "TEVENT_BUILD_INFANTRY",
    "TEVENT_BUILD_AIRCRAFT",
];

/// RA action types whose legacy union payload is masked to one byte.
pub const RA_LEGACY_ACTION_LOW_BYTE_TYPES: &[&str] = &[
    "TACTION_1_SPECIAL",
    "TACTION_FULL_SPECIAL",
    "TACTION_FIRE_SALE",
    "TACTION_WIN",
    "TACTION_LOSE",
    "TACTION_ALL_HUNT",
    "TACTION_BEGIN_PRODUCTION",
    "TACTION_AUTOCREATE",
    "TACTION_BASE_BUILDING",
    "TACTION_CREATE_TEAM",
    "TACTION_DESTROY_TEAM",
    "TACTION_REINFORCEMENTS",
    "TACTION_FORCE_TRIGGER",
    "TACTION_DESTROY_TRIGGER",
    "TACTION_DZ",
    "TACTION_REVEAL_SOME",
    "TACTION_REVEAL_ZONE",
    "TACTION_PLAY_MUSIC",
    "TACTION_PLAY_MOVIE",
    "TACTION_PLAY_SOUND",
    "TACTION_PLAY_SPEECH",
    "TACTION_PREFERRED_TARGET",
];

pub const RA_TEXT_TRIGGER_ACTION_TYPE: &str = "TACTION_TEXT_TRIGGER";

/// RA reader with the exact legacy union-fix identifier sets from the pinned
/// GamePlugin source. The supplied event/action catalogs still preserve the
/// variant's source order for positional index resolution.
pub fn decode_red_alert_triggers_source_compatible(
    records: &[(String, String)],
    houses: &[HouseTypeRef],
    teams: &[TeamType],
    event_types: &[String],
    action_types: &[String],
) -> Result<DecodedTriggers, TriggerDecodeError> {
    let event_fix = RA_LEGACY_EVENT_LOW_BYTE_TYPES
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let action_fix = RA_LEGACY_ACTION_LOW_BYTE_TYPES
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    decode_red_alert_triggers(
        records,
        houses,
        teams,
        event_types,
        action_types,
        &event_fix,
        &action_fix,
        RA_TEXT_TRIGGER_ACTION_TYPE,
    )
}

/// Reads TD's compact [Triggers] values. Records with fewer than five tokens
/// are diagnosed and skipped; extra tokens are ignored. Persistence defaults
/// to Volatile when the optional sixth token is absent.
pub fn decode_tiberian_dawn_triggers(
    records: &[(String, String)],
    houses: &[HouseTypeRef],
) -> Result<DecodedTriggers, TriggerDecodeError> {
    let mut triggers = Vec::new();
    let mut diagnostics = Vec::new();

    for (record_index, (name, value)) in records.iter().enumerate() {
        let tokens = value.split(',').collect::<Vec<_>>();
        if tokens.len() < 5 {
            diagnostics.push(TriggerDecodeDiagnostic {
                record_index,
                name: name.clone(),
                expected: "at least 5",
                actual_tokens: tokens.len(),
            });
            continue;
        }

        let event_data = parse_i64(tokens[2], record_index, 2)?;
        let house = houses
            .iter()
            .find(|house| house.name.eq_ignore_ascii_case(tokens[3]))
            .map(|house| house.name.clone())
            .unwrap_or_else(|| "None".to_owned());
        let persistence = if tokens.len() >= 6 {
            TriggerPersistantType::from_raw(parse_i32(tokens[5], record_index, 5)?)
        } else {
            TriggerPersistantType::Volatile
        };

        let mut trigger = Trigger {
            name: Some(name.clone()),
            persistant_type: persistence,
            house: Some(house),
            ..Trigger::default()
        };
        trigger.event1.event_type = Some(tokens[0].to_owned());
        trigger.event1.data = event_data;
        trigger.action1.action_type = Some(tokens[1].to_owned());
        trigger.action1.team = Some(tokens[4].to_owned());
        triggers.push(trigger);
    }

    Ok(DecodedTriggers {
        triggers,
        diagnostics,
    })
}

/// Reads RA's exact 18-token [Trigs] values.
///
/// The token at index 3 (ActionControl) is intentionally ignored, matching the
/// inspected source reader. The writer derives it from Action2. Invalid event or
/// action type indexes fall back to the first catalog entry, as in source.
/// Team/trigger references are resolved only after every trigger is loaded.
pub fn decode_red_alert_triggers(
    records: &[(String, String)],
    houses: &[HouseTypeRef],
    teams: &[TeamType],
    event_types: &[String],
    action_types: &[String],
    legacy_event_low_byte_types: &[String],
    legacy_action_low_byte_types: &[String],
    text_trigger_action_type: &str,
) -> Result<DecodedTriggers, TriggerDecodeError> {
    let mut triggers = Vec::new();
    let mut diagnostics = Vec::new();

    for (record_index, (name, value)) in records.iter().enumerate() {
        let tokens = value.split(',').collect::<Vec<_>>();
        if tokens.len() != 18 {
            diagnostics.push(TriggerDecodeDiagnostic {
                record_index,
                name: name.clone(),
                expected: "exactly 18",
                actual_tokens: tokens.len(),
            });
            continue;
        }

        let persistence = TriggerPersistantType::from_raw(parse_i32(tokens[0], record_index, 0)?);
        let house_id = parse_i8(tokens[1], record_index, 1)?;
        let house = houses
            .iter()
            .find(|house| house.id == house_id)
            .map(|house| house.name.clone())
            .unwrap_or_else(|| "None".to_owned());
        let event_control = TriggerMultiStyleType::from_raw(parse_i32(tokens[2], record_index, 2)?);

        let event1_type = resolve_type_index(event_types, tokens[4], record_index, "event")?;
        let event2_type = resolve_type_index(event_types, tokens[7], record_index, "event")?;
        let action1_type = resolve_type_index(action_types, tokens[10], record_index, "action")?;
        let action2_type = resolve_type_index(action_types, tokens[14], record_index, "action")?;

        let mut trigger = Trigger {
            name: Some(name.clone()),
            persistant_type: persistence,
            house: Some(house),
            event_control,
            event1: TriggerEvent {
                event_type: Some(event1_type),
                team: Some(tokens[5].to_owned()),
                data: parse_i64(tokens[6], record_index, 6)?,
            },
            event2: TriggerEvent {
                event_type: Some(event2_type),
                team: Some(tokens[8].to_owned()),
                data: parse_i64(tokens[9], record_index, 9)?,
            },
            action1: TriggerAction {
                action_type: Some(action1_type),
                team: Some(tokens[11].to_owned()),
                trigger: Some(tokens[12].to_owned()),
                data: parse_i64(tokens[13], record_index, 13)?,
            },
            action2: TriggerAction {
                action_type: Some(action2_type),
                team: Some(tokens[15].to_owned()),
                trigger: Some(tokens[16].to_owned()),
                data: parse_i64(tokens[17], record_index, 17)?,
            },
        };

        fix_event_data(&mut trigger.event1, legacy_event_low_byte_types);
        fix_event_data(&mut trigger.event2, legacy_event_low_byte_types);
        fix_action_data(
            &mut trigger.action1,
            legacy_action_low_byte_types,
            text_trigger_action_type,
        );
        fix_action_data(
            &mut trigger.action2,
            legacy_action_low_byte_types,
            text_trigger_action_type,
        );
        triggers.push(trigger);
    }

    // The source resolves these positional references after the full trigger
    // collection exists, so forward references are supported. Snapshot the
    // target names first to avoid aliasing the mutable trigger collection.
    let team_names = teams
        .iter()
        .map(|team| team.name.clone().unwrap_or_else(|| "None".to_owned()))
        .collect::<Vec<_>>();
    let trigger_names = triggers
        .iter()
        .map(|trigger| trigger.name.clone().unwrap_or_else(|| "None".to_owned()))
        .collect::<Vec<_>>();
    for (record_index, trigger) in triggers.iter_mut().enumerate() {
        resolve_optional_index(&mut trigger.event1.team, &team_names, record_index, 5)?;
        resolve_optional_index(&mut trigger.event2.team, &team_names, record_index, 8)?;
        resolve_optional_index(&mut trigger.action1.team, &team_names, record_index, 11)?;
        resolve_optional_index(&mut trigger.action1.trigger, &trigger_names, record_index, 12)?;
        resolve_optional_index(&mut trigger.action2.team, &team_names, record_index, 15)?;
        resolve_optional_index(&mut trigger.action2.trigger, &trigger_names, record_index, 16)?;
    }

    Ok(DecodedTriggers {
        triggers,
        diagnostics,
    })
}

fn resolve_type_index(
    catalog: &[String],
    raw_index: &str,
    record_index: usize,
    catalog_name: &'static str,
) -> Result<String, TriggerDecodeError> {
    let index = raw_index.trim().parse::<i32>().ok();
    if let Some(value) = index.and_then(|index| usize::try_from(index).ok()).and_then(|i| catalog.get(i)) {
        return Ok(value.clone());
    }
    catalog
        .first()
        .cloned()
        .ok_or(TriggerDecodeError::EmptyFallbackCatalog {
            record_index,
            catalog: catalog_name,
        })
}

fn resolve_optional_index(
    field: &mut Option<String>,
    values: &[String],
    record_index: usize,
    token_index: usize,
) -> Result<(), TriggerDecodeError> {
    let Some(raw) = field.as_deref() else { return Ok(()) };
    let index = parse_i32(raw, record_index, token_index)?;
    let resolved = usize::try_from(index)
        .ok()
        .and_then(|index| values.get(index))
        .cloned()
        .unwrap_or_else(|| "None".to_owned());
    *field = Some(resolved);
    Ok(())
}

fn fix_event_data(event: &mut TriggerEvent, low_byte_types: &[String]) {
    if event
        .event_type
        .as_deref()
        .is_some_and(|name| low_byte_types.iter().any(|candidate| candidate == name))
    {
        event.data &= 0xFF;
    }
}

fn fix_action_data(
    action: &mut TriggerAction,
    low_byte_types: &[String],
    text_trigger_action_type: &str,
) {
    let Some(action_type) = action.action_type.as_deref() else { return };
    if low_byte_types.iter().any(|candidate| candidate == action_type) {
        action.data &= 0xFF;
    } else if action_type == text_trigger_action_type {
        action.data = action.data.clamp(1, 209);
    }
}

fn parse_i8(
    value: &str,
    record_index: usize,
    token_index: usize,
) -> Result<i8, TriggerDecodeError> {
    value.trim().parse().map_err(|_| TriggerDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

fn parse_i32(
    value: &str,
    record_index: usize,
    token_index: usize,
) -> Result<i32, TriggerDecodeError> {
    value.parse().map_err(|_| TriggerDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

fn parse_i64(
    value: &str,
    record_index: usize,
    token_index: usize,
) -> Result<i64, TriggerDecodeError> {
    value.parse().map_err(|_| TriggerDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HouseTypeRef, TeamType};

    #[test]
    fn td_reader_accepts_five_tokens_defaults_persistence_and_ignores_extras() {
        let records = vec![(
            "ALPHA".to_owned(),
            "EVENT,ACTION,42,goodguy,TEAM,ignored,extra".to_owned(),
        )];
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let decoded = decode_tiberian_dawn_triggers(&records, &houses).unwrap();
        assert!(decoded.diagnostics.is_empty());
        assert_eq!(decoded.triggers[0].persistant_type, TriggerPersistantType::Volatile);
        assert_eq!(decoded.triggers[0].house.as_deref(), Some("GoodGuy"));
        assert_eq!(decoded.triggers[0].event1.data, 42);
        assert_eq!(decoded.triggers[0].action1.team.as_deref(), Some("TEAM"));
    }

    #[test]
    fn td_reader_diagnoses_short_records_and_propagates_numeric_errors() {
        let short = vec![("BAD".to_owned(), "A,B".to_owned())];
        let decoded = decode_tiberian_dawn_triggers(&short, &[]).unwrap();
        assert_eq!(decoded.diagnostics.len(), 1);
        assert_eq!(decoded.diagnostics[0].expected, "at least 5");

        let malformed = vec![("BAD".to_owned(), "A,B,nope,HOUSE,TEAM".to_owned())];
        assert!(matches!(
            decode_tiberian_dawn_triggers(&malformed, &[]),
            Err(TriggerDecodeError::InvalidNumber { token_index: 2, .. })
        ));
    }

    #[test]
    fn ra_reader_resolves_forward_team_and_trigger_indexes_and_repairs_union_data() {
        let records = vec![
            (
                "FIRST".to_owned(),
                "2,2,3,1,0,1,511,1,0,-2,0,1,1,900,1,0,1,800".to_owned(),
            ),
            (
                "SECOND".to_owned(),
                "0,-1,0,0,0,-1,0,0,-1,0,0,-1,-1,0,0,-1,-1,0".to_owned(),
            ),
        ];
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let teams = vec![
            TeamType { name: Some("TEAM0".to_owned()), ..TeamType::default() },
            TeamType { name: Some("TEAM1".to_owned()), ..TeamType::default() },
        ];
        let events = vec!["LOW_BYTE_EVENT".to_owned()];
        let actions = vec!["LOW_BYTE_ACTION".to_owned(), "TEXT_TRIGGER".to_owned()];
        let decoded = decode_red_alert_triggers(
            &records,
            &houses,
            &teams,
            &events,
            &actions,
            &events,
            &["LOW_BYTE_ACTION".to_owned()],
            "TEXT_TRIGGER",
        )
        .unwrap();

        assert!(decoded.diagnostics.is_empty());
        assert_eq!(decoded.triggers[0].house.as_deref(), Some("GoodGuy"));
        assert_eq!(decoded.triggers[0].event1.team.as_deref(), Some("TEAM1"));
        assert_eq!(decoded.triggers[0].action1.trigger.as_deref(), Some("SECOND"));
        assert_eq!(decoded.triggers[0].event1.data, 255);
        assert_eq!(decoded.triggers[0].action1.data, 132);
        assert_eq!(decoded.triggers[0].action2.data, 209);
        assert_eq!(decoded.triggers[0].event_control, TriggerMultiStyleType::Linked);
    }

    #[test]
    fn ra_reader_preserves_unknown_enum_values_and_diagnoses_wrong_token_count() {
        let malformed = vec![("SHORT".to_owned(), "0,0,0".to_owned())];
        let decoded = decode_red_alert_triggers(
            &malformed,
            &[],
            &[],
            &["EVENT".to_owned()],
            &["ACTION".to_owned()],
            &[],
            &[],
            "TEXT",
        )
        .unwrap();
        assert_eq!(decoded.diagnostics.len(), 1);

        let record = vec![(
            "UNKNOWN".to_owned(),
            "77,-1,-8,0,0,-1,0,0,-1,0,0,-1,-1,0,0,-1,-1,0".to_owned(),
        )];
        let decoded = decode_red_alert_triggers(
            &record,
            &[],
            &[],
            &["EVENT".to_owned()],
            &["ACTION".to_owned()],
            &[],
            &[],
            "TEXT",
        )
        .unwrap();
        assert_eq!(decoded.triggers[0].persistant_type.raw(), 77);
        assert_eq!(decoded.triggers[0].event_control.raw(), -8);
    }

    #[test]
    fn ra_source_compatible_reader_applies_pinned_union_fix_sets() {
        let records = vec![(
            "ALPHA".to_owned(),
            "0,-1,0,0,0,-1,511,0,-1,0,0,-1,-1,300,0,-1,-1,0".to_owned(),
        )];
        let decoded = decode_red_alert_triggers_source_compatible(
            &records,
            &[],
            &[],
            &["TEVENT_BUILD".to_owned()],
            &["TACTION_TEXT_TRIGGER".to_owned()],
        )
        .unwrap();
        assert_eq!(decoded.triggers[0].event1.data, 255);
        assert_eq!(decoded.triggers[0].action1.data, 209);
    }

    #[test]
    fn ra_reader_falls_back_to_first_catalog_value_for_bad_indexes() {
        let records = vec![(
            "ALPHA".to_owned(),
            "0,-1,0,0,not-a-number,-1,0,99,-1,0,99,-1,-1,0,99,-1,-1,0".to_owned(),
        )];
        let decoded = decode_red_alert_triggers(
            &records,
            &[],
            &[],
            &["FIRST_EVENT".to_owned()],
            &["FIRST_ACTION".to_owned()],
            &[],
            &[],
            "TEXT",
        )
        .unwrap();
        assert_eq!(decoded.triggers[0].event1.event_type.as_deref(), Some("FIRST_EVENT"));
        assert_eq!(decoded.triggers[0].action2.action_type.as_deref(), Some("FIRST_ACTION"));
    }
}
