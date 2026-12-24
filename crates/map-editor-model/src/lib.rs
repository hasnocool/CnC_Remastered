//! Initial portable map-editor document model.

pub mod allies_mask;
pub mod editor_house;
pub mod cell_metrics;
pub mod ini_document;
pub mod house_ini_codec;
pub mod mission_catalogs;
pub mod new_map;
pub mod team_type;
pub mod team_trigger_codec;
pub mod trigger;
pub use allies_mask::{AlliesMask, AlliesMaskIter, InvalidAllyId};
pub use house_ini_codec::{parse_house_section, write_house_section, HouseIniCodecError};
pub use editor_house::{convert_allies_from, convert_allies_to, get_base_player, house_types, EditorHouse, EditorHouseType, RedAlertHouseSettings, RA_HOUSE_TYPES, TD_HOUSE_TYPES};
pub use cell_metrics::CellMetrics;
pub use mission_catalogs::{action_types, event_types, mission_types, team_mission_types};
pub use new_map::{NewMapSelection, TheaterSlot};
pub use team_type::{TeamType, TeamTypeClass, TeamTypeMission, TEAM_TYPE_NONE};
pub use team_trigger_codec::{encode_team_trigger_sections, parse_team_trigger_sections, EncodedTeamTriggerSections, ParsedTeamTriggerSections, ScenarioHouse, TeamTriggerCodecCatalog, TeamTriggerCodecDiagnostic, TeamTriggerCodecError, MAX_TEAM_CLASSES, MAX_TEAM_MISSIONS};
pub use trigger::{
    Trigger, TriggerAction, TriggerCollectionChange, TriggerEvent, TriggerMultiStyleType,
    TriggerPersistantType, TRIGGER_NONE,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use rts_core::{CellCoord, GameVariant, MapDimensions};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellLayers {
    pub template: Option<u16>,
    /// Logical icon slot within the selected template type's theater ICON set.
    /// Ignored when template is None.
    pub template_icon: u8,
    pub terrain: Option<u16>,
    pub overlay: Option<u16>,
    pub smudge: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapDocumentError {
    DimensionsExceedVariant { requested: MapDimensions, maximum: MapDimensions },
    CellOutOfBounds(CellCoord),
    WaypointOutOfBounds(CellCoord),
    DuplicateWaypoint(u16),
}

#[derive(Debug, Clone)]
pub struct MapDocument {
    variant: GameVariant,
    dimensions: MapDimensions,
    cells: Vec<CellLayers>,
    waypoints: BTreeMap<u16, CellCoord>,
    team_types: Vec<TeamType>,
    triggers: Vec<Trigger>,
    houses: Vec<EditorHouse>,
}

impl MapDocument {
    pub fn new(
        variant: GameVariant,
        dimensions: MapDimensions,
    ) -> Result<Self, MapDocumentError> {
        let maximum = variant.global_dimensions();
        if dimensions.width() > maximum.width() || dimensions.height() > maximum.height() {
            return Err(MapDocumentError::DimensionsExceedVariant {
                requested: dimensions,
                maximum,
            });
        }

        Ok(Self {
            variant,
            dimensions,
            cells: vec![CellLayers::default(); dimensions.cell_count()],
            waypoints: BTreeMap::new(),
            team_types: Vec::new(),
            triggers: Vec::new(),
            houses: house_types(variant).iter().map(|house_type| EditorHouse::new(house_type, variant)).collect(),
        })
    }

    pub const fn variant(&self) -> GameVariant {
        self.variant
    }

    pub const fn dimensions(&self) -> MapDimensions {
        self.dimensions
    }

    /// Editor Houses in the exact variant catalog order established at Map construction.
    pub fn houses(&self) -> &[EditorHouse] { &self.houses }

    /// Mutable access to editor House state without changing catalog ordering.
    pub fn houses_mut(&mut self) -> &mut [EditorHouse] { &mut self.houses }

    /// Parses the source House Allies field against this document's active House array.
    pub fn parse_allies(&self, value: &str) -> Result<AlliesMask, InvalidAllyId> {
        convert_allies_from(Some(&self.houses), Some(value))?.ok_or(InvalidAllyId { id: -1 })
    }

    /// Formats the source House Allies field against this document's active House array.
    pub fn format_allies(&self, value: &AlliesMask) -> String {
        convert_allies_to(Some(&self.houses), Some(value)).unwrap_or_default()
    }

    /// Read-only row-major cell storage for renderers and editor serialization.
    pub fn cells(&self) -> &[CellLayers] {
        &self.cells
    }

    pub fn cell(&self, coordinate: CellCoord) -> Option<&CellLayers> {
        let index = self.dimensions.index(coordinate)?;
        self.cells.get(index)
    }

    /// Iterates template references in the document's row-major cell order.
    ///
    /// The values are map-model template IDs, not necessarily TMP archive tile
    /// indices. A game/theater-specific resolver must translate them before
    /// passing them to the renderer.
    pub fn template_indices(&self) -> impl ExactSizeIterator<Item = Option<u16>> + '_ {
        self.cells.iter().map(|cell| cell.template)
    }

    /// Iterates complete template references in row-major order.
    ///
    /// TD/RA map cells carry both a template type and a logical icon index.
    /// The icon index is resolved through that type's theater-specific ICON
    /// set; it is not a TMP archive tile index.
    pub fn template_cells(&self) -> impl ExactSizeIterator<Item = Option<(u16, u8)>> + '_ {
        self.cells
            .iter()
            .map(|cell| cell.template.map(|template| (template, cell.template_icon)))
    }

    pub fn set_cell(
        &mut self,
        coordinate: CellCoord,
        layers: CellLayers,
    ) -> Result<(), MapDocumentError> {
        let index = self
            .dimensions
            .index(coordinate)
            .ok_or(MapDocumentError::CellOutOfBounds(coordinate))?;
        self.cells[index] = layers;
        Ok(())
    }

    pub fn add_waypoint(
        &mut self,
        number: u16,
        coordinate: CellCoord,
    ) -> Result<(), MapDocumentError> {
        if !self.dimensions.contains(coordinate) {
            return Err(MapDocumentError::WaypointOutOfBounds(coordinate));
        }
        if self.waypoints.contains_key(&number) {
            return Err(MapDocumentError::DuplicateWaypoint(number));
        }
        self.waypoints.insert(number, coordinate);
        Ok(())
    }

    pub fn waypoint(&self, number: u16) -> Option<CellCoord> {
        self.waypoints.get(&number).copied()
    }

    pub fn waypoints(&self) -> &BTreeMap<u16, CellCoord> {
        &self.waypoints
    }

    /// Team definitions in their source list order.
    pub fn team_types(&self) -> &[TeamType] {
        &self.team_types
    }

    /// Replaces TeamTypes after an accepted editor transaction.
    pub fn replace_team_types(&mut self, staged: Vec<TeamType>) {
        self.team_types = staged;
    }

    /// Trigger definitions in current observable-collection order.
    pub fn triggers(&self) -> &[Trigger] {
        &self.triggers
    }

    /// Applies MainForm's transaction ordering: old-only removals, new-only
    /// additions, then same-name replacements with add-before-remove semantics.
    ///
    /// The source joins names with the default case-sensitive string comparer.
    /// Trigger::matches_name separately implements case-insensitive UI checks.
    /// Indexed deltas allow future Building reference observers to reproduce
    /// collection-change cleanup at each intermediate state.
    pub fn replace_triggers(&mut self, staged: Vec<Trigger>) -> Vec<TriggerCollectionChange> {
        let old = std::mem::take(&mut self.triggers);

        let old_only: Vec<usize> = old
            .iter()
            .enumerate()
            .filter_map(|(old_index, old_trigger)| {
                (!staged.iter().any(|new_trigger| old_trigger.exact_name_matches(new_trigger)))
                    .then_some(old_index)
            })
            .collect();

        let new_only: Vec<usize> = staged
            .iter()
            .enumerate()
            .filter_map(|(new_index, new_trigger)| {
                (!old.iter().any(|old_trigger| old_trigger.exact_name_matches(new_trigger)))
                    .then_some(new_index)
            })
            .collect();

        let mut same = Vec::new();
        for (old_index, old_trigger) in old.iter().enumerate() {
            for (new_index, new_trigger) in staged.iter().enumerate() {
                if old_trigger.exact_name_matches(new_trigger) {
                    same.push((old_index, new_index));
                }
            }
        }

        // Origin indices model source object identity. Repeated Remove calls
        // against an already removed object produce no second change event.
        let mut working: Vec<(Option<usize>, Trigger)> = old
            .into_iter()
            .enumerate()
            .map(|(index, trigger)| (Some(index), trigger))
            .collect();
        let mut changes = Vec::new();

        for old_index in old_only {
            if let Some(index) = working
                .iter()
                .position(|(origin, _)| *origin == Some(old_index))
            {
                let (_, trigger) = working.remove(index);
                changes.push(TriggerCollectionChange::Removed { index, trigger });
            }
        }

        for new_index in new_only {
            let trigger = staged[new_index].clone();
            let index = working.len();
            working.push((None, trigger.clone()));
            changes.push(TriggerCollectionChange::Added { index, trigger });
        }

        for (old_index, new_index) in same {
            let trigger = staged[new_index].clone();
            let index = working.len();
            working.push((None, trigger.clone()));
            changes.push(TriggerCollectionChange::Added { index, trigger });

            if let Some(index) = working
                .iter()
                .position(|(origin, _)| *origin == Some(old_index))
            {
                let (_, trigger) = working.remove(index);
                changes.push(TriggerCollectionChange::Removed { index, trigger });
            }
        }

        self.triggers = working.into_iter().map(|(_, trigger)| trigger).collect();
        changes
    }

    /// Parses the source plugin's TeamTypes plus variant-specific Triggers/Trigs
    /// section rows into this map. The document and catalog variants must match.
    /// On parse failure the existing collections remain unchanged.
    pub fn load_team_trigger_sections(
        &mut self,
        team_rows: &[(String, String)],
        trigger_rows: &[(String, String)],
        catalog: &TeamTriggerCodecCatalog,
    ) -> Result<Vec<TeamTriggerCodecDiagnostic>, TeamTriggerCodecError> {
        if self.variant != catalog.variant {
            return Err(TeamTriggerCodecError::WrongVariant {
                map: self.variant,
                codec: catalog.variant,
            });
        }

        let parsed = parse_team_trigger_sections(team_rows, trigger_rows, catalog)?;
        self.team_types = parsed.team_types;
        self.triggers = parsed.triggers;
        Ok(parsed.diagnostics)
    }

    /// Encodes this map's ordered TeamTypes and variant-specific trigger rows.
    pub fn encode_team_trigger_sections(
        &self,
        catalog: &TeamTriggerCodecCatalog,
    ) -> Result<EncodedTeamTriggerSections, TeamTriggerCodecError> {
        if self.variant != catalog.variant {
            return Err(TeamTriggerCodecError::WrongVariant {
                map: self.variant,
                codec: catalog.variant,
            });
        }

        encode_team_trigger_sections(&self.team_types, &self.triggers, catalog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_indices_preserve_row_major_cell_order() {
        let dimensions = MapDimensions::new(3, 1).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        map.set_cell(CellCoord::new(0, 0), CellLayers { template: Some(7), ..CellLayers::default() }).unwrap();
        map.set_cell(CellCoord::new(2, 0), CellLayers { template: Some(3), ..CellLayers::default() }).unwrap();

        assert_eq!(map.template_indices().collect::<Vec<_>>(), vec![Some(7), None, Some(3)]);
    }

    #[test]
    fn template_cells_preserve_type_and_logical_icon_row_major() {
        let dimensions = MapDimensions::new(3, 1).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        map.set_cell(
            CellCoord::new(0, 0),
            CellLayers { template: Some(7), template_icon: 3, ..CellLayers::default() },
        ).unwrap();
        map.set_cell(
            CellCoord::new(2, 0),
            CellLayers { template: Some(3), template_icon: 11, ..CellLayers::default() },
        ).unwrap();

        assert_eq!(
            map.template_cells().collect::<Vec<_>>(),
            vec![Some((7, 3)), None, Some((3, 11))],
        );
    }

    #[test]
    fn stores_and_reads_cell_layers() {
        let dimensions = MapDimensions::new(10, 10).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let coordinate = CellCoord::new(2, 3);
        let layers = CellLayers {
            template: Some(12),
            terrain: Some(7),
            overlay: Some(9),
            smudge: None,
        };
        map.set_cell(coordinate, layers).expect("cell is in bounds");
        assert_eq!(map.cell(coordinate), Some(&layers));
    }

    #[test]
    fn rejects_cells_outside_map() {
        let dimensions = MapDimensions::new(10, 10).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let coordinate = CellCoord::new(10, 0);
        assert_eq!(
            map.set_cell(coordinate, CellLayers::default()),
            Err(MapDocumentError::CellOutOfBounds(coordinate))
        );
    }

    #[test]
    fn enforces_variant_global_extent() {
        let dimensions = MapDimensions::new(65, 64).expect("valid dimensions");
        assert!(matches!(
            MapDocument::new(GameVariant::TiberianDawn, dimensions),
            Err(MapDocumentError::DimensionsExceedVariant { .. })
        ));
        assert!(MapDocument::new(GameVariant::RedAlert, dimensions).is_ok());
    }

    #[test]
    fn accepted_team_type_replacement_preserves_order_and_values() {
        let dimensions = MapDimensions::new(4, 4).expect("dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("map");
        let mut first = TeamType::new("TEAM_A", "GDI");
        first.max_allowed = 2;
        let second = TeamType::new("TEAM_B", "NOD");
        map.replace_team_types(vec![first.clone(), second]);
        assert_eq!(map.team_types().len(), 2);
        assert_eq!(map.team_types()[0].name.as_deref(), Some("TEAM_A"));
        assert_eq!(map.team_types()[0].max_allowed, 2);

        first.max_allowed = 7;
        map.replace_team_types(vec![first]);
        assert_eq!(map.team_types().len(), 1);
        assert_eq!(map.team_types()[0].max_allowed, 7);
    }

    #[test]
    fn trigger_replacement_preserves_mainform_change_order() {
        let dimensions = MapDimensions::new(4, 4).expect("dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("map");
        map.replace_triggers(vec![
            Trigger::new("A", "GoodGuy"),
            Trigger::new("B", "BadGuy"),
            Trigger::new("C", "Neutral"),
        ]);

        let mut replacement_b = Trigger::new("B", "BadGuy");
        replacement_b.event1_mut().data = 42;
        let changes = map.replace_triggers(vec![
            Trigger::new("A", "GoodGuy"),
            replacement_b,
            Trigger::new("D", "Special"),
        ]);

        assert_eq!(changes.len(), 6);
        assert!(matches!(&changes[0], TriggerCollectionChange::Removed { index: 2, trigger } if trigger.name.as_deref() == Some("C")));
        assert!(matches!(&changes[1], TriggerCollectionChange::Added { index: 2, trigger } if trigger.name.as_deref() == Some("D")));
        assert!(matches!(&changes[2], TriggerCollectionChange::Added { index: 3, trigger } if trigger.name.as_deref() == Some("A")));
        assert!(matches!(&changes[3], TriggerCollectionChange::Removed { index: 0, trigger } if trigger.name.as_deref() == Some("A")));
        assert!(matches!(&changes[4], TriggerCollectionChange::Added { index: 3, trigger } if trigger.name.as_deref() == Some("B")));
        assert!(matches!(&changes[5], TriggerCollectionChange::Removed { index: 0, trigger } if trigger.name.as_deref() == Some("B")));

        let names: Vec<_> = map.triggers().iter().map(|trigger| trigger.name.as_deref().unwrap()).collect();
        assert_eq!(names, vec!["D", "A", "B"]);
        assert_eq!(map.triggers()[2].event1().data, 42);
    }

    #[test]
    fn case_only_trigger_rename_is_old_remove_then_new_add() {
        let dimensions = MapDimensions::new(4, 4).expect("dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("map");
        map.replace_triggers(vec![Trigger::new("Alpha", "GoodGuy")]);

        let changes = map.replace_triggers(vec![Trigger::new("alpha", "GoodGuy")]);
        assert_eq!(changes.len(), 2);
        assert!(matches!(&changes[0], TriggerCollectionChange::Removed { trigger, .. } if trigger.name.as_deref() == Some("Alpha")));
        assert!(matches!(&changes[1], TriggerCollectionChange::Added { trigger, .. } if trigger.name.as_deref() == Some("alpha")));
        assert_eq!(map.triggers()[0].name.as_deref(), Some("alpha"));
    }

    #[test]
    fn waypoint_numbers_are_unique() {
        let dimensions = MapDimensions::new(10, 10).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let coordinate = CellCoord::new(1, 1);
        map.add_waypoint(3, coordinate).expect("first waypoint");
        assert_eq!(
            map.add_waypoint(3, CellCoord::new(2, 2)),
            Err(MapDocumentError::DuplicateWaypoint(3))
        );
        assert_eq!(map.waypoint(3), Some(coordinate));
    }
}


impl MapDocument {
    /// Extracts and parses known House sections in source House-array order.
    /// Present sections enable their House after successful parsing; absent
    /// sections disable it. Unmatched sections remain for plugin-level handling.
    pub fn load_house_sections(
        &mut self,
        sections: &mut ini_document::IniSectionCollection,
    ) -> Result<(), HouseIniCodecError> {
        let map_houses = self.houses().to_vec();
        for house in self.houses_mut() {
            if house.house_type.id() < 0 { continue; }
            if let Some(section) = sections.extract(house.house_type.name()) {
                parse_house_section(house, &map_houses, &section)?;
                house.enabled = true;
            } else {
                house.enabled = false;
            }
        }
        Ok(())
    }

    /// Writes enabled Houses in catalog order, retaining unrelated keys.
    pub fn write_house_sections(
        &self,
        sections: &mut ini_document::IniSectionCollection,
    ) -> Result<(), HouseIniCodecError> {
        for house in self.houses() {
            if house.house_type.id() < 0 || !house.enabled { continue; }
            let section = sections.add(house.house_type.name());
            write_house_section(house, self.houses(), section)?;
        }
        Ok(())
    }
}
