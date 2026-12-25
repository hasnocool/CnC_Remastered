# Original C# map editor source guide

The original editor is under `CnCTDRAMapEditor/`. It is a separate C# Windows Forms application, not part of either game's C++ runtime DLL.

## Major areas

| Folder | Responsibility (high-level; detailed audit pending) |
|---|---|
| `Controls/` | Reusable UI controls for map panels, settings, object/terrain properties, and editor widgets. |
| `Dialogs/` | Modal workflows such as map creation/settings, team types, and Steam-related dialogs. |
| `Model/` | Editor-side map/scenario data model. |
| `RedAlert/` | Red Alert-specific editor integration and rules. |
| `TiberianDawn/` | Tiberian Dawn-specific editor integration and rules. |
| `Tools/` | Editing tools and user operations on map content. |
| `Utility/` | Shared editor helpers. |
| `Interface/` | Editor interface abstractions. |
| `Render/` | Map drawing/preview support. |
| `Properties/` and `Resources/` | Application settings, embedded resources, and generated metadata. |
| `Steamworks.NET/` | Steamworks interop/wrapper code included by the editor. |

## Documentation rule

Designer-generated files and resource files still receive a role description, but they should not be treated as handwritten game logic. For each handwritten editor class, document its events, data model, user interactions, and serialization effects.

The editor's data model should be compared with the game runtime's map classes; do not assume the editor model exactly matches the runtime object graph.


## Plugin, serialization, and Workshop boundary

The common host contract is [IGamePlugin.cs](IGamePlugin.cs.md). Its concrete implementations are game-specific:

- [Red Alert GamePlugin](RedAlert/GamePlugin.cs.md) — complete 1,774-line body review: INI/MEG/PGM dispatch, every section reader/writer, object placement, validation, LCW MapPack/OverlayPack, preview/JSON and disposal.
- [Tiberian Dawn GamePlugin](TiberianDawn/GamePlugin.cs.md) — paired INI/BIN data, per-cell two-byte binary map records, and TD-specific team/trigger records; full-body audit is the next serializer tranche.
- [Shared INI utility](Utility/INI.cs.md) — case-insensitive ordered sections, reflection converters, and unknown-section preservation.
- [SteamSection](SteamSection.cs.md), [SteamworksUGC](Utility/SteamworksUGC.cs.md), and [SteamDialog](Dialogs/SteamDialog.cs.md) — Workshop metadata, callback state machine, and publish UI.
- [Serialization contract comparison](Serialization-Contract.md) — exact cross-variant differences and required parity tests.

The current Rust map-editor-model crate is still an initial document model. It does not yet implement either C# game plugin, the INI codec, the TD binary sidecar, the RA LCW map sections, or Workshop integration.



## House model and variant-specific state

- [TD and RA House subclass bodies — 6U-B-F.13](Utility/Variant-House-Subclasses-6U-B-F.13.md) documents the complete concrete subclass bodies, RA-only fields, reflection-based construction and the unresolved `SetDefault()` dependency. The shared [House/Allies codec guide](Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md) covers the base record and signed alliance mask.

## Tool windows and placement controls

The tool-window layer is now documented in [Tools/Dialogs](Tools/Dialogs/README.md), with individual guides for CellTriggersToolDialog, GenericToolDialog, ObjectToolDialog, ResourcesToolDialog, TemplateToolDialog, TerrainToolDialog, and WaypointsToolDialog. [TypeComboBox](Controls/TypeComboBox.cs.md) documents the owner-drawn type/thumbnail selector. [PlacementTools](Tools/PlacementTools.md) documents the CellTriggersTool and WaypointsTool event, model-mutation, and undo paths.

The GenericToolDialog designer has a resource-manager type mismatch that can null its missing-thumbnail fallback; the issue and regression-test requirement are recorded in the source guide. The tool windows share one persisted location setting and currently save synchronously on every move event. These UI details are not implemented by the current portable map-editor-model crate.


## Property editing and selector controls

- [ObjectProperties](Controls/ObjectProperties.cs.md) — Infantry, Unit, and Building property binding, dirty tracking, mock-object isolation, and popup lifecycle.
- [PropertiesComboBox](Controls/PropertiesComboBox.cs.md) — nested dropdown AutoClose coordination.
- [TypeItem<T>](TypeItem.cs.md) — display-name/value adapter for typed selector entries.
- [Object property editing overview](Controls/ObjectPropertyEditing.md) — control relationships and porting findings.
- [TerrainProperties](Controls/TerrainProperties.cs.md) — terrain trigger binding and the unwired dirty-notification handler.
- [NavigationWidget](Widgets/NavigationWidget.cs.md) — mouse-to-cell/subpixel conversion and pan state.


## Viewport and utility controls

- [MapPanel](MapPanel.cs.md) — source camera contract and incremental invalidation; Rust MapCamera/MapCanvas now provide aspect-fit transforms, 1..8 cursor-anchored zoom, middle-button pan and visible-cell culling. Overlapper invalidation and pre/post tool render lifecycle remain outstanding.
- [MapPanel designer/resources](MapPanel.Designer.cs.md) — component-only designer and the single Boolean tray metadata entry.
- [ImageTooltip](Controls/ImageTooltip.cs.md) — owner-drawn image tooltip and aspect-ratio behavior.
- [MenuButton](Controls/MenuButton.cs.md) — split-button menu dispatch and rendering.


## Map aggregate and spatial model contracts

- [Map model contracts](MapModel-Contracts.md) — Map aggregate ownership, cell indexing, occupancy masks, overlap closure, update batching, derived resource/wall icons, building bibs, and clone semantics.
- [Map.cs](Map.cs.md) — full local Map aggregate method bodies and event wiring.
- [MapSection.cs](MapSection.cs.md) — theatre conversion, map bounds fields, and property notifications.
- [CellMetrics.cs](CellMetrics.cs.md) — row-major coordinates, adjacency, and clipping.
- [CellGrid.cs](CellGrid.cs.md) — generic evented cell storage and enumeration.
- [OccupierSet.cs](OccupierSet.cs.md) — mask-based object occupancy and event order.
- [OverlapperSet.cs](OverlapperSet.cs.md) — rectangle overlap index and transitive closure.
- [Template.cs](Template.cs.md) — per-cell template instance; distinct from multi-cell TemplateType.IconMask.

The current Rust map-editor-model crate covers only the document/layer/waypoint foundation and part of CellMetrics. It does not yet reproduce the C# aggregate's occupancy, overlap, trigger, bib, batching, invalidation, or typed catalog behavior. Source-body review does not establish parity.


## Remaining map/scenario model records

- [CellTrigger](CellTrigger.cs.md) — per-cell trigger-name reference and its separate cleanup behavior.
- [Overlay](Overlay.cs.md) and [Smudge](Smudge.cs.md) — placed overlay/smudge records, icon/data/tint fields, and type-catalog boundary.
- [Waypoint](Waypoint.cs.md) — named waypoint, player-start flag, nullable cell, and partial Rust coordinate mapping.
- [Trigger](Trigger.cs.md) — trigger event/action pairs, defaults, deep clone, and Building reference cleanup.
- [TeamType](TeamType.cs.md) — team composition, byte-sized limits, mission sequence, and mixed clone semantics.
- [Tiberian Dawn mission catalogues](TiberianDawn/MissionTypes.cs.md) and [TD team mission catalogues](TiberianDawn/TeamMissionTypes.cs.md); [Red Alert mission catalogues](RedAlert/MissionTypes.cs.md) and [RA team mission catalogues](RedAlert/TeamMissionTypes.cs.md) preserve each source array's exact ordering.

See [Map model contracts](MapModel-Contracts.md) for how these records participate in the Map aggregate. Their source bodies are reviewed, but no Rust parity is claimed.


## Type definitions and variant catalogs

The model's definition/catalog layer is now documented separately from placed map instances:

- [Type catalog contracts](TypeCatalog-Contracts.md) — ten definition classes, exact IDs/flags, mask and overlap differences, image initialization, equality behavior, and Rust gaps.
- [Type catalog interfaces](TypeCatalog-Interfaces.md) — exact IBrowsableType, ICellOccupier, ICellOverlapper and ITechnoType declarations.
- Per-file guides: [BuildingType](BuildingType.cs.md), [DirectionType](DirectionType.cs.md), [HouseType](HouseType.cs.md), [InfantryType](InfantryType.cs.md), [OverlayType](OverlayType.cs.md), [SmudgeType](SmudgeType.cs.md), [TemplateType](TemplateType.cs.md), [TerrainType](TerrainType.cs.md), [TheaterType](TheaterType.cs.md), and [UnitType](UnitType.cs.md).

### TD/RA static registries — Tranches 6R and 6S-A/B

- [6R registry comparison](Variant-Registry-Catalogs.md) — directions, houses, infantry and units.
- [6S-A catalog comparison](Variant-Static-Catalogs-6S-A.md) — buildings, overlays and smudges.
- [6S-B terrain/theatre comparison](Variant-Terrain-Theater-Catalogs-6S-B.md) — masks, theatre restrictions, ordered tilesets and TD duplicate theatre-ID anomaly.
- RA: [DirectionTypes](RedAlert/DirectionTypes.cs.md), [HouseTypes](RedAlert/HouseTypes.cs.md), [InfantryTypes](RedAlert/InfantryTypes.cs.md), [UnitTypes](RedAlert/UnitTypes.cs.md), [BuildingTypes](RedAlert/BuildingTypes.cs.md), [OverlayTypes](RedAlert/OverlayTypes.cs.md), [SmudgeTypes](RedAlert/SmudgeTypes.cs.md), [TerrainTypes](RedAlert/TerrainTypes.cs.md), [TheaterTypes](RedAlert/TheaterTypes.cs.md).
- TD: [DirectionTypes](TiberianDawn/DirectionTypes.cs.md), [HouseTypes](TiberianDawn/HouseTypes.cs.md), [InfantryTypes](TiberianDawn/InfantryTypes.cs.md), [UnitTypes](TiberianDawn/UnitTypes.cs.md), [BuildingTypes](TiberianDawn/BuildingTypes.cs.md), [OverlayTypes](TiberianDawn/OverlayTypes.cs.md), [SmudgeTypes](TiberianDawn/SmudgeTypes.cs.md), [TerrainTypes](TiberianDawn/TerrainTypes.cs.md), [TheaterTypes](TiberianDawn/TheaterTypes.cs.md).

Eighteen registry bodies (nine classes per variant) are Body reviewed. TD TemplateTypes declarations IDs0–215 are fully catalogued; RA declarations IDs0–223 are catalogued. Both files remain Partially reviewed pending full initialization, dependency, consumer and serializer parity. Initialization parity/tests are not claimed.


The ten definition bodies are Body reviewed; the four small interfaces are Header reviewed. No complete typed Rust map-editor catalog mapping or parity tests are claimed; partial engine-side template asset metadata is documented in the latest tranche.


### TemplateTypes — Tranche 6S-C-A (partial)

- [TD IDs0–31](TiberianDawn/TemplateTypes-6S-C-A.md) · [RA IDs0–31](RedAlert/TemplateTypes-6S-C-A.md) · [catalog/model/tool/serialization comparison](Variant-TemplateTypes-6S-C-A.md).

Both registries remain Partially reviewed; TD total216 and RA total401, with IDs32+ open. No Rust mapping/tests.

### TemplateTypes — Tranche 6S-C-B

- [TD IDs32–63](TiberianDawn/TemplateTypes-6S-C-B.md) · [RA IDs32–63](RedAlert/TemplateTypes-6S-C-B.md) · [comparison](Variant-TemplateTypes-6S-C-B.md).

Cumulative slices0–63 documented per variant. TD216, RA401 total; IDs64+ remain open. No Rust mapping/tests.


### TemplateTypes — Tranche 6S-C-C

- [TD IDs64–95](TiberianDawn/TemplateTypes-6S-C-C.md) · [RA IDs64–95](RedAlert/TemplateTypes-6S-C-C.md) · [comparison](Variant-TemplateTypes-6S-C-C.md).

Cumulative catalog declaration coverage IDs0–95 (TD216/RA401 totals); both remain Partially reviewed, IDs96+ and parity open.


### TemplateTypes — Tranche 6S-C-D

- [TD IDs96–127](TiberianDawn/TemplateTypes-6S-C-D.md) · [RA IDs96–127](RedAlert/TemplateTypes-6S-C-D.md) · [comparison](Variant-TemplateTypes-6S-C-D.md).

Cumulative declaration coverage is IDs0–127 (TD216/RA401 total); both inventory rows remain Partially reviewed. TD's slice is Road4–Road35. RA's slice includes ShoreCliff38, boulders, patches, rivers and falls. RA Boulder4–6 and Patch15 declare 0×0 dimensions; the Map.InitTheater/TemplateType.Init source path requests a zero-sized Bitmap, with runtime exception still untested. No editor catalog Rust mapping or parity tests.


### TemplateTypes — Tranche 6S-C-E

- [TD IDs128–159](TiberianDawn/TemplateTypes-6S-C-E.md) · [RA IDs128–159](RedAlert/TemplateTypes-6S-C-E.md) · [comparison](Variant-TemplateTypes-6S-C-E.md).

Cumulative declaration coverage is IDs0–159 (TD216/RA401 total). TD's range covers roads and two theatre-specific river groups; RA covers Falls2a, fords, bridges and slopes. All entries use the None flag through the verified constructor overload. Both registry paths remain Partially reviewed; IDs160+ and full initializer/consumer/serializer parity remain open.


### TemplateTypes — Tranche 6S-C-F

- [TD IDs160–191](TiberianDawn/TemplateTypes-6S-C-F.md) · [RA IDs160–191](RedAlert/TemplateTypes-6S-C-F.md) · [comparison](Variant-TemplateTypes-6S-C-F.md).

Cumulative coverage is IDs0–191 (192/216 TD and 192/401 RA). TD combines River25, fords/falls, bridges, Desert shores, Winter patches and Temperate/Winter shores; RA continues Slope26–38 then Road01–19, all Temperate/Snow. All entries use Flag=None. Both paths remain Partially reviewed; TD IDs192–215 and RA IDs192–400 plus full consumer/serializer parity remain open. No typed Rust editor catalog or parity tests are claimed.


### TemplateTypes — Tranche 6S-C-G

- [TD final IDs192–215](TiberianDawn/TemplateTypes-6S-C-G.md) · [RA IDs192–223](RedAlert/TemplateTypes-6S-C-G.md) · [comparison](Variant-TemplateTypes-6S-C-G.md).

TD declaration enumeration is complete (216/216). RA coverage is 224/401. TD IDs192–215 are Desert Shore40–63; RA IDs192–215 are Road20–43 and IDs216–223 are Rough01–08. All entries use Flag=None; TD is Desert-only and RA is Temperate/Snow. Both rows remain Partially reviewed until dependencies, initialization, consumers and GamePlugin serializers are fully audited. No typed Rust catalogue or parity tests are claimed.

## Template registry declaration audit

The declaration catalogue covers all216 Tiberian Dawn IDs and all401 Red Alert IDs; both C# registry source bodies are reviewed. The latest RA 6S-C-J guide records GSTR0009–0011, LWAL0001–0027 and STRP0001–0002, all 1×1 Interior-only. This is metadata enumeration, not proof of tile payload availability or full C# editor parity. Rust has partial asset metadata and ICON-set resolution; both registry source rows remain Partially reviewed until implementation bodies, consumers, theatre initialization and serializers are fully audited.


### TemplateTypes — Tranche 6S-C-I

- [RA IDs256–287](RedAlert/TemplateTypes-6S-C-I.md) · [TD/RA comparison](Variant-TemplateTypes-6S-C-I.md).

Cumulative declaration enumeration is TD216/216 and RA288/401. RA IDs256–287 are ARRO0004–0015, FLOR0001–0007, GFLR0001–0005 and GSTR0001–0008; every entry is 1×1, Interior-only and Flag=None. Both registry files remain Partially reviewed pending full initialization, consumers, plugin serialization and complete editor-type parity. Rust has partial source-derived asset metadata and ICON-set resolution for these IDs, but not the C# dimensions/flags/IconMask/Thumbnail/UI behavior. Next RA range: IDs288–319.


### TemplateTypes — Tranche 6S-C-J

- [RA IDs288–319](RedAlert/TemplateTypes-6S-C-J.md) · [TD/RA comparison](Variant-TemplateTypes-6S-C-J.md).

Cumulative declaration enumeration is TD216/216 and RA320/401. IDs288–319 are GSTR0009–0011, LWAL0001–0027 and STRP0001–0002; every entry is 1×1, Interior-only and Flag=None. Both C# registry paths remain Partially reviewed. Rust's source-derived asset catalog matches these 32 IDs/stems/theatre masks, but it lacks the C# dimensions, flags, IconMask/Thumbnail lifecycle and TemplateTool UI. Rust RA metadata currently omits C# ID400 AntHill; the pinned C++ `FIXIT_ANTS` macro/build contract needs reconciliation. Raw TD/RA decoders exist, but their atlas builders currently pass null-cell sentinels into catalog lookup. See [Serialization-Contract.md](Serialization-Contract.md). Next RA range: IDs320–351.


### TemplateTypes — Tranche 6S-C-K

- [RA IDs320–351](RedAlert/TemplateTypes-6S-C-K.md) · [TD/RA comparison](Variant-TemplateTypes-6S-C-K.md).

Cumulative declaration coverage is TD216/216 and RA352/401. RA IDs320–328 are STRP0003–0011; IDs329–350 are WALL0001–0022; ID351 is WALL0023 with a 2×2 footprint. All 32 are Interior-only and Flag=None. Rust asset metadata matches IDs/stems/theatre masks but does not model the C# dimensions, flags, IconMask/Thumbnail lifecycle or TemplateTool placement contract. Both TemplateTypes inventory rows remain Partially reviewed. Next RA range: IDs352–383.


### TemplateTypes — Tranche 6S-C-L

- [RA IDs352–383](RedAlert/TemplateTypes-6S-C-L.md) · [TD/RA comparison](Variant-TemplateTypes-6S-C-L.md).

Cumulative declaration enumeration is TD216/216 and RA384/401. IDs352–377 are Interior-only walls with 2×2, 2×3, 3×2 or 3×3 icon grids. IDs378–383 are Temperate/Snow-only bridges with footprints from 5×1 to 5×5. All use Flag=None. Rust asset metadata matches the 32 IDs, stems and theatre masks but still omits the C# dimensions, flags and runtime IconMask/Thumbnail contract. Bridge placement is per-cell and the RA MapPack stores each cell's type/icon pair. Both TemplateTypes sources remain Partially reviewed. Next range: IDs384–400.


## Final TemplateTypes tranche — 6S-C-M

[RA IDs384–400](RedAlert/TemplateTypes-6S-C-M.md) · [comparison](Variant-TemplateTypes-6S-C-M.md) · [RA body](RedAlert/TemplateTypes.cs.md) · [TD body](TiberianDawn/TemplateTypes.cs.md).

Coverage is TD216/216 and RA401/401. Both registry files are Body reviewed; consumer parity and Rust mapping remain open. AntHill ID400 is4×3, Temperate-only and enabled by the pinned unconditional FIXIT_ANTS definition. Rust omits ID400 and has row-stride64/empty-value0 mismatches against C++128/65535. See [build guide](../REDALERT/DEFINES.H.md) and [TemplateClass audit](../REDALERT/TEMPLATE.CPP.md).

## Complete Red Alert GamePlugin source review — 6T-A

[RedAlert/GamePlugin.cs.md](RedAlert/GamePlugin.cs.md) documents all 1,774 lines of the pinned RA plugin: construction, New, INI/BIN/MEG/PGM dispatch, every LoadINI and SaveINI section, object placement, validation, preview/JSON, LCW framing, Map update batching, MainForm callers and disposal.

The Rust RA MapPack decoder preserves raw `0xFFFF/0xFF` null sentinels and validates framing, but `TemplateAssetProvider::build_ra_terrain_atlas` currently attempts to load every raw template ID, including `0xFFFF`. Normalize at the semantic atlas boundary; Clear ID0 must remain distinct. No runtime failure or test execution is claimed. The TD GamePlugin body remains the next audit.

## Complete Tiberian Dawn GamePlugin source review — 6T-B

[TD GamePlugin body guide](TiberianDawn/GamePlugin.cs.md) documents all 1,345 lines: TD registries/map construction, movie enumeration, all INI section readers/writers, occupancy rules, validation, interleaved BIN, MEG/PGM, TGA/JSON, events and disposal. TD BIN is interleaved type/icon bytes per row-major cell with FF/FF null; do not reuse RA's type-plane/icon-plane LCW MapPack. TD and RA LoadINI both bracket updates without finally protection. Neither plugin is Rust-mapped or tested.


## Shared INI codec and placed records — 6T-C-A

[Utility/INI.cs.md](Utility/INI.cs.md) covers the complete ordered INI parser, reflection section codec and diff model. [Terrain.cs.md](Terrain.cs.md) records the typed terrain occupier/overlapper contract. The Rust document model currently stores numeric layer IDs, not equivalent typed placed records or the INI codec. See the [cross-reference](../03-rust-port-cross-reference.md) and [serialization contract](Serialization-Contract.md).


## MainForm designer, resources and settings — 6U-A

- [MainForm.Designer.cs](MainForm.Designer.cs.md): complete generated control tree, properties, event wiring and disposal; Header reviewed.
- [MainForm.resx](MainForm.resx.md): 11 toolbar bitmaps, form icon, four tray metadata records; Resource reviewed. Payload decoding/visual comparison remains open.
- [Settings contract](Settings-Contract.md): Quality, ToolDialogPosition and ShowInviteWarning; generated accessors Body reviewed, settings XML Resource reviewed. GenericToolDialog persists position synchronously on every move; Rust should debounce and write asynchronously.

Next: finish paired dialog/control designer and ResX audits, then Steamworks/native integration.


## Scenario settings controls — 6U-B-A

- [BasicSettings](BasicSettings.md): typed BasicSection bindings, TD/RA field split, movie selectors and SinglePlayer enablement.
- [BriefingSettings](BriefingSettings.md): Briefing text binding and single-control designer.
- [PlayerSettings](PlayerSettings.md): PropertyTracker-backed House settings and AlliesMask list-index semantics.

All three code-behind files are Body reviewed; all three designers are Header reviewed; all three ResX files are Resource reviewed (four headers, zero actual payload elements each). No Rust UI mapping or runtime test is claimed.


## Map setup dialogs — 6U-B-C

See Dialogs/MapSettingsDialog.cs.md for tree/panel, House.Enabled and Win32 checkbox behavior; see Dialogs/NewMapDialog.cs.md for TD/RA theater selection. NewMapDialog's selection state is implemented in map-editor-model/src/new_map.rs. The frontend and MainForm plugin lifecycle remain unported.


## Team and trigger scenario editing

- [TeamTypesDialog](Dialogs/TeamTypesDialog.cs.md) — staged team clones, virtual composition/mission grids, variant controls, designer and ResX.
- [TriggersDialog](Dialogs/TriggersDialog.cs.md) — TD/RA event/action editor, payload-specific selectors, designer and ResX.
- [Team/trigger transaction comparison](Dialogs/Team-Trigger-Dialog-Comparison.md) — MainForm OK/Cancel behavior, collection replacement ordering, name comparison and Rust gaps.

These are source reviews only. Rust team/trigger models, transaction integration, serializer round trips and runtime UI validation remain open.

- [ErrorMessageBox and InviteMessageBox](Dialogs/ErrorMessageBox-InviteMessageBox.md) — error-report clipboard behavior, invite warning checkbox/icon lifecycle, designers and empty ResX resources.


## Typed INI section conversion — 6U-B-F.6

See [INI typed section conversion and map context](Utility/INI-Section-Conversion-6U-B-F.6.md) for the exact TypeDescriptor conversion rules, MapContext flags, MapSection notifications, SteamSection field widths/defaults, and TD/RA plugin unknown-section retention contract. Typed Rust codecs and executed parity tests remain outstanding.


## BasicSection INI scalar conversion — 6U-B-F.7

See [BasicSection and INI scalar converters](Utility/BasicSection-INI-Scalar-Converters-6U-B-F.7.md) for shared BasicSection fields, attributes, converter gates, percentage semantics and synchronous PropertyChanged behavior. Variant-specific BasicSection files and typed Rust codecs remain open.


## Variant BasicSection extensions — 6U-B-F.8

See [Variant BasicSection extensions](Utility/Variant-BasicSection-6U-B-F.8.md) for TD BuildLevel and RA win-condition/Boolean flag fields, attributes, inherited notifications, serializer behavior and remaining Rust mapping requirements. Both variant source files are Body reviewed; no Rust mapping or executed tests are claimed.


## ExtensionMethods and BasicSection defaults — 6U-B-F.9

See [ExtensionMethods and BasicSection default initialization](Utility/ExtensionMethods-6U-B-F.9.md) for all helper bodies, reflection semantics, TD/RA plugin call sites and BasicSettings binding behavior. The source is Body reviewed; concrete Rust defaults/codecs and executed tests remain outstanding.


## BasicSection initialization and scenario serialization

[BasicSection load/save integration — 6U-B-F.10](Utility/BasicSection-Load-Save-Integration-6U-B-F.10.md) documents constructor default ordering and the asymmetric TD/RA MapContext flags: TD load=false, RA load=true, and both saves=false. It also records Player/BasePlayer normalization, extra-section preservation, PGM Steam omission and the RA NewINIFormat override. The existing Rust INI document model is not yet a typed scenario codec.


## MapContext, House, and alliance INI conversion — 6U-B-F.11

See [MapContext and house allies codec](Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md) for MapContext's service/provider behavior, AlliesMask bit ordering/range, HouseType name matching, Enabled serialization exclusion, TD/RA house parse/write contexts, and Map update-batch exception hazards. The original House.cs is Body reviewed; Rust mapping and tests remain open.


## House alliance bitfield

The shared `AlliesMask` primitive is implemented in `crates/map-editor-model/src/allies_mask.rs` as a signed 32-bit mask with source-range IDs 0–31 and ascending iteration. The contextual C# name converter and TD/RA House serialization are not yet implemented; see [the source-to-Rust cross-reference](../03-rust-port-cross-reference.md).


## TD and RA HouseType catalogs — 6U-B-F.14

See [HouseType catalog comparison](Utility/HouseType-Catalogs-6U-B-F.14.md) for both full ID/name catalogs, color mappings, TD BadGuy object overrides, reflection enumeration, equality behavior and variant-specific base-player rules. TD/RA static catalogs and variant rules are Rust-mapped in `map-editor-model::editor_house`; six tests are authored but unexecuted. Shared HouseType API gaps are tracked in [6U-B-F.18](Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md).


## House construction and effective defaults — 6U-B-F.15

See [House construction and effective defaults](Utility/House-Construction-and-Defaults-6U-B-F.15.md) for the exact Map constructor factory sequence, inherited/default property assignment, self-alliance retention and RA-specific effective defaults. `editor_house.rs` implements the common House record, RA settings, self-alliance and active-map AlliesMask name conversion. Typed INI integration and executed parity tests remain outstanding.


## Editor House model boundary — 6U-B-F.16

The existing `rts_core::house` module is a TD runtime HouseTypeClass/palette model, not the map-editor HouseType/House model. Keep a separate editor-domain record and catalog in `map-editor-model`; see [the boundary audit](Utility/Editor-House-Model-Boundary-6U-B-F.16.md). No editor House Rust mapping or parity tests are claimed.


## Editor House model and alliance codec — 6U-B-F.17

The editor-domain House catalog and record are implemented in [editor_house.rs](../../../crates/map-editor-model/src/editor_house.rs), exported by the crate and initialized in MapDocument using the active variant's source-ordered catalog. The module includes contextual AlliesMask name conversion. Six unit tests are authored but not executed; this is not yet a verified 1:1 serialization port.


The TD and RA HouseTypes.cs catalog files are now Rust-mapped to `map-editor-model::editor_house` (explicit source-order catalogs and variant-specific base-player rules). Six tests are authored but not executed; these paths are not Tested/Complete.


## Shared HouseType Rust parity boundary — 6U-B-F.18

See [HouseType Rust parity gaps](Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md) for the distinction between the now-integrated static TD/RA catalog adapter and the full public C# HouseType class contract. The two variant HouseTypes.cs files are Rust-mapped; the shared HouseType.cs remains Body reviewed pending general constructor/equality/hash/string parity decisions. No tests have been executed.


## House section serialization context matrix — 6U-B-F.19

[House serialization context audit](Utility/House-Serialization-Context-Matrix-6U-B-F.19.md) records TD/RA parse/write context flags, section-presence Enabled behavior, save filtering, reflection converter gates and the active-map AlliesMask contract. Rust model helpers are not yet wired into typed INI parse/save.


## House INI section codec — 6U-B-F.20

crates/map-editor-model/src/house_ini_codec.rs parses and writes shared House fields plus RA-only fields against the active ordered House catalog. MapDocument::load_house_sections extracts known House sections, enables present Houses after successful parsing and disables missing Houses; write_house_sections emits enabled Houses in catalog order. The codec omits Enabled and preserves unrelated keys in existing sections. This is a concrete partial mapping, not the complete TD/RA GamePlugin file/container lifecycle. Three tests are authored but unexecuted; no Tested/Complete status is claimed.

## House INI typed codec — 6U-B-F.21

See [House INI codec source comparison](Utility/House-INI-Codec-Source-Comparison-6U-B-F.21.md) for the exact generic converter gates, TD/RA context values, section-presence Enabled behavior, current typed field coverage and remaining integration/failure-path tests.


## House codec failure semantics and context — 6U-B-F.22

[House codec failure semantics](Utility/House-Codec-Failure-Semantics-6U-B-F.22.md) traces MapDocument section extraction/insertion order against the pinned reflection serializer and records the missing TD/RA operation context plus required failure-path tests.
