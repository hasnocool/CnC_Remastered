//! Map-editor HouseType catalogs and editable House records.
//! Kept separate from the TD runtime HouseTypeClass in rts-core.
use crate::{AlliesMask, InvalidAllyId};
use rts_core::GameVariant;

/// Immutable editor-side identity and team-color metadata for one house.
#[derive(Debug, Clone, Copy)]
pub struct EditorHouseType {
    id: i8,
    name: &'static str,
    unit_team_color: Option<&'static str>,
    building_team_color: Option<&'static str>,
    override_team_colors: &'static [(&'static str, &'static str)],
}
impl EditorHouseType {
    pub const fn new(id: i8, name: &'static str, unit_team_color: Option<&'static str>,
        building_team_color: Option<&'static str>,
        override_team_colors: &'static [(&'static str, &'static str)]) -> Self {
        Self { id, name, unit_team_color, building_team_color, override_team_colors }
    }
    pub const fn id(self) -> i8 { self.id }
    pub const fn name(self) -> &'static str { self.name }
    pub const fn unit_team_color(self) -> Option<&'static str> { self.unit_team_color }
    pub const fn building_team_color(self) -> Option<&'static str> { self.building_team_color }
    pub const fn override_team_colors(self) -> &'static [(&'static str, &'static str)] { self.override_team_colors }
    /// The C# class overload uses reference identity for HouseType arguments.
    pub fn same_instance(&self, other: &Self) -> bool { std::ptr::eq(self, other) }
    /// The C# sbyte overload compares only IDs.
    pub const fn equals_id(self, id: i8) -> bool { self.id == id }
    /// All names in the pinned catalogs are ASCII, so this matches their
    /// StringComparison.OrdinalIgnoreCase behavior for these catalog values.
    pub fn equals_name(self, name: &str) -> bool { self.name.eq_ignore_ascii_case(name) }
    pub fn override_team_color(self, object_type: &str) -> Option<&'static str> {
        self.override_team_colors.iter().find(|(name, _)| *name == object_type).map(|(_, color)| *color)
    }
}

pub const TD_HOUSE_TYPES: [EditorHouseType; 10] = [
    EditorHouseType::new(0, "GoodGuy", Some("GOOD"), Some("GOOD"), &[]),
    EditorHouseType::new(1, "BadGuy", Some("BAD_UNIT"), Some("BAD_STRUCTURE"), &[("harv", "BAD_STRUCTURE"), ("mcv", "BAD_STRUCTURE")]),
    EditorHouseType::new(2, "Neutral", None, None, &[]),
    EditorHouseType::new(3, "Special", None, None, &[]),
    EditorHouseType::new(4, "Multi1", Some("MULTI1"), Some("MULTI1"), &[]),
    EditorHouseType::new(5, "Multi2", Some("MULTI2"), Some("MULTI2"), &[]),
    EditorHouseType::new(6, "Multi3", Some("MULTI3"), Some("MULTI3"), &[]),
    EditorHouseType::new(7, "Multi4", Some("MULTI4"), Some("MULTI4"), &[]),
    EditorHouseType::new(8, "Multi5", Some("MULTI5"), Some("MULTI5"), &[]),
    EditorHouseType::new(9, "Multi6", Some("MULTI6"), Some("MULTI6"), &[]),
];
pub const RA_HOUSE_TYPES: [EditorHouseType; 20] = [
    EditorHouseType::new(0, "Spain", Some("SPAIN"), Some("SPAIN"), &[]),
    EditorHouseType::new(1, "Greece", Some("GREECE"), Some("GREECE"), &[]),
    EditorHouseType::new(2, "USSR", Some("USSR"), Some("USSR"), &[]),
    EditorHouseType::new(3, "England", Some("ENGLAND"), Some("ENGLAND"), &[]),
    EditorHouseType::new(4, "Ukraine", Some("UKRAINE"), Some("UKRAINE"), &[]),
    EditorHouseType::new(5, "Germany", Some("GERMANY"), Some("GERMANY"), &[]),
    EditorHouseType::new(6, "France", Some("FRANCE"), Some("FRANCE"), &[]),
    EditorHouseType::new(7, "Turkey", Some("TURKEY"), Some("TURKEY"), &[]),
    EditorHouseType::new(8, "GoodGuy", Some("GOOD"), Some("GOOD"), &[]),
    EditorHouseType::new(9, "BadGuy", Some("BAD"), Some("BAD"), &[]),
    EditorHouseType::new(10, "Neutral", None, None, &[]),
    EditorHouseType::new(11, "Special", None, None, &[]),
    EditorHouseType::new(12, "Multi1", Some("MULTI1"), Some("MULTI1"), &[]),
    EditorHouseType::new(13, "Multi2", Some("MULTI2"), Some("MULTI2"), &[]),
    EditorHouseType::new(14, "Multi3", Some("MULTI3"), Some("MULTI3"), &[]),
    EditorHouseType::new(15, "Multi4", Some("MULTI4"), Some("MULTI4"), &[]),
    EditorHouseType::new(16, "Multi5", Some("MULTI5"), Some("MULTI5"), &[]),
    EditorHouseType::new(17, "Multi6", Some("MULTI6"), Some("MULTI6"), &[]),
    EditorHouseType::new(18, "Multi7", Some("MULTI7"), Some("MULTI7"), &[]),
    EditorHouseType::new(19, "Multi8", Some("MULTI8"), Some("MULTI8"), &[]),
];

pub fn house_types(variant: GameVariant) -> &'static [EditorHouseType] {
    match variant { GameVariant::TiberianDawn => &TD_HOUSE_TYPES, GameVariant::RedAlert => &RA_HOUSE_TYPES }
}
pub fn get_base_player(variant: GameVariant, player: &str) -> &'static str {
    match variant {
        GameVariant::TiberianDawn => if TD_HOUSE_TYPES[1].equals_name(player) { "GoodGuy" } else { "BadGuy" },
        GameVariant::RedAlert => if RA_HOUSE_TYPES[2].equals_name(player) || RA_HOUSE_TYPES[4].equals_name(player) || RA_HOUSE_TYPES[9].equals_name(player) { "GoodGuy" } else { "BadGuy" },
    }
}

/// RA-only editable fields and their source DefaultValue attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedAlertHouseSettings {
    pub max_infantry: i32, pub max_vessel: i32, pub tech_level: i32, pub iq: i32, pub player_control: bool,
}
impl Default for RedAlertHouseSettings {
    fn default() -> Self { Self { max_infantry: 150, max_vessel: 150, tech_level: 99, iq: 5, player_control: false } }
}

/// Common editor House record. enabled is excluded from INI by NonSerializedINIKey.
#[derive(Debug, Clone)]
pub struct EditorHouse {
    pub house_type: &'static EditorHouseType,
    pub enabled: bool,
    pub allies: AlliesMask,
    pub max_building: i32,
    pub max_unit: i32,
    pub edge: String,
    pub credits: i32,
    pub red_alert: Option<RedAlertHouseSettings>,
}
impl EditorHouse {
    pub fn new(house_type: &'static EditorHouseType, variant: GameVariant) -> Self {
        let allies = AlliesMask::new(1_i32 << u32::try_from(house_type.id).expect("catalog IDs are non-negative"));
        Self { house_type, enabled: true, allies, max_building: 150, max_unit: 150, edge: "North".into(),
            credits: 0, red_alert: (variant == GameVariant::RedAlert).then(RedAlertHouseSettings::default) }
    }
}

/// Parses comma-separated names against the active map House array. Unknown
/// names are ignored and the first matching House wins. None represents the
/// source converter's null result for unsupported context/input.
pub fn convert_allies_from(houses: Option<&[EditorHouse]>, value: Option<&str>)
    -> Result<Option<AlliesMask>, InvalidAllyId> {
    let (Some(houses), Some(value)) = (houses, value) else { return Ok(None) };
    let mut mask = AlliesMask::new(0);
    for name in value.split(',') {
        if let Some(house) = houses.iter().find(|house| house.house_type.equals_name(name)) {
            mask.set(i32::from(house.house_type.id))?;
        }
    }
    Ok(Some(mask))
}

/// Emits set IDs in ascending bit order, resolves against active map Houses,
/// and omits IDs that do not resolve.
pub fn convert_allies_to(houses: Option<&[EditorHouse]>, value: Option<&AlliesMask>) -> Option<String> {
    let (Some(houses), Some(value)) = (houses, value) else { return None };
    let names: Vec<&str> = value.iter().filter_map(|id| {
        houses.iter().find(|house| house.house_type.equals_id(id as i8)).map(|house| house.house_type.name)
    }).collect();
    Some(names.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn houses(variant: GameVariant) -> Vec<EditorHouse> {
        house_types(variant).iter().map(|ty| EditorHouse::new(ty, variant)).collect()
    }
    #[test]
    fn catalogs_have_source_order_ids_and_variant_counts() {
        assert_eq!(TD_HOUSE_TYPES.len(), 10); assert_eq!(RA_HOUSE_TYPES.len(), 20);
        for (i, ty) in TD_HOUSE_TYPES.iter().enumerate() { assert_eq!(ty.id(), i as i8); }
        for (i, ty) in RA_HOUSE_TYPES.iter().enumerate() { assert_eq!(ty.id(), i as i8); }
        assert_eq!(TD_HOUSE_TYPES[3].name(), "Special"); assert_eq!(RA_HOUSE_TYPES[2].name(), "USSR");
    }
    #[test]
    fn td_badguy_colors_and_object_overrides_match_source() {
        let bad = TD_HOUSE_TYPES[1];
        assert_eq!(bad.unit_team_color(), Some("BAD_UNIT")); assert_eq!(bad.building_team_color(), Some("BAD_STRUCTURE"));
        assert_eq!(bad.override_team_color("harv"), Some("BAD_STRUCTURE"));
        assert_eq!(bad.override_team_color("MCV"), None);
        assert_eq!(bad.override_team_color("mcv"), Some("BAD_STRUCTURE"));
        assert_eq!(bad.override_team_color("2TNK"), None);
        assert!(RA_HOUSE_TYPES.iter().all(|ty| ty.override_team_colors().is_empty()));
    }
    #[test]
    fn base_player_rules_remain_variant_specific() {
        assert_eq!(get_base_player(GameVariant::TiberianDawn, "badguy"), "GoodGuy");
        assert_eq!(get_base_player(GameVariant::TiberianDawn, "GoodGuy"), "BadGuy");
        assert_eq!(get_base_player(GameVariant::RedAlert, "USSR"), "GoodGuy");
        assert_eq!(get_base_player(GameVariant::RedAlert, "Ukraine"), "GoodGuy");
        assert_eq!(get_base_player(GameVariant::RedAlert, "BadGuy"), "GoodGuy");
        assert_eq!(get_base_player(GameVariant::RedAlert, "GoodGuy"), "BadGuy");
    }
    #[test]
    fn house_defaults_and_self_alliance_match_source() {
        let td = EditorHouse::new(&TD_HOUSE_TYPES[1], GameVariant::TiberianDawn);
        assert!(td.enabled); assert_eq!(td.allies.value(), 1 << 1);
        assert_eq!((td.max_building, td.max_unit, td.edge.as_str(), td.credits), (150, 150, "North", 0));
        assert!(td.red_alert.is_none());
        let ra = EditorHouse::new(&RA_HOUSE_TYPES[2], GameVariant::RedAlert);
        assert_eq!(ra.allies.value(), 1 << 2); assert_eq!(ra.red_alert, Some(RedAlertHouseSettings::default()));
    }
    #[test]
    fn alliance_conversion_uses_active_order_ignores_unknown_and_emits_id_order() {
        let map_houses = houses(GameVariant::TiberianDawn);
        let mask = convert_allies_from(Some(&map_houses), Some("BadGuy,missing,GoodGuy,badguy")).unwrap().unwrap();
        assert_eq!(mask.iter().collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(convert_allies_to(Some(&map_houses), Some(&mask)).as_deref(), Some("GoodGuy,BadGuy"));
    }
    #[test]
    fn alliance_conversion_preserves_empty_tokens_and_unmapped_ids_behavior() {
        let map_houses = houses(GameVariant::TiberianDawn);
        let mask = convert_allies_from(Some(&map_houses), Some(",Unknown,")).unwrap().unwrap();
        assert_eq!(mask.value(), 0);
        let mask = AlliesMask::new(i32::MIN | 1);
        assert_eq!(convert_allies_to(Some(&map_houses), Some(&mask)).as_deref(), Some("GoodGuy"));
        assert!(convert_allies_from(None, Some("GoodGuy")).unwrap().is_none());
        assert!(convert_allies_to(None, Some(&mask)).is_none());
    }
}
