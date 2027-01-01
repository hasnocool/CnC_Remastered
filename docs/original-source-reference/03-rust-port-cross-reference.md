# Original source to Rust port cross-reference

This page maps the first audited original files to the current Rust workspace. The mapping is a navigation aid, not proof of complete parity. Consult [PORTING_STATUS.md](../../PORTING_STATUS.md) and [CPP_PORT_INVENTORY.md](../CPP_PORT_INVENTORY.md) for the authoritative implementation status.

| Original file | Original responsibility | Current Rust location / status |
|---|---|---|
| `TIBERIANDAWN/MAP.CPP` | Map grid lifecycle, map binary read/write, placement/overlap, visibility, validation, map logic. | `crates/map-editor-model` only contains an initial editor model; runtime map behavior is not ported. |
| `TIBERIANDAWN/MAP.H` | Declares map class and its public state/operations. | No complete runtime `MapClass` equivalent yet. |
| `TIBERIANDAWN/TEMPLATE.CPP` | Runtime template objects placed on map cells and serialized through scenario INI. | Not fully ported. |
| `TIBERIANDAWN/CDATA.CPP` | Static template type definitions and theatre-specific graphics initialization. | No complete theatre/template registry yet. |
| `TIBERIANDAWN/INI.CPP` | Scenario INI loading and scenario object placement. | Scenario parsing/assembly remains incomplete. |
| `TIBERIANDAWN/MIXFILE.CPP/H` | Legacy MIX archive caching, lookup, retrieval, and offsets. | `crates/rts-formats/src/mix.rs` (partial; see port status). |
| `REDALERT/MAP.CPP` | Red Alert map runtime, map binary read/write, zones, bridge operations, placement and visibility. | No complete Red Alert runtime map implementation yet. |
| `REDALERT/CDATA.CPP` | Red Alert static type tables, template definitions, theatre and template initialization. | No complete theatre/template registry yet. |
| `TIBERIANDAWN/WIN32LIB/ICONSET.CPP` | Reads IFF icon sets and exposes image/map/transparency data. | `crates/rts-formats/src/iconset.rs` (initial implementation; variant layout audit required). |
| `TIBERIANDAWN/WIN32LIB/TILE.H` | Tiberian Dawn icon-set control structure and loader declarations. | `crates/rts-formats/src/iconset.rs`; do not serialize a native C struct as a universal cross-variant header. |
| `REDALERT/WIN32LIB/TILE.H` | Red Alert icon-set control structure, including map width/height fields. | `crates/rts-formats/src/iconset.rs`; Red Alert metadata needs explicit support. |
| `CnCTDRAMapEditor/Model/` | Editor-side map representation and related models. | `crates/map-editor-model/` is only an initial subset. |

## Required architecture direction

Keep these as separate responsibilities in Rust:

- `rts-formats`: byte-level parsing of MIX, IFF, icon sets, maps, palettes, and related legacy formats.
- Theatre/template catalog: theatre identity, suffixes, supported template types, template dimensions, and icon-set associations.
- Map document: decoded map cells and object/layer references, with TD and RA decoders kept distinct.
- Terrain resolver: converts a map's template ID + icon index into the actual tile image and occupancy behavior.
- Renderer: draws already-resolved terrain and layers; it should not guess template identity from atlas coordinates.


## Map-editor plugin and serialization findings
| CnCTDRAMapEditor/Model/HouseType.cs | House identity, signed-byte ID, canonical name, nullable unit/building colors, mutable override dictionary, overloads, equality/hash/string behavior. | Body reviewed; static catalog subset maps to `map-editor-model::editor_house::EditorHouseType`. General constructors, mutable override map, duplicate-key failure, object-dispatch equality, HashCode/ToString and arbitrary Unicode parity remain open; see [6U-B-F.18](MAP_EDITOR/Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md). |
| CnCTDRAMapEditor/Model/House.cs | Shared AlliesMask, context-gated name converter, common house fields and INI metadata. | `map-editor-model::editor_house::EditorHouse` and `MapDocument::{parse_allies,format_allies}` map the common record and active-map name conversion; typed INI context/section integration and executed parity remain open. |
| CnCTDRAMapEditor/TiberianDawn/House.cs | Concrete TD subclass; constructor forwards HouseType and adds no properties. | Body reviewed; maps to common `EditorHouse` without TD-only fields; typed INI integration remains open. |
| CnCTDRAMapEditor/RedAlert/House.cs | Concrete RA subclass; adds MaxInfantry, MaxVessel, TechLevel, IQ and PlayerControl. | Body reviewed; RA fields/defaults map to `RedAlertHouseSettings`; typed INI integration remains open. See [variant subclass audit](MAP_EDITOR/Utility/Variant-House-Subclasses-6U-B-F.13.md). |

| Original file | Responsibility established from source | Current Rust location / status |
|---|---|---|
| CnCTDRAMapEditor/Interface/IGamePlugin.cs | Shared editor plugin contract, file/game enums, map/image/dirty state, load/save and disposal boundary. | No matching plugin trait or lifecycle implementation found. |
| CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs | Complete TD editor plugin: INI/BIN and MEG/PGM dispatch, section readers/writers, occupancy, validation, interleaved BIN, preview/JSON and disposal. | Body reviewed. `rts-formats/src/td_map.rs` is only a raw BIN decoder; no full TD INI/plugin/archive writer. TD null-pair normalization remains an atlas integration requirement. |
| CnCTDRAMapEditor/RedAlert/GamePlugin.cs | Complete RA editor plugin: MEG/PGM/INI dispatch, all scenario section readers/writers, object placement, validation, LCW MapPack/OverlayPack, preview/JSON and disposal. | Source body is Body reviewed. `crates/rts-formats/src/ra_map_pack.rs` is only a raw MapPack decoder; no full RA INI/plugin/OverlayPack/MEG/PGM writer. `renderer::template_assets` has a raw-null-ID 65535 atlas integration gap. |
| CnCTDRAMapEditor/Utility/INI.cs | Ordered case-insensitive INI collections, parsing, reflection conversion, and diff model. | No editor INI parser/writer found. rts-core/inibin.rs is an empty-translation-unit marker, not this serializer. |
| CnCTDRAMapEditor/Model/SteamSection.cs | Workshop metadata embedded in map INI. | No Rust equivalent found. |
| CnCTDRAMapEditor/Utility/SteamworksUGC.cs | Steam init/shutdown, callback pump, single active Workshop publish operation. | No Rust Steamworks service found. |

The current `map-editor-model` source contains MapDocument, CellLayers (including the logical template icon byte), dimensions and waypoints, plus CellMetrics and object-selection planning. `rts-formats` also contains TD BIN and RA MapPack raw decoders with unit tests, but no full scenario INI/MEG/PGM serializer or matching map-payload writers. The complete RA GamePlugin C# body is now reviewed; the TD GamePlugin body is the next bounded source audit. Tests were not executed in this audit.


## Map-editor tool UI and placement

| Original source | Responsibility established from source | Current Rust location / status |
|---|---|---|
| CnCTDRAMapEditor/Tools/Dialogs/*.cs and generated designers | WinForms tool-window composition, shared position persistence, selectors, preview panels, property controls. | No Rust desktop tool-dialog layer found; keep UI adapters separate from map-format parsing. |
| CnCTDRAMapEditor/Controls/TypeComboBox.cs | IBrowsableType binding, owner-drawn names, thumbnail measurement/drawing, missing-thumbnail fallback. | No Rust type catalog/thumbnail widget; map-editor-model has no UI layer. |
| CnCTDRAMapEditor/Tools/CellTriggersTool.cs | Shift-to-paint cell-trigger placement, pick/remove, drag-batched undo/redo. | No CellTrigger collection or placement command in map-editor-model. |
| CnCTDRAMapEditor/Tools/WaypointsTool.cs | Select, assign, clear waypoint cells with per-operation undo/redo. | MapDocument has waypoint-number-to-CellCoord storage and CellMetrics, but no UI selection, placement mode, or undo command. 
| CnCTDRAMapEditor/Tools/BuildingTool.cs | Place/remove/move structures, apply two occupancy masks, manage bib smudges and base-building priority order, preview and property editing. | No Building model, occupancy-set equivalent, bib lifecycle, base-priority command, or placement UI found in map-editor-model. 
| CnCTDRAMapEditor/Tools/InfantryTool.cs | Manage InfantryGroup and five stopping slots, nearest-stop selection, add/remove/move, property editing and preview. | No Infantry/InfantryGroup types, stopping-slot model, or group placement commands found. 
| CnCTDRAMapEditor/Tools/UnitTool.cs | Place/remove/move individual units with OccupierSet collision validation and rollback, plus pick/edit/preview. | No Unit entity, occupancy mask, or movement command found. |
| CnCTDRAMapEditor/Tools/ViewTool.cs | Shared ITool lifecycle, map-panel render callbacks, layer toggles, navigation widget, and waypoint/trigger/boundary overlays. | No Rust viewport, layer renderer, navigation adapter, invalidation scheduler, or trigger overlay painter found. |
| CnCTDRAMapEditor/Tools/TerrainTool.cs | Place/remove/move terrain technos with type-specific occupancy masks, transformable icons, trigger properties, preview and undo for add/remove. | CellLayers.terrain stores only an optional numeric ID; no TerrainType catalog, occupancy mask, trigger/icon model, or placement commands. |\n| CnCTDRAMapEditor/Tools/ResourcesTool.cs | Paint/erase Tiberium, gold, and gems with a square brush, adjacency-derived icons, resource totals, and per-stroke undo. | CellLayers.overlay stores only an optional numeric ID; no OverlayType flags, resource values, adjacency resolver, brush command, or stroke undo. |
| CnCTDRAMapEditor/Tools/TemplateTool.cs | Theatre-filtered multi-icon template catalog, IconMask-based placement/removal, per-cell undo, preview selection, and map-boundary resizing. | `CellLayers` stores `template: Option<u16>` plus `template_icon: u8`; no typed TemplateType dimensions/flags/IconMask catalog, map-bounds command, or undo adapter. Renderer-side asset lookup is partial. |\n| CnCTDRAMapEditor/Tools/OverlaysTool.cs | Select, place, remove, and preview decorative/crate overlays with category filtering and per-click undo. | CellLayers.overlay stores only an optional numeric ID; no OverlayType flags, placeability policy, or overlay commands. |
| CnCTDRAMapEditor/Tools/SmudgeTool.cs | Place/remove/pick cell smudges while protecting building bib cells; per-click undo. | No typed Smudge cell, bib ownership marker, or smudge commands. |\n| CnCTDRAMapEditor/Tools/WallsTool.cs | Paint/remove wall overlays with dual occupancy checks, connected icons, and per-stroke undo. | No wall overlay type flags, Buildings/Technos wall registration, connectivity resolver, or stroke commands. |

The dialog pass also found a static resource lookup defect in GenericToolDialog: its designer asks TemplateToolDialog's resource manager for a key stored in GenericToolDialog.resx. Fix this before using the original UI as the parity oracle. No GUI test or Rust parity test was executed.


The three object tools are documented in [ObjectPlacementTools.md](MAP_EDITOR/Tools/ObjectPlacementTools.md), with per-file guides for [BuildingTool](MAP_EDITOR/Tools/BuildingTool.cs.md), [InfantryTool](MAP_EDITOR/Tools/InfantryTool.cs.md), and [UnitTool](MAP_EDITOR/Tools/UnitTool.cs.md). All three are Body reviewed only. Their source bodies do not use the inherited UndoRedoList, and the current MapDocument still stores only generic cell layers and waypoints.


The shared renderer and lifecycle base is documented in [ViewTool.cs.md](MAP_EDITOR/Tools/ViewTool.cs.md). It is Body reviewed only; its GDI overlay lifetime and synchronous pre-render work remain explicit porting concerns.


See [TerrainTool.cs.md](MAP_EDITOR/Tools/TerrainTool.cs.md), [ResourcesTool.cs.md](MAP_EDITOR/Tools/ResourcesTool.cs.md), and [TerrainAndResourceTools.md](MAP_EDITOR/Tools/TerrainAndResourceTools.md) for the source-level contracts and identified dirty/undo/resource-recalculation gaps.


See [TemplateTool.cs.md](MAP_EDITOR/Tools/TemplateTool.cs.md), [OverlaysTool.cs.md](MAP_EDITOR/Tools/OverlaysTool.cs.md), and [TemplateAndOverlayTools.md](MAP_EDITOR/Tools/TemplateAndOverlayTools.md) for the full source contracts and porting findings.


See [SmudgeTool.cs.md](MAP_EDITOR/Tools/SmudgeTool.cs.md), [WallsTool.cs.md](MAP_EDITOR/Tools/WallsTool.cs.md), and [SmudgeAndWallsTools.md](MAP_EDITOR/Tools/SmudgeAndWallsTools.md) for bib ownership and wall occupancy/connectivity contracts.


## Additional control references

- **NavigationWidget.cs:** mouse-to-cell/subpixel conversion, pointer-cell events, odd cursor footprint, middle-button panning, and cursor rendering. The current widget can update a subpixel coordinate while retaining a stale cell outside Metrics.
- **TerrainProperties.cs:** trigger list binding, popup lifecycle, trigger collection refresh, and an unwired Obj_PropertyChanged dirty handler.
- **TerrainProperties.Designer.cs:** one-row Trigger label and PropertiesComboBox with SelectedIndexChanged wiring.
- **TerrainProperties.resx:** four resource headers and no data/metadata payload.

See [NavigationWidget.cs.md](MAP_EDITOR/Widgets/NavigationWidget.cs.md) and [TerrainProperties.cs.md](MAP_EDITOR/Controls/TerrainProperties.cs.md) for complete source and resource findings.

See [NavigationWidget.cs.md](MAP_EDITOR/Widgets/NavigationWidget.cs.md) and [TerrainProperties.cs.md](MAP_EDITOR/Controls/TerrainProperties.cs.md) for complete source and resource findings.


- **ObjectProperties.cs:** typed property bindings for Infantry/Unit/Building, mock-object dirty isolation, IsPrebuilt house normalization, and popup event lifetime; the current Rust editor has no equivalent property command/UI adapter.
- **ObjectProperties.Designer.cs / ObjectProperties.resx:** generated control layout and event wiring; the .resx has four headers and no data/metadata payload.
- **PropertiesComboBox.cs:** nested ToolStripDropDown AutoClose coordination; no equivalent Rust popup ownership adapter.
- **TypeItem.cs:** generic display-name/value wrapper used by HouseType and DirectionType selectors; replace with typed selector IDs rather than serializing this UI wrapper.

See [ObjectPropertyEditing.md](MAP_EDITOR/Controls/ObjectPropertyEditing.md), [ObjectProperties.cs.md](MAP_EDITOR/Controls/ObjectProperties.cs.md), [PropertiesComboBox.cs.md](MAP_EDITOR/Controls/PropertiesComboBox.cs.md), and [TypeItem.cs.md](MAP_EDITOR/TypeItem.cs.md).


- **MapPanel.cs / MapPanel.Designer.cs / MapPanel.resx:** camera transforms, zoom anchoring, incremental cell invalidation, render event order, Windows WM_SETREDRAW calls, component-only designer, and one Boolean tray metadata entry. `crates/engine/rts-render/src/lib.rs` now implements the source-derived 1..8 integer camera, aspect-fit/clamped bounds, cursor-anchored wheel zoom, affine map/screen transforms, middle-button panning, viewport clipping/culling, and map-cell picking through `MapCamera`/`MapCanvas`. This is partial: Overlappers invalidation expansion, full invalidation precedence, PreRender/PostRender tool hooks, Quality, FocusOnMouseEnter, image ownership/replacement, developer diagnostics, and source-equivalent scrollbar integration remain unported.
- **ImageTooltip.cs:** owner-drawn image tooltip with MaxSize clipping; the current clamp can distort aspect ratio. No Rust image-tooltip adapter is present.
- **MenuButton.cs:** split-button ContextMenuStrip hit testing and arrow rendering. No Rust split-button adapter is present.

See [MapPanel.cs.md](MAP_EDITOR/MapPanel.cs.md), [MapPanel.Designer.cs.md](MAP_EDITOR/MapPanel.Designer.cs.md), [ImageTooltip.cs.md](MAP_EDITOR/Controls/ImageTooltip.cs.md), and [MenuButton.cs.md](MAP_EDITOR/Controls/MenuButton.cs.md).


## Editor map aggregate and spatial model — source-body pass

| Pinned C# source | Verified source contract | Current Rust path/status |
|---|---|---|
| CnCTDRAMapEditor/Model/Map.cs | Aggregate owns sections, type catalogs, cell grids, occupier/overlapper indexes, houses, triggers, teams, resource values, derived overlay icons, bib lifecycle, clone and TGA preview behavior. | crates/map-editor-model/src/lib.rs is only MapDocument/CellLayers/waypoints; no equivalent aggregate. |
| CnCTDRAMapEditor/Model/MapSection.cs | X/Y/Width/Height and Theater with INotifyPropertyChanged; MapContext-scoped string TypeConverter falls back to first theatre on unknown string. | No theatre/bounds section or property-notification adapter. |
| CnCTDRAMapEditor/Model/CellMetrics.cs | Row-major coordinate conversion, eight-direction adjacency, and two margin-aware clipping overloads. | crates/map-editor-model/src/cell_metrics.rs maps dimensions/index/adjacency/basic clipping; margin overloads and exact invalid-dimension behavior differ. |
| CnCTDRAMapEditor/Model/CellGrid.cs | Generic T[,] storage, synchronous CellChanged/Cleared events, copy/intersection/enumeration helpers. | Vec<CellLayers> in MapDocument provides flattened typed layers only; no generic event grid. |
| CnCTDRAMapEditor/Model/OccupierSet.cs | Object-to-anchor dictionary plus per-cell mask index; CanAdd/Add/Remove/Clear and synchronous events. | No occupancy set in map-editor-model. |
| CnCTDRAMapEditor/Model/OverlapperSet.cs | Rectangle index with iterative transitive overlap closure; no clipping or collision rejection. | No overlapper index in map-editor-model. |
| CnCTDRAMapEditor/Model/Template.cs | One-cell ICellOccupier instance with TemplateType and Icon. | `CellLayers` stores the ID plus logical icon byte, but has no typed TemplateType instance or IconMask integration. |

See [MapModel-Contracts.md](MAP_EDITOR/MapModel-Contracts.md) and the per-file guides in MAP_EDITOR. Source files are Body reviewed where marked in the inventory; none of these model files is marked Rust-mapped, Tested, or Complete by this documentation pass.


## Editor type definitions and catalogs

| Original source | Verified responsibility | Current Rust location / status |
|---|---|---|
| CnCTDRAMapEditor/Model/BuildingType.cs | Building identity, localized name, owner/theatre/fake/turret/factory metadata, base/full occupancy masks, bib expansion and preview. | No typed BuildingType/catalog in map-editor-model; CellLayers stores numeric IDs only. |
| CnCTDRAMapEditor/Model/DirectionType.cs | Byte ID, name and FacingType with cross-type equality. | No DirectionType catalog or selector adapter in map-editor-model. |
| CnCTDRAMapEditor/Model/HouseType.cs | House ID/name, unit/building team colors, override map, constructor overloads and equality/hash/string behavior. | Static TD/RA catalog subset maps to `map-editor-model::editor_house::EditorHouseType`; general constructor, mutable dictionary, duplicate-key, object equality/hash/string and Unicode parity remain open (6U-B-F.18). |
| CnCTDRAMapEditor/Model/InfantryType.cs | Infantry identity, owner, tile-index-4 lookup, center-slot preview. | No typed InfantryType/InfantryGroup catalog. |
| CnCTDRAMapEditor/Model/OverlayType.cs | Resource/wall/crate/flag bitfields, placeability rule and one-cell occupancy. | CellLayers.overlay is only an optional numeric ID; no typed flags/catalog. |
| CnCTDRAMapEditor/Model/SmudgeType.cs | Logical size, render size, bib bit flags and theatre image fitting. | No typed SmudgeType catalog or bib metadata. |
| CnCTDRAMapEditor/Model/TemplateType.cs | Multi-icon dimensions, row-major tile lookup, [x,y] IconMask and template flags. | No C#-equivalent editor definition in `map-editor-model`; partial ID/name/stem/theatre metadata and ICON-set resolution exist in `rts-core::template_catalog` and `renderer::template_assets`, but omit dimensions, flags and IconMask/Thumbnail lifecycle. |
| CnCTDRAMapEditor/Model/TerrainType.cs | Occupancy mask, render-derived overlap rectangle, transformable/OreMine tile selection. | CellLayers.terrain is only an optional numeric ID; no TerrainType catalog. |
| CnCTDRAMapEditor/Model/TheaterType.cs | Theatre identity and ordered tileset-name sequence. | `rts-core::TemplateTheater` models variant-aware theatre identity/masks and the renderer supplies suffixes; no C#-equivalent TheaterType with ordered tileset-name sequence exists. |
| CnCTDRAMapEditor/Model/UnitType.cs | sbyte ID masks for aircraft/vessels, owner/turret/fixed-wing metadata, occupancy and overlap footprints. | No typed UnitType catalog or variant ID-mask mapping. |
| CnCTDRAMapEditor/Interface/IBrowsableType.cs | DisplayName and Image Thumbnail getters. | No UI-facing browsable-type trait; avoid System.Drawing in the core model. |
| CnCTDRAMapEditor/Interface/ICellOccupier.cs | Two-dimensional occupancy-mask getter. | No mask-backed occupancy abstraction. |
| CnCTDRAMapEditor/Interface/ICellOverlapper.cs | Integer-space overlap rectangle getter. | No overlapper spatial index. |
| CnCTDRAMapEditor/Interface/ITechnoType.cs | sbyte ID and Name getters. | No typed techno definition identity trait. |

| CnCTDRAMapEditor/RedAlert/DirectionTypes.cs | 16-entry RA direction byte catalog, canonical Facing values and reflection enumeration. | No Rust direction catalog; body reviewed. |
| CnCTDRAMapEditor/RedAlert/HouseTypes.cs | 20 RA houses, colors and faction/base-player helper. | Rust-mapped to `editor_house::RA_HOUSE_TYPES` and `get_base_player`; tests authored, not executed. |
| CnCTDRAMapEditor/RedAlert/InfantryTypes.cs | 26 RA infantry IDs, tokens, text keys and owner strings. | No typed RA infantry catalog; body reviewed. |
| CnCTDRAMapEditor/RedAlert/UnitTypes.cs | 22 ground + 7 air + 7 vessels; encoded sbyte masks and flags. | No typed RA unit catalog; body reviewed. |
| CnCTDRAMapEditor/TiberianDawn/DirectionTypes.cs | 16-entry TD direction catalog, same encoded values as RA. | No Rust direction catalog; body reviewed. |
| CnCTDRAMapEditor/TiberianDawn/HouseTypes.cs | 10 TD houses, split BadGuy colors and harv/mcv overrides. | Rust-mapped to `editor_house::TD_HOUSE_TYPES` and `get_base_player`; tests authored, not executed. |
| CnCTDRAMapEditor/TiberianDawn/InfantryTypes.cs | 20 TD infantry; field E7 aliases Name token e6. | No typed TD infantry catalog; body reviewed. |
| CnCTDRAMapEditor/TiberianDawn/UnitTypes.cs | 22 ground + 5 air; no vessels. | No typed TD unit catalog; body reviewed. |

See [TypeCatalog-Contracts.md](MAP_EDITOR/TypeCatalog-Contracts.md) and [TypeCatalog-Interfaces.md](MAP_EDITOR/TypeCatalog-Interfaces.md). The current Rust map-editor model has no complete typed equivalents. A partial template asset catalog/resolver exists, but it is not a full C# editor registry mapping; none of these C# source paths is promoted to Rust-mapped. Eighteen TD/RA registry bodies are Body reviewed (nine classes per variant). Both TD TemplateTypes (216 declarations) and RA TemplateTypes (401 declarations) are Body reviewed after complete source-body/registry inspection. Their editor contracts are not yet Rust-mapped or tested. The complete RA GamePlugin body is Body reviewed; the TD GamePlugin and end-to-end serializer parity remain open.


## Static registry body review — Tranche 6S-A

| Source | Review evidence | Rust status |
|---|---|---|
| TD/RA BuildingTypes.cs | Complete catalog fields, masks, reflection and GetTypes documented. | No typed BuildingType catalog. |
| TD/RA OverlayTypes.cs | IDs, text keys, flags, theatre restrictions and consumers documented. | CellLayers.overlay remains numeric-only. |
| TD/RA SmudgeTypes.cs | Identical 15-entry catalogs, logical sizes and bib flags documented. | No typed SmudgeType/bib model. |

See [Variant-Static-Catalogs-6S-A.md](MAP_EDITOR/Variant-Static-Catalogs-6S-A.md) and the six per-file guides. Arrays are reflection-derived without explicit sort; GetTypes returns array-backed sequences. Map.InitTheater mutates shared render metadata. Concurrency/stale-state behavior needs runtime tests.

## Static registry body review — Tranche 6S-B

| Source | Review evidence | Rust status |
|---|---|---|
| TD/RA TerrainTypes.cs | Complete 32/35 catalogs, masks, theatre lists, transformable state, flags, reflection and GetTypes documented. | No typed terrain catalog, masks, theatre restrictions or render cache. |
| TD/RA TheaterTypes.cs | Three theatres per variant, ordered terrain/common tilesets, reflection/GetTypes; TD duplicate ID2 recorded. | No typed theatre catalog or tileset source abstraction. |

See [Variant-Terrain-Theater-Catalogs-6S-B.md](MAP_EDITOR/Variant-Terrain-Theater-Catalogs-6S-B.md) and four per-file guides. Map.InitTheater initializes all terrain entries before UI theatre filtering. Missing tile lookup leaves TerrainType metadata unchanged. Body-reviewed only; not Rust-mapped/Tested/Complete


## TemplateTypes partial catalog review — Tranche 6S-C-A

TD and RA TemplateTypes are **Partially reviewed**: IDs0–31 documented (32 entries each), static constructor/GetTypes inspected, totals 216/401 established. Full catalogs and Rust mapping remain open. See [Variant-TemplateTypes-6S-C-A.md](MAP_EDITOR/Variant-TemplateTypes-6S-C-A.md). TD Water entries lack Water flag; RA Water/Water2 carry it. TemplateType.Init derives masks from successful tile lookup; TemplateTool excludes Clear and missing-thumbnail types. Serialization call-site traces are in the comparison; plugin files remain not fully body-reviewed.

## TemplateTypes partial catalog review — Tranche 6S-C-B

TD/RA IDs32–63 documented in [comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-B.md) and per-variant guides. Cumulative slices0–63 catalog-documented; source paths remain Partially reviewed. TD: Slope20–38, Shore32/33, desert Shore20–23, Brush1–7. RA: Shore30–56, ShoreCliff01–05. All Flag=None. IDs64+ and consumer parity open; no Rust mapping/tests.


## TemplateTypes partial catalog review — Tranche 6S-C-C

TD/RA declarations IDs64–95 documented in [the comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-C.md) and per-variant guides. Cumulative coverage IDs0–95 (96 each), full totals TD216/RA401. TD theatre variation and RA ShoreCliff06–37 dimensions/tokens recorded. Both rows remain Partially reviewed; complete body/dependency review, Rust mapping and tests open. Next IDs96–127.


## TemplateTypes partial catalog review — Tranche 6S-C-D

TD/RA declarations IDs96–127 are documented in [the comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-D.md) and per-variant guides. Cumulative coverage is IDs0–127 (128/216 TD; 128/401 RA). TD IDs96–127 are Road4–Road35, tokens d04–d35, all three theatres. RA IDs96–127 cover ShoreCliff38, Boulder1–6, selected patches, River01–13 and Falls1/1a/2, all Temperate/Snow. RA Boulder4–6 (IDs100–102) and Patch15 (ID111) have source dimensions 0×0; Map.InitTheater iterates all template types and TemplateType.Init requests a zero-sized Bitmap. Exact runtime exception was not executed. Both registry files remain Partially reviewed, not Rust-mapped/Tested/Complete. The existing rts-core Red Alert TemplateClass module is a runtime object port, not the editor TemplateType catalog.


## TemplateTypes partial catalog review — Tranche 6S-C-E

TD/RA declarations IDs128–159 are documented in [the comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-E.md) and per-variant guides. Cumulative coverage is IDs0–159 (160/216 TD; 160/401 RA). TD IDs128–135 are Road36–Road43 (all three theatres); IDs136–148 are River1–13 (Winter/Temperate); IDs149–159 are River14–24 (Desert-only). RA IDs128–134 are Falls2a/fords/bridges and IDs135–159 are Slope01–25, all Temperate/Snow. All entries default to TemplateTypeFlag.None through the verified five-argument constructor. No 0×0 declarations occur in this slice. Both rows remain Partially reviewed; IDs160+ and full dependency/serializer review remain open. No Rust mapping or tests.


## TemplateTypes partial catalog review — Tranche 6S-C-F

| Source | Review evidence | Rust status |
|---|---|---|
| TD TemplateTypes.cs IDs160–191 | 32 declarations parsed: River25, fords/falls, bridges, Desert shores, Winter patches and Temperate/Winter shores. Exact tokens, dimensions, theatre lists, flags and lines documented. | No typed TD editor catalog; CellLayers.template remains Option<u16>. |
| RA TemplateTypes.cs IDs160–191 | 32 declarations parsed: Slope26–38 and Road01–19. Exact tokens, dimensions, theatre lists, flags and lines documented. | No typed RA editor catalog; runtime TemplateClass is a different layer. |

Cumulative coverage is IDs0–191: 192/216 TD and 192/401 RA. Both paths remain Partially reviewed; TD has 24 declarations remaining and RA 209. Complete registry dependencies and both GamePlugin serializer bodies remain open. No Rust mapping or tests are claimed.


## TemplateTypes declaration audit — Tranche 6S-C-G

| Source | Review evidence | Rust status |
|---|---|---|
| TD TemplateTypes.cs IDs192–215 | Final 24 declarations Shore40–63, keys sh40–sh63, Desert-only; exact dimensions/source lines documented. TD declaration enumeration complete at 216/216. | No typed TD editor catalogue; CellLayers.template remains Option<u16>. |
| RA TemplateTypes.cs IDs192–223 | Road20–43 followed by Rough01–08; exact keys, dimensions, Temperate/Snow whitelist/source lines documented. Cumulative coverage 224/401. | No typed RA editor catalogue; runtime TemplateClass is separate. |

All 56 declarations use the five-argument constructor and Flag=None. Shared initialization creates a max-footprint square thumbnail and icon mask using successful theatre tile lookups; Map.InitTheater invokes every template initializer. Static registries reflect public static readonly fields without explicit sorting and GetTypes returns the backing array as IEnumerable. Earlier RA zero-dimension records IDs100–102 and 111 remain an untested initialization hazard.

TD declaration enumeration is complete, but both inventory rows remain Partially reviewed pending full dependency, consumer, initialization and GamePlugin serializer audit. Rust-mapped=0, Tested=0, Complete=0. See [the tranche comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-G.md) and per-variant guides.

## Editor template registry — latest declaration coverage

- Pinned RA `TemplateTypes.cs` declares 401 contiguous explicit IDs0–400. Tranche 6S-C-H documents IDs224–255 (source lines248–279): Rough09–11, Road44–45, River14–15, RiverCliff01–04, Bridge1a–3f, F01–F06 and Interior-only ARRO0001–0003.
- The five-argument constructor defaults to `TemplateTypeFlag.None`; this metadata is not proof that a tile payload exists for each theatre/key.
- TD declaration enumeration is complete at 216/216. RA coverage is 288/401. Both inventory rows remain Partially reviewed pending full body/dependency/consumer/serialization review; neither is Rust-mapped or Tested.
- Rust `CellLayers.template: Option<u16>` is an untyped ID slot, not a theatre-aware template registry. See [6S-C-H guide](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-H.md) and [variant comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-H.md).


### Red Alert TemplateTypes — Tranche 6S-C-I

- Pinned RA source `027bb5658e2297cf2ade84f9a01567acc8238db8`: IDs256–287 are ARRO0004–0015, FLOR0001–0007, GFLR0001–0005 and GSTR0001–0008 (lines280–311).
- All 32 declarations have 1×1 dimensions, explicit Interior-only theatre whitelist and Flag=None via the five-argument constructor.
- Cumulative declaration enumeration is TD216/216 and RA288/401. Both TemplateTypes inventory rows remain Partially reviewed pending complete initializer, consumer, GamePlugin serialization and Rust parity work. See [RA slice guide](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-I.md) and [variant comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-I.md).


## TemplateTypes audit reconciliation — Tranche 6S-C-J

- RA IDs288–319 are GSTR0009–0011, LWAL0001–0027 and STRP0001–0002; every declaration is 1×1, Interior-only and Flag=None. See [RA guide](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-J.md) and [TD/RA comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-J.md).
- Cumulative declarations: TD216/216, RA320/401. Both C# TemplateTypes source rows remain Partially reviewed; no source path is promoted to Rust-mapped/Tested/Complete.
- Rust does contain a partial template asset implementation: RA metadata IDs288–319 match the C# keys and Interior mask=4; `TemplateAssetProvider` resolves `.INT` ICON sets from caller-supplied MIX archives. The C# editor's dimensions, TemplateTypeFlag, reflection catalog semantics, IconMask/Thumbnail lifecycle and TemplateTool UI are not mapped.
- The Rust RA asset catalog has IDs0–399, not the C# editor's IDs0–400. C# ID400 AntHill is missing; pinned upstream defines `FIXIT_ANTS` in `REDALERT/DEFINES.H`, while enum and CDATA declarations are guarded. The Rust comment calling the macro non-default needs build-contract reconciliation.
- Rust TD/RA raw map decoders exist (`rts-formats::td_map`, `rts-formats::ra_map_pack`), but both atlas builders currently send raw null sentinels (255/65535) into catalog lookup. Empty cells therefore reach UnknownTemplateType before atlas construction; add sentinel normalization and regression tests.
- No Rust code changed and no tests were executed in this audit. The map-payload decoders have unit tests in source, but those are not retail validation.


## TemplateTypes declaration audit — Tranche 6S-C-K

- Pinned RA `TemplateTypes.cs` declarations IDs320–351 are STRP0003–0011, WALL0001–0022 and WALL0023 (source lines344–375). All are explicitly Interior-only and Flag=None through the five-argument constructor. ID351 WALL0023 is 2×2; the other 31 are 1×1.
- Rust `rts-core::template_catalog` has matching IDs, symbolic names, asset stems and Interior mask=4 for all 32. The metadata record omits C# editor width/height, flags, IconMask and thumbnail state. The separate runtime `TemplateTypeInfo` is not wired to the editor catalog. See [6S-C-K RA guide](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-K.md) and [comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-K.md).
- Cumulative declaration enumeration: TD216/216, RA352/401. Both C# TemplateTypes source rows remain Partially reviewed; serializer, complete consumer and typed editor-catalog parity remain open. No Rust code changed or tests were executed.


## TemplateTypes declaration audit — Tranche 6S-C-L

- Pinned RA TemplateTypes.cs IDs352–383 are WALL0024–WALL0049 (IDs352–377) and six bridges (IDs378–383), source lines376–407. All use Flag=None. Wall entries are Interior-only; bridges are Temperate/Snow-only. Footprints range from 2×2 through 5×5.
- Rust rts-core::template_catalog has all 32 IDs, uppercase asset stems and matching theatre masks (Interior=4, Temperate+Snow=3). Rust symbolic names for IDs380–381 are TEMPLATE_BRIDGE_1AX/TEMPLATE_BRIDGE_2AX; C# fields are Bridge1ax/Bridge2ax, but asset stems BR1X/BR2X match.
- C# TemplateType.Init mask is [x,y] and logical icons advance row-major. TemplateTool places one per-cell Template per mask-true icon; RA MapPack serializes the per-cell type plane and icon plane, not a single bridge object. Rust catalog metadata lacks dimensions, flags and mask required to reproduce this editor behavior. See [RA 6S-C-L](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-L.md), [comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-L.md), [TemplateType.cs](MAP_EDITOR/TemplateType.cs.md) and [serialization contract](MAP_EDITOR/Serialization-Contract.md).
- Cumulative declaration enumeration is TD216/216 and RA384/401. Both TemplateTypes source paths remain Partially reviewed; no Rust-mapped/Tested/Complete promotion is justified.


## TemplateTypes and TemplateClass reconciliation — 6S-C-M

- TD TemplateTypes.cs (216 IDs0–215) and RA TemplateTypes.cs (401 IDs0–400) are Body reviewed. Both reflect public static readonly TemplateType fields into cached arrays without an explicit ID sort. See [TD guide](MAP_EDITOR/TiberianDawn/TemplateTypes.cs.md), [RA guide](MAP_EDITOR/RedAlert/TemplateTypes.cs.md), [6S-C-M](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-M.md).
- RA ID400 AntHill is4×3, Temperate-only, Flag=None. Pinned FIXIT_ANTS is unconditional; Debug/Release Win32 both compile CDATA.CPP through FUNCTION.H. Rust RA metadata stops at399; expected row ID400/TEMPLATE_HILL01/HILL01/Temperate mask1.
- REDALERT/TEMPLATE.CPP is Body reviewed. Rust red_alert_template uses stride64 vs C++ MAP_CELL_W128 and empty value0 vs TEMPLATE_NONE65535. Its i16 type cannot represent65535; tests encode stride64 but were not executed.
- RA MapPack stores UInt16 type plane then icon bytes; null uses ushort.MaxValue/byte.MaxValue. Rust template_assets sends raw65535 to catalog lookup unless normalized.
- DEFINES.H and CDATA.CPP Partially reviewed; FUNCTION.H Partially reviewed for include chain; TEMPLATE.H Header reviewed; TEMPLATE.CPP Body reviewed; RedAlert.vcxproj remains legacy Reviewed. No Rust code/build/tests changed; Rust-mapped/Tested/Complete remain0.

## Complete Red Alert GamePlugin body audit — 6T-A

- Pinned RA GamePlugin blob `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` was read in full (1,774 lines). Its inventory row advances from Partially reviewed to Body reviewed; no Rust-mapped/Tested/Complete status is inferred.
- All section readers/writers, team/trigger schemas, object placement, validation, LCW helpers, MainForm callers and disposal are documented in [the complete RA GamePlugin guide](MAP_EDITOR/RedAlert/GamePlugin.cs.md).
- `LoadINI` brackets model mutation with BeginUpdate/EndUpdate but has no finally. A thrown parse/codec error can leave the Map update counter elevated.
- The C# LCW reader uses the low header word as compressed length, ignores the high decoded-length word and does not assert exact final output size. Rust `ra_map_pack` validates both chunk lengths and exact output sizes.
- Rust `RaTemplateMap` correctly preserves raw `0xFFFF/0xFF`; the current RA atlas builder requests an ICON set for every raw ID and does not filter `u16::MAX`. Empty cells can reach UnknownTemplateType(65535). This is a static finding, not an executed failure.
- MainForm plugin replacement/disposal, extension-based game detection, load exception handling, dirty-state reset and preview generation were traced. The TD GamePlugin full-body audit is next.

## Complete Tiberian Dawn GamePlugin body audit — 6T-B

- Pinned TD GamePlugin blob `ae24699eb1e213ad19ba09f55e50f42aa1a809dc` was read in full (1,345 lines). Inventory row advanced from Partially reviewed to Body reviewed only.
- Construction binds TD registries, 8 player starts, 17 general waypoints and Flare/Home/Reinf.; movie choices are enumerated from MOVIES_TD.MEG; TiberiumOrGoldValue=25.
- INI load order: Basic, Map, Briefing, Steam, TeamTypes, Triggers, Terrain, Overlay, Smudge, Infantry, Units, Aircraft, Structures, Base, Waypoints, CellTriggers, houses. Unknown sections are retained.
- TeamTypes and Triggers use TD-specific layouts; Units/Aircraft have distinct 7/6-field records; Infantry has eight fields and stop slots; Structures has six fields.
- BIN is interleaved row-major `(type:u8, icon:u8)` per cell; null FF/FF. It is not RA's UInt16 type plane + icon plane LCW MapPack. Truncated input throws; trailing bytes are not checked.
- LoadINI has BeginUpdate without finally-protected EndUpdate. Malformed numeric/index paths may throw; malformed Smudge token counts are silently ignored. Base records can synthesize non-prebuilt buildings.
- Save emits INI/BIN/TGA/JSON sidecars or four MEG/PGM members. TD writes Steam even for PGM. JSON contains bounds, theatre and player-start waypoint cells only.
- Rust has a raw TD BIN decoder, not the full editor plugin/INI/archive serializer. Normalize FF/FF before atlas catalog lookup without corrupting raw decode fidelity. No runtime failure or test execution is claimed.


## Shared editor INI and placed-model contracts — 6T-C-A

| Original file | Source behavior established | Rust mapping at refreshed target |
|---|---|---|
| CnCTDRAMapEditor/Utility/INI.cs | Complete ordered, case-insensitive INI collections/parser, reflection-based section codec, and structural diff model. | No equivalent editor INI parser/writer. rts-core/src/inibin.rs is unrelated legacy translation-unit scaffolding. |
| CnCTDRAMapEditor/Model/MapSection.cs | Map bounds/theatre properties, notifications, and context-sensitive theatre converter. | MapDocument dimensions exist; no equivalent section/converter/property notification contract. |
| CnCTDRAMapEditor/Model/SteamSection.cs | Five Workshop metadata properties and Steamworks visibility enum. | No SteamSection or UGC publishing service found. |
| CnCTDRAMapEditor/Model/Template.cs | One-cell occupier carrying TemplateType and logical icon; distinct from multi-cell TemplateType mask. | CellLayers has optional u16 ID and icon byte, but not typed instance/occupancy contract. |
| CnCTDRAMapEditor/Model/Overlay.cs | One-cell placed overlay, type-derived occupancy mask, icon and white-default tint. | CellLayers has only optional numeric overlay ID. |
| CnCTDRAMapEditor/Model/Smudge.cs | Placed smudge type/icon/data/tint record; no ICellOccupier implementation. | CellLayers has only optional numeric smudge ID. |
| CnCTDRAMapEditor/Model/Terrain.cs | Occupier + overlapper, type-derived masks/bounds, trigger, tint, change notifications and clone. | CellLayers has only optional numeric terrain ID; no typed trigger/occupancy/overlap object. |

The complete INI implementation guide is [Utility/INI.cs.md](MAP_EDITOR/Utility/INI.cs.md). Terrain behavior is documented in [Terrain.cs.md](MAP_EDITOR/Terrain.cs.md). Other compact model records were read in this pass but their inventory status was not advanced beyond their existing Body reviewed state.


## MainForm host UI and application settings — 6U-A

| Original file | Contract established | Rust mapping status |
|---|---|---|
| `CnCTDRAMapEditor/MainForm.Designer.cs` | Generated menu/toolbar/status/map-panel containment, command/event wiring, layer toggles, form properties and active-tool/component disposal. | No equivalent Rust desktop host; preserve semantic commands and state, not WinForms generated layout. Header reviewed only. |
| `CnCTDRAMapEditor/MainForm.resx` | Eleven toolbar bitmap payloads, form icon, four tray-position metadata entries and four ResX headers. | UI assets require extraction/verification and explicit lifetime; not runtime map assets. Resource reviewed only. |
| `CnCTDRAMapEditor/Properties/Settings.Designer.cs` + `Settings.settings` | Synchronized settings singleton; Quality=2 app-scoped, ToolDialogPosition=(0,0) user-scoped, ShowInviteWarning=true user-scoped. | No equivalent settings adapter yet. Use typed preferences and debounced asynchronous persistence. |

See [MainForm designer guide](MAP_EDITOR/MainForm.Designer.cs.md), [MainForm resource guide](MAP_EDITOR/MainForm.resx.md) and [settings contract](MAP_EDITOR/Settings-Contract.md). MapPanel reads Quality; GenericToolDialog writes ToolDialogPosition and calls Save synchronously on each move. ShowInviteWarning consumer remains unlocated. No Rust mapping or tests claimed.


## Scenario settings controls — 6U-B-A

| Original file family | Contract established from pinned source | Rust mapping / outstanding work |
|---|---|---|
| `Controls/BasicSettings.cs` + designer + ResX | BasicSection bindings, house/movie selectors, TD BuildLevel vs RA BasePlayer/Win2–Win4, SoloMission-dependent control enablement; designer is a 2-column/17-row control; ResX has four headers and no payload entries. | No typed UI adapter. Implement variant-aware typed fields; disabled fields must retain stored values. |
| `Controls/BriefingSettings.cs` + designer + ResX | One TextBox binds directly to `BriefingSection.Briefing`; plugin argument is unused; no local validation; designer contains one text box; ResX has no actual data. | No briefing editor adapter. Preserve text and defer encoding/length rules to audited format/model contracts. |
| `Controls/PlayerSettings.cs` + designer + ResX | PropertyTracker-backed House fields; TD hides RA-only properties; RA binds infantry/vessel/tech/IQ/player-control; AlliesMask is reconstructed from selected house-list indices. | No equivalent property-tracked panel. Add validated canonical house-order bitset editing and explicit transaction/dirty semantics. |

All three ResX files are the same blob and contain zero actual data/metadata/assembly elements once XML comments are excluded. Do not treat schema examples inside comments as embedded assets. Guides: [BasicSettings](MAP_EDITOR/BasicSettings.md), [BriefingSettings](MAP_EDITOR/BriefingSettings.md), [PlayerSettings](MAP_EDITOR/PlayerSettings.md). No Rust mapping or test evidence is claimed.


## New-map selection model

CnCTDRAMapEditor/Dialogs/NewMapDialog.cs selection semantics map to crates/map-editor-model/src/new_map.rs. NewMapSelection preserves the TD default, three ordered radio slots, exact TD/RA labels, slot retention across variant changes, and the no-selection/null state. Four tests are authored but not executed. The frontend and MainForm post-accept plugin/asset lifecycle remain unported. MapSettingsDialog has no Rust UI mapping; its tree, tracker bindings and native Win32 checkbox behavior remain frontend work.


## Ordered INI document primitives — 6U-B-F.4

| Original source | Responsibility | Rust mapping / remaining gap |
|---|---|---|
| `CnCTDRAMapEditor/Utility/INI.cs` | Case-insensitive ordered section/key collections; lexical parsing/encoding; reflection-based section conversion; INIDiff/INISectionDiff. | `crates/map-editor-model/src/ini_document.rs` ports the ordered document model, source-compatible section/key scanning, duplicate merge/replacement, extraction/removal and deterministic encoding. Reflection/TypeDescriptor conversion, NonSerializedINIKey attributes and diff construction/formatting are not ported. The Rust module is not yet wired into scenario GamePlugin loading/saving. | Rust implementation in crates/map-editor-model/src/ini_document.rs now includes ordered lexical document primitives and structural INIDiff/INISectionDiff behavior (including source comparer quirk); TypeDescriptor conversion/attribute and GamePlugin integration remain unported.

The implementation preserves original key spelling/position on case-insensitive replacement, merges repeated section headers, ignores preamble lines and comments, retains whitespace in values, and truncates values at the first semicolon. Five focused unit tests were added but not executed in this environment.

## Team and trigger dialog/model mapping — 6U-B-D

| Original source | Responsibility established from pinned source | Current Rust location / status |
|---|---|---|
| CnCTDRAMapEditor/Dialogs/ErrorMessageBox.cs, designer and ResX | Load-error report dialog; newline-joins errors and copies the read-only text directly to the system clipboard. | No portable error-report presentation/clipboard adapter in Rust; UI host integration and clipboard failure semantics remain unported. |
| CnCTDRAMapEditor/Dialogs/InviteMessageBox.cs, designer and ResX | Informational warning that online invites require exiting the editor; exposes the opt-out checkbox and creates a 32×32 system information icon on Load. | No portable invite-warning presentation/preference contract in Rust; no source caller found in the pinned tree search, so invocation semantics remain unresolved. |
| CnCTDRAMapEditor/Dialogs/TeamTypesDialog.cs and designer | Staged team clone editor for metadata, techno composition and ordered missions; TD/RA controls differ. MainForm replaces TeamTypes only after OK. | No TeamType, TeamTypeClass, TeamTypeMission model or editor dialog in map-editor-model. |
| CnCTDRAMapEditor/Dialogs/TriggersDialog.cs and designer | Staged trigger editor with TD single event/action and RA two event/action pairs plus payload-specific selectors. MainForm applies a name-keyed collection diff after OK. | No Trigger, TriggerEvent, TriggerAction model or trigger editor in map-editor-model. |
| CnCTDRAMapEditor/Model/TeamType.cs | Team flags, house, origin/trigger, byte-sized limits, ordered class and mission lists; nested rows deep-cloned, HouseType shared. | map-editor-model::TeamType/TeamTypeClass/TeamTypeMission are integrated in MapDocument and JSON v2 with exact scalar widths, null preservation, ordered vectors, defaults and deep clone. HouseType/ITechnoType object links are stored as catalog names; TD/RA scenario serializers and dialog workflows remain open. |
| CnCTDRAMapEditor/Model/Trigger.cs | Persistence/event-control enums, two event/action records, None defaults and deep nested clone. | map-editor-model::Trigger/TriggerEvent/TriggerAction preserve enum values, nullable payload fields, i64 data, separate nested defaults and deep clone. MapDocument::replace_triggers emits MainForm-compatible indexed collection deltas in exact old-only/new-only/same-name add-before-remove order. Building reference cleanup and TD/RA event payload serialization remain open. |
| CnCTDRAMapEditor/TiberianDawn/MissionTypes.cs | Ordered 22-label TD object mission catalogue returned directly from a static array. | mission_catalogs::mission_types(TiberianDawn) exact ordered slice. |
| CnCTDRAMapEditor/RedAlert/MissionTypes.cs | Ordered 23-label RA object mission catalogue; adds QMove and Harmless relative to TD. | mission_catalogs::mission_types(RedAlert) exact ordered slice. |
| CnCTDRAMapEditor/TiberianDawn/TeamMissionTypes.cs | Ordered 12-label TD team mission catalogue. | mission_catalogs::team_mission_types(TiberianDawn) exact ordered slice. |
| CnCTDRAMapEditor/RedAlert/TeamMissionTypes.cs | Ordered 17-label RA team mission catalogue. | mission_catalogs::team_mission_types(RedAlert) exact ordered slice. |

The existing new_map.rs covers only NewMapDialog selection semantics. See [TeamTypesDialog](MAP_EDITOR/Dialogs/TeamTypesDialog.cs.md), [TriggersDialog](MAP_EDITOR/Dialogs/TriggersDialog.cs.md), and [transaction comparison](MAP_EDITOR/Dialogs/Team-Trigger-Dialog-Comparison.md).

## Typed INI section conversion and plugin lifecycle — 6U-B-F.6

The complete source-to-Rust contract for `INI.ParseSection` / `WriteSection`, `MapContext`, `MapSection`, `SteamSection`, and the TD/RA GamePlugin call sites is documented in [INI typed section conversion and map context](MAP_EDITOR/Utility/INI-Section-Conversion-6U-B-F.6.md). The existing `map-editor-model::ini_document` module currently covers lexical documents and structural diffs only; it is not yet a typed section codec. Required parity includes absent-key preservation, descriptor-converter selection, bool yes/no fallback, NonSerializedINIKey omission, context-sensitive theatre conversion, u64 Workshop IDs, and preservation/order of unrecognized sections. No Rust mapping or executed tests are claimed for this tranche.


## BasicSection scalar conversion — 6U-B-F.7

The shared `Model/BasicSection.cs` source is body-reviewed in [BasicSection and INI scalar converters](MAP_EDITOR/Utility/BasicSection-INI-Scalar-Converters-6U-B-F.7.md). It defines context-gated BooleanTypeConverter and PercentageTypeConverter plus the BasicSection property/notification model. The existing Rust INI document module is lexical only; no BasicSection typed codec is mapped. The two variant-specific BasicSection paths, converter usages, SetDefault extension and .NET differential behavior (especially decimal `ToString("D2")`) remain to be verified. No tests were executed.


## Variant BasicSection extensions — 6U-B-F.8

The two derived variant records are documented in [Variant BasicSection extensions](MAP_EDITOR/Utility/Variant-BasicSection-6U-B-F.8.md). TD adds Int32 BuildLevel with DefaultValue(99). RA adds Win2/Win3/Win4 plus eleven bool flags, each explicitly decorated with BooleanTypeConverter and DefaultValue(false). The RA converter is therefore used by concrete reflected properties; shared SoloMission and TD BuildLevel do not use it. Both files are Body reviewed, but no typed Rust BasicSection codec or executed parity tests are claimed.


## ExtensionMethods and BasicSection default initialization — 6U-B-F.9

The complete pinned `Utility/ExtensionMethods.cs` body is documented in [ExtensionMethods and BasicSection default initialization](MAP_EDITOR/Utility/ExtensionMethods-6U-B-F.9.md). Its reflection-based `SetDefault<T>` enumerates public instance properties with public setters, reads `DefaultValueAttribute`, and assigns each attribute value through the property setter. Both TD and RA GamePlugin constructors call it immediately after constructing BasicSection and before setting the initial Player. The helper is therefore a real source dependency of the variant BasicSection initialization contract. The Rust port needs explicit variant defaults and must not assume C# reflection/property enumeration semantics. ExtensionMethods is Body reviewed; no Rust mapping or tests are claimed.


## BasicSection scenario load/save integration — 6U-B-F.10

[BasicSection load/save integration](MAP_EDITOR/Utility/BasicSection-Load-Save-Integration-6U-B-F.10.md) traces the TD/RA plugin construction and typed section call sites. TD loads Basic with MapContext(false); RA loads Basic with MapContext(true); both save Basic with MapContext(false). Player canonicalization, RA BasePlayer derivation, unknown-section preservation, PGM Steam omission and the RA NewINIFormat=3 override are documented. The Rust INI document layer remains lexical/structural and is not a typed BasicSection codec; no Rust mapping or executed parity tests are claimed.


## MapContext and house alliance conversion — 6U-B-F.11

[MapContext and house allies codec](MAP_EDITOR/Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md) documents the ITypeDescriptorContext adapter, percentage-conversion mode, AlliesMask bit contract, case-insensitive house-name conversion, House serialization exclusions/defaults, and Map BeginUpdate/EndUpdate failure behavior. The original House.cs remains Body reviewed; common House state and contextual map-level name conversion are implemented in `editor_house.rs`, while typed INI conversion/context flags and executed parity tests remain open.


## House alliance bitfield primitive

| Original source | Responsibility | Rust location / status |
|---|---|---|
| `CnCTDRAMapEditor/Model/House.cs` — `AlliesMask` | Signed `Int32` alliance bits, checked IDs 0–31, ascending set-bit enumeration. | `crates/map-editor-model/src/allies_mask.rs` implements the raw bitfield and deterministic iterator with unit tests. `AlliesMaskTypeConverter`, map-house name resolution, House records, and INI integration remain outstanding; this is not complete House serialization parity. |


## TD/RA HouseType catalogs — 6U-B-F.14

The pinned TD and RA static HouseType catalogs are compared in [the HouseType catalog audit](MAP_EDITOR/Utility/HouseType-Catalogs-6U-B-F.14.md). TD has 10 IDs (0–9), RA has 20 (0–19); TD BadGuy has separate unit/building colors and harv/mcv overrides. Their GetBasePlayer rules differ. Both variant HouseTypes.cs paths are now Rust-mapped to explicit arrays and variant rules in `map-editor-model::editor_house`; tests remain unexecuted. The shared HouseType.cs general-purpose API parity gaps are documented in [6U-B-F.18](MAP_EDITOR/Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md).


## House construction and effective defaults — 6U-B-F.15

[House construction and effective defaults](MAP_EDITOR/Utility/House-Construction-and-Defaults-6U-B-F.15.md) traces the Map constructor's concrete TD/RA House factory, shared constructor self-alliance initialization and the exact reflection-based SetDefault call. Common defaults are Enabled=true, MaxBuilding=150, MaxUnit=150, Edge="North", Credits=0; Allies retains its constructor self-bit. RA adds MaxInfantry=150, MaxVessel=150, TechLevel=99, IQ=5 and PlayerControl=false. The existing Rust AlliesMask is only a bitfield primitive; House records, catalogs, defaults and contextual codec remain unmapped. No tests were executed.


## Editor House model is separate from runtime HouseTypeClass — 6U-B-F.16

The existing `rts_core::house` module is the TD runtime `HouseTypeClass` / palette catalog, not the map-editor `HouseType` and editable `House` records. Keep these domains separate; see [Editor House model boundary](MAP_EDITOR/Utility/Editor-House-Model-Boundary-6U-B-F.16.md) for the concrete field/semantic comparison and required adapter boundary. The editor module still needs explicit TD/RA catalogs, common/RA House fields and contextual AlliesMask serialization. No mapping or tests are claimed.


## Editor House model and contextual alliance conversion — 6U-B-F.17

The separate editor-domain implementation is in [editor_house.rs](../../crates/map-editor-model/src/editor_house.rs) and is integrated into MapDocument. It defines the 10-entry TD and 20-entry RA catalogs, named team colors, TD BadGuy harv/mcv overrides, variant-specific GetBasePlayer rules, common House defaults, RA-only fields, self-alliance, and ordered active-map AlliesMask conversion. The existing rts-core runtime HouseTypeClass remains a distinct domain. Code and six focused tests are authored; tests have not been executed, so no Tested/Complete status is claimed.


### Inventory status transition — 6U-B-F.17

The exact source paths `CnCTDRAMapEditor/TiberianDawn/HouseTypes.cs` and `CnCTDRAMapEditor/RedAlert/HouseTypes.cs` are now Rust-mapped to `crates/map-editor-model/src/editor_house.rs`. Their static catalog data and variant-specific GetBasePlayer behavior have concrete integrated Rust implementations. Tests are authored but unexecuted; no Tested or Complete status is claimed. The shared HouseType.cs, shared House.cs and concrete House subclass source paths remain Body reviewed pending their remaining compatibility/serialization work.


## House section serialization context matrix — 6U-B-F.19

See [the pinned-source context matrix](MAP_EDITOR/Utility/House-Serialization-Context-Matrix-6U-B-F.19.md). House contexts are TD parse/write false/false and RA true/true. Basic/Map/Steam have a different RA save policy (parse true, write false). Section presence controls Enabled; disabled and negative-ID Houses are omitted on save. Rust active-map AlliesMask helpers exist, but no typed INI section codec or plugin load/save integration calls them yet.


| CnCTDRAMapEditor/Model/House.cs, RedAlert/House.cs, TiberianDawn/House.cs | Shared House fields, RA-only fields, contextual AlliesMask conversion, section parse/write and Enabled exclusion | crates/map-editor-model/src/editor_house.rs and house_ini_codec.rs; MapDocument section extraction/writing integrated. Full GamePlugin file/container lifecycle and .NET converter differential parity remain outstanding. |

## House INI typed codec comparison — 6U-B-F.21

See [House INI codec source comparison](MAP_EDITOR/Utility/House-INI-Codec-Source-Comparison-6U-B-F.21.md). The typed Rust codec covers the known common and RA-only House fields and is integrated with MapDocument section extraction/writing. It is not the generic TypeDescriptor codec or full TD/RA file/container coordinator. Its tests are authored, not executed; no Tested/Complete status is claimed.


House codec follow-up: Boolean parsing now trims only the true/false converter path and leaves yes/no fallback untrimmed, matching the pinned TypeDescriptor/FormatException behavior. Regression test is authored but unexecuted.


## House codec failure and context boundary — 6U-B-F.22

The Rust House codec is a concrete typed implementation but its map-level section integration remains non-transactional: parse extracts before conversion (failed sections remain extracted and earlier mutations persist); write inserts the section before fallible conversion (empty/partial output can remain). The four codec/MapDocument entry points currently omit the upstream operation/variant context. Preserve TD parse/write `FractionalPercentages=false` and RA parse/write `true` in a typed boundary. See [House codec failure semantics — 6U-B-F.22](MAP_EDITOR/Utility/House-Codec-Failure-Semantics-6U-B-F.22.md). These are source/code-inspection findings; tests are not executed.


## Red Alert aircraft tick orchestration (partial)

| Original file | Original responsibility | Current Rust location / status |
|---|---|---|
| `REDALERT/AIRCRAFT.CPP::AircraftClass::AI` | Source-ordered per-tick orchestration around base FootClass AI, mission commencement, rotation/movement, marking, sighting, landing/takeoff transitions, redraw and edge-of-world handling. | `rts-core::red_alert_aircraft_helpers::aircraft_ai_tick_plan` models operation order and early-return gates. It is a pure plan, not a live AircraftClass scheduler or implementation of delegated engine callbacks. See [REDALERT/AIRCRAFT.CPP audit](REDALERT/AIRCRAFT.CPP.md). |


| `REDALERT/AIRCRAFT.CPP::AircraftClass::Rotation_AI` | Primary/secondary facing rotation, fixed-wing facing copy and redraw marks. | Facing primitives exist; live aircraft rotation/mark callback integration is not mapped. See [RA aircraft audit](REDALERT/AIRCRAFT.CPP.md#delegated-ai-tick-operations--run-15-2026-12-26). |
| `REDALERT/AIRCRAFT.CPP::AircraftClass::Movement_AI` | NavCom/mission repair, speed gate, ground versus airborne Mark/Physics order. | Existing tick plan does not execute Physics or the distinct Mark lifecycle; host callback adapter remains required. |
| `REDALERT/AIRCRAFT.CPP::AircraftClass::Edge_Of_World_AI` | Retreat-only out-of-radar cargo detach, evacuation/team flags, stun and self-delete; in-radar lock. | No live radar/ownership/detach/delete mapping. Self-deletion must be a terminal tick outcome. |
| `REDALERT/AIRCRAFT.CPP::AircraftClass::Look` / `In_Which_Layer` | Ground sight-range override and fixed-wing top-layer rule. | `uses_top_layer` covers the layer predicate; sight service and AI gate remain unintegrated. |
| `REDALERT/AIRCRAFT.CPP::AircraftClass::Assign_Destination` | NavCom equality early return, takeoff transition and base destination delegation. | `destination_assignment_plan` models part of the decision; actual FootClass mutation remains external. |
| `REDALERT/AIRCRAFT.CPP::AircraftClass::Overlap_List` | Standard/Badger lists, grounded fallback and conditional PARTIAL shape spill. | `overlap_offsets` covers static lists/fallback; PARTIAL shape-dimension branch remains unmapped. |


| `REDALERT/AIRCRAFT.CPP::Process_Take_Off` / `Process_Landing` | Exact fixed-wing and rotorcraft height-stage state transitions, speed/facing changes and completion returns. | `process_take_off` / `process_landing` produce pure action plans. Fixed-wing takeoff's return-true-with-`IsTakingOff`-still-set quirk is preserved. Side effects remain caller-owned. |
| `REDALERT/AIRCRAFT.CPP::Landing_Takeoff_AI` | Door gate, old/new layer transition, per-pixel altitude steps, fixed-wing touchdown destruction, blocked rotorcraft landing correction, map remove/submit, tether/radio/sight side effects and early returns. | `landing_takeoff_ai` returns ordered effects and preserves major branch order. It uses a ground/non-ground layer boundary and caller-supplied snapshots; live Map/Radio/Mark/Damage integration and full FootClass layer contract remain open. |


| `REDALERT/FLY.CPP` and `TIBERIANDAWN/FLY.CPP` — `FlyClass::Physics` | Stateful SpeedAccum, pixel-quantized Coord_Move, no-op detection, HIGH_COORD_MASK rollback and ImpactType. | `rts-core::fly::FlyState::physics` is a concrete stateful helper; live AircraftClass/engine integration and executed differential tests remain open. |
| `REDALERT/FLY.CPP::FlyClass::Fly_Speed` | Q16.16 `fixed(speed, 256)` then rounded fixed-to-unsigned conversion. | `FlyState::fly_speed_red_alert`; source-derived helper, tests authored but unexecuted. `effective_flight_speed` is a different AircraftClass adjustment. |
| `REDALERT/FOOT.CPP::FootClass::Mark` / `TECHNO.CPP::TechnoClass::Mark` | PARTIAL normalization, Map pick-up/place-down, overlap/occupy refresh and tether redraw. | Ordering plan only; live callbacks absent. |
| `REDALERT/OBJECT.CPP::ObjectClass::In_Which_Layer` | Ground/top threshold; aircraft fixed-wing override is top for any positive Height. | Confirms Boolean ground/non-ground is sufficient for this aircraft path. |

| `TIBERIANDAWN/FLY.CPP::FlyClass::Fly_Speed` | 8-bit `Fixed_To_Cardinal(maximum, speed)`: low-32-bit product, +0x80, high-byte saturation, >>8. | `FlyState::fly_speed_tiberian_dawn`; corrected in Run 18. TD pointer fixups and object integration remain open. |

| `REDALERT/MAP.CPP::MapClass::Pick_Up/Place_Down/Overlap_Up/Overlap_Down` | Footprint/layer gates, 32-offset list copies, cell bounds checks, occupancy-before-overlap ordering and redraw/recalc side effects. | No runtime map occupancy/overlap implementation; `rts-core::map::MapDimensions` is geometry only. |
| `REDALERT/CELL.CPP::CellClass::Occupy_Down/Up` | Linked occupant chain, building append rule, radar/reveal effects and special occupancy bits. | No occupant-chain or reveal/radar parity implementation. |
| `REDALERT/CELL.CPP::CellClass::Overlap_Down/Up` | Fixed 6/10-slot overlap list, duplicate suppression, building eviction and first-match removal. | No overlap-slot parity implementation; full protected-slot building case is a source-confirmed no-insert branch. |
| `REDALERT/COORD.CPP::Coord_Move/Move_Point` | 16-bit distance ABI, packed coordinate halves, 256-entry signed trig tables and coordinate delta calculation. | `rts-core::coordinate` implements table-driven movement; FlyState narrows quantized distance to u16. Tests not executed. |
| `REDALERT/COORDA.ASM` / `TIBERIANDAWN/COORDA.ASM` | Variant-specific fixed-point conversion ABI: RA 16.16/no high-byte saturation; TD 8.8/high-byte saturation. | Variant-specific FlyState speed helpers; TD correction is source-derived. Differential tests not executed. |
| `REDALERT/COORDA.h` / `TIBERIANDAWN/COORDA.h` | Shared prototypes/commented 8.8 contract; active RA assembly differs at 16.16. | Preserve per-variant assembly behavior; do not treat the shared comment as RA implementation authority. |


## Red Alert object heap persistence — Run 20

| Original source | Observed contract | Rust mapping / evidence |
|---|---|---|
| `REDALERT/HEAP.H::TFixedIHeapClass<T>` | Typed facade over `FixedIHeapClass`; exposes typed allocation/free, active `Ptr`, bounds-checked `Raw_Ptr`, Save/Load and pointer-code hooks. | No fixed indexed object heap/save-image equivalent established. |
| `REDALERT/HEAP.CPP::TFixedIHeapClass<T>::Save` | Writes active count, then each object's physical heap index and exactly `sizeof(T)` raw bytes. | FlyState scalar fields must be represented in a compatible explicit codec if Rust save parity is pursued; no mapping yet. |
| `REDALERT/HEAP.CPP::TFixedIHeapClass<T>::Load` | Reads count/index, activates the indexed slot, reads raw object bytes, then invokes `T(NoInitClass())` in-place. | Confirms RA FlyClass scalar bytes are restored before the NoInit constructor; constructor must not overwrite them. No executed round-trip test. |
| `REDALERT/SAVELOAD.CPP::Put_All/Code_All_Pointers/Decode_All_Pointers` | Saves Aircraft heap in object sequence; pointer coding precedes raw serialization; pointer decoding follows object-heap loading, with Houses decoded before other object arrays. | No Rust object graph pointer-code / save restore pipeline. |


## Object heap mapping — Run 21

| Original source | Responsibility | Rust mapping / evidence |
|---|---|---|
| `REDALERT/HEAP.CPP`, `REDALERT/HEAP.H` | Fixed block allocator, active pointer order, raw object heap serialization and pointer traversal. | `crates/rts-core/src/heap.rs`: `FixedHeap`, `FixedIndexHeap`, stable `HeapHandle`, RA raw codec and active visitor. Concrete mapping; safety checks intentionally reject malformed count/index/short payload; tests authored, not executed. |
| `TIBERIANDAWN/HEAP.CPP`, `TIBERIANDAWN/HEAP.H` | Fixed block allocator, active pointer order, per-object FileClass Save/Load and pointer traversal. | `crates/rts-core/src/heap.rs`: same heap core plus callback-based TD codecs. Structural mapping exists; object-level serialization/fixup parity remains open. |


## Aircraft object persistence — Run 22

| Original source | Verified responsibility | Rust mapping / evidence |
|---|---|---|
| `REDALERT/AIRCRAFT.H` | Declares `AircraftClass : FootClass, FlyClass`, public state and AI/query operations, `Load(Straw&)` and `Save(Pipe&) const`; pointer-fixup methods are inherited from FootClass, not redeclared here. | Header reviewed only. No concrete aircraft object codec or live object-graph fixup implementation is established. |
| `TIBERIANDAWN/AIRCRAFT.H` | Declares `AircraftClass : FootClass, FlyClass`, distinct public/private state, `Load(FileClass&)`, `Save(FileClass&)`, and explicit virtual Code_Pointers/Decode_Pointers overrides. | Header reviewed only. Override definitions/call resolution and a concrete Rust aircraft snapshot remain open. |
| `REDALERT/HEAP.CPP::TFixedIHeapClass<T>::Save/Load` | Serializes each active object as physical slot index + raw `sizeof(T)` image. The object-level `ptr->Load(file)` call is commented out. | Do not route this path through the RA AircraftClass Pipe/Straw methods without evidence; an explicit stable Rust record is required for portability. |
| `TIBERIANDAWN/HEAP.H::TFixedIHeapClass<T>::Save/Load` | Serializes active count + slot index, then dispatches to each object's `Save(FileClass&)` / `Load(FileClass&)`; propagates callback failure. | A per-object codec boundary is appropriate, but aircraft callback bodies and pointer transforms still need complete tracing. |
| `REDALERT/SAVELOAD.CPP`, `TIBERIANDAWN/SAVELOAD.CPP` | Global object ordering includes Aircraft; both Code_All_Pointers and Decode_All_Pointers traverse Aircraft. Houses decode before other object arrays. TD checks heap call results; RA load sequence shown does not check each individual heap return at the call site. | No Rust global save graph / ordered pointer-fixup pipeline. Existing heap and FlyState helpers are not a complete aircraft persistence mapping. |

### Important evidence boundary

The RA raw-object statement applies to the instantiated fixed-index heap path, not every method named Save/Load on AircraftClass. The RA header's Pipe/Straw methods remain declarations whose use must be established independently. Likewise, TD's explicit AircraftClass pointer override declarations are not proof of their definitions; the complete TD AIRCRAFT.CPP body does not contain matching definitions. Continue by locating definitions and tracing base-class pointer fields and member-specific transformations. No save fixture was executed.


## Aircraft pointer-fixup boundary — Run 23

See [the Run 23 pointer-fixup trace](AIRCRAFT-POINTER-FIXUP-Run23.md). The heap's active-object virtual dispatch and global Houses-before-other-objects decode order are established. The actual TD AircraftClass override definitions and concrete base-class member transformations were not located in the inspected Aircraft/Foot/Techno/Object/Radio translation units. Existing Rust heap and FlyState primitives are not a complete object-graph mapping. No Rust-mapped or Tested promotion is justified.
