//! Typed House INI section conversion from the pinned map-editor implementation.
//! This covers shared TD/RA House fields and the five RA-only fields.
use crate::{convert_allies_from, convert_allies_to, EditorHouse, InvalidAllyId};
use crate::ini_document::IniSection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HouseIniCodecError {
    InvalidAllyId(InvalidAllyId),
    MissingMapContext,
    InvalidInteger { key: &'static str, value: String },
    InvalidBoolean { key: &'static str, value: String },
}
impl From<InvalidAllyId> for HouseIniCodecError {
    fn from(value: InvalidAllyId) -> Self { Self::InvalidAllyId(value) }
}
fn parse_integer(section: &IniSection, key: &'static str) -> Result<Option<i32>, HouseIniCodecError> {
    let Some(value) = section.keys.get(key) else { return Ok(None) };
    value.trim().parse::<i32>().map(Some).map_err(|_| HouseIniCodecError::InvalidInteger { key, value: value.to_owned() })
}
fn parse_boolean(section: &IniSection, key: &'static str) -> Result<Option<bool>, HouseIniCodecError> {
    let Some(value) = section.keys.get(key) else { return Ok(None) };
    // BooleanConverter/Boolean.Parse accepts surrounding whitespace for
    // true/false. The upstream FormatException fallback lowercases but does
    // not trim yes/no, so keep those tokens exact apart from case.
    let trimmed = value.trim();
    let parsed = if trimmed.eq_ignore_ascii_case("true") {
        true
    } else if trimmed.eq_ignore_ascii_case("false") {
        false
    } else if value.eq_ignore_ascii_case("yes") {
        true
    } else if value.eq_ignore_ascii_case("no") {
        false
    } else {
        return Err(HouseIniCodecError::InvalidBoolean { key, value: value.to_owned() });
    };
    Ok(Some(parsed))
}

/// Applies present fields in deterministic source-property order. Missing keys
/// preserve defaults; Enabled is not read. Mutations before an error remain.
pub fn parse_house_section(house: &mut EditorHouse, map_houses: &[EditorHouse], section: &IniSection)
    -> Result<(), HouseIniCodecError> {
    if let Some(value) = section.keys.get("Allies") {
        house.allies = convert_allies_from(Some(map_houses), Some(value))?
            .ok_or(HouseIniCodecError::MissingMapContext)?;
    }
    if let Some(value) = parse_integer(section, "MaxBuilding")? { house.max_building = value; }
    if let Some(value) = parse_integer(section, "MaxUnit")? { house.max_unit = value; }
    if let Some(value) = section.keys.get("Edge") { house.edge = value.to_owned(); }
    if let Some(value) = parse_integer(section, "Credits")? { house.credits = value; }
    if let Some(settings) = house.red_alert.as_mut() {
        if let Some(value) = parse_integer(section, "MaxInfantry")? { settings.max_infantry = value; }
        if let Some(value) = parse_integer(section, "MaxVessel")? { settings.max_vessel = value; }
        if let Some(value) = parse_integer(section, "TechLevel")? { settings.tech_level = value; }
        if let Some(value) = parse_integer(section, "IQ")? { settings.iq = value; }
        if let Some(value) = parse_boolean(section, "PlayerControl")? { settings.player_control = value; }
    }
    Ok(())
}

/// Writes serializable fields into an existing section. Enabled is omitted;
/// unrelated existing keys are retained.
pub fn write_house_section(house: &EditorHouse, map_houses: &[EditorHouse], section: &mut IniSection)
    -> Result<(), HouseIniCodecError> {
    let allies = convert_allies_to(Some(map_houses), Some(&house.allies))
        .ok_or(HouseIniCodecError::MissingMapContext)?;
    section.keys.insert("Allies", allies);
    section.keys.insert("MaxBuilding", house.max_building.to_string());
    section.keys.insert("MaxUnit", house.max_unit.to_string());
    section.keys.insert("Edge", house.edge.clone());
    section.keys.insert("Credits", house.credits.to_string());
    if let Some(settings) = house.red_alert {
        section.keys.insert("MaxInfantry", settings.max_infantry.to_string());
        section.keys.insert("MaxVessel", settings.max_vessel.to_string());
        section.keys.insert("TechLevel", settings.tech_level.to_string());
        section.keys.insert("IQ", settings.iq.to_string());
        section.keys.insert("PlayerControl", if settings.player_control { "True" } else { "False" });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::house_types;
    use rts_core::GameVariant;
    fn map_houses(variant: GameVariant) -> Vec<EditorHouse> {
        house_types(variant).iter().map(|kind| EditorHouse::new(kind, variant)).collect()
    }
    #[test]
    fn parses_shared_and_ra_fields_and_does_not_parse_enabled() {
        let houses = map_houses(GameVariant::RedAlert);
        let mut house = houses[2].clone();
        let mut section = IniSection::new("USSR");
        for (key, value) in [
            ("Allies", "Spain,USSR,Unknown"), ("MaxBuilding", "175"), ("MaxUnit", "160"),
            ("Edge", "South"), ("Credits", "900"), ("MaxInfantry", "155"),
            ("MaxVessel", "145"), ("TechLevel", "7"), ("IQ", "4"),
            ("PlayerControl", "yes"), ("Enabled", "false"),
        ] { section.keys.insert(key, value); }
        parse_house_section(&mut house, &houses, &section).unwrap();
        assert_eq!(house.allies.iter().collect::<Vec<_>>(), vec![0, 2]);
        assert_eq!((house.max_building, house.max_unit, house.edge.as_str(), house.credits), (175, 160, "South", 900));
        let ra = house.red_alert.unwrap();
        assert_eq!((ra.max_infantry, ra.max_vessel, ra.tech_level, ra.iq, ra.player_control), (155, 145, 7, 4, true));
        assert!(house.enabled);
    }
    #[test]
    fn writes_fields_and_preserves_unknown_keys_but_omits_enabled() {
        let houses = map_houses(GameVariant::RedAlert);
        let mut section = IniSection::new("USSR");
        section.keys.insert("FutureField", "keep");
        write_house_section(&houses[2], &houses, &mut section).unwrap();
        assert_eq!(section.keys.get("Allies"), Some("USSR"));
        assert_eq!(section.keys.get("MaxBuilding"), Some("150"));
        assert_eq!(section.keys.get("PlayerControl"), Some("False"));
        assert_eq!(section.keys.get("Enabled"), None);
        assert_eq!(section.keys.get("FutureField"), Some("keep"));
    }
    #[test]
    fn boolean_whitespace_matches_boolean_converter_and_yes_no_fallback() {
        let houses = map_houses(GameVariant::RedAlert);
        let mut house = houses[0].clone();
        let mut section = IniSection::new("Spain");
        section.keys.insert("PlayerControl", "  TRUE  ");
        parse_house_section(&mut house, &houses, &section).unwrap();
        assert!(house.red_alert.unwrap().player_control);

        let mut house = houses[0].clone();
        section.keys.insert("PlayerControl", " yes ");
        assert!(matches!(
            parse_house_section(&mut house, &houses, &section),
            Err(HouseIniCodecError::InvalidBoolean { key: "PlayerControl", .. })
        ));
    }
    #[test]
    fn td_ignores_ra_only_fields_and_bad_integers_fail() {
        let houses = map_houses(GameVariant::TiberianDawn);
        let mut house = houses[0].clone();
        let mut section = IniSection::new("GoodGuy");
        section.keys.insert("MaxBuilding", "151");
        section.keys.insert("PlayerControl", "yes");
        parse_house_section(&mut house, &houses, &section).unwrap();
        assert_eq!(house.max_building, 151);
        assert!(house.red_alert.is_none());
        section.keys.insert("MaxUnit", "not-an-integer");
        assert!(matches!(parse_house_section(&mut house, &houses, &section),
            Err(HouseIniCodecError::InvalidInteger { key: "MaxUnit", .. })));
    }
}
