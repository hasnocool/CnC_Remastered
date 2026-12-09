# RedAlert/GamePlugin.cs — complete Red Alert editor plugin and scenario serializer

> **Audit status: Body reviewed.** The complete 1,774-line implementation was read at the pinned upstream commit, including every member, section reader/writer, validation branch, LCW helper, property-change handler and disposal method. This is source-review evidence only; Rust mapping, executed parity tests and retail fixtures remain separate.

- Upstream: https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs
- Pinned source blob: `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57`
- Source size: 79,464 characters; 1,774 lines
- Type: internal `MobiusEditor.RedAlert.GamePlugin : IGamePlugin`
- Shared contract: [IGamePlugin.cs](../IGamePlugin.cs.md)

## Purpose and dependencies

`GamePlugin` is the Red Alert-specific Windows Forms editor adapter. It owns a `Map`, optional preview `Bitmap`, dirty flag, preserved unknown INI sections, and the RA editor load/save pipeline. It is not the C++ runtime map class and exposes no asynchronous or streaming contract.

Dependencies include the editor interface/model/utility namespaces, Newtonsoft.Json, collections, component notifications, drawing, file/stream IO, LINQ, text building and Windows Forms. The implementation calls `Megafile`/`MegafileBuilder`, `INI`, `WWCompression`, `Map.GenerateMapPreview`, and the static TD/RA catalog classes.

## Complete member inventory

| Member | Source lines | Contract / role |
|---|---:|---|
| `movieTypes` | 32–159 | Ordered movie identifier list; starts with `x`; comments mark SHIPYARD, SIZZLE and SIZZLE2 as missing assets. |
| `technoTypes` | 161, 173–176 | Static `IEnumerable<ITechnoType>` from InfantryTypes followed by UnitTypes; used by TeamTypes class resolution. |
| `GameType` | 163 | Read-only property returning `GameType.RedAlert`. |
| `Map` | 165 | Read-only editor Map aggregate. |
| `MapImage` | 167 | Public read/private set Image; allocated only when requested. |
| `Dirty` | 169 | Public get/set flag; `New` sets true, MainForm clears after successful load/save. |
| `extraSections` | 171 | Unrecognized INI sections left after recognized sections are extracted; reinserted on save. |
| Static constructor | 173–176 | Builds the shared techno type lookup sequence. |
| `GamePlugin(bool mapImage)` / `GamePlugin()` | 178–213 | Initialize catalogs/map and optional map-sized bitmap; default overload delegates to true. |
| `New(string theater)` | 215–224 | Select theatre, set playable bounds, update base-player ownership, mark dirty. |
| `Load(path, fileType)` | 226–266 | File/container dispatch and string diagnostics. |
| `LoadINI(INI)` | 268–1150 | Complete INI section parsing and map reconstruction. |
| `Save(path, fileType)` | 1152–1220 | Validate and dispatch sidecar/package output. |
| `SaveINI(INI, fileType)` | 1222–1548 | Serialize every RA INI section plus MapPack and OverlayPack. |
| `SaveMapPreview(Stream)` / `SaveJSON(JsonTextWriter)` | 1550–1576 | TGA preview and Workshop JSON metadata. |
| `Validate()` | 1578–1658 | Object-count and waypoint limits; modal error on failure. |
| Property-change handlers | 1660–1682 | BasePlayer and Theater reactions. |
| `UpdateBasePlayerHouse()` | 1684–1694 | Assign BasePlayer to non-prebuilt buildings. |
| LCW helpers | 1696–1750 | Base64-framed LCW section compression/decompression. |
| `Dispose(bool)` / `Dispose()` | 1752–1770 | Idempotently dispose optional MapImage. |

No nested types are declared in this file.

## Construction and new-map behavior

The static constructor builds `technoTypes` from all InfantryTypes followed by UnitTypes. The instance constructor creates player-start waypoints `P0`–`P7`, general numbered waypoints 8–97, then `Home`, `Reinf.` and `Special`. It calls `BasicSection.SetDefault()`, selects the first house as player, and constructs Map with RA house, theatre, template, terrain, overlay, smudge, event, action, mission, direction, infantry, unit, building and team-mission catalogs. It sets `TiberiumOrGoldValue=35` and `GemValue=110`, subscribes to BasicSection and MapSection property changes, and optionally allocates a bitmap sized from map metrics and global tile dimensions.

`New(theater)` selects a matching theatre or falls back to Temperate, sets `TopLeft=(1,1)`, sets playable size to global map size minus a two-cell border, updates base-player ownership and sets `Dirty=true`.

## Load dispatch

`Load(path, fileType)` returns diagnostics but does not convert IO or parse exceptions into that list.

| FileType | Actual RA behavior |
|---|---|
| `INI` / `BIN` | Both parse `path` as text INI. `BIN` is not a separate RA binary sidecar format in this plugin. |
| `MEG` / `PGM` | Open Megafile, select the first member whose extension lowercases to `.mpr`, parse it if found, then dispose the archive. |
| Other | Throw `NotSupportedException`. |

If a MEG/PGM contains no `.mpr`, Load returns an empty diagnostics list without loading a map. It does not parse the TGA/JSON members.

## LoadINI: update scope and section order

`LoadINI` calls `Map.BeginUpdate()` before mutation. Recognized sections are extracted in this order: `Basic`, `Map`, `Steam`, `TeamTypes`, `Trigs`, `MapPack`, `Terrain`, `OverlayPack`, `Smudge`, `Units`, `Aircraft`, `Ships`, `Infantry`, `Structures`, `Base`, `Waypoints`, `CellTriggers`, `Briefing`, then enabled house-name sections.

`Basic`, `Map`, `Steam` and house sections use reflection-based `INI.ParseSection` with `MapContext`. Player is normalized to a known house or the first house; BasePlayer is derived with `HouseTypes.GetBasePlayer`. Parsing Map can change Theater; `MapSection_PropertyChanged` calls `Map.InitTheater(GameType)` when Theater changes.

### TeamTypes

Each key is a team name. The comma-separated value is consumed positionally: house ID, packed flags, recruit priority, initial count, maximum count, origin, trigger, class count/classes, then mission count/missions. Origin is stored as file value plus one. Flag bits are `0x01` roundabout, `0x02` suicide, `0x04` autocreate, `0x08` prebuilt and `0x10` reinforcable. Class records use `TYPE:COUNT` and resolve against `technoTypes`; mission records use `INDEX:ARGUMENT`. Counts are capped by `Globals.MaxTeamClasses` and `Globals.MaxTeamMissions`. Unknown classes and malformed class/mission shapes add diagnostics. Only `ArgumentOutOfRangeException` is swallowed around a team record; numeric format/overflow errors can escape.

### Trigs

Each Trigs value must contain exactly 18 comma-separated tokens. The parser assigns persistence, house, event-control, two events and two actions. Event/action type indexes use `indexToType`, which falls back to the first catalog value for invalid/out-of-range indexes. Legacy union payloads are repaired by masking selected event/action data to the low byte. `TACTION_TEXT_TRIGGER` is clamped to 1–209. Other token counts add a diagnostic; malformed numeric values can throw.

### MapPack

If present, Map.Templates is cleared and `DecompressLCWSection(section, 3)` returns three bytes per cell. The reader consumes a complete row-major UInt16 template-ID plane, then a complete row-major icon-byte plane. Each ID is resolved against Map.TemplateTypes; a known type unavailable in the active theatre becomes null. In the icon pass, a non-Clear type with `iconValue >= NumIcons` is cleared; Clear ID0 is exempt from this icon-range check. Serialized null is `ushort.MaxValue` plus `byte.MaxValue`; Clear ID0 is a real template and not the null sentinel. Unknown IDs also resolve to null. Short payloads can throw from BinaryReader.

### Terrain, OverlayPack and Smudge

- `Terrain`: each key is parsed as a cell index; the value before the first comma is a terrain name. A known type is placed in Map.Technos with icon 22 when transformable, otherwise 0, and no trigger. Occupancy conflicts produce type-specific diagnostics; unknown names are reported.
- `OverlayPack`: clears the overlay layer, decompresses one signed byte per cell, and installs non-negative known overlay IDs with icon 0. Negative values mean empty; unknown non-negative IDs add diagnostics.
- `Smudge`: each key is a cell; values with exactly three tokens resolve the type and parse token 2 as Data. Bib-flagged smudges are rejected with a diagnostic. Unknown names are reported. Other token counts are silently ignored.

### Units, Aircraft and Ships

`Units` expects seven tokens and resolves only UnitTypes with `IsUnit`. `Aircraft` expects six tokens and resolves only `IsAircraft`. `Ships` expects seven and resolves only `IsVessel`. Each creates a Unit with house, strength, cell, direction and applicable mission/trigger fields. Direction is quantized by `(value + 0x08) & ~0x0F`. Units and ships retain Trigger; Aircraft has no trigger token. Ships resolve Mission by name, while Units/Aircraft store the mission token directly. Unknown types, wrong token counts and occupancy conflicts produce diagnostics.

### Infantry

`Infantry` expects eight tokens. Records are grouped by cell into an InfantryGroup; an empty cell receives a new group, while an existing non-infantry occupier prevents placement and generates an overlap diagnostic. Token 4 selects a stopping position. The code checks only `stoppingPos < Globals.NumInfantryStops`, not an explicit non-negative lower bound, before indexing the slot array. A free slot receives Infantry with house, strength, quantized direction, mission and trigger. Occupied slots and invalid upper positions produce diagnostics. Negative positions or out-of-range cells can throw.

### Structures and Base

`Structures` accepts at least six tokens. It resolves BuildingType, quantizes direction, reads house/strength/cell/trigger, and optionally reads Sellable from token 6 and Rebuild from token 7; additional tokens are ignored. Buildings are inserted through Map.Buildings, whose event wiring mirrors base occupancy into Technos and handles bib cells. Unknown types, malformed counts and overlap conflicts add diagnostics.

`Base` treats Player specially, ignores Count, and parses other keys as integer priorities. A two-token value contains building type and cell. If a building already occupies the resolved location, BasePriority is updated; otherwise a non-prebuilt building is created with strength 256 and North direction. Unknown types, malformed pairs and non-integer keys add diagnostics.

### Waypoints, CellTriggers, Briefing and houses

`Waypoints` requires numeric keys and cell values. Valid indexes/cells are assigned; cell `-1` clears a waypoint. Invalid cells/indexes add diagnostics except the explicit `-1` cases. `CellTriggers` requires an integer key inside map metrics and stores the value as trigger name. `Briefing` prefers a Text key; otherwise it joins section values with spaces. Both paths convert `@` to environment newlines.

For every house whose type ID is non-negative, a matching named section is reflection-parsed and enables the house; absence disables it. After parsing, team trigger references and trigger event/action team/trigger references are converted from numeric indexes to names with `Trigger.None` or `TeamType.None` fallbacks. `UpdateBasePlayerHouse` then assigns BasePlayer to every non-prebuilt building.

Finally, remaining INI sections are saved to `extraSections`, preserving unrecognized sections for a later save, and `Map.EndUpdate()` flushes deferred map updates.

### Update-scope failure behavior

`Map.BeginUpdate` increments `Map.updateCount`; `Map.EndUpdate` decrements it and calls Update only when the count reaches zero. LoadINI has no `try/finally`. A malformed numeric field, invalid index, truncated MapPack or other thrown exception can bypass EndUpdate, leaving the update count elevated and deferred invalidation/overlap rebuilding unflushed. MainForm catches exceptions outside this method in non-DEVELOPER builds, but does not repair the update count.

## Save dispatch and side effects

`Save` calls Validate first; false returns without writing. INI and BIN both write three files sharing the requested basename: `.mpr` text, `.tga` preview and `.json` metadata. MEG and PGM use MegafileBuilder and add uppercase `.MPR`, `.TGA` and `.JSON` entries. Unsupported values throw. PGM omits the Steam section.

`Save` does not reset Dirty; MainForm resets it only after successful load/save. IO, conversion and builder exceptions propagate.

## SaveINI: exact section and record behavior

Unknown `extraSections` are re-added first. Basic and Map are written through reflection with `MapContext(Map, false)`. Steam is written except for PGM. `Basic.NewINIFormat` is set to `3`.

| Section | Writer behavior |
|---|---|
| `SMUDGE` | Emits non-Bib smudges only; uppercase type name, cell and Data. |
| `TERRAIN` | Emits cell key and uppercase terrain name. |
| `CellTriggers` | Emits cell key and trigger name. |
| `TeamTypes` | House ID, packed flags, recruit priority, initial/max counts, origin minus one, trigger index, class count and `TYPE:COUNT` records, mission count and `INDEX:ARGUMENT` records. |
| `INFANTRY` | Flattens each non-null infantry slot to its own D3 key; house, type, strength, cell, stop slot, mission, direction ID and trigger. |
| `STRUCTURES` | Writes prebuilt buildings only; house, type, strength, cell, direction, trigger, Sellable and Rebuild. |
| `Base` | Player, Count, then non-negative BasePriority buildings sorted by priority as type/cell pairs. |
| `UNITS` | Unit-flagged records: house, type, strength, cell, direction, mission and trigger. |
| `AIRCRAFT` | Aircraft-flagged records: house, type, strength, cell, direction and mission. |
| `SHIPS` | Vessel-flagged records: house, type, strength, cell, direction, mission and trigger. |
| `Trigs` | Skips empty names; emits 18 positional fields. Action2 type index greater than zero selects AND; otherwise ONLY. |
| `Waypoints` | Emits only waypoints with a cell. |
| House sections | Writes only houses with non-negative IDs that are enabled. |
| `Briefing` | Removes previous section and adds Text only when non-empty; newlines become `@`. |
| `MapPack` | Writes complete UInt16 type plane followed by icon-byte plane; null cells are `0xFFFF` and `0xFF`. |
| `OverlayPack` | Writes one signed overlay ID per cell; empty cells are `-1`. |

TeamType flags are packed as 1/2/4/8/16 in the same bit positions read by LoadINI. Classes use uppercase type names. Numeric indexes follow the current catalog sequence; missing names serialize as `-1`.

## Preview and JSON sidecar

`SaveMapPreview` calls `Map.GenerateMapPreview().Save(stream)`. `SaveJSON` writes `MapTileX`, `MapTileY`, `MapTileWidth`, `MapTileHeight`, uppercase `Theater`, and an array of placed player-start waypoint cell indexes. The INI remains the scenario payload.

## Validation

`Validate` counts aircraft, prebuilt buildings, infantry members, terrain objects, units, vessels, team types, triggers and placed waypoints. It enforces `Constants.MaxAircraft`, `MaxBuildings`, `MaxInfantry`, `MaxTerrain`, `MaxUnits`, `MaxVessels`, `MaxTeams` and `MaxTriggers`. Non-solo maps require at least two placed waypoints. Solo maps require Home. Failure displays a modal Validation Error and returns false. It does not validate every referenced type, trigger, cell or conversion.

## Property changes and lifetime

- `BasicSection_PropertyChanged` reacts only to BasePlayer and calls UpdateBasePlayerHouse.
- `MapSection_PropertyChanged` reacts only to Theater and calls `Map.InitTheater(GameType)`, which initializes template, smudge, overlay, terrain, infantry, unit and building resources.
- `UpdateBasePlayerHouse` resolves BasePlayer or falls back to the first house, then assigns it to non-prebuilt buildings only.
- `Dispose(bool)` disposes MapImage when disposing is true and only once. It does not dispose Map, catalogs or global managers.

## MainForm callers and observable lifecycle

Pinned MainForm constructs the RA plugin for new maps and detected RA loads, unsubscribes the old map trigger collection handler before disposing a replaced plugin, calls New/Load/Save, assigns MapImage and clears Dirty after successful load/save. For `.ini`/`.mpr`, MainForm chooses TD when a sibling `.bin` exists and RA otherwise; `.bin` forces TD. Developer PGM detection looks for an `.mpr` member to select RA. The normal load path catches plugin exceptions; DEVELOPER builds rethrow, other builds return false. The preview-folder path constructs `GamePlugin(false)`, loads the INI, generates a preview, then disposes the plugin; this temporary path has no try/finally.

MainForm source: https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/MainForm.cs (plugin replacement lines 256–300; load/save lines 692–870; preview batch lines 1290–1331).

## Rust mapping and verified gaps

| Original behavior | Current Rust location | Mapping status |
|---|---|---|
| RA MapPack Base64/LCW decode and type/icon planes | `crates/rts-formats/src/ra_map_pack.rs` | Raw decoder exists; preserves raw u16/u8 values and has unit tests. No GamePlugin integration or writer. |
| LCW block decompression | `crates/rts-formats/src/lcw.rs` | Safe decoder with output bounds, terminator and expected-size checks. |
| Framed LCW compression/stream helpers | `crates/rts-formats/src/lcw_blocks.rs` | Partial generic block codec; not a complete RA INI section/package writer. |
| Editor cell/waypoint model | `crates/map-editor-model/src/lib.rs` | Initial MapDocument; no RA INI records, teams, triggers, house sections or plugin lifecycle. |
| Theatre ICON lookup | `crates/renderer/src/template_assets.rs` | Partial asset resolver/atlas builder, not the C# TemplateType catalog or serializer. |

`RaTemplateMap` preserves `template_type=65535` and `icon=255` in `RaTemplateCell`; this is correct raw decode fidelity. However, `TemplateAssetProvider::build_ra_terrain_atlas` collects every raw type ID into a BTreeSet, calls `load_icon_sets` for each, and maps every cell to `Some((type, icon))`. It does not filter `u16::MAX` or convert the null cell to `None`. Since 65535 is not a catalog entry, an ordinary map with empty template cells reaches `UnknownTemplateType(65535)`. This is a confirmed source-level integration gap; no runtime failure was executed.

Other missing Rust behavior includes OverlayPack codec, RA INI parser/writer, section schemas, object placement/collision diagnostics, team/trigger codecs, unknown-section preservation, preview/JSON sidecars, MEG/PGM packaging, validation, Dirty lifecycle and IGamePlugin replacement/disposal. No complete plugin implementation was identified.

## Port requirements and test evidence

1. Keep raw RA decoding lossless: `0xFFFF` and `0xFF` remain representable at the wire layer.
2. At the semantic map/renderer boundary, convert `type=0xFFFF` to an empty template cell and do not request an ICON set for that ID. Clear ID0 remains a real template.
3. Add an atlas regression with valid template cells and empty cells; verify no UnknownTemplateType(65535) and verify empty cells remain empty.
4. Add raw decoder tests proving `0xFFFF/0xFF` survive decode unchanged, plus integration tests proving semantic normalization.
5. Add RA MapPack round trips, OverlayPack fixtures, INI section golden fixtures, malformed numeric/token cases, unknown-section preservation and MEG/PGM packaging tests.
6. Preserve the C# error boundary intentionally: return accumulated diagnostics for handled unknown/overlap cases, but represent thrown parse/IO/codec failures with typed Rust errors.

Rust unit tests exist in decoder modules but were not executed in this run. No C# runtime, C++ build, Rust test, retail MIX/ICON asset or scenario round-trip validation was performed.

## Remaining audit

- [x] Read all 1,774 lines and inventory all members/branches in this file.
- [x] Trace recognized section order, parse/write fields, object placement, validation, compression and disposal.
- [x] Trace MainForm plugin construction, load/save and preview call sites.
- [ ] Complete the TD GamePlugin body audit and exact TD/RA comparison.
- [ ] Execute Rust tests when the required toolchain is available; keep synthetic tests separate from retail validation.
- [ ] Validate against legally owned RA INI/MEG/PGM and ICON/MIX fixtures.

## Partial Rust mapping — TeamTypes and Trigs row codecs

The TeamTypes and strict 18-token Trigs row logic is now represented by map-editor-model::team_trigger_codec. MapDocument exposes variant-checked load/encode methods. RA preserves house/team/trigger indexes, packed flags, origin adjustment, exact 17/33/37 catalog indexes, ignored-reader/derived-writer ActionControl, legacy data normalization and Text Trigger clamping. Other GamePlugin behavior remains unported: INI extraction/writing, LCW MapPack/OverlayPack integration, placed object sections, house/cell triggers, base/waypoint sections, preview/JSON sidecars, validation, MEG/PGM dispatch and image ownership.
