//! Variant-specific TeamTypes INI record writers.
//!
//! These functions encode only the TeamTypes section values. They do not
//! implement INI lexical handling, catalog loading, or whole-map serialization.

use crate::{TeamType, Trigger};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamTypeEncodeError {
    MissingName { team_index: usize },
    MissingHouse { team_index: usize },
    MissingTechnoType { team_index: usize, class_index: usize },
}

pub type EncodedTeamTypeRecords = Vec<(String, String)>;

/// Writes TD TeamTypes records using the original separate boolean fields and
/// direct mission names. Record order follows the supplied slice.
pub fn encode_tiberian_dawn_team_types(
    teams: &[TeamType],
) -> Result<EncodedTeamTypeRecords, TeamTypeEncodeError> {
    let mut records = Vec::with_capacity(teams.len());

    for (team_index, team) in teams.iter().enumerate() {
        let name = team.name.clone().ok_or(TeamTypeEncodeError::MissingName { team_index })?;
        let house = team
            .house
            .as_ref()
            .ok_or(TeamTypeEncodeError::MissingHouse { team_index })?;

        let mut tokens = vec![
            house.name.clone(),
            bool_token(team.is_round_about),
            bool_token(team.is_learning),
            bool_token(team.is_suicide),
            bool_token(team.is_autocreate),
            bool_token(team.is_mercenary),
            team.recruit_priority.to_string(),
            team.max_allowed.to_string(),
            team.init_num.to_string(),
            team.fear.to_string(),
        ];

        let classes = team
            .classes
            .iter()
            .enumerate()
            .map(|(class_index, class)| {
                let techno = class.techno_type.as_ref().ok_or(
                    TeamTypeEncodeError::MissingTechnoType {
                        team_index,
                        class_index,
                    },
                )?;
                Ok(format!("{}:{}", techno.name.to_lowercase(), class.count))
            })
            .collect::<Result<Vec<_>, TeamTypeEncodeError>>()?;

        let missions = team
            .missions
            .iter()
            .map(|mission| {
                format!(
                    "{}:{}",
                    mission.mission.as_deref().unwrap_or_default(),
                    mission.argument
                )
            })
            .collect::<Vec<_>>();

        tokens.push(classes.len().to_string());
        tokens.push(classes.join(","));
        tokens.push(missions.len().to_string());
        tokens.push(missions.join(","));
        tokens.push(bool_token(team.is_reinforcable));
        tokens.push(bool_token(team.is_prebuilt));

        // The C# writer removes empty tokens before joining. This matters for
        // empty class/mission payload fields and is intentionally retained.
        records.push((
            name,
            tokens
                .into_iter()
                .filter(|token| !token.is_empty())
                .collect::<Vec<_>>()
                .join(","),
        ));
    }

    Ok(records)
}

/// Writes RA TeamTypes records using packed flags, catalog indexes, and the
/// variant-specific origin offset. Trigger names are matched case-insensitively
/// because the original Trigger.Equals(string) overload does so.
pub fn encode_red_alert_team_types(
    teams: &[TeamType],
    team_mission_names: &[String],
    triggers: &[Trigger],
) -> Result<EncodedTeamTypeRecords, TeamTypeEncodeError> {
    let mut records = Vec::with_capacity(teams.len());

    for (team_index, team) in teams.iter().enumerate() {
        let name = team.name.clone().ok_or(TeamTypeEncodeError::MissingName { team_index })?;
        let house = team
            .house
            .as_ref()
            .ok_or(TeamTypeEncodeError::MissingHouse { team_index })?;

        let classes = team
            .classes
            .iter()
            .enumerate()
            .map(|(class_index, class)| {
                let techno = class.techno_type.as_ref().ok_or(
                    TeamTypeEncodeError::MissingTechnoType {
                        team_index,
                        class_index,
                    },
                )?;
                Ok(format!("{}:{}", techno.name.to_uppercase(), class.count))
            })
            .collect::<Result<Vec<_>, TeamTypeEncodeError>>()?;

        let missions = team
            .missions
            .iter()
            .map(|mission| {
                let index = mission
                    .mission
                    .as_deref()
                    .and_then(|name| team_mission_names.iter().position(|candidate| candidate == name))
                    .map_or(-1, |index| index as i32);
                format!("{index}:{}", mission.argument)
            })
            .collect::<Vec<_>>();

        let mut flags = 0_i32;
        if team.is_round_about {
            flags |= 0x01;
        }
        if team.is_suicide {
            flags |= 0x02;
        }
        if team.is_autocreate {
            flags |= 0x04;
        }
        if team.is_prebuilt {
            flags |= 0x08;
        }
        if team.is_reinforcable {
            flags |= 0x10;
        }

        let trigger_index = triggers
            .iter()
            .position(|candidate| candidate.name_eq_ignore_ascii_case(&team.trigger))
            .map_or(-1, |index| index as i32);

        let tokens = vec![
            house.id.to_string(),
            flags.to_string(),
            team.recruit_priority.to_string(),
            team.init_num.to_string(),
            team.max_allowed.to_string(),
            team.origin.wrapping_sub(1).to_string(),
            trigger_index.to_string(),
            classes.len().to_string(),
            classes.join(","),
            missions.len().to_string(),
            missions.join(","),
        ];

        records.push((
            name,
            tokens
                .into_iter()
                .filter(|token| !token.is_empty())
                .collect::<Vec<_>>()
                .join(","),
        ));
    }

    Ok(records)
}

fn bool_token(value: bool) -> String {
    if value { "1" } else { "0" }.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        HouseTypeRef, TeamTypeClass, TeamTypeMission, TechnoTypeKind, TechnoTypeRef,
    };

    fn sample_team() -> TeamType {
        TeamType {
            name: Some("ALPHA".to_owned()),
            house: Some(HouseTypeRef {
                id: 2,
                name: "GoodGuy".to_owned(),
            }),
            is_round_about: true,
            is_learning: true,
            is_suicide: true,
            is_autocreate: true,
            is_mercenary: true,
            recruit_priority: 7,
            max_allowed: 8,
            init_num: 3,
            fear: 4,
            is_reinforcable: true,
            is_prebuilt: true,
            origin: 10,
            trigger: "TRIG1".to_owned(),
            classes: vec![TeamTypeClass {
                techno_type: Some(TechnoTypeRef {
                    kind: TechnoTypeKind::Unit,
                    id: 1,
                    name: "1TNK".to_owned(),
                }),
                count: 2,
            }],
            missions: vec![TeamTypeMission {
                mission: Some("Attack".to_owned()),
                argument: -4,
            }],
        }
    }

    #[test]
    fn td_writer_uses_separate_flags_and_direct_mission_names() {
        let records = encode_tiberian_dawn_team_types(&[sample_team()]).unwrap();
        assert_eq!(records[0].0, "ALPHA");
        assert_eq!(
            records[0].1,
            "GoodGuy,1,1,1,1,1,7,8,3,4,1,1tnk:2,1,Attack:-4,1,1"
        );
    }

    #[test]
    fn ra_writer_packs_flags_and_uses_catalog_indexes() {
        let mut trigger = Trigger::default();
        trigger.name = Some("trig1".to_owned());
        let records = encode_red_alert_team_types(
            &[sample_team()],
            &["Attack".to_owned()],
            &[trigger],
        )
        .unwrap();
        assert_eq!(records[0].0, "ALPHA");
        assert_eq!(records[0].1, "2,31,7,3,8,9,0,1,1TNK:2,1,0:-4");
    }

    #[test]
    fn ra_writer_uses_minus_one_for_missing_trigger_and_mission() {
        let mut team = sample_team();
        team.trigger = "MISSING".to_owned();
        team.missions[0].mission = Some("MissingMission".to_owned());
        let records = encode_red_alert_team_types(&[team], &[], &[]).unwrap();
        assert!(records[0].1.contains(",-1,1,0:-4"));
    }

    #[test]
    fn writers_reject_missing_catalog_references_instead_of_panicking() {
        let mut team = sample_team();
        team.name = None;
        assert_eq!(
            encode_tiberian_dawn_team_types(&[team.clone()]),
            Err(TeamTypeEncodeError::MissingName { team_index: 0 })
        );

        team.name = Some("ALPHA".to_owned());
        team.house = None;
        assert_eq!(
            encode_tiberian_dawn_team_types(&[team.clone()]),
            Err(TeamTypeEncodeError::MissingHouse { team_index: 0 })
        );

        team.house = sample_team().house;
        team.classes[0].techno_type = None;
        assert_eq!(
            encode_red_alert_team_types(&[team], &[], &[]),
            Err(TeamTypeEncodeError::MissingTechnoType {
                team_index: 0,
                class_index: 0,
            })
        );
    }

    #[test]
    fn td_writer_keeps_learning_and_mercenary_fields_that_ra_does_not_have() {
        let mut team = sample_team();
        team.is_learning = false;
        team.is_mercenary = false;
        let td = encode_tiberian_dawn_team_types(&[team.clone()]).unwrap();
        let ra = encode_red_alert_team_types(&[team], &[], &[]).unwrap();
        assert!(td[0].1.starts_with("GoodGuy,1,0,1,1,0,"));
        assert!(ra[0].1.starts_with("2,31,"));
    }
}
