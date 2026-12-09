//! Ordered TD/RA object mission and team mission labels.
//!
//! These arrays are copied from the pinned source's static arrays. Labels and
//! order are editor data contracts, not engine opcode definitions or serializer
//! mappings.

use rts_core::GameVariant;

static TIBERIAN_DAWN_MISSION_TYPES: [&str; 22] = [
    "Sleep", "Attack", "Move", "Retreat", "Guard", "Sticky", "Enter", "Capture",
    "Harvest", "Area Guard", "Return", "Stop", "Ambush", "Hunt", "Timed Hunt",
    "Unload", "Sabotage", "Construction", "Selling", "Repair", "Rescue", "Missile",
];

static RED_ALERT_MISSION_TYPES: [&str; 23] = [
    "Sleep", "Attack", "Move", "QMove", "Retreat", "Guard", "Sticky", "Enter",
    "Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush", "Hunt",
    "Unload", "Sabotage", "Construction", "Selling", "Repair", "Rescue", "Missile",
    "Harmless",
];

static TIBERIAN_DAWN_TEAM_MISSION_TYPES: [&str; 12] = [
    "Attack Base", "Attack Units", "Attack Civil.", "Rampage", "Defend Base",
    "Move", "Move to Cell", "Retreat", "Guard", "Loop", "Attack Tarcom", "Unload",
];

static RED_ALERT_TEAM_MISSION_TYPES: [&str; 17] = [
    "Attack...", "Attack Waypoint...", "Change Formation to...", "Move to waypoint...",
    "Move to Cell...", "Guard area (1/10th min)...", "Jump to line #...", "Attack Tarcom",
    "Unload", "Deploy", "Follow friendlies", "Do this...", "Set global...",
    "Invulnerable", "Load onto Transport", "Spy on bldg @ waypt...",
    "Patrol to waypoint...",
];

pub fn mission_types(variant: GameVariant) -> &'static [&'static str] {
    match variant {
        GameVariant::TiberianDawn => &TIBERIAN_DAWN_MISSION_TYPES,
        GameVariant::RedAlert => &RED_ALERT_MISSION_TYPES,
    }
}

pub fn team_mission_types(variant: GameVariant) -> &'static [&'static str] {
    match variant {
        GameVariant::TiberianDawn => &TIBERIAN_DAWN_TEAM_MISSION_TYPES,
        GameVariant::RedAlert => &RED_ALERT_TEAM_MISSION_TYPES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_catalog_sizes_and_variant_only_entries_are_preserved() {
        assert_eq!(mission_types(GameVariant::TiberianDawn).len(), 22);
        assert_eq!(mission_types(GameVariant::RedAlert).len(), 23);
        assert!(!mission_types(GameVariant::TiberianDawn).contains(&"QMove"));
        assert!(mission_types(GameVariant::RedAlert).contains(&"QMove"));
        assert!(!mission_types(GameVariant::TiberianDawn).contains(&"Harmless"));
        assert!(mission_types(GameVariant::RedAlert).contains(&"Harmless"));
    }

    #[test]
    fn team_mission_catalogues_preserve_order_and_variant_differences() {
        let td = team_mission_types(GameVariant::TiberianDawn);
        let ra = team_mission_types(GameVariant::RedAlert);
        assert_eq!(td.len(), 12);
        assert_eq!(ra.len(), 17);
        assert_eq!(td[0], "Attack Base");
        assert_eq!(ra[0], "Attack...");
        assert_eq!(ra[16], "Patrol to waypoint...");
        assert!(!td.contains(&"Deploy"));
        assert!(ra.contains(&"Deploy"));
    }
}
