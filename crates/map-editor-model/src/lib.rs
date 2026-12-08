//! Initial portable map-editor document model.

pub mod cell_metrics;
pub mod ini_codec;
pub mod ini_diff;
pub mod ini_properties;
pub mod new_map;
pub mod team_types;
pub mod team_type_codec;
pub mod team_type_decode;
pub mod trigger_codec;
pub mod trigger_decode;
pub mod triggers;
pub mod validation;
pub use new_map::{NewMapSelection, TheaterSlot};
pub use cell_metrics::CellMetrics;
pub use ini_codec::{IniDocument, IniKeyValue, IniSection};
pub use ini_diff::{IniDiff, IniDiffType, IniKeyDiff, IniSectionDiff, IniSectionDiffEntry};
pub use ini_properties::{IniConversionContext, IniConversionError, IniProperty, IniSectionSchema, IniValueCodec};
pub use trigger_decode::{
    decode_red_alert_triggers, decode_red_alert_triggers_source_compatible,
    decode_tiberian_dawn_triggers, DecodedTriggers, TriggerDecodeDiagnostic,
    TriggerDecodeError, RA_LEGACY_ACTION_LOW_BYTE_TYPES, RA_LEGACY_EVENT_LOW_BYTE_TYPES,
    RA_TEXT_TRIGGER_ACTION_TYPE,
};
pub use trigger_codec::{
    encode_red_alert_triggers, encode_tiberian_dawn_triggers, EncodedTriggerRecords,
};
pub use team_type_decode::{
    decode_red_alert_team_types, decode_tiberian_dawn_team_types, DecodedTeamTypes,
    TeamTypeDecodeDiagnostic, TeamTypeDecodeDiagnosticCode, TeamTypeDecodeError,
    resolve_red_alert_team_type_trigger_references,
    MAX_TEAM_CLASSES, MAX_TEAM_MISSIONS,
};
pub use team_type_codec::{
    encode_red_alert_team_types, encode_tiberian_dawn_team_types, EncodedTeamTypeRecords,
    TeamTypeEncodeError,
};
pub use team_types::{
    HouseTypeRef, TeamType, TeamTypeClass, TeamTypeMission, TeamTypesEdit,
    TechnoTypeKind, TechnoTypeRef,
};
pub use triggers::{
    Trigger, TriggerAction, TriggerCollectionChange, TriggerCollectionDelta, TriggerEvent,
    TriggerMultiStyleType, TriggerPersistantType, TriggersEdit,
    clear_dangling_building_trigger_references,
};
pub use validation::{
    validate_team_types, validate_triggers, EditorRecordKind, EditorValidationCode,
    EditorValidationIssue, MAX_TEAM_TYPES, TD_TEAM_TYPE_NAME_MAX_UTF16,
    RA_TEAM_TYPE_NAME_MAX_UTF16, TD_TRIGGER_COUNT_MAX, RA_TRIGGER_COUNT_MAX,
    TD_TRIGGER_NAME_MAX_UTF16, RA_TRIGGER_NAME_MAX_UTF16,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapEditorSectionLoadError {
    TeamTypes(TeamTypeDecodeError),
    Triggers(TriggerDecodeError),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MapEditorSectionLoadDiagnostics {
    pub team_types: Vec<TeamTypeDecodeDiagnostic>,
    pub triggers: Vec<TriggerDecodeDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapDocument {
    variant: GameVariant,
    dimensions: MapDimensions,
    cells: Vec<CellLayers>,
    waypoints: BTreeMap<u16, CellCoord>,
    team_types: Vec<TeamType>,
    triggers: Vec<Trigger>,
    /// Opaque sections retained because their domain models are not integrated yet.
    /// The modeled TeamTypes and variant-specific trigger section are excluded.
    preserved_ini_sections: Vec<IniSection>,
    /// Stable identities let a removal target the original entry even after additions.
    trigger_ids: Vec<u64>,
    next_trigger_id: u64,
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
            preserved_ini_sections: Vec::new(),
            trigger_ids: Vec::new(),
            next_trigger_id: 0,
        })
    }

    pub const fn variant(&self) -> GameVariant {
        self.variant
    }

    pub const fn dimensions(&self) -> MapDimensions {
        self.dimensions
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

    /// Current ordered TeamTypes collection.
    pub fn team_types(&self) -> &[TeamType] {
        &self.team_types
    }

    /// Begins a dialog-style edit using a deep clone of the complete collection.
    ///
    /// Changes are isolated until commit_team_types_edit is called. Dropping the
    /// returned transaction is equivalent to cancelling the original dialog.
    pub fn begin_team_types_edit(&self) -> TeamTypesEdit {
        TeamTypesEdit::from_source(&self.team_types)
    }

    /// Replaces the entire TeamTypes collection with the accepted staged copy.
    ///
    /// This mirrors MainForm's accepted TeamTypesDialog path. Dirty-state
    /// ownership belongs to the future application/plugin host, not MapDocument.
    pub fn commit_team_types_edit(&mut self, edit: TeamTypesEdit) {
        self.team_types = edit.into_staged();
    }

    /// Decodes a TeamTypes INI section using the selected game's record schema.
    pub fn decode_team_types_section(
        &self,
        section: &IniSection,
        houses: &[HouseTypeRef],
        techno_types: &[TechnoTypeRef],
        team_mission_names: &[String],
    ) -> Result<DecodedTeamTypes, TeamTypeDecodeError> {
        self.decode_team_types(
            &section.records(),
            houses,
            techno_types,
            team_mission_names,
        )
    }

    /// Builds the TeamTypes INI section with the selected game's wire schema.
    pub fn encode_team_types_section(
        &self,
        team_mission_names: &[String],
    ) -> Result<IniSection, TeamTypeEncodeError> {
        let records = self.encode_team_types(team_mission_names)?;
        Ok(IniSection::from_records("TeamTypes", records))
    }

    /// Loads the TeamTypes and trigger sections as one staged operation.
    ///
    /// RA's TeamTypes trigger indexes are retained until Trigs has been decoded;
    /// then trigger event/action references and TeamType trigger references are
    /// resolved against the complete collections. The document is only mutated
    /// after every parse and reference-resolution step succeeds.
    pub fn load_team_and_trigger_sections(
        &mut self,
        ini: &IniDocument,
        houses: &[HouseTypeRef],
        techno_types: &[TechnoTypeRef],
        team_mission_names: &[String],
        event_types: &[String],
        action_types: &[String],
    ) -> Result<MapEditorSectionLoadDiagnostics, MapEditorSectionLoadError> {
        let team_records = ini
            .section("TeamTypes")
            .map(IniSection::records)
            .unwrap_or_default();

        let decoded_teams = match self.variant {
            GameVariant::TiberianDawn => {
                decode_tiberian_dawn_team_types(&team_records, houses, techno_types)
            }
            GameVariant::RedAlert => {
                decode_red_alert_team_types(
                    &team_records,
                    houses,
                    techno_types,
                    team_mission_names,
                )
            }
        }
        .map_err(MapEditorSectionLoadError::TeamTypes)?;

        let trigger_section_name = match self.variant {
            GameVariant::TiberianDawn => "Triggers",
            GameVariant::RedAlert => "Trigs",
        };
        let trigger_records = ini
            .section(trigger_section_name)
            .map(IniSection::records)
            .unwrap_or_default();

        let decoded_triggers = match self.variant {
            GameVariant::TiberianDawn => {
                decode_tiberian_dawn_triggers(&trigger_records, houses)
            }
            GameVariant::RedAlert => decode_red_alert_triggers_source_compatible(
                &trigger_records,
                houses,
                &decoded_teams.team_types,
                event_types,
                action_types,
            ),
        }
        .map_err(MapEditorSectionLoadError::Triggers)?;

        let mut staged_team_types = decoded_teams.team_types;
        if self.variant == GameVariant::RedAlert {
            resolve_red_alert_team_type_trigger_references(
                &mut staged_team_types,
                &decoded_triggers.triggers,
            )
            .map_err(MapEditorSectionLoadError::TeamTypes)?;
        }

        let preserved_ini_sections = ini
            .sections()
            .filter(|section| {
                !section.name().eq_ignore_ascii_case("TeamTypes")
                    && !section.name().eq_ignore_ascii_case(trigger_section_name)
            })
            .cloned()
            .collect();

        let next_trigger_id = decoded_triggers.triggers.len() as u64;
        let trigger_ids = (0..decoded_triggers.triggers.len())
            .map(|index| index as u64)
            .collect();

        self.team_types = staged_team_types;
        self.triggers = decoded_triggers.triggers;
        self.preserved_ini_sections = preserved_ini_sections;
        self.trigger_ids = trigger_ids;
        self.next_trigger_id = next_trigger_id;

        Ok(MapEditorSectionLoadDiagnostics {
            team_types: decoded_teams.diagnostics,
            triggers: decoded_triggers.diagnostics,
        })
    }

    /// Builds both record sections using the selected game's names and schemas.
    pub fn encode_team_and_trigger_sections(
        &self,
        team_mission_names: &[String],
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> Result<(IniSection, IniSection), TeamTypeEncodeError> {
        let team_types = self.encode_team_types_section(team_mission_names)?;
        let triggers = self.encode_triggers_section(houses, event_types, action_types);
        Ok((team_types, triggers))
    }

    /// Saves the TeamTypes and trigger sections into an existing INI document.
    /// Sections unknown to this model are retained, and existing section positions
    /// are kept while newly introduced sections are appended.
    pub fn save_team_and_trigger_sections(
        &self,
        ini: &mut IniDocument,
        team_mission_names: &[String],
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> Result<(), TeamTypeEncodeError> {
        let (team_types, triggers) = self.encode_team_and_trigger_sections(
            team_mission_names,
            houses,
            event_types,
            action_types,
        )?;
        // Keep opaque sections from the loaded document even when the caller
        // serializes into a fresh INI document. Existing section positions win.
        ini.upsert_sections_preserving_unknown(self.preserved_ini_sections.iter().cloned());
        ini.upsert_sections_preserving_unknown([team_types, triggers]);
        Ok(())
    }

    /// Decodes TeamTypes records using this document's variant-specific schema.
    ///
    /// The RA mission catalog must be supplied in source order. Numeric trigger
    /// references remain unresolved until Trigs has loaded and the document's
    /// post-load resolver is called.
    pub fn decode_team_types(
        &self,
        records: &[(String, String)],
        houses: &[HouseTypeRef],
        techno_types: &[TechnoTypeRef],
        team_mission_names: &[String],
    ) -> Result<DecodedTeamTypes, TeamTypeDecodeError> {
        match self.variant {
            GameVariant::TiberianDawn => {
                decode_tiberian_dawn_team_types(records, houses, techno_types)
            }
            GameVariant::RedAlert => decode_red_alert_team_types(
                records,
                houses,
                techno_types,
                team_mission_names,
            ),
        }
    }

    /// Encodes this document's TeamTypes using its own game variant's wire schema.
    ///
    /// TD uses direct mission names and separate booleans. RA uses packed flags,
    /// mission/trigger catalog indexes, and its origin offset. The RA mission
    /// catalog is supplied by the plugin; trigger indexes use this document's
    /// ordered trigger collection.
    pub fn encode_team_types(
        &self,
        team_mission_names: &[String],
    ) -> Result<EncodedTeamTypeRecords, TeamTypeEncodeError> {
        match self.variant {
            GameVariant::TiberianDawn => encode_tiberian_dawn_team_types(&self.team_types),
            GameVariant::RedAlert => {
                encode_red_alert_team_types(&self.team_types, team_mission_names, &self.triggers)
            }
        }
    }

    /// Decodes the variant-specific trigger INI section. RA uses the pinned
    /// legacy union-fix identifier sets; TD uses the compact [Triggers] reader.
    pub fn decode_triggers_section(
        &self,
        section: &IniSection,
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> Result<DecodedTriggers, TriggerDecodeError> {
        self.decode_triggers_source_compatible(
            &section.records(),
            houses,
            event_types,
            action_types,
        )
    }

    /// Builds the correct variant-specific trigger section name and records:
    /// TD [Triggers], RA [Trigs].
    pub fn encode_triggers_section(
        &self,
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> IniSection {
        let name = match self.variant {
            GameVariant::TiberianDawn => "Triggers",
            GameVariant::RedAlert => "Trigs",
        };
        IniSection::from_records(
            name,
            self.encode_triggers(houses, event_types, action_types),
        )
    }

    /// Decodes trigger records using this document's variant-specific schema.
    ///
    /// The caller supplies catalogs from the selected game plugin. RA reference
    /// indexes and legacy union repairs are resolved in the same order as source.
    pub fn decode_triggers(
        &self,
        records: &[(String, String)],
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
        legacy_event_low_byte_types: &[String],
        legacy_action_low_byte_types: &[String],
        text_trigger_action_type: &str,
    ) -> Result<DecodedTriggers, TriggerDecodeError> {
        match self.variant {
            GameVariant::TiberianDawn => decode_tiberian_dawn_triggers(records, houses),
            GameVariant::RedAlert => decode_red_alert_triggers(
                records,
                houses,
                &self.team_types,
                event_types,
                action_types,
                legacy_event_low_byte_types,
                legacy_action_low_byte_types,
                text_trigger_action_type,
            ),
        }
    }

    /// Decodes triggers with the pinned RA union-fix set when this is a RA map.
    /// TD uses its compact reader and does not apply the RA repair rules.
    pub fn decode_triggers_source_compatible(
        &self,
        records: &[(String, String)],
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> Result<DecodedTriggers, TriggerDecodeError> {
        match self.variant {
            GameVariant::TiberianDawn => decode_tiberian_dawn_triggers(records, houses),
            GameVariant::RedAlert => decode_red_alert_triggers_source_compatible(
                records,
                houses,
                &self.team_types,
                event_types,
                action_types,
            ),
        }
    }

    /// Encodes this document's triggers using the variant-specific INI schema.
    ///
    /// RA catalog slices must be supplied in the exact plugin order because the
    /// serializer persists positional indexes rather than stable IDs.
    pub fn encode_triggers(
        &self,
        houses: &[HouseTypeRef],
        event_types: &[String],
        action_types: &[String],
    ) -> EncodedTriggerRecords {
        match self.variant {
            GameVariant::TiberianDawn => encode_tiberian_dawn_triggers(&self.triggers),
            GameVariant::RedAlert => encode_red_alert_triggers(
                &self.triggers,
                houses,
                &self.team_types,
                event_types,
                action_types,
            ),
        }
    }

    /// Resolves numeric RA TeamType.Trigger references after trigger records load.
    /// TD stores no TeamType trigger index in its schema and is left unchanged.
    pub fn resolve_team_type_trigger_references(
        &mut self,
    ) -> Result<(), TeamTypeDecodeError> {
        if self.variant == GameVariant::RedAlert {
            resolve_red_alert_team_type_trigger_references(
                &mut self.team_types,
                &self.triggers,
            )?;
        }
        Ok(())
    }

    /// Opaque INI sections retained during section loading because their
    /// domain models are not integrated yet. They remain in original order.
    pub fn preserved_ini_sections(&self) -> &[IniSection] {
        &self.preserved_ini_sections
    }

    /// Current ordered trigger collection.
    pub fn triggers(&self) -> &[Trigger] {
        &self.triggers
    }

    /// Adds a trigger to the document and assigns it a stable collection identity.
    pub fn add_trigger(&mut self, trigger: Trigger) {
        self.triggers.push(trigger);
        self.trigger_ids.push(self.next_trigger_id);
        self.next_trigger_id = self.next_trigger_id.wrapping_add(1);
    }

    /// Begins a dialog-style trigger edit using deep-cloned records.
    pub fn begin_triggers_edit(&self) -> TriggersEdit {
        TriggersEdit::from_source(&self.triggers)
    }

    /// Applies the original MainForm three-pass delta and returns the ordered
    /// collection notifications for hosts that maintain trigger references.
    pub fn commit_triggers_edit(&mut self, edit: TriggersEdit) -> Vec<TriggerCollectionChange> {
        let mut notifications = Vec::new();
        self.commit_triggers_edit_with(edit, |change, _current| {
            notifications.push(change.clone());
        });
        notifications
    }

    /// Commits a trigger edit while mirroring the source map's building-link
    /// cleanup after every ObservableCollection-style mutation. The supplied
    /// slice contains the current Building.Trigger properties in map order.
    pub fn commit_triggers_edit_with_building_refs(
        &mut self,
        edit: TriggersEdit,
        building_trigger_refs: &mut [String],
    ) -> Vec<TriggerCollectionChange> {
        let mut notifications = Vec::new();
        self.commit_triggers_edit_with(edit, |change, current| {
            clear_dangling_building_trigger_references(building_trigger_refs, current);
            notifications.push(change.clone());
        });
        notifications
    }

    /// Applies one collection change at a time and synchronously notifies the
    /// host after each mutation. The host receives the post-change collection
    /// snapshot and can mirror Map.Triggers_CollectionChanged, e.g. clearing
    /// dangling Building.Trigger links. Same-name replacements notify Added
    /// before Removed, so the matching name remains present during removal.
    pub fn commit_triggers_edit_with<F>(&mut self, edit: TriggersEdit, mut on_change: F)
    where
        F: FnMut(&TriggerCollectionChange, &[Trigger]),
    {
        let staged = edit.into_staged();
        let delta = TriggerCollectionDelta::between(&self.triggers, &staged);
        let original_ids = self.trigger_ids.clone();

        for change in delta.changes().iter().cloned() {
            match &change {
                TriggerCollectionChange::Added(trigger) => {
                    self.triggers.push(trigger.clone());
                    self.trigger_ids.push(self.next_trigger_id);
                    self.next_trigger_id = self.next_trigger_id.wrapping_add(1);
                }
                TriggerCollectionChange::Removed { original_index, .. } => {
                    if let Some(original_id) = original_ids.get(*original_index) {
                        if let Some(position) = self.trigger_ids.iter().position(|id| id == original_id) {
                            self.trigger_ids.remove(position);
                            self.triggers.remove(position);
                        }
                    }
                }
            }
            on_change(&change, &self.triggers);
        }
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

    #[test]
    fn team_type_edit_commit_replaces_the_entire_collection() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut initial = TeamType::default();
        initial.name = Some("OLD".to_owned());
        map.team_types = vec![initial];

        let mut edit = map.begin_team_types_edit();
        edit.team_types_mut().clear();
        let mut replacement = TeamType::default();
        replacement.name = Some("NEW".to_owned());
        edit.team_types_mut().push(replacement);
        map.commit_team_types_edit(edit);

        assert_eq!(map.team_types().len(), 1);
        assert_eq!(map.team_types()[0].name.as_deref(), Some("NEW"));
    }

    #[test]
    fn trigger_edit_replacement_notifies_add_before_remove() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut original = Trigger::default();
        original.name = Some("ALPHA".to_owned());
        original.event1.data = 1;
        map.add_trigger(original);

        let mut edit = map.begin_triggers_edit();
        edit.triggers_mut()[0].event1.data = 2;
        let mut observed = Vec::new();
        map.commit_triggers_edit_with(edit, |change, current| {
            observed.push((
                change.is_addition(),
                change.trigger().event1.data,
                current.iter().map(|trigger| trigger.event1.data).collect::<Vec<_>>(),
            ));
        });

        assert_eq!(observed.len(), 2);
        assert_eq!(observed[0], (true, 2, vec![1, 2]));
        assert_eq!(observed[1], (false, 1, vec![2]));
        assert_eq!(map.triggers().len(), 1);
        assert_eq!(map.triggers()[0].event1.data, 2);
    }

    #[test]
    fn replacement_keeps_building_trigger_reference_through_add_before_remove() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut original = Trigger::default();
        original.name = Some("ALPHA".to_owned());
        original.event1.data = 1;
        map.add_trigger(original);

        let mut building_refs = vec!["ALPHA".to_owned()];
        let mut edit = map.begin_triggers_edit();
        edit.triggers_mut()[0].event1.data = 2;
        let notifications = map.commit_triggers_edit_with_building_refs(edit, &mut building_refs);

        assert_eq!(notifications.len(), 2);
        assert_eq!(building_refs, vec!["ALPHA".to_owned()]);
        assert_eq!(map.triggers()[0].event1.data, 2);
    }

    #[test]
    fn deleting_trigger_clears_building_reference_to_none() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut original = Trigger::default();
        original.name = Some("ALPHA".to_owned());
        map.add_trigger(original);

        let mut building_refs = vec!["ALPHA".to_owned()];
        let mut edit = map.begin_triggers_edit();
        edit.triggers_mut().clear();
        map.commit_triggers_edit_with_building_refs(edit, &mut building_refs);
        assert_eq!(building_refs, vec![Trigger::NONE.to_owned()]);
    }

    #[test]
    fn trigger_edit_removes_deleted_records_and_adds_new_records() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut old = Trigger::default();
        old.name = Some("OLD".to_owned());
        map.add_trigger(old);

        let mut edit = map.begin_triggers_edit();
        edit.triggers_mut().clear();
        let mut new = Trigger::default();
        new.name = Some("NEW".to_owned());
        edit.triggers_mut().push(new);

        let notifications = map.commit_triggers_edit(edit);
        assert_eq!(notifications.len(), 2);
        assert!(matches!(&notifications[0], TriggerCollectionChange::Removed { .. }));
        assert!(matches!(&notifications[1], TriggerCollectionChange::Added(_)));
        assert_eq!(map.triggers().len(), 1);
        assert_eq!(map.triggers()[0].name.as_deref(), Some("NEW"));
    }

    #[test]
    fn trigger_edit_cancel_preserves_original_records() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut original = Trigger::default();
        original.name = Some("ALPHA".to_owned());
        original.action1.data = 7;
        map.add_trigger(original);

        {
            let mut edit = map.begin_triggers_edit();
            edit.triggers_mut()[0].name = Some("BETA".to_owned());
            edit.triggers_mut()[0].action1.data = 99;
        }

        assert_eq!(map.triggers()[0].name.as_deref(), Some("ALPHA"));
        assert_eq!(map.triggers()[0].action1.data, 7);
    }

    #[test]
    fn map_document_save_updates_known_sections_without_dropping_unknown_sections() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut ini = IniDocument::parse(
            "[Basic]\nName=Map\n\n[ThirdParty]\nOpaque=Keep\n",
        );
        map.save_team_and_trigger_sections(&mut ini, &[], &[], &[], &[]).unwrap();
        assert_eq!(ini.section("Basic").unwrap().get("Name"), Some("Map"));
        assert_eq!(ini.section("ThirdParty").unwrap().get("Opaque"), Some("Keep"));
        assert!(ini.section("TeamTypes").is_some());
        assert!(ini.section("Triggers").is_some());
        assert_eq!(
            ini.sections().map(IniSection::name).collect::<Vec<_>>(),
            vec!["Basic", "ThirdParty", "TeamTypes", "Triggers"],
        );
    }

    #[test]
    fn loaded_unmodeled_ini_sections_survive_save_to_a_fresh_document() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let source = IniDocument::parse(
            "[Basic]\nName=OpaqueMap\n\n[TeamTypes]\n\n[Triggers]\n\n[ThirdParty]\nPayload=KeepMe\n",
        );
        map.load_team_and_trigger_sections(&source, &[], &[], &[], &[], &[]).unwrap();
        assert_eq!(
            map.preserved_ini_sections().iter().map(IniSection::name).collect::<Vec<_>>(),
            vec!["Basic", "ThirdParty"],
        );

        let mut output = IniDocument::new();
        map.save_team_and_trigger_sections(&mut output, &[], &[], &[], &[]).unwrap();
        assert_eq!(output.section("Basic").unwrap().get("Name"), Some("OpaqueMap"));
        assert_eq!(output.section("ThirdParty").unwrap().get("Payload"), Some("KeepMe"));
        assert!(output.section("TeamTypes").is_some());
        assert!(output.section("Triggers").is_some());
    }

    #[test]
    fn red_alert_load_preserves_unmodeled_sections_and_uses_trigs_name() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let source = IniDocument::parse(
            "[Basic]\\nName=RedAlert\\n\\n[TeamTypes]\\n\\n[Trigs]\\n\\n[Triggers]\\nLegacy=Preserve\\n\\n[ThirdParty]\\nPayload=KeepMe\\n",
        );
        map.load_team_and_trigger_sections(&source, &[], &[], &[], &[], &[]).unwrap();
        assert_eq!(
            map.preserved_ini_sections().iter().map(IniSection::name).collect::<Vec<_>>(),
            vec!["Basic", "Triggers", "ThirdParty"],
        );

        let mut output = IniDocument::new();
        map.save_team_and_trigger_sections(&mut output, &[], &[], &[], &[]).unwrap();
        assert!(output.section("Trigs").is_some());
        assert!(output.section("Triggers").is_some());
        assert_eq!(output.section("Triggers").unwrap().get("Legacy"), Some("Preserve"));
        assert_eq!(output.section("ThirdParty").unwrap().get("Payload"), Some("KeepMe"));
    }

    #[test]
    fn red_alert_section_load_resolves_cross_section_indexes_in_source_order() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let ini = IniDocument::parse(
            "[TeamTypes]\nRATEAM=2,31,7,3,8,9,0,1,1TNK:2,1,0:-4\n\n[Trigs]\nTRIG1=2,2,3,1,0,0,511,0,-1,-2,0,0,1,900,1,0,1,800\nTRIG2=0,-1,0,0,0,-1,0,0,-1,0,0,-1,-1,0,0,-1,-1,0\n",
        );
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let techno_types = vec![TechnoTypeRef {
            kind: TechnoTypeKind::Unit,
            id: 1,
            name: "1TNK".to_owned(),
        }];
        let diagnostics = map
            .load_team_and_trigger_sections(
                &ini,
                &houses,
                &techno_types,
                &["Attack".to_owned()],
                &["TEVENT_BUILD".to_owned()],
                &[
                    "TACTION_FIRE_SALE".to_owned(),
                    "TACTION_TEXT_TRIGGER".to_owned(),
                ],
            )
            .unwrap();

        assert!(diagnostics.team_types.is_empty());
        assert!(diagnostics.triggers.is_empty());
        assert_eq!(map.team_types().len(), 1);
        assert_eq!(map.team_types()[0].trigger, "TRIG1");
        assert_eq!(map.team_types()[0].missions[0].mission.as_deref(), Some("Attack"));
        assert_eq!(map.triggers().len(), 2);
        assert_eq!(map.triggers()[0].event1.team.as_deref(), Some("RATEAM"));
        assert_eq!(map.triggers()[0].event1.data, 255);
        assert_eq!(map.triggers()[0].action1.trigger.as_deref(), Some("TRIG2"));
        assert_eq!(map.triggers()[0].action1.data, 132);
        assert_eq!(map.triggers()[0].action2.data, 209);
        assert_eq!(map.triggers()[0].event_control, TriggerMultiStyleType::Linked);
    }

    #[test]
    fn section_load_is_atomic_when_trigger_decode_fails() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut original_team = TeamType::default();
        original_team.name = Some("OLDTEAM".to_owned());
        let mut edit = map.begin_team_types_edit();
        edit.team_types_mut().push(original_team);
        map.commit_team_types_edit(edit);
        let mut original_trigger = Trigger::default();
        original_trigger.name = Some("OLDTRIG".to_owned());
        map.add_trigger(original_trigger);

        let ini = IniDocument::parse(
            "[TeamTypes]\nNEWTEAM=2,0,0,0,0,0,0,0,0,0,0,0\n[Trigs]\nBROKEN=nope,-1,0,0,0,-1,0,0,-1,0,0,-1,-1,0,0,-1,-1,0\n",
        );
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let result = map.load_team_and_trigger_sections(
            &ini,
            &houses,
            &[],
            &[],
            &["EVENT".to_owned()],
            &["ACTION".to_owned()],
        );
        assert!(matches!(
            result,
            Err(MapEditorSectionLoadError::Triggers(
                TriggerDecodeError::InvalidNumber { token_index: 0, .. }
            ))
        ));
        assert_eq!(map.team_types()[0].name.as_deref(), Some("OLDTEAM"));
        assert_eq!(map.triggers()[0].name.as_deref(), Some("OLDTRIG"));
    }

    #[test]
    fn ini_sections_round_trip_through_td_team_and_trigger_codecs() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let techno_types = vec![TechnoTypeRef {
            kind: TechnoTypeKind::Unit,
            id: 1,
            name: "1TNK".to_owned(),
        }];
        let source = IniDocument::parse(
            "[TeamTypes]\nTDTEAM=GoodGuy,0,1,0,0,1,7,8,3,4,0,0,1,0\n\n[Triggers]\nALPHA=EVENT,ACTION,12,goodguy,TEAM,2\n",
        );

        let decoded_teams = map
            .decode_team_types_section(
                source.section("TeamTypes").unwrap(),
                &houses,
                &techno_types,
                &[],
            )
            .unwrap();
        let mut team_edit = map.begin_team_types_edit();
        team_edit.team_types_mut().extend(decoded_teams.team_types);
        map.commit_team_types_edit(team_edit);

        let decoded_triggers = map
            .decode_triggers_section(
                source.section("Triggers").unwrap(),
                &houses,
                &["EVENT".to_owned()],
                &["ACTION".to_owned()],
            )
            .unwrap();
        for trigger in decoded_triggers.triggers {
            map.add_trigger(trigger);
        }

        let team_section = map.encode_team_types_section(&[]).unwrap();
        let trigger_section = map.encode_triggers_section(&houses, &[], &[]);
        assert_eq!(
            team_section.get("TDTEAM"),
            Some("GoodGuy,0,1,0,0,1,7,8,3,4,0,0,1,0")
        );
        assert_eq!(
            trigger_section.get("ALPHA"),
            Some("EVENT,ACTION,12,GoodGuy,TEAM,2")
        );
    }

    #[test]
    fn map_document_uses_variant_specific_trigger_ini_section_names() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let td = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let ra = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");

        let td_team_types = td.encode_team_types_section(&[]).unwrap();
        let ra_team_types = ra.encode_team_types_section(&[]).unwrap();
        let td_triggers = td.encode_triggers_section(&[], &[], &[]);
        let ra_triggers = ra.encode_triggers_section(&[], &[], &[]);

        assert_eq!(td_team_types.name(), "TeamTypes");
        assert_eq!(ra_team_types.name(), "TeamTypes");
        assert_eq!(td_triggers.name(), "Triggers");
        assert_eq!(ra_triggers.name(), "Trigs");
    }

    #[test]
    fn map_document_selects_team_type_wire_schema_by_variant() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut td = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut ra = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut team = TeamType::default();
        team.name = Some("ALPHA".to_owned());
        team.house = Some(HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        });
        td.team_types.push(team.clone());
        ra.team_types.push(team);

        let td_record = td.encode_team_types(&[]).unwrap();
        let ra_record = ra.encode_team_types(&[]).unwrap();
        assert!(td_record[0].1.starts_with("GoodGuy,"));
        assert!(ra_record[0].1.starts_with("2,"));
        assert_ne!(td_record[0].1, ra_record[0].1);
    }

    #[test]
    fn map_document_selects_trigger_wire_schema_by_variant() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut td = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut ra = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut trigger = Trigger::default();
        trigger.name = Some("ALPHA".to_owned());
        trigger.house = Some("GoodGuy".to_owned());
        trigger.action1.team = Some("TEAM".to_owned());
        td.add_trigger(trigger.clone());
        ra.add_trigger(trigger);

        let td_records = td.encode_triggers(&[], &[], &[]);
        let ra_records = ra.encode_triggers(&[], &[], &[]);
        assert_eq!(td_records[0].1.split(',').count(), 6);
        assert_eq!(ra_records[0].1.split(',').count(), 18);
    }

    #[test]
    fn map_document_selects_team_type_decoder_by_variant() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let td = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let mut ra = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let techno_types = vec![TechnoTypeRef {
            kind: TechnoTypeKind::Unit,
            id: 1,
            name: "1TNK".to_owned(),
        }];
        let td_records = vec![(
            "TDTEAM".to_owned(),
            "GoodGuy,0,1,0,0,1,7,8,3,4,0,0,1,0".to_owned(),
        )];
        let ra_records = vec![(
            "RATEAM".to_owned(),
            "2,31,7,3,8,9,0,1,1TNK:2,1,0:-4".to_owned(),
        )];
        let td_decoded = td
            .decode_team_types(&td_records, &houses, &techno_types, &[])
            .unwrap();
        let ra_decoded = ra
            .decode_team_types(
                &ra_records,
                &houses,
                &techno_types,
                &["Attack".to_owned()],
            )
            .unwrap();
        assert!(td_decoded.team_types[0].is_learning);
        assert!(td_decoded.team_types[0].is_prebuilt);
        assert_eq!(ra_decoded.team_types[0].trigger, "0");
        assert_eq!(ra_decoded.team_types[0].missions[0].mission.as_deref(), Some("Attack"));

        let mut edit = ra.begin_team_types_edit();
        edit.team_types_mut().extend(ra_decoded.team_types);
        ra.commit_team_types_edit(edit);
        let mut trigger = Trigger::default();
        trigger.name = Some("TRIG1".to_owned());
        ra.add_trigger(trigger);
        ra.resolve_team_type_trigger_references().unwrap();
        assert_eq!(ra.team_types()[0].trigger, "TRIG1");
    }

    #[test]
    fn map_document_selects_trigger_decoder_by_variant() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let td = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");
        let ra = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let houses = vec![HouseTypeRef {
            id: 2,
            name: "GoodGuy".to_owned(),
        }];
        let td_records = vec![(
            "ALPHA".to_owned(),
            "EVENT,ACTION,12,goodguy,TEAM,2".to_owned(),
        )];
        let ra_records = vec![(
            "ALPHA".to_owned(),
            "2,2,3,0,0,-1,12,0,-1,0,0,-1,-1,0,0,-1,-1,0".to_owned(),
        )];
        let events = vec!["EVENT".to_owned()];
        let actions = vec!["ACTION".to_owned()];

        let td_decoded = td
            .decode_triggers(&td_records, &houses, &events, &actions, &[], &[], "TEXT")
            .unwrap();
        let ra_decoded = ra
            .decode_triggers(&ra_records, &houses, &events, &actions, &[], &[], "TEXT")
            .unwrap();
        assert_eq!(td_decoded.triggers[0].event1.data, 12);
        assert_eq!(ra_decoded.triggers[0].event1.data, 12);
        assert_eq!(ra_decoded.triggers[0].event_control, TriggerMultiStyleType::Linked);
    }

    #[test]
    fn staged_team_and_trigger_edits_expose_variant_validation() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let map = MapDocument::new(GameVariant::TiberianDawn, dimensions).expect("valid map");

        let mut team_edit = map.begin_team_types_edit();
        let mut long_team = TeamType::default();
        long_team.name = Some("TOO-LONG-NAME".to_owned());
        team_edit.team_types_mut().push(long_team);
        assert!(team_edit.validate(GameVariant::TiberianDawn).iter().any(|issue| {
            issue.record_kind == EditorRecordKind::TeamType
                && issue.code == EditorValidationCode::NameTooLong
        }));

        let mut trigger_edit = map.begin_triggers_edit();
        let mut long_trigger = Trigger::default();
        long_trigger.name = Some("TOOLONG".to_owned());
        trigger_edit.triggers_mut().push(long_trigger);
        assert!(trigger_edit.validate(GameVariant::TiberianDawn).iter().any(|issue| {
            issue.record_kind == EditorRecordKind::Trigger
                && issue.code == EditorValidationCode::NameTooLong
        }));
    }

    #[test]
    fn cancelling_team_type_edit_preserves_original_collection_and_nested_data() {
        let dimensions = MapDimensions::new(4, 4).expect("valid dimensions");
        let mut map = MapDocument::new(GameVariant::RedAlert, dimensions).expect("valid map");
        let mut original = TeamType::default();
        original.name = Some("ALPHA".to_owned());
        original.classes.push(TeamTypeClass {
            techno_type: Some(TechnoTypeRef {
                kind: TechnoTypeKind::Unit,
                id: 3,
                name: "1TNK".to_owned(),
            }),
            count: 2,
        });
        map.team_types.push(original);

        {
            let mut edit = map.begin_team_types_edit();
            edit.team_types_mut()[0].name = Some("BETA".to_owned());
            edit.team_types_mut()[0].classes[0].count = 9;
        }

        assert_eq!(map.team_types()[0].name.as_deref(), Some("ALPHA"));
        assert_eq!(map.team_types()[0].classes[0].count, 2);
    }
}
