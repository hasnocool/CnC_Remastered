# TiberianDawn/GamePlugin.cs — complete TD editor plugin and scenario serializer

> **Status: Body reviewed.** The complete pinned 1,345-line implementation was read. This is source-review status only, not Rust mapping, executed testing, or retail validation.

- Upstream: [pinned GamePlugin.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs)
- Blob SHA: `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`
- 1,345 lines; 61,343 characters.
- Implements `MobiusEditor.Interface.IGamePlugin`.

## State and initialization

Static `MovieRegex` extracts a BK2 basename case-insensitively. Static `technoTypes` concatenates TD InfantryTypes and UnitTypes as ITechnoType for TeamTypes class resolution. Instance `movieTypes` comes from MOVIES_TD.MEG and starts with the `x` entry. Public state: constant TD GameType, Map, optional MapImage, mutable Dirty. Private `extraSections` preserves unknown INI sections; `disposedValue` guards repeated disposal.

The static constructor initializes technoTypes. `GamePlugin(bool mapImage)` creates P0–P7 player starts, 17 general waypoints 8–24, and Flare/Home/Reinf.; enumerates BK2 movie names; initializes Basic defaults and first house as Player; constructs Map with TD registries and Constants.MaxSize; sets TiberiumOrGoldValue=25; subscribes BasicSection and MapSection PropertyChanged; optionally allocates MapImage from metrics × tile dimensions. Parameterless constructor delegates with true.

## Public lifecycle and file dispatch

### New(theater)

Selects a matching theatre or Temperate fallback, sets TopLeft=(1,1), sets Size to metrics size minus 2×2, updates base-player house and sets Dirty.

### Load(path,fileType)

- INI/BIN resolve sibling .ini and .bin paths. INI is parsed and LoadINI runs before LoadBinary.
- MEG/PGM select the first .ini and first .bin member, case-normalizing extensions. If either is absent, no load occurs and no diagnostic is added.
- Unsupported types throw NotSupportedException.
- Readers and streams use using scopes. IO, parse and truncated-binary exceptions can propagate.

### Save(path,fileType)

Validate runs first; false aborts. Loose INI/BIN output creates .ini, .bin, .tga and .json. MEG/PGM output builds four uppercase-extension members (INI/BIN/TGA/JSON). Save returns true after writing; it does not itself clear Dirty. Unsupported types throw.

## LoadINI — section order and semantics

LoadINI creates diagnostics and calls Map.BeginUpdate(), but does not protect Map.EndUpdate() with finally. An uncaught parsing/index exception can leave the update counter elevated and derived updates unflushed.

Sections are extracted in this exact order:

1. **Basic** — reflection ParseSection; Player normalized to a known house or first-house fallback.
2. **Map** — reflection ParseSection; theatre PropertyChanged invokes Map.InitTheater.
3. **Briefing** — uses Text if present, otherwise joins values; @ becomes Environment.NewLine.
4. **Steam** — reflection parse into SteamSection.
5. **TeamTypes** — comma fields: house; five booleans (roundabout, learning, suicide, autocreate, mercenary); recruit priority; max/init/fear bytes; class count and TYPE:COUNT records; mission count and MISSION:ARG records; optional reinforcable and prebuilt booleans. Counts are capped by Globals.MaxTeamClasses/MaxTeamMissions. Unknown class and malformed pair shape add diagnostics. Only ArgumentOutOfRangeException is swallowed per record; numeric format/overflow errors escape.
6. **Triggers** — [Triggers] records contain event type, action type, event data, house, team and optional persistence; default is Volatile. Fewer than five tokens produce a diagnostic; numeric conversion exceptions escape.
7. **Terrain** — key is cell; value is terrain type,trigger. Transformable terrain starts icon22, otherwise icon0. Unknown type, malformed field count and occupancy collisions are diagnosed. Invalid key/index can throw.
8. **Overlay** — cell key and type name; valid types are assigned icon0. Unknown type diagnosed; invalid cell indexing can throw.
9. **Smudge** — expects three tokens; non-bib type assigned icon0 and Data from token 3. Bib and unknown type diagnosed. Wrong token count is silently ignored.
10. **Infantry** — exactly eight fields: house,type,strength,cell,stop-slot,mission,direction,trigger. Creates/reuses InfantryGroup; checks stop slot against Globals.NumInfantryStops; direction quantized by `(value + 0x08) & ~0x0F`; duplicate slot and occupancy collisions diagnosed. Bad numbers/indices may throw.
11. **Units** — exactly seven fields: house,type,strength,cell,direction,mission,trigger. Catalog lookup requires IsUnit. Direction quantized to 16-step facing. Map.Technos.Add enforces occupancy and emits per-occupant collision diagnostics.
12. **Aircraft** — exactly six fields: house,type,strength,cell,direction,mission. Lookup requires IsAircraft; same direction quantization and occupancy diagnostics. No trigger field.
13. **Structures** — exactly six fields: house,type,strength,cell,direction,trigger. Inserted through Map.Buildings with occupancy collision diagnostics.
14. **Base** — numeric keys are priorities; value is building type and packed coordinate. Six-bit X/Y are unpacked. Existing building gets BasePriority; otherwise a non-prebuilt strength-256 north-facing building is synthesized. Count is ignored; other nonnumeric keys diagnosed. The chained FirstOrDefault().Occupier access must be checked against missing-location behavior; do not assume null safety.
15. **Waypoints** — integer waypoint key and cell value; validates both; -1 clears. Invalid keys/values and out-of-range cells are diagnosed.
16. **CellTriggers** — integer in-range cell keys become CellTrigger records; malformed/out-of-range entries diagnosed.
17. **House sections** — negative-ID synthetic houses skipped; present section is parsed and enables house; absent section disables it.
18. UpdateBasePlayerHouse runs; unrecognized remaining sections are retained in extraSections; Map.EndUpdate runs; diagnostics returned.

Order matters because Terrain/Infantry/Units share techno occupancy and Buildings use Map.Buildings occupancy enforcement. Overlay occupies a separate plane.

## TD binary template format

### LoadBinary(BinaryReader)

Clears Map.Templates; loops Y outer then X. Reads two bytes per cell: type then icon. Resolves type ID, rejects theatre-incompatible types, uses Clear for null comparison, rejects non-Clear icon >= NumIcons, then stores a Template only for valid non-Clear type. BinaryReader.ReadByte throws on truncation. No trailing-byte check is performed.

### SaveBinary(BinaryWriter)

Loops row-major Y then X. Writes interleaved `type:u8, icon:u8` for each cell. Null writes `0xFF,0xFF`. Payload length is exactly width × height × 2 bytes. This is not RA's UInt16 type plane + icon plane LCW MapPack.

## SaveINI

Unknown extraSections are re-added first. Basic and Map are reflection-written. Steam is written for all file types, including PGM. Briefing is replaced with Text using @ newline encoding. Then CellTriggers, TeamTypes, Triggers, Waypoints, Base, Infantry, Structures, Units, Aircraft, enabled houses, Overlay, non-bib Smudge and Terrain are emitted.

TeamTypes uses the same positional fields, with lower-case TYPE:COUNT and MISSION:ARGUMENT. Triggers writes six fields (event, action, data, house, team, persistence). Base buildings with nonnegative priority are ordered descending and written with packed coordinates and Count. Infantry groups flatten occupied stop slots into individual eight-field records. Structures contains prebuilt buildings only. Units and Aircraft are separate; units include trigger and aircraft do not. Overlay emits names; Smudge excludes bibs; Terrain writes type and literal None trigger. Empty sections are emitted for several collections.

## Preview, JSON and validation

SaveMapPreview calls Map.GenerateMapPreview().Save(stream). SaveJSON writes MapTileX/Y/Width/Height, uppercase Theater and an array of placed PlayerStart waypoint cells; it is not a full map dump.

Validate counts aircraft, prebuilt buildings, occupied infantry slots, terrain, units, teams, triggers and placed waypoints. It checks Constants maxima and requires at least two player starts for non-solo maps or a Home waypoint for solo missions. Errors are shown in a WinForms MessageBox and false is returned. It does not validate every parser field, cell reference or binary payload length.

## Events, ownership and disposal

BasicSection_PropertyChanged reacts to Player and calls UpdateBasePlayerHouse. MapSection_PropertyChanged reacts to Theater and calls Map.InitTheater(GameType). UpdateBasePlayerHouse maps Basic.Player to BasePlayer and changes only non-prebuilt building owners, falling back to the first house. Dispose(bool) is idempotent and disposes MapImage when disposing=true; event handlers are not explicitly unsubscribed here.

## Dependencies and callers

Dependencies: IGamePlugin, Map and model/section classes, TD type registries, INI/MapContext reflection conversion, Megafile/MegafileBuilder, Globals, Constants, System.Drawing, BinaryReader/Writer, Newtonsoft.Json and WinForms MessageBox. MainForm selects TD plugin, calls New/Load/Save, handles diagnostics/exceptions and disposes replaced plugins. File IO, archive enumeration, image generation and parsing are synchronous on the caller thread.

## TD versus RA

- TD BIN: row-major interleaved type byte + icon byte; null FF/FF; no LCW MapPack.
- RA MapPack: LCW chunks; UInt16 type plane then icon-byte plane; null FFFF/FF.
- TD [Triggers] is a compact one-event/one-action record; RA [Trigs] has a distinct 18-field schema.
- TD [Overlay] plus BIN differs from RA [OverlayPack] plus MapPack.
- TD plugin has no Ships section.
- TD writes Steam for PGM; RA omits Steam for PGM.
- Do not merge the two scenario serializers merely because both implement IGamePlugin.

## Rust mapping and evidence

`crates/rts-formats/src/td_map.rs` is a raw TD BIN decoder, not a full plugin/INI/MEG/PGM serializer. No matching typed plugin lifecycle, preview/JSON writer or full TD scenario serializer was found in the inspected Rust architecture. The TD atlas path must interpret FF/FF as empty before catalog lookup while preserving raw decoder bytes.

No Rust code changed. No cargo tests/build, C# runtime, C++ build or retail TD/RA scenario validation was executed.

## Port requirements

1. Preserve TD section extraction order, record token layouts and occupancy conflict semantics.
2. Implement typed diagnostics without silently changing accepted legacy inputs.
3. Guarantee update-batch cleanup with a scope guard/finally equivalent.
4. Preserve interleaved row-major BIN and FF/FF null cells.
5. Normalize null only at semantic atlas boundary; Clear is distinct.
6. Detect truncated BIN and explicitly decide trailing-byte policy.
7. Preserve unknown INI sections and ordering/case behavior.
8. Reproduce maxima and Home/player-start validation.
9. Test every section round trip, malformed fields, unknown types, collisions, invalid cells, missing archive members, short/extra BIN and all byte sentinel cases.
10. Keep synthetic fixtures separate from legally owned retail validation.

## Review conclusion

TD GamePlugin is Body reviewed, not Rust-mapped, Tested or Complete. Next: line-anchored TD/RA comparison and shared INI/map-model audits, then resources/designers and remaining editor/engine files.


## Partial Rust mapping — TeamTypes and Triggers row codecs

The TeamTypes and six-field Triggers row logic is now represented by map-editor-model::team_trigger_codec. MapDocument exposes variant-checked load/encode methods. TD retains source house-name lookup, five flags, byte fields, literal mission labels, lower-case class IDs, optional Boolean tails, optional sixth persistence token and ignored trailing trigger values. Other GamePlugin behavior remains unported: INI extraction/writing, object layers, terrain/overlay/smudge, house and cell triggers, base/waypoint sections, TD BIN integration, preview/JSON sidecars, validation, file/container dispatch and image ownership.
