//! Variant-specific trigger INI record writers.
//!
//! TD stores one event/action directly. RA stores catalog indexes and an
//! 18-token record, including a separately derived action-combination field.

use crate::{
    HouseTypeRef, TeamType, Trigger, TriggerMultiStyleType,
};

pub type EncodedTriggerRecords = Vec<(String, String)>;

/// Writes the compact six-field TD [Triggers] record.
pub fn encode_tiberian_dawn_triggers(triggers: &[Trigger]) -> EncodedTriggerRecords {
    triggers
        .iter()
        .filter_map(|trigger| {
            let name = trigger.name.as_deref().unwrap_or_default();
            if name.is_empty() {
                return None;
            }
            let tokens = [
                trigger.event1.event_type.as_deref().unwrap_or_default().to_owned(),
                trigger.action1.action_type.as_deref().unwrap_or_default().to_owned(),
                trigger.event1.data.to_string(),
                trigger.house.as_deref().unwrap_or_default().to_owned(),
                trigger.action1.team.as_deref().unwrap_or_default().to_owned(),
                trigger.persistant_type.raw().to_string(),
            ];
            Some((
                name.to_owned(),
                tokens
                    .into_iter()
                    .filter(|token| !token.is_empty())
                    .collect::<Vec<_>>()
                    .join(","),
            ))
        })
        .collect()
}

/// Writes the RA 18-token [Trigs] record.
///
/// The source uses ordinal/case-sensitive equality for event/action catalog
/// strings, but custom case-insensitive Equals(string) overloads for houses,
/// teams, and triggers. ActionControl is derived from Action2's catalog index:
/// an index greater than zero means And; zero or a missing action means Only.
pub fn encode_red_alert_triggers(
    triggers: &[Trigger],
    houses: &[HouseTypeRef],
    teams: &[TeamType],
    event_types: &[String],
    action_types: &[String],
) -> EncodedTriggerRecords {
    triggers
        .iter()
        .filter_map(|trigger| {
            let name = trigger.name.as_deref().unwrap_or_default();
            if name.is_empty() {
                return None;
            }

            let action2_type_index = exact_index(
                action_types,
                trigger.action2.action_type.as_deref(),
            );
            let action_control = if action2_type_index > 0 {
                TriggerMultiStyleType::And
            } else {
                TriggerMultiStyleType::Only
            };

            let house_id = trigger
                .house
                .as_deref()
                .filter(|name| !name.is_empty())
                .and_then(|name| {
                    houses
                        .iter()
                        .find(|house| house.name.eq_ignore_ascii_case(name))
                })
                .map_or(-1_i32, |house| i32::from(house.id));

            let tokens = [
                trigger.persistant_type.raw().to_string(),
                house_id.to_string(),
                trigger.event_control.raw().to_string(),
                action_control.raw().to_string(),
                exact_index(event_types, trigger.event1.event_type.as_deref()).to_string(),
                team_index(teams, trigger.event1.team.as_deref()).to_string(),
                trigger.event1.data.to_string(),
                exact_index(event_types, trigger.event2.event_type.as_deref()).to_string(),
                team_index(teams, trigger.event2.team.as_deref()).to_string(),
                trigger.event2.data.to_string(),
                exact_index(action_types, trigger.action1.action_type.as_deref()).to_string(),
                team_index(teams, trigger.action1.team.as_deref()).to_string(),
                trigger_index(triggers, trigger.action1.trigger.as_deref()).to_string(),
                trigger.action1.data.to_string(),
                action2_type_index.to_string(),
                team_index(teams, trigger.action2.team.as_deref()).to_string(),
                trigger_index(triggers, trigger.action2.trigger.as_deref()).to_string(),
                trigger.action2.data.to_string(),
            ];

            Some((name.to_owned(), tokens.join(",")))
        })
        .collect()
}

fn exact_index(values: &[String], candidate: Option<&str>) -> i32 {
    candidate
        .and_then(|candidate| values.iter().position(|value| value == candidate))
        .map_or(-1, |index| index as i32)
}

fn team_index(teams: &[TeamType], candidate: Option<&str>) -> i32 {
    candidate
        .and_then(|candidate| {
            teams
                .iter()
                .position(|team| team.name_eq_ignore_ascii_case(candidate))
        })
        .map_or(-1, |index| index as i32)
}

fn trigger_index(triggers: &[Trigger], candidate: Option<&str>) -> i32 {
    candidate
        .and_then(|candidate| {
            triggers
                .iter()
                .position(|trigger| trigger.name_eq_ignore_ascii_case(candidate))
        })
        .map_or(-1, |index| index as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        HouseTypeRef, TeamType, Trigger, TriggerAction, TriggerEvent,
        TriggerPersistantType,
    };

    fn sample_trigger() -> Trigger {
        Trigger {
            name: Some("TRIG1".to_owned()),
            persistant_type: TriggerPersistantType::Persistant,
            house: Some("goodguy".to_owned()),
            event_control: TriggerMultiStyleType::Or,
            event1: TriggerEvent {
                event_type: Some("EVENT_A".to_owned()),
                team: Some("team_a".to_owned()),
                data: 10,
            },
            event2: TriggerEvent {
                event_type: Some("EVENT_B".to_owned()),
                team: Some("TEAM_B".to_owned()),
                data: -20,
            },
            action1: TriggerAction {
                action_type: Some("ACTION_A".to_owned()),
                trigger: Some("trig2".to_owned()),
                team: Some("TEAM_A".to_owned()),
                data: 30,
            },
            action2: TriggerAction {
                action_type: Some("ACTION_B".to_owned()),
                trigger: Some("TRIG1".to_owned()),
                team: Some("team_b".to_owned()),
                data: -40,
            },
        }
    }

    #[test]
    fn td_writer_emits_six_field_compact_record_and_skips_empty_names() {
        let mut unnamed = Trigger::default();
        unnamed.name = Some(String::new());
        let records = encode_tiberian_dawn_triggers(&[sample_trigger(), unnamed]);
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0],
            ("TRIG1".to_owned(), "None,None,10,goodguy,2".to_owned())
        );
    }

    #[test]
    fn ra_writer_emits_exact_eighteen_field_order_and_variant_indexes() {
        let trigger = sample_trigger();
        let second = Trigger {
            name: Some("TRIG2".to_owned()),
            ..Trigger::default()
        };
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let teams = vec![
            TeamType {
                name: Some("TEAM_A".to_owned()),
                ..TeamType::default()
            },
            TeamType {
                name: Some("TEAM_B".to_owned()),
                ..TeamType::default()
            },
        ];
        let events = vec!["EVENT_A".to_owned(), "EVENT_B".to_owned()];
        let actions = vec!["ACTION_A".to_owned(), "ACTION_B".to_owned()];
        let records = encode_red_alert_triggers(
            &[trigger, second],
            &houses,
            &teams,
            &events,
            &actions,
        );

        assert_eq!(records.len(), 2);
        assert_eq!(
            records[0].1,
            "2,2,2,1,0,0,10,1,1,-20,0,0,1,30,1,1,0,-40"
        );
    }

    #[test]
    fn writers_preserve_unknown_enum_discriminants() {
        let mut trigger = sample_trigger();
        trigger.persistant_type = TriggerPersistantType::Other(77);
        trigger.event_control = TriggerMultiStyleType::Other(-8);
        let td = encode_tiberian_dawn_triggers(&[trigger.clone()]);
        let ra = encode_red_alert_triggers(&[trigger], &[], &[], &[], &[]);
        assert!(td[0].1.ends_with(",77"));
        assert_eq!(ra[0].1.split(',').nth(0), Some("77"));
        assert_eq!(ra[0].1.split(',').nth(2), Some("-8"));
    }

    #[test]
    fn ra_writer_uses_only_when_action_two_is_first_or_missing() {
        let mut trigger = sample_trigger();
        trigger.action2.action_type = Some("ACTION_A".to_owned());
        let actions = vec!["ACTION_A".to_owned(), "ACTION_B".to_owned()];
        let records = encode_red_alert_triggers(&[trigger.clone()], &[], &[], &[], &actions);
        assert_eq!(records[0].1.split(',').nth(3), Some("0"));

        trigger.action2.action_type = Some("UNKNOWN".to_owned());
        let records = encode_red_alert_triggers(&[trigger], &[], &[], &[], &actions);
        assert_eq!(records[0].1.split(',').nth(3), Some("0"));
    }

    #[test]
    fn ra_writer_uses_minus_one_for_unresolved_catalog_references() {
        let mut trigger = sample_trigger();
        trigger.house = Some("unknown".to_owned());
        trigger.event1.event_type = Some("UNKNOWN".to_owned());
        trigger.event1.team = Some("UNKNOWN".to_owned());
        trigger.action1.trigger = Some("UNKNOWN".to_owned());
        let records = encode_red_alert_triggers(&[trigger], &[], &[], &[], &[]);
        assert_eq!(
            records[0].1,
            "2,-1,2,0,-1,-1,10,-1,-1,-20,-1,-1,-1,30,-1,-1,-1,-40"
        );
    }

    #[test]
    fn ra_action_control_is_and_only_when_action_two_index_is_greater_than_zero() {
        let mut trigger = sample_trigger();
        trigger.action2.action_type = Some("ACTION_B".to_owned());
        let actions = vec!["ACTION_A".to_owned(), "ACTION_B".to_owned()];
        let record = encode_red_alert_triggers(&[trigger], &[], &[], &[], &actions);
        assert_eq!(record[0].1.split(',').nth(3), Some("1"));
    }
}
