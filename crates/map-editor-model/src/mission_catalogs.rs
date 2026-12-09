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
    fn event_and_action_catalogues_preserve_reflection_order() {
        assert_eq!(event_types(GameVariant::TiberianDawn).len(), 17);
        assert_eq!(event_types(GameVariant::RedAlert).len(), 33);
        assert_eq!(action_types(GameVariant::TiberianDawn).len(), 18);
        assert_eq!(action_types(GameVariant::RedAlert).len(), 37);
        assert_eq!(event_types(GameVariant::RedAlert)[3], "Thieved by...");
        assert_eq!(action_types(GameVariant::RedAlert)[11], "Text Trigger (ID num)...");
        assert_eq!(action_types(GameVariant::RedAlert)[14], "");
    }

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


// Event/action labels are reflected from public const string fields in the
// upstream static classes. Preserve declaration/metadata order exactly.
static TIBERIAN_DAWN_EVENT_TYPES: [&str; 17] = [
    "None", "Player Enters", "Discovered", "Attacked", "Destroyed", "Any",
    "House Discov.", "Units Destr.", "Bldgs Destr.", "All Destr.", "Credits",
    "Time", "# Bldgs Dstr.", "# Units Dstr.", "No Factories", "Civ. Evac.", "Built It",
];

static RED_ALERT_EVENT_TYPES: [&str; 33] = [
    "None", "Entered by...", "Spied by...", "Thieved by...", "Discovered by player",
    "House Discovered...", "Attacked by anybody", "Destroyed by anybody", "Any Event",
    "Destroyed, Units, All...", "Destroyed, Buildings, All...", "Destroyed, All...",
    "Credits exceed (x100)...", "Elapsed Time (1/10th min)...", "Mission Timer Expired",
    "Destroyed, Buildings, #...", "# Destroyed, Units, #...", "No Factories left",
    "Civilians Evacuated", "Build Building Type...", "Build Unit Type...",
    "Build Infantry Type...", "Build Aircraft Type...", "Leaves map (team)...",
    "Zone Entry by...", "Crosses Horizontal Line...", "Crosses Vertical Line...",
    "Global is set...", "Global is clear...", "Destroyed, Fakes, All...", "Low Power...",
    "All bridges destroyed", "Building exists...",
];

static TIBERIAN_DAWN_ACTION_TYPES: [&str; 18] = [
    "None", "Win", "Lose", "Production", "Create Team", "Dstry Teams", "All to Hunt",
    "Reinforce.", "DZ at 'Z'", "Airstrike", "Nuclear Missile", "Ion Cannon",
    "Dstry Trig 'XXXX'", "Dstry Trig 'YYYY'", "Dstry Trig 'ZZZZ'", "Autocreate",
    "Cap=Win/Des=Lose", "Allow Win",
];

static RED_ALERT_ACTION_TYPES: [&str; 37] = [
    "None", "Winner is...", "Loser is...", "Production Begins", "Create Team...",
    "Destroy All Teams", "All to Hunt...", "Reinforcement (team)...",
    "Drop Zone Flare (waypoint)...", "Fire Sale...", "Play Movie...",
    "Text Trigger (ID num)...", "Destroy Trigger...", "Autocreate Begins...", "",
    "Allow Win", "Reveal all map", "Reveal around waypoint...", "Reveal zone of waypoint...",
    "Play sound effect...", "Play music theme...", "Play speech...", "Force Trigger...",
    "Timer Start", "Timer Stop", "Timer Extend (1/10th min)...",
    "Timer Shorten (1/10th min)...", "Timer Set (1/10th min)...", "Global Set...",
    "Global Clear...", "Auto Base Building...", "Grow shroud one 'step'",
    "Destroy attached building", "Add 1-time special weapon...",
    "Add repeating special weapon...", "Preferred target...", "Launch Nukes",
];

pub fn event_types(variant: GameVariant) -> &'static [&'static str] {
    match variant {
        GameVariant::TiberianDawn => &TIBERIAN_DAWN_EVENT_TYPES,
        GameVariant::RedAlert => &RED_ALERT_EVENT_TYPES,
    }
}

pub fn action_types(variant: GameVariant) -> &'static [&'static str] {
    match variant {
        GameVariant::TiberianDawn => &TIBERIAN_DAWN_ACTION_TYPES,
        GameVariant::RedAlert => &RED_ALERT_ACTION_TYPES,
    }
}
