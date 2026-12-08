//! Variant-specific TeamTypes INI record readers.
//!
//! TD stores separate boolean fields and direct mission names. RA stores packed
//! flags, catalog indexes, and an origin offset. Catalog order is supplied by
//! the game plugin because it is part of the serialized contract.

use crate::{
    HouseTypeRef, TeamType, TeamTypeClass, TeamTypeMission, TechnoTypeRef,
    Trigger,
};

pub const MAX_TEAM_CLASSES: usize = 5;
pub const MAX_TEAM_MISSIONS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamTypeDecodeDiagnosticCode {
    MalformedClass,
    UnknownTechnoType,
    MalformedMission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTypeDecodeDiagnostic {
    pub record_index: usize,
    pub name: String,
    pub code: TeamTypeDecodeDiagnosticCode,
    pub item_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamTypeDecodeError {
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
pub struct DecodedTeamTypes {
    pub team_types: Vec<TeamType>,
    pub diagnostics: Vec<TeamTypeDecodeDiagnostic>,
}

/// Reads TD's TeamTypes positional fields. Missing tokens trigger the source's
/// silent ArgumentOutOfRangeException catch and skip that team; numeric parse
/// failures remain errors. Unknown techno types and malformed item pairs are
/// retained as diagnostics while the rest of the record is processed.
pub fn decode_tiberian_dawn_team_types(
    records: &[(String, String)],
    houses: &[HouseTypeRef],
    techno_types: &[TechnoTypeRef],
) -> Result<DecodedTeamTypes, TeamTypeDecodeError> {
    let mut team_types = Vec::new();
    let mut diagnostics = Vec::new();

    for (record_index, (name, value)) in records.iter().enumerate() {
        let tokens = value.split(',').collect::<Vec<_>>();
        let mut cursor = 0_usize;

        let Some(house_name) = next_token(&tokens, &mut cursor) else { continue };
        let Some(round_about) = next_token(&tokens, &mut cursor) else { continue };
        let Some(learning) = next_token(&tokens, &mut cursor) else { continue };
        let Some(suicide) = next_token(&tokens, &mut cursor) else { continue };
        let Some(autocreate) = next_token(&tokens, &mut cursor) else { continue };
        let Some(mercenary) = next_token(&tokens, &mut cursor) else { continue };
        let Some(recruit_priority) = next_token(&tokens, &mut cursor) else { continue };
        let Some(max_allowed) = next_token(&tokens, &mut cursor) else { continue };
        let Some(init_num) = next_token(&tokens, &mut cursor) else { continue };
        let Some(fear) = next_token(&tokens, &mut cursor) else { continue };
        let Some(class_count) = next_token(&tokens, &mut cursor) else { continue };

        let house = houses
            .iter()
            .find(|house| house.name.eq_ignore_ascii_case(house_name))
            .cloned();
        let mut team = TeamType {
            name: Some(name.clone()),
            house,
            is_round_about: parse_i32(round_about, record_index, cursor - 10)? != 0,
            is_learning: parse_i32(learning, record_index, cursor - 9)? != 0,
            is_suicide: parse_i32(suicide, record_index, cursor - 8)? != 0,
            is_autocreate: parse_i32(autocreate, record_index, cursor - 7)? != 0,
            is_mercenary: parse_i32(mercenary, record_index, cursor - 6)? != 0,
            recruit_priority: parse_i32(recruit_priority, record_index, cursor - 5)?,
            max_allowed: parse_u8(max_allowed, record_index, cursor - 4)?,
            init_num: parse_u8(init_num, record_index, cursor - 3)?,
            fear: parse_u8(fear, record_index, cursor - 2)?,
            ..TeamType::default()
        };

        let class_count = parse_i32(class_count, record_index, cursor - 1)?;
        let class_items = class_count.max(0).min(MAX_TEAM_CLASSES as i32) as usize;
        for item_index in 0..class_items {
            let Some(class_token) = next_token(&tokens, &mut cursor) else { break };
            let parts = class_token.split(':').collect::<Vec<_>>();
            if parts.len() != 2 {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::MalformedClass,
                    item_index,
                });
                continue;
            }
            let count = parse_u8(parts[1], record_index, cursor - 1)?;
            if let Some(techno_type) = find_techno_type(techno_types, parts[0]) {
                team.classes.push(TeamTypeClass {
                    techno_type: Some(techno_type.clone()),
                    count,
                });
            } else {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::UnknownTechnoType,
                    item_index,
                });
            }
        }

        let Some(mission_count) = next_token(&tokens, &mut cursor) else { continue };
        let mission_count = parse_i32(mission_count, record_index, cursor - 1)?;
        let mut truncated = false;
        let mission_items = mission_count.max(0).min(MAX_TEAM_MISSIONS as i32) as usize;
        for item_index in 0..mission_items {
            let Some(mission_token) = next_token(&tokens, &mut cursor) else {
                truncated = true;
                break;
            };
            let parts = mission_token.split(':').collect::<Vec<_>>();
            if parts.len() == 2 {
                team.missions.push(TeamTypeMission {
                    mission: Some(parts[0].to_owned()),
                    argument: parse_i32(parts[1], record_index, cursor - 1)?,
                });
            } else {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::MalformedMission,
                    item_index,
                });
            }
        }
        if truncated {
            continue;
        }

        if let Some(value) = next_token(&tokens, &mut cursor) {
            team.is_reinforcable = parse_i32(value, record_index, cursor - 1)? != 0;
        }
        if let Some(value) = next_token(&tokens, &mut cursor) {
            team.is_prebuilt = parse_i32(value, record_index, cursor - 1)? != 0;
        }

        team_types.push(team);
    }

    Ok(DecodedTeamTypes {
        team_types,
        diagnostics,
    })
}

/// Reads RA's packed TeamTypes records. Mission and trigger indexes are resolved
/// using the supplied source-ordered catalogs. Missing tokens silently skip the
/// affected team, matching the source's ArgumentOutOfRangeException catch.
pub fn decode_red_alert_team_types(
    records: &[(String, String)],
    houses: &[HouseTypeRef],
    techno_types: &[TechnoTypeRef],
    team_mission_names: &[String],
) -> Result<DecodedTeamTypes, TeamTypeDecodeError> {
    let mut team_types = Vec::new();
    let mut diagnostics = Vec::new();

    for (record_index, (name, value)) in records.iter().enumerate() {
        let tokens = value.split(',').collect::<Vec<_>>();
        let mut cursor = 0_usize;

        let Some(house_id) = next_token(&tokens, &mut cursor) else { continue };
        let Some(flags) = next_token(&tokens, &mut cursor) else { continue };
        let Some(recruit_priority) = next_token(&tokens, &mut cursor) else { continue };
        let Some(init_num) = next_token(&tokens, &mut cursor) else { continue };
        let Some(max_allowed) = next_token(&tokens, &mut cursor) else { continue };
        let Some(origin) = next_token(&tokens, &mut cursor) else { continue };
        let Some(trigger_index) = next_token(&tokens, &mut cursor) else { continue };
        let Some(class_count) = next_token(&tokens, &mut cursor) else { continue };

        let house_id = parse_i8(house_id, record_index, cursor - 8)?;
        let flags = parse_i32(flags, record_index, cursor - 7)?;
        let mut team = TeamType {
            name: Some(name.clone()),
            house: houses.iter().find(|house| house.id == house_id).cloned(),
            is_round_about: flags & 0x01 != 0,
            is_suicide: flags & 0x02 != 0,
            is_autocreate: flags & 0x04 != 0,
            is_prebuilt: flags & 0x08 != 0,
            is_reinforcable: flags & 0x10 != 0,
            recruit_priority: parse_i32(recruit_priority, record_index, cursor - 6)?,
            init_num: parse_u8(init_num, record_index, cursor - 5)?,
            max_allowed: parse_u8(max_allowed, record_index, cursor - 4)?,
            origin: parse_i32(origin, record_index, cursor - 3)?.wrapping_add(1),
            trigger: trigger_index.to_owned(),
            ..TeamType::default()
        };

        let class_count = parse_i32(class_count, record_index, cursor - 1)?;
        let class_items = class_count.max(0).min(MAX_TEAM_CLASSES as i32) as usize;
        for item_index in 0..class_items {
            let Some(class_token) = next_token(&tokens, &mut cursor) else { break };
            let parts = class_token.split(':').collect::<Vec<_>>();
            if parts.len() != 2 {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::MalformedClass,
                    item_index,
                });
                continue;
            }
            let count = parse_u8(parts[1], record_index, cursor - 1)?;
            if let Some(techno_type) = find_techno_type(techno_types, parts[0]) {
                team.classes.push(TeamTypeClass {
                    techno_type: Some(techno_type.clone()),
                    count,
                });
            } else {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::UnknownTechnoType,
                    item_index,
                });
            }
        }

        let Some(mission_count) = next_token(&tokens, &mut cursor) else { continue };
        let mission_count = parse_i32(mission_count, record_index, cursor - 1)?;
        let mut truncated = false;
        let mission_items = mission_count.max(0).min(MAX_TEAM_MISSIONS as i32) as usize;
        for item_index in 0..mission_items {
            let Some(mission_token) = next_token(&tokens, &mut cursor) else {
                truncated = true;
                break;
            };
            let parts = mission_token.split(':').collect::<Vec<_>>();
            if parts.len() == 2 {
                let mission_index = parts[0].trim().parse::<i32>().ok();
                let mission = mission_index
                    .and_then(|index| usize::try_from(index).ok())
                    .and_then(|index| team_mission_names.get(index))
                    .cloned()
                    .or_else(|| team_mission_names.first().cloned())
                    .ok_or(TeamTypeDecodeError::EmptyFallbackCatalog {
                        record_index,
                        catalog: "team mission",
                    })?;
                team.missions.push(TeamTypeMission {
                    mission: Some(mission),
                    argument: parse_i32(parts[1], record_index, cursor - 1)?,
                });
            } else {
                diagnostics.push(TeamTypeDecodeDiagnostic {
                    record_index,
                    name: name.clone(),
                    code: TeamTypeDecodeDiagnosticCode::MalformedMission,
                    item_index,
                });
            }
        }
        if truncated {
            continue;
        }

        // Keep the numeric trigger index until the later post-load resolution pass.

        team_types.push(team);
    }

    Ok(DecodedTeamTypes {
        team_types,
        diagnostics,
    })
}

/// Resolves RA TeamType.Trigger numeric indexes after the trigger collection
/// has been loaded, matching GamePlugin's post-section reference-resolution pass.
pub fn resolve_red_alert_team_type_trigger_references(
    team_types: &mut [TeamType],
    triggers: &[Trigger],
) -> Result<(), TeamTypeDecodeError> {
    for (record_index, team) in team_types.iter_mut().enumerate() {
        let trigger_index = parse_i32(&team.trigger, record_index, 6)?;
        team.trigger = usize::try_from(trigger_index)
            .ok()
            .and_then(|index| triggers.get(index))
            .and_then(|trigger| trigger.name.clone())
            .unwrap_or_else(|| "None".to_owned());
    }
    Ok(())
}

fn next_token<'a>(tokens: &'a [&'a str], cursor: &mut usize) -> Option<&'a str> {
    let token = tokens.get(*cursor).copied();
    if token.is_some() {
        *cursor += 1;
    }
    token
}

fn find_techno_type<'a>(
    catalog: &'a [TechnoTypeRef],
    name: &str,
) -> Option<&'a TechnoTypeRef> {
    catalog
        .iter()
        .find(|techno_type| techno_type.name.eq_ignore_ascii_case(name))
}

fn parse_i8(value: &str, record_index: usize, token_index: usize) -> Result<i8, TeamTypeDecodeError> {
    value.trim().parse().map_err(|_| TeamTypeDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

fn parse_u8(value: &str, record_index: usize, token_index: usize) -> Result<u8, TeamTypeDecodeError> {
    value.trim().parse().map_err(|_| TeamTypeDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

fn parse_i32(value: &str, record_index: usize, token_index: usize) -> Result<i32, TeamTypeDecodeError> {
    value.trim().parse().map_err(|_| TeamTypeDecodeError::InvalidNumber {
        record_index,
        token_index,
        value: value.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TechnoTypeKind, Trigger};

    fn houses() -> Vec<HouseTypeRef> {
        vec![HouseTypeRef { id: 2, name: "GoodGuy".to_owned() }]
    }

    fn techno() -> Vec<TechnoTypeRef> {
        vec![TechnoTypeRef {
            kind: TechnoTypeKind::Unit,
            id: 1,
            name: "1TNK".to_owned(),
        }]
    }

    #[test]
    fn td_reader_preserves_separate_flags_and_direct_mission_names() {
        let records = vec![(
            "ALPHA".to_owned(),
            "goodguy,1,1,1,1,1,7,8,3,4,1,1TNK:2,1,Attack:-4,1,1".to_owned(),
        )];
        let decoded = decode_tiberian_dawn_team_types(&records, &houses(), &techno()).unwrap();
        assert!(decoded.diagnostics.is_empty());
        let team = &decoded.team_types[0];
        assert!(team.is_learning);
        assert!(team.is_mercenary);
        assert_eq!(team.classes[0].count, 2);
        assert_eq!(team.missions[0].mission.as_deref(), Some("Attack"));
        assert_eq!(team.missions[0].argument, -4);
        assert!(team.is_reinforcable);
        assert!(team.is_prebuilt);
    }

    #[test]
    fn ra_reader_decodes_packed_flags_and_catalog_indexes() {
        let records = vec![(
            "ALPHA".to_owned(),
            "2,31,7,3,8,9,0,1,1TNK:2,1,0:-4".to_owned(),
        )];
        let triggers = vec![Trigger { name: Some("TRIG1".to_owned()), ..Trigger::default() }];
        let decoded = decode_red_alert_team_types(
            &records,
            &houses(),
            &techno(),
            &["Attack".to_owned()],
        )
        .unwrap();
        let team = &decoded.team_types[0];
        assert!(team.is_round_about && team.is_suicide && team.is_autocreate);
        assert!(team.is_prebuilt && team.is_reinforcable);
        assert_eq!(team.origin, 10);
        assert_eq!(team.trigger, "0");
        let mut resolved = decoded.team_types.clone();
        resolve_red_alert_team_type_trigger_references(&mut resolved, &triggers).unwrap();
        assert_eq!(resolved[0].trigger, "TRIG1");
        assert_eq!(team.missions[0].mission.as_deref(), Some("Attack"));
    }

    #[test]
    fn td_reader_silently_skips_truncated_records_and_diagnoses_unknown_types() {
        let records = vec![
            ("SHORT".to_owned(), "house,1".to_owned()),
            ("UNKNOWN".to_owned(), "GoodGuy,0,0,0,0,0,0,0,0,0,1,XXXX:1,0,0,0".to_owned()),
        ];
        let decoded = decode_tiberian_dawn_team_types(&records, &houses(), &techno()).unwrap();
        assert_eq!(decoded.team_types.len(), 1);
        assert_eq!(decoded.diagnostics[0].code, TeamTypeDecodeDiagnosticCode::UnknownTechnoType);
    }

    #[test]
    fn ra_reader_reports_malformed_numeric_fields() {
        let records = vec![("BAD".to_owned(), "2,nope,0,0,0,0,0,0,0".to_owned())];
        assert!(matches!(
            decode_red_alert_team_types(&records, &houses(), &techno(), &[], &[]),
            Err(TeamTypeDecodeError::InvalidNumber { token_index: 1, .. })
        ));
    }
}
