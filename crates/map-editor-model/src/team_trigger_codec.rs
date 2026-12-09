//! Variant-aware TeamTypes/Triggers INI section codecs.
//!
//! These codecs port the two distinct GamePlugin.cs wire formats. They operate
//! on already-tokenized INI key/value rows; the INI document/parser remains the
//! responsibility of the scenario container layer.

use crate::{
    action_types, event_types, team_mission_types, TeamType, TeamTypeClass,
    TeamTypeMission, Trigger, TriggerAction, TriggerEvent, TriggerMultiStyleType,
    TriggerPersistantType, TEAM_TYPE_NONE, TRIGGER_NONE,
};
use rts_core::GameVariant;

pub const MAX_TEAM_CLASSES: usize = 5;
pub const MAX_TEAM_MISSIONS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioHouse {
    pub id: i8,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct TeamTriggerCodecCatalog {
    pub variant: GameVariant,
    pub houses: Vec<ScenarioHouse>,
    pub techno_types: Vec<String>,
    pub team_mission_types: Vec<String>,
    pub event_types: Vec<String>,
    pub action_types: Vec<String>,
    pub max_team_classes: usize,
    pub max_team_missions: usize,
}

impl TeamTriggerCodecCatalog {
    /// Creates the variant's static mission/event/action catalogues while
    /// accepting house and ITechnoType catalogs from its game-plugin boundary.
    pub fn new(
        variant: GameVariant,
        houses: Vec<ScenarioHouse>,
        techno_types: Vec<String>,
    ) -> Self {
        Self {
            variant,
            houses,
            techno_types,
            team_mission_types: team_mission_types(variant)
                .iter()
                .map(|value| (*value).to_owned())
                .collect(),
            event_types: event_types(variant)
                .iter()
                .map(|value| (*value).to_owned())
                .collect(),
            action_types: action_types(variant)
                .iter()
                .map(|value| (*value).to_owned())
                .collect(),
            max_team_classes: MAX_TEAM_CLASSES,
            max_team_missions: MAX_TEAM_MISSIONS,
        }
    }

    fn house_by_name(&self, name: &str) -> Option<&ScenarioHouse> {
        self.houses.iter().find(|house| house.name.eq_ignore_ascii_case(name))
    }

    fn house_by_id(&self, id: i8) -> Option<&ScenarioHouse> {
        self.houses.iter().find(|house| house.id == id)
    }

    fn techno_type(&self, name: &str) -> Option<&str> {
        self.techno_types
            .iter()
            .find(|candidate| candidate.eq_ignore_ascii_case(name))
            .map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamTriggerCodecDiagnostic {
    UnknownTechnoType { team: String, name: String },
    WrongClassTokenCount { team: String, index: usize, actual: usize },
    WrongMissionTokenCount { team: String, index: usize, actual: usize },
    WrongTriggerTokenCount { trigger: String, actual: usize, expected: usize },
}

#[derive(Debug, Clone)]
pub struct ParsedTeamTriggerSections {
    pub team_types: Vec<TeamType>,
    pub triggers: Vec<Trigger>,
    pub diagnostics: Vec<TeamTriggerCodecDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedTeamTriggerSections {
    pub team_types_section: &'static str,
    pub triggers_section: &'static str,
    pub team_types: Vec<(String, String)>,
    pub triggers: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamTriggerCodecError {
    WrongVariant { map: GameVariant, codec: GameVariant },
    InvalidInteger { section: &'static str, key: String, token: String },
    InvalidByte { section: &'static str, key: String, token: String },
    InvalidSByte { section: &'static str, key: String, token: String },
    EmptyCatalog { name: &'static str },
    MissingTeamName { index: usize },
    MissingTriggerName { index: usize },
    MissingTeamHouse { team: String },
    MissingTechnoType { team: String },
    MissingTriggerHouse { trigger: String },
}

impl std::fmt::Display for TeamTriggerCodecError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for TeamTriggerCodecError {}

#[derive(Debug)]
enum RowError {
    MissingToken,
    Invalid(TeamTriggerCodecError),
}

fn next_token<'a>(
    tokens: &[&'a str],
    cursor: &mut usize,
) -> Result<&'a str, RowError> {
    let token = tokens.get(*cursor).copied().ok_or(RowError::MissingToken)?;
    *cursor += 1;
    Ok(token)
}

fn parse_i32(
    value: &str,
    section: &'static str,
    key: &str,
) -> Result<i32, RowError> {
    value.trim().parse().map_err(|_| RowError::Invalid(TeamTriggerCodecError::InvalidInteger {
        section,
        key: key.to_owned(),
        token: value.to_owned(),
    }))
}

fn parse_i64(
    value: &str,
    section: &'static str,
    key: &str,
) -> Result<i64, TeamTriggerCodecError> {
    value.trim().parse().map_err(|_| TeamTriggerCodecError::InvalidInteger {
        section,
        key: key.to_owned(),
        token: value.to_owned(),
    })
}

fn parse_u8(
    value: &str,
    section: &'static str,
    key: &str,
) -> Result<u8, RowError> {
    value.trim().parse().map_err(|_| RowError::Invalid(TeamTriggerCodecError::InvalidByte {
        section,
        key: key.to_owned(),
        token: value.to_owned(),
    }))
}

fn parse_i8(
    value: &str,
    section: &'static str,
    key: &str,
) -> Result<i8, RowError> {
    value.trim().parse().map_err(|_| RowError::Invalid(TeamTriggerCodecError::InvalidSByte {
        section,
        key: key.to_owned(),
        token: value.to_owned(),
    }))
}

fn parse_team_types(
    rows: &[(String, String)],
    catalog: &TeamTriggerCodecCatalog,
    diagnostics: &mut Vec<TeamTriggerCodecDiagnostic>,
) -> Result<Vec<TeamType>, TeamTriggerCodecError> {
    let mut output = Vec::with_capacity(rows.len());

    for (key, value) in rows {
        let tokens: Vec<&str> = value.split(',').collect();
        let mut cursor = 0;
        let parsed = (|| -> Result<TeamType, RowError> {
            let mut team = TeamType::new(key.clone(), "");
            team.house = match catalog.variant {
                GameVariant::TiberianDawn => {
                    let name = next_token(&tokens, &mut cursor)?;
                    catalog.house_by_name(name).map(|house| house.name.clone())
                }
                GameVariant::RedAlert => {
                    let raw = next_token(&tokens, &mut cursor)?;
                    let id = parse_i8(raw, "TeamTypes", key)?;
                    catalog.house_by_id(id).map(|house| house.name.clone())
                }
            };

            match catalog.variant {
                GameVariant::TiberianDawn => {
                    team.is_round_about = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)? != 0;
                    team.is_learning = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)? != 0;
                    team.is_suicide = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)? != 0;
                    team.is_autocreate = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)? != 0;
                    team.is_mercenary = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)? != 0;
                    team.recruit_priority = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.max_allowed = parse_u8(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.init_num = parse_u8(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.fear = parse_u8(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                }
                GameVariant::RedAlert => {
                    let flags = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.is_round_about = (flags & 0x01) != 0;
                    team.is_suicide = (flags & 0x02) != 0;
                    team.is_autocreate = (flags & 0x04) != 0;
                    team.is_prebuilt = (flags & 0x08) != 0;
                    team.is_reinforcable = (flags & 0x10) != 0;
                    team.recruit_priority = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.init_num = parse_u8(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.max_allowed = parse_u8(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
                    team.origin = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?
                        .wrapping_add(1);
                    team.trigger = Some(next_token(&tokens, &mut cursor)?.to_owned());
                }
            }

            let class_count = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
            let class_limit = i32::try_from(catalog.max_team_classes).unwrap_or(i32::MAX);
            for index in 0..class_count.min(class_limit).max(0) as usize {
                let pair = next_token(&tokens, &mut cursor)?;
                let parts: Vec<&str> = pair.split(':').collect();
                if parts.len() != 2 {
                    diagnostics.push(TeamTriggerCodecDiagnostic::WrongClassTokenCount {
                        team: key.clone(),
                        index,
                        actual: parts.len(),
                    });
                    continue;
                }
                let count = parse_u8(parts[1], "TeamTypes", key)?;
                if let Some(techno_type) = catalog.techno_type(parts[0]) {
                    team.classes.push(TeamTypeClass {
                        techno_type: Some(techno_type.to_owned()),
                        count,
                    });
                } else {
                    diagnostics.push(TeamTriggerCodecDiagnostic::UnknownTechnoType {
                        team: key.clone(),
                        name: parts[0].to_owned(),
                    });
                }
            }

            let mission_count = parse_i32(next_token(&tokens, &mut cursor)?, "TeamTypes", key)?;
            let mission_limit = i32::try_from(catalog.max_team_missions).unwrap_or(i32::MAX);
            for index in 0..mission_count.min(mission_limit).max(0) as usize {
                let pair = next_token(&tokens, &mut cursor)?;
                let parts: Vec<&str> = pair.split(':').collect();
                if parts.len() != 2 {
                    diagnostics.push(TeamTriggerCodecDiagnostic::WrongMissionTokenCount {
                        team: key.clone(),
                        index,
                        actual: parts.len(),
                    });
                    continue;
                }
                let argument = parse_i32(parts[1], "TeamTypes", key)?;
                let mission = match catalog.variant {
                    GameVariant::TiberianDawn => parts[0].to_owned(),
                    GameVariant::RedAlert => index_to_type(
                        &catalog.team_mission_types,
                        parts[0],
                        "team mission",
                    )
                    .map_err(RowError::Invalid)?,
                };
                team.missions.push(TeamTypeMission {
                    mission: Some(mission),
                    argument,
                });
            }

            if catalog.variant == GameVariant::TiberianDawn {
                if let Some(raw) = tokens.get(cursor) {
                    team.is_reinforcable = parse_i32(raw, "TeamTypes", key)? != 0;
                    cursor += 1;
                }
                if let Some(raw) = tokens.get(cursor) {
                    team.is_prebuilt = parse_i32(raw, "TeamTypes", key)? != 0;
                }
            }

            Ok(team)
        })();

        match parsed {
            Ok(team) => output.push(team),
            // The source catches ArgumentOutOfRangeException around each
            // TeamTypes row and silently skips an incomplete row.
            Err(RowError::MissingToken) => {}
            Err(RowError::Invalid(error)) => return Err(error),
        }
    }

    Ok(output)
}

fn parse_triggers(
    rows: &[(String, String)],
    catalog: &TeamTriggerCodecCatalog,
    diagnostics: &mut Vec<TeamTriggerCodecDiagnostic>,
) -> Result<Vec<Trigger>, TeamTriggerCodecError> {
    let mut output = Vec::with_capacity(rows.len());

    for (key, value) in rows {
        let tokens: Vec<&str> = value.split(',').collect();
        match catalog.variant {
            GameVariant::TiberianDawn => {
                if tokens.len() < 5 {
                    diagnostics.push(TeamTriggerCodecDiagnostic::WrongTriggerTokenCount {
                        trigger: key.clone(),
                        actual: tokens.len(),
                        expected: 5,
                    });
                    continue;
                }
                let mut trigger = Trigger::new(key.clone(), "");
                trigger.event1_mut().event_type = Some(tokens[0].to_owned());
                trigger.event1_mut().data = parse_i64(tokens[2], "Triggers", key)?;
                trigger.action1_mut().action_type = Some(tokens[1].to_owned());
                trigger.house = Some(
                    catalog
                        .house_by_name(tokens[3])
                        .map(|house| house.name.clone())
                        .unwrap_or_else(|| TRIGGER_NONE.to_owned()),
                );
                trigger.action1_mut().team = Some(tokens[4].to_owned());
                trigger.persistant_type = if let Some(raw) = tokens.get(5) {
                    TriggerPersistantType::from_source_value(raw.trim().parse().map_err(|_| {
                        TeamTriggerCodecError::InvalidInteger {
                            section: "Triggers",
                            key: key.clone(),
                            token: (*raw).to_owned(),
                        }
                    })?)
                } else {
                    TriggerPersistantType::Volatile
                };
                // The source ignores tokens after the optional persistence value.
                output.push(trigger);
            }
            GameVariant::RedAlert => {
                if tokens.len() != 18 {
                    diagnostics.push(TeamTriggerCodecDiagnostic::WrongTriggerTokenCount {
                        trigger: key.clone(),
                        actual: tokens.len(),
                        expected: 18,
                    });
                    continue;
                }

                let mut trigger = Trigger::new(key.clone(), "");
                let parse_enum = |index: usize| -> Result<i32, TeamTriggerCodecError> {
                    tokens[index].trim().parse().map_err(|_| TeamTriggerCodecError::InvalidInteger {
                        section: "Trigs",
                        key: key.clone(),
                        token: tokens[index].to_owned(),
                    })
                };
                trigger.persistant_type = TriggerPersistantType::from_source_value(parse_enum(0)?);
                let house_id: i8 = tokens[1].trim().parse().map_err(|_| TeamTriggerCodecError::InvalidSByte {
                    section: "Trigs",
                    key: key.clone(),
                    token: tokens[1].to_owned(),
                })?;
                trigger.house = Some(
                    catalog
                        .house_by_id(house_id)
                        .map(|house| house.name.clone())
                        .unwrap_or_else(|| TRIGGER_NONE.to_owned()),
                );
                trigger.event_control = TriggerMultiStyleType::from_source_value(parse_enum(2)?);
                // tokens[3] is ActionControl. The original parser deliberately
                // ignores it; the writer derives ActionControl from Action2.
                trigger.event1_mut().event_type = Some(index_to_type(
                    &catalog.event_types,
                    tokens[4],
                    "event type",
                )?);
                trigger.event1_mut().team = Some(tokens[5].to_owned());
                trigger.event1_mut().data = parse_i64(tokens[6], "Trigs", key)?;
                trigger.event2_mut().event_type = Some(index_to_type(
                    &catalog.event_types,
                    tokens[7],
                    "event type",
                )?);
                trigger.event2_mut().team = Some(tokens[8].to_owned());
                trigger.event2_mut().data = parse_i64(tokens[9], "Trigs", key)?;
                trigger.action1_mut().action_type = Some(index_to_type(
                    &catalog.action_types,
                    tokens[10],
                    "action type",
                )?);
                trigger.action1_mut().team = Some(tokens[11].to_owned());
                trigger.action1_mut().trigger = Some(tokens[12].to_owned());
                trigger.action1_mut().data = parse_i64(tokens[13], "Trigs", key)?;
                trigger.action2_mut().action_type = Some(index_to_type(
                    &catalog.action_types,
                    tokens[14],
                    "action type",
                )?);
                trigger.action2_mut().team = Some(tokens[15].to_owned());
                trigger.action2_mut().trigger = Some(tokens[16].to_owned());
                trigger.action2_mut().data = parse_i64(tokens[17], "Trigs", key)?;

                normalize_event(trigger.event1_mut());
                normalize_event(trigger.event2_mut());
                normalize_action(trigger.action1_mut());
                normalize_action(trigger.action2_mut());
                output.push(trigger);
            }
        }
    }
    Ok(output)
}

/// Parse TeamTypes and the variant's trigger section together so RA index
/// references are resolved only after both ordered collections exist.
pub fn parse_team_trigger_sections(
    team_rows: &[(String, String)],
    trigger_rows: &[(String, String)],
    catalog: &TeamTriggerCodecCatalog,
) -> Result<ParsedTeamTriggerSections, TeamTriggerCodecError> {
    let mut diagnostics = Vec::new();
    let mut team_types = parse_team_types(team_rows, catalog, &mut diagnostics)?;
    let mut triggers = parse_triggers(trigger_rows, catalog, &mut diagnostics)?;

    if catalog.variant == GameVariant::RedAlert {
        let team_names: Vec<Option<String>> = team_types.iter().map(|team| team.name.clone()).collect();
        let trigger_names: Vec<Option<String>> = triggers.iter().map(|trigger| trigger.name.clone()).collect();

        for team in &mut team_types {
            team.trigger = Some(index_to_optional_name(
                &trigger_names,
                team.trigger.as_deref().unwrap_or(""),
                TEAM_TYPE_NONE,
            ));
        }
        for trigger in &mut triggers {
            trigger.event1_mut().team = Some(index_to_optional_name(
                &team_names,
                trigger.event1().team.as_deref().unwrap_or(""),
                TEAM_TYPE_NONE,
            ));
            trigger.event2_mut().team = Some(index_to_optional_name(
                &team_names,
                trigger.event2().team.as_deref().unwrap_or(""),
                TEAM_TYPE_NONE,
            ));
            trigger.action1_mut().team = Some(index_to_optional_name(
                &team_names,
                trigger.action1().team.as_deref().unwrap_or(""),
                TEAM_TYPE_NONE,
            ));
            trigger.action1_mut().trigger = Some(index_to_optional_name(
                &trigger_names,
                trigger.action1().trigger.as_deref().unwrap_or(""),
                TRIGGER_NONE,
            ));
            trigger.action2_mut().team = Some(index_to_optional_name(
                &team_names,
                trigger.action2().team.as_deref().unwrap_or(""),
                TEAM_TYPE_NONE,
            ));
            trigger.action2_mut().trigger = Some(index_to_optional_name(
                &trigger_names,
                trigger.action2().trigger.as_deref().unwrap_or(""),
                TRIGGER_NONE,
            ));
        }
    }

    Ok(ParsedTeamTriggerSections {
        team_types,
        triggers,
        diagnostics,
    })
}

fn index_to_type(
    values: &[String],
    raw_index: &str,
    catalog_name: &'static str,
) -> Result<String, TeamTriggerCodecError> {
    let first = values.first().ok_or(TeamTriggerCodecError::EmptyCatalog { name: catalog_name })?;
    Ok(raw_index
        .trim()
        .parse::<i32>()
        .ok()
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| values.get(index))
        .unwrap_or(first)
        .clone())
}

fn index_to_optional_name(
    values: &[Option<String>],
    raw_index: &str,
    default: &str,
) -> String {
    raw_index
        .trim()
        .parse::<i32>()
        .ok()
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| values.get(index))
        .and_then(Option::as_deref)
        .unwrap_or(default)
        .to_owned()
}

fn name_to_index(values: &[String], name: Option<&str>) -> i32 {
    values
        .iter()
        .position(|candidate| name.is_some_and(|name| candidate == name))
        .map(|index| index as i32)
        .unwrap_or(-1)
}

fn name_to_team_index(values: &[Option<String>], name: Option<&str>) -> i32 {
    values
        .iter()
        .position(|candidate| {
            candidate
                .as_deref()
                .zip(name)
                .is_some_and(|(candidate, name)| candidate.eq_ignore_ascii_case(name))
        })
        .map(|index| index as i32)
        .unwrap_or(-1)
}

fn name_to_trigger_index(values: &[Option<String>], name: Option<&str>) -> i32 {
    name_to_team_index(values, name)
}

fn normalize_event(event: &mut TriggerEvent) {
    let mask = matches!(
        event.event_type.as_deref(),
        Some(
            "Thieved by..."
                | "Entered by..."
                | "Crosses Horizontal Line..."
                | "Crosses Vertical Line..."
                | "Zone Entry by..."
                | "House Discovered..."
                | "Destroyed, Buildings, All..."
                | "Destroyed, Units, All..."
                | "Destroyed, All..."
                | "Low Power..."
                | "Building exists..."
                | "Build Building Type..."
                | "Build Unit Type..."
                | "Build Infantry Type..."
                | "Build Aircraft Type..."
        )
    );
    if mask {
        event.data &= 0xFF;
    }
}

fn normalize_action(action: &mut TriggerAction) {
    match action.action_type.as_deref() {
        Some(
            "Add 1-time special weapon..."
                | "Add repeating special weapon..."
                | "Fire Sale..."
                | "Winner is..."
                | "Loser is..."
                | "All to Hunt..."
                | "Production Begins"
                | "Autocreate Begins..."
                | "Auto Base Building..."
                | "Create Team..."
                | "Destroy All Teams"
                | "Reinforcement (team)..."
                | "Force Trigger..."
                | "Destroy Trigger..."
                | "Drop Zone Flare (waypoint)..."
                | "Reveal around waypoint..."
                | "Reveal zone of waypoint..."
                | "Play music theme..."
                | "Play Movie..."
                | "Play sound effect..."
                | "Play speech..."
                | "Preferred target..."
        ) => action.data &= 0xFF,
        Some("Text Trigger (ID num)...") => action.data = action.data.clamp(1, 209),
        _ => {}
    }
}

fn encode_team_types(
    teams: &[TeamType],
    triggers: &[Trigger],
    catalog: &TeamTriggerCodecCatalog,
) -> Result<Vec<(String, String)>, TeamTriggerCodecError> {
    let trigger_names: Vec<Option<String>> = triggers.iter().map(|trigger| trigger.name.clone()).collect();
    let mut rows = Vec::with_capacity(teams.len());

    for (index, team) in teams.iter().enumerate() {
        let name = team.name.as_deref().ok_or(TeamTriggerCodecError::MissingTeamName { index })?;
        let mut tokens = Vec::new();
        match catalog.variant {
            GameVariant::TiberianDawn => {
                let house = team.house.as_deref().and_then(|name| catalog.house_by_name(name))
                    .ok_or_else(|| TeamTriggerCodecError::MissingTeamHouse { team: name.to_owned() })?;
                let classes: Vec<String> = team.classes.iter().map(|class| {
                    class.techno_type.as_deref()
                        .map(|value| format!("{}:{}", value.to_lowercase(), class.count))
                        .ok_or_else(|| TeamTriggerCodecError::MissingTechnoType { team: name.to_owned() })
                }).collect::<Result<_, _>>()?;
                let missions: Vec<String> = team.missions.iter().map(|mission| {
                    format!("{}:{}", mission.mission.as_deref().unwrap_or(""), mission.argument)
                }).collect();

                tokens.extend([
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
                    classes.len().to_string(),
                    classes.join(","),
                    missions.len().to_string(),
                    missions.join(","),
                    bool_token(team.is_reinforcable),
                    bool_token(team.is_prebuilt),
                ]);
            }
            GameVariant::RedAlert => {
                let house = team.house.as_deref().and_then(|name| catalog.house_by_name(name))
                    .ok_or_else(|| TeamTriggerCodecError::MissingTeamHouse { team: name.to_owned() })?;
                let classes: Vec<String> = team.classes.iter().map(|class| {
                    class.techno_type.as_deref()
                        .map(|value| format!("{}:{}", value.to_uppercase(), class.count))
                        .ok_or_else(|| TeamTriggerCodecError::MissingTechnoType { team: name.to_owned() })
                }).collect::<Result<_, _>>()?;
                let missions: Vec<String> = team.missions.iter().map(|mission| {
                    let mission_index = name_to_index(
                        &catalog.team_mission_types,
                        mission.mission.as_deref(),
                    );
                    format!("{mission_index}:{}", mission.argument)
                }).collect();

                let mut flags = 0;
                if team.is_round_about { flags |= 0x01; }
                if team.is_suicide { flags |= 0x02; }
                if team.is_autocreate { flags |= 0x04; }
                if team.is_prebuilt { flags |= 0x08; }
                if team.is_reinforcable { flags |= 0x10; }

                tokens.extend([
                    house.id.to_string(),
                    flags.to_string(),
                    team.recruit_priority.to_string(),
                    team.init_num.to_string(),
                    team.max_allowed.to_string(),
                    team.origin.wrapping_sub(1).to_string(),
                    name_to_trigger_index(&trigger_names, team.trigger.as_deref()).to_string(),
                    classes.len().to_string(),
                    classes.join(","),
                    missions.len().to_string(),
                    missions.join(","),
                ]);
            }
        }
        tokens.retain(|token| !token.is_empty());
        rows.push((name.to_owned(), tokens.join(",")));
    }
    Ok(rows)
}

fn encode_triggers(
    triggers: &[Trigger],
    teams: &[TeamType],
    catalog: &TeamTriggerCodecCatalog,
) -> Result<Vec<(String, String)>, TeamTriggerCodecError> {
    let team_names: Vec<Option<String>> = teams.iter().map(|team| team.name.clone()).collect();
    let trigger_names: Vec<Option<String>> = triggers.iter().map(|trigger| trigger.name.clone()).collect();
    let mut rows = Vec::with_capacity(triggers.len());

    for trigger in triggers {
        let Some(name) = trigger.name.as_deref().filter(|name| !name.is_empty()) else {
            continue;
        };
        let mut tokens = Vec::new();
        match catalog.variant {
            GameVariant::TiberianDawn => {
                tokens.extend([
                    trigger.event1().event_type.clone().unwrap_or_default(),
                    trigger.action1().action_type.clone().unwrap_or_default(),
                    trigger.event1().data.to_string(),
                    trigger.house.clone().unwrap_or_default(),
                    trigger.action1().team.clone().unwrap_or_default(),
                    trigger.persistant_type.source_value().to_string(),
                ]);
            }
            GameVariant::RedAlert => {
                let house_id = trigger.house.as_deref()
                    .and_then(|name| catalog.house_by_name(name))
                    .map(|house| house.id.to_string())
                    .unwrap_or_else(|| "-1".to_owned());
                let action2_index = name_to_index(
                    &catalog.action_types,
                    trigger.action2().action_type.as_deref(),
                );
                let action_control = if action2_index > 0 {
                    TriggerMultiStyleType::And
                } else {
                    TriggerMultiStyleType::Only
                };
                tokens.extend([
                    trigger.persistant_type.source_value().to_string(),
                    house_id,
                    trigger.event_control.source_value().to_string(),
                    action_control.source_value().to_string(),
                    name_to_index(&catalog.event_types, trigger.event1().event_type.as_deref()).to_string(),
                    name_to_team_index(&team_names, trigger.event1().team.as_deref()).to_string(),
                    trigger.event1().data.to_string(),
                    name_to_index(&catalog.event_types, trigger.event2().event_type.as_deref()).to_string(),
                    name_to_team_index(&team_names, trigger.event2().team.as_deref()).to_string(),
                    trigger.event2().data.to_string(),
                    name_to_index(&catalog.action_types, trigger.action1().action_type.as_deref()).to_string(),
                    name_to_team_index(&team_names, trigger.action1().team.as_deref()).to_string(),
                    name_to_trigger_index(&trigger_names, trigger.action1().trigger.as_deref()).to_string(),
                    trigger.action1().data.to_string(),
                    action2_index.to_string(),
                    name_to_team_index(&team_names, trigger.action2().team.as_deref()).to_string(),
                    name_to_trigger_index(&trigger_names, trigger.action2().trigger.as_deref()).to_string(),
                    trigger.action2().data.to_string(),
                ]);
            }
        }
        rows.push((name.to_owned(), tokens.join(",")));
    }
    Ok(rows)
}

fn bool_token(value: bool) -> String {
    if value { "1".to_owned() } else { "0".to_owned() }
}

pub fn encode_team_trigger_sections(
    teams: &[TeamType],
    triggers: &[Trigger],
    catalog: &TeamTriggerCodecCatalog,
) -> Result<EncodedTeamTriggerSections, TeamTriggerCodecError> {
    Ok(EncodedTeamTriggerSections {
        team_types_section: "TeamTypes",
        triggers_section: match catalog.variant {
            GameVariant::TiberianDawn => "Triggers",
            GameVariant::RedAlert => "Trigs",
        },
        team_types: encode_team_types(teams, triggers, catalog)?,
        triggers: encode_triggers(triggers, teams, catalog)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(variant: GameVariant) -> TeamTriggerCodecCatalog {
        TeamTriggerCodecCatalog::new(
            variant,
            vec![
                ScenarioHouse { id: 0, name: "GoodGuy".into() },
                ScenarioHouse { id: 1, name: "BadGuy".into() },
                ScenarioHouse { id: 2, name: "Neutral".into() },
            ],
            vec!["E1".into(), "2TNK".into()],
        )
    }

    #[test]
    fn tiberian_dawn_team_and_six_field_trigger_round_trip() {
        let catalog = catalog(GameVariant::TiberianDawn);
        let mut team = TeamType::new("ALPHA", "GoodGuy");
        team.is_round_about = true;
        team.is_learning = true;
        team.is_mercenary = true;
        team.recruit_priority = 7;
        team.max_allowed = 3;
        team.init_num = 2;
        team.fear = 5;
        team.classes.push(TeamTypeClass { techno_type: Some("E1".into()), count: 4 });
        team.missions.push(TeamTypeMission { mission: Some("Attack Base".into()), argument: 9 });
        team.is_reinforcable = true;
        team.is_prebuilt = true;
        let mut trigger = Trigger::new("TRIG_A", "GoodGuy");
        trigger.event1_mut().event_type = Some("Time".into());
        trigger.event1_mut().data = 120;
        trigger.action1_mut().action_type = Some("Reinforce.".into());
        trigger.action1_mut().team = Some("ALPHA".into());
        trigger.persistant_type = TriggerPersistantType::Persistant;

        let encoded = encode_team_trigger_sections(&[team], &[trigger], &catalog).unwrap();
        assert_eq!(encoded.triggers_section, "Triggers");
        assert_eq!(encoded.team_types[0].1, "GoodGuy,1,1,0,0,1,7,3,2,5,1,e1:4,1,Attack Base:9,1,1");
        assert_eq!(encoded.triggers[0].1, "Time,Reinforce.,120,GoodGuy,ALPHA,2");

        let rows = parse_team_trigger_sections(&encoded.team_types, &encoded.triggers, &catalog).unwrap();
        assert_eq!(rows.team_types[0].classes[0].count, 4);
        assert_eq!(rows.team_types[0].missions[0].argument, 9);
        assert_eq!(rows.team_types[0].is_learning, true);
        assert_eq!(rows.triggers[0].event1().data, 120);
        assert_eq!(rows.triggers[0].persistant_type, TriggerPersistantType::Persistant);
    }

    #[test]
    fn red_alert_uses_flags_indices_eighteen_tokens_and_legacy_union_fixes() {
        let catalog = catalog(GameVariant::RedAlert);
        let team = TeamType::new("TEAM_A", "GoodGuy");
        let mut trigger = Trigger::new("TRIG_A", "GoodGuy");
        trigger.event1_mut().event_type = Some("Thieved by...".into());
        trigger.event1_mut().team = Some("TEAM_A".into());
        trigger.event1_mut().data = 258;
        trigger.event2_mut().event_type = Some("Entered by...".into());
        trigger.event2_mut().team = Some("TEAM_A".into());
        trigger.event2_mut().data = 1;
        trigger.action1_mut().action_type = Some("Winner is...".into());
        trigger.action1_mut().team = Some("TEAM_A".into());
        trigger.action1_mut().trigger = Some("TRIG_A".into());
        trigger.action1_mut().data = 259;
        trigger.action2_mut().action_type = Some("Text Trigger (ID num)...".into());
        trigger.action2_mut().team = Some("TEAM_A".into());
        trigger.action2_mut().trigger = Some("TRIG_A".into());
        trigger.action2_mut().data = 999;

        let encoded = encode_team_trigger_sections(&[team], &[trigger], &catalog).unwrap();
        assert_eq!(encoded.triggers_section, "Trigs");
        assert_eq!(encoded.triggers[0].1.split(',').count(), 18);
        let parsed = parse_team_trigger_sections(&encoded.team_types, &encoded.triggers, &catalog).unwrap();

        assert_eq!(parsed.team_types[0].trigger.as_deref(), Some("None"));
        assert_eq!(parsed.triggers[0].event1().data, 2);
        assert_eq!(parsed.triggers[0].action1().data, 3);
        assert_eq!(parsed.triggers[0].action2().data, 209);
        assert_eq!(parsed.triggers[0].event1().team.as_deref(), Some("TEAM_A"));
        assert_eq!(parsed.triggers[0].action1().trigger.as_deref(), Some("TRIG_A"));
        assert_eq!(parsed.triggers[0].event_control, TriggerMultiStyleType::Only);
    }

    #[test]
    fn td_triggers_accept_extra_tokens_but_ra_requires_exactly_eighteen() {
        let td = catalog(GameVariant::TiberianDawn);
        let td_rows = vec![("T".into(), "Time,Win,10,GoodGuy,Alpha,1,ignored".into())];
        let parsed = parse_team_trigger_sections(&[], &td_rows, &td).unwrap();
        assert_eq!(parsed.triggers.len(), 1);

        let ra = catalog(GameVariant::RedAlert);
        let ra_rows = vec![("T".into(), "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,extra".into())];
        let parsed = parse_team_trigger_sections(&[], &ra_rows, &ra).unwrap();
        assert!(matches!(parsed.diagnostics.as_slice(), [TeamTriggerCodecDiagnostic::WrongTriggerTokenCount { expected: 18, actual: 19, .. }]));
    }

    #[test]
    fn map_document_load_encode_boundary_is_variant_checked_and_atomic() {
        use rts_core::MapDimensions;

        let dimensions = MapDimensions::new(4, 4).expect("dimensions");
        let td_catalog = catalog(GameVariant::TiberianDawn);
        let mut document = crate::MapDocument::new(GameVariant::TiberianDawn, dimensions)
            .expect("TD map");

        let team_rows = vec![(
            "TEAM_A".to_owned(),
            "GoodGuy,1,0,0,0,0,3,2,1,0,0,0,0,0".to_owned(),
        )];
        let trigger_rows = vec![(
            "TRIG_A".to_owned(),
            "Time,Win,12,GoodGuy,TEAM_A,0".to_owned(),
        )];
        let diagnostics = document
            .load_team_trigger_sections(&team_rows, &trigger_rows, &td_catalog)
            .expect("valid TD rows");
        assert!(diagnostics.is_empty());
        assert_eq!(document.team_types().len(), 1);
        assert_eq!(document.triggers().len(), 1);

        let encoded = document
            .encode_team_trigger_sections(&td_catalog)
            .expect("TD row encoding");
        assert_eq!(encoded.team_types, team_rows);
        assert_eq!(encoded.triggers, trigger_rows);

        let before_team_count = document.team_types().len();
        let before_trigger_count = document.triggers().len();
        let invalid = vec![("BROKEN".to_owned(), "House,not-a-number".to_owned())];
        assert!(document
            .load_team_trigger_sections(&invalid, &[], &td_catalog)
            .is_err());
        assert_eq!(document.team_types().len(), before_team_count);
        assert_eq!(document.triggers().len(), before_trigger_count);

        let ra_catalog = catalog(GameVariant::RedAlert);
        assert!(matches!(
            document.encode_team_trigger_sections(&ra_catalog),
            Err(TeamTriggerCodecError::WrongVariant {
                map: GameVariant::TiberianDawn,
                codec: GameVariant::RedAlert
            })
        ));
    }

    #[test]
    fn unknown_enum_values_round_trip_without_loss() {
        let catalog = catalog(GameVariant::TiberianDawn);
        let rows = vec![("T".into(), "Time,Win,10,GoodGuy,Alpha,12345".into())];
        let parsed = parse_team_trigger_sections(&[], &rows, &catalog).unwrap();
        assert_eq!(parsed.triggers[0].persistant_type, TriggerPersistantType::Unknown(12345));
        let encoded = encode_team_trigger_sections(&[], &parsed.triggers, &catalog).unwrap();
        assert_eq!(encoded.triggers[0].1.split(',').last(), Some("12345"));
    }
}
