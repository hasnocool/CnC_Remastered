# Map editor serialization contract — Tiberian Dawn and Red Alert

> **Audit status: RA GamePlugin body reviewed; TD GamePlugin body and end-to-end cross-variant parity remain open.** The RA source body and MainForm call sites have now been read in full. Fixture tests remain unexecuted.

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.

## Shared plugin boundary

The host uses IGamePlugin for both variants. It exposes GameType, Map, MapImage, Dirty, New(theater), Load(path, FileType), Save(path, FileType), and IDisposable. MainForm selects the concrete plugin by GameType and owns normal load/save interaction.

## FileType behavior is variant-specific

| FileType | Tiberian Dawn | Red Alert |
|---|---|---|
| INI | Reads/writes paired .ini text and .bin map data | Reads/writes .mpr text plus .tga preview and .json metadata |
| BIN | Same paired .ini/.bin path as INI | Aliased to the same .mpr/.tga/.json path as INI; no separate .bin sidecar in this plugin |
| MEG | Reads .ini and .bin entries; writes .INI, .BIN, .TGA, .JSON package entries | Reads the first .mpr entry; writes .MPR, .TGA, .JSON package entries |
| PGM | Same package path, but Steam section is omitted from the INI | Same package path, but Steam section is omitted from the INI |

Unsupported values throw NotSupportedException. FileType is not a universal extension mapping: the two game plugins implement different container and map-data contracts.

## INI lexical and reflection rules

The shared parser stores sections and keys in insertion-ordered, case-insensitive OrderedDictionary instances. Section headers use a bracket regex; comment lines beginning with # or ; are ignored; key/value parsing stops at the first semicolon. INISectionCollection.Extract removes a section from the source collection. The Rust `map-editor-model::ini_codec` now models these lexical and ordered-collection behaviors for the ASCII scenario identifier alphabet, including duplicate section merge, duplicate key overwrite-in-place, extraction/removal, empty-section preservation, and CRLF formatting. Exact .NET Unicode OrdinalIgnoreCase behavior remains open.

ParseSection and WriteSection use reflection plus TypeDescriptor converters. Public writable properties are parsed, public readable properties are written, NonSerializedINIKey properties are excluded, and converters are selected from descriptors or the property type. ParseSection has a bool-only yes/no fallback when a converter throws FormatException. WriteSection emits value types and non-null reference types. MapContext supplies game/map context to converters.

Each plugin extracts recognized sections and assigns the remaining collection to extraSections. Save re-adds those sections, preserving unknown sections through an editor round trip.

## Tiberian Dawn format contract

The standalone/package map payload is a separate binary stream. Each map cell is row-major and contains two interleaved bytes: template ID then icon ID. Empty cells write 0xFF for both.

The INI sections consumed by the editor are Basic, Map, Briefing, Steam, TeamTypes, Triggers, Terrain, Overlay, Smudge, Infantry, Units, Aircraft, Structures, Base, Waypoints, and CellTriggers.

TD TeamTypes uses separate comma-delimited boolean fields for roundabout, learning, suicide, autocreate, and mercenary, followed by recruit priority, max/initial counts, fear, class count and TYPE:COUNT entries, mission count and mission/argument entries, and reinforcable/prebuilt flags. TD Triggers uses a six-field record in the inspected writer. Do not reuse the RA packed flags or 18-token trigger parser.

## Red Alert format contract

RA's MapPack is Base64-wrapped LCW data. The decompressed layout is plane-oriented: a UInt16 template ID for every cell, followed by one icon byte for every cell. OverlayPack is a separate one-byte-per-cell stream with -1 as the empty sentinel. Compression chunks contain UInt16 compressed and decompressed lengths followed by LCW data; input chunks are at most 8,192 decompressed bytes and encoded Base64 text is split into 70-character values.

The INI sections consumed by the editor are Basic, Map, Steam, TeamTypes, Trigs, MapPack, Terrain, OverlayPack, Smudge, Units, Aircraft, Ships, Infantry, Structures, Base, Waypoints, CellTriggers, and Briefing.

RA TeamTypes uses a packed flag integer: 0x01 roundabout, 0x02 suicide, 0x04 autocreate, 0x08 prebuilt, and 0x10 reinforcable. Its Trigs section has 18 positional tokens. The parser repairs legacy union payloads by masking selected event/action data to one byte and clamps Text Trigger action data to 1..209.

## Workshop metadata and publishing

SteamSection contains Title, Description, PreviewFile, Visibility, and PublishedFileId. Both serializers include [Steam] except for PGM. SteamDialog writes a PGM package to a temporary directory and requests a UGC create/update operation. SteamworksUGC allows one active operation and requires its callback pump to be serviced by MainForm's 500 ms timer. Program owns Init/Shutdown.

A concrete risk was observed: SteamDialog ignores the bool returned by plugin.Save when producing MAPDATA.PGM, then proceeds to PublishUGC. A port should stop before upload if package validation/save fails.

## Rust parity boundary at the target commit

At the current feature-branch head, `map-editor-model` includes an ordered INI document/section codec, typed section-property schemas, INI diff support, and variant-specific TeamTypes/Triggers record codecs. `MapDocument` can load those two sections atomically, resolve RA cross-section references, and save them back while retaining unrelated sections. Rust also has raw TD BIN and RA Base64/LCW MapPack decoders in `rts-formats::td_map` and `rts-formats::ra_map_pack`, plus partial template asset metadata/ICON-set resolution in `rts-core::template_catalog` and `renderer::template_assets`. These are still partial model/codec integrations, not full TD/RA GamePlugin serializers: matching map-payload writers, the complete plugin load/save lifecycle, SteamSection model, Steamworks UGC state machine, and Workshop UI remain open. `crates/rts-core/src/inibin.rs` is only a marker for the intentionally empty legacy REDALERT/INIBIN translation unit and must not be mistaken for the editor INI codec.

## Required parity tests

- Golden INI parse/write tests for case-insensitive names, comments, semicolon truncation, converters, and unknown-section preservation.
- TD paired .ini/.bin byte-for-byte round trips, including empty cells and invalid template/icon values.
- RA MapPack LCW decode tests for chunk boundaries, truncated headers, invalid Base64, and map-size bounds; add matching encoder/decoder round trips and null-sentinel atlas integration tests.
- TD and RA TeamTypes/Triggers schema fixtures, malformed token counts, unknown type names, and numeric overflow.
- PGM omission of Steam metadata, MEG entry naming/casing, preview/JSON sidecar generation, and validation failure.
- Workshop create/update callback success/failure, concurrent publish rejection, callback pump shutdown, and save-after-dialog behavior.


## Template type resolution and Rust decoder boundary — Tranche 6S-C-J

The RA editor serializer resolves MapPack types only after decoding the two planes. For each cell it reads a UInt16 type ID, finds a matching `TemplateType` by `Equals(ushort)`, nulls a type whose `Theaters` excludes the active theatre, then reads the icon plane. For non-Clear templates, `iconValue >= NumIcons` clears the cell. Save writes the UInt16 type plane followed by icon bytes; null cells use `ushort.MaxValue` and `byte.MaxValue`. TD remains interleaved byte pairs with null sentinel `0xFF,0xFF`. Source: [RA load](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L478), [RA save](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L1486), [TD load](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs#L831), [TD save](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs#L1161).

Rust's `TdTemplateMap` and `RaTemplateMap` preserve raw cell IDs (including TD 255 and RA 65535) rather than normalizing them to empty cells. The current `TemplateAssetProvider` atlas builders collect every raw ID and call `load_icon_sets` before atlas construction; they do not filter those sentinels. Since neither sentinel is in the corresponding source-derived catalog, maps with empty cells reach `UnknownTemplateType`. This is a source-level integration defect; it was not executed in this run. Preserve raw decode fidelity if desired, but normalize sentinels at the renderer/map-model boundary and add regression tests for both variants.

Rust unit tests exist in the two decoder modules and template catalog, but they were not executed here and are not retail scenario validation. The RA asset catalog currently has IDs0–399; the C# editor registry includes ID400 AntHill, while the pinned RA `DEFINES.H` defines `FIXIT_ANTS` at line87 and conditionally includes the enum/CData entry. Reconcile this macro/build contract before claiming full catalog parity.


## Multi-cell editor template contract — RA ID351

The newly documented RA declaration ID351 (`WALL0023`) is 2×2, Interior-only and Flag=None; `TemplateType.NumIcons` is therefore 4. `TemplateTool.SetTemplate` iterates y outer/x inner, advances the logical icon index for every position, checks `IconMask[x,y]`, and writes a per-cell `Template { Type, Icon }` only for mask-true cells ([source lines525–585](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Tools/TemplateTool.cs#L525-L585)). The RA per-cell type/icon wire representation must retain those individual icon indices; do not reduce WALL0023 to one cell or one icon. The actual mask and availability of all four icons remain dependent on theatre-specific tile lookup and were not validated against retail assets. See [6S-C-K](RedAlert/TemplateTypes-6S-C-K.md).


## Multi-cell bridge templates — RA IDs378–383 (6S-C-L)

The C# RA catalog defines six Temperate/Snow-only bridge types: ID378 Bridge1h 5×3, ID379 Bridge2h 5×2, ID380 Bridge1ax 5×3, ID381 Bridge2ax 5×1, ID382 Bridge1x 5×4 and ID383 Bridge2x 5×5. These are logical icon grids, not one indivisible serialized object. TemplateType.Init creates a width×height mask populated by successful theatre tile lookups; TemplateTool.SetTemplate walks the grid row-major and creates one single-cell Template for each true mask position. The RA MapPack loader resolves each cell's UInt16 type independently, rejects types unavailable in the active theatre, and validates each non-Clear cell's icon against NumIcons. The writer emits each cell's type ID (or ushort.MaxValue) in the first plane and each cell's icon (or byte.MaxValue) in the second. No separate bridge-footprint record or load-time adjacency reconstruction exists in the inspected code. See [6S-C-L](RedAlert/TemplateTypes-6S-C-L.md), [RA load](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L478) and [RA save](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L1486).

The Rust RA asset catalog has matching IDs/stems/theatre masks, but its metadata omits editor dimensions and runtime masks. The per-cell map model can retain raw ID/icon pairs; full C# bridge placement/mask parity remains unimplemented. No bridge ICON/MIX fixture was loaded and no tests were run in this tranche.


## Final RA entry and null sentinel

RA ID400 AntHill is4×3, Temperate-only, Flag=None. RA GamePlugin passes TemplateTypes.GetTypes() to Map. MapPack load reads the UInt16 type plane, resolves IDs, rejects theatre-incompatible types, then reads icon bytes and rejects non-Clear indices >= NumIcons. Save writes type plane then icon plane; null cells use ushort.MaxValue and byte.MaxValue before LCW compression.

C++ TEMPLATE_NONE is65535. TemplateClass::Mark writes it when removing a template or placing Clear1; Clear ID0 is not the null sentinel. Rust red_alert_template writes0 and stores type in i16; no conversion is visible. It also uses row stride64 vs C++ MAP_CELL_W128. Rust atlas loading passes raw65535 to catalog lookup; normalize at the semantic asset boundary, not in the raw decoder.

See [ID400](RedAlert/TemplateTypes-6S-C-M.md), [TemplateClass](../REDALERT/TEMPLATE.CPP.md), [build gate](../REDALERT/DEFINES.H.md). No Rust tests or retail MapPack validation executed.

## Complete Red Alert GamePlugin body audit — 6T-A

The complete 1,774-line RA implementation was reviewed at the pinned commit. `Load` aliases INI and BIN to text parsing, while MEG/PGM reads the first `.mpr` member. `Save` emits `.mpr`, `.tga`, `.json` sidecars for INI/BIN and uppercase `.MPR`, `.TGA`, `.JSON` members for MEG/PGM. PGM omits `[Steam]`. See [RedAlert/GamePlugin.cs.md](RedAlert/GamePlugin.cs.md).

### Load section semantics

| Section | Read behavior / important constraints |
|---|---|
| Basic / Map / Steam | Reflection conversion with MapContext; player normalized to a known house; theatre changes initialize type resources. |
| TeamTypes | Packed flags `1,2,4,8,16`; `TYPE:COUNT` classes and `INDEX:ARGUMENT` missions; bounded counts; only ArgumentOutOfRangeException is swallowed. |
| Trigs | Exactly 18 tokens; event/action union payload repair; Text Trigger data clamped to 1–209. |
| MapPack | LCW, 3 bytes/cell; all UInt16 type IDs first, then icon bytes; null is `0xFFFF/0xFF`; theatre-incompatible and invalid non-Clear icons become null. |
| Terrain / OverlayPack / Smudge | Terrain placement with collision diagnostics; signed overlay IDs with -1 empty; Bib smudges skipped. |
| Units / Aircraft / Ships | Distinct type predicates and 7/6/7-token records; directions quantized to 16-step facings. |
| Infantry | Eight-token records grouped into per-cell infantry stop slots. |
| Structures / Base | Structures accept at least six tokens with optional sellable/rebuild; Base updates or synthesizes non-prebuilt base buildings. |
| Waypoints / CellTriggers / Briefing | Numeric range checks, -1 waypoint clearing, cell-trigger bounds checks and @ newline conversion. |
| House sections | Enabled/disabled by section presence; numeric team/trigger references are resolved to names after parsing. |

`LoadINI` calls `Map.BeginUpdate()` but does not protect `Map.EndUpdate()` with finally. `Map.EndUpdate()` decrements the update counter and flushes derived map updates only at zero; an exception can leave the aggregate in a batched state. MainForm catches plugin exceptions outside the method (rethrows under DEVELOPER, otherwise returns false).

### Save sections and payloads

Save re-adds unrecognized sections, writes Basic/Map and Steam except for PGM, then emits SMUDGE, TERRAIN, CellTriggers, TeamTypes, INFANTRY, STRUCTURES, Base, UNITS, AIRCRAFT, SHIPS, Trigs, Waypoints, enabled house sections and Briefing. Infantry groups flatten to one record per occupied stop; only prebuilt buildings go into STRUCTURES; base buildings are ordered by BasePriority. Trigs writes the 18-field positional schema. MapPack writes a UInt16 type plane followed by an icon-byte plane; OverlayPack writes signed IDs with -1 empty.

### LCW framing and robustness difference

RA writes chunks of at most 8,192 uncompressed bytes. Each chunk has little-endian UInt16 compressed length, UInt16 uncompressed length, then LCW bytes; the stream is Base64 encoded and split into 70-character INI values. The C# reader concatenates values in section enumeration order, reads the header as UInt32, uses only the low 16-bit compressed length, ignores the high decoded-length word, and does not verify the final decoded byte count.

Rust `RaTemplateMap::decode_lcw_chunks` checks nonzero lengths, the 8,192-byte limit, compressed input bounds, per-chunk exact output length, total expected map size and trailing incomplete headers. This is stricter than the C# helper. It preserves raw sentinel values rather than normalizing them, which is appropriate for a raw decoder.

### Rust atlas integration defect

`TemplateAssetProvider::build_ra_terrain_atlas` currently collects every `RaTemplateCell.template_type`, including `u16::MAX`, and loads an ICON set for every ID. It also passes every cell as `Some((type, icon))`. Since 65535 is not a template catalog entry, empty MapPack cells reach `UnknownTemplateType(65535)`. Normalize `u16::MAX` to an empty semantic cell at the atlas/map-model boundary while preserving the raw decoder. Clear ID0 remains a real template. This is confirmed by source inspection; no runtime test was executed.

RA GamePlugin is Body reviewed, not Rust-mapped, Tested or Complete. Rust decoder tests exist but were not run. No RA INI/MEG/PGM fixture, retail MIX/ICON asset, C# runtime or C++ build was validated.

## Complete Tiberian Dawn GamePlugin body audit — 6T-B

TD's binary payload is row-major interleaved `(type:u8, icon:u8)` per cell, two bytes/cell; null is FF/FF. The loader resolves TD template IDs, checks theatre compatibility and validates non-Clear icon indices. Truncated input throws and trailing bytes are not checked. This is not the RA UInt16 type plane + icon plane LCW MapPack. TD uses [Triggers] with a compact event/action record, [Overlay] plus BIN, and no Ships section. TeamTypes, infantry stop slots, Units, Aircraft, Structures, Base, Waypoints and house records are variant-specific. See [TD GamePlugin guide](TiberianDawn/GamePlugin.cs.md).

TD Save emits INI/BIN/TGA/JSON sidecars or four MEG/PGM members; unlike RA, TD writes Steam for PGM. JSON is only map bounds, theatre and player-start waypoint cells. The Rust TD decoder is raw format support, not the complete editor serializer. Normalize FF/FF at the semantic atlas boundary while preserving raw decoder bytes. No tests or retail fixtures were executed.


## Shared INI codec — complete source-body review, 6T-C-A

The editor's shared Utility/INI.cs implements an insertion-ordered, ordinal-ignore-case section/key model; parses section headers with a leading-whitespace-tolerant bracket regex; parses key/value pairs up to the first semicolon; ignores full-line # and ; comments at document level; and ignores pre-section content. Duplicate section headers merge into the existing section and duplicate keys overwrite in place. Serialization emits sections and keys in insertion order and appends a final newline.

The reflection codec enumerates public instance properties. Parse requires a public setter; write requires a public getter. NonSerializedINIKeyAttribute excludes a property from both directions. TypeDescriptor converters are selected from instance property descriptors where available, otherwise from the property type, and receive the caller's ITypeDescriptorContext. Parse catches FormatException only; bool properties additionally accept case-insensitive yes/no after converter failure. Other exceptions propagate. Write emits value types and non-null reference values; null reference properties are omitted.

The diff implementation compares section/key values and suppresses unchanged entries. A source inconsistency is now covered by a regression test: INIDiff initializes its section dictionary with OrdinalIgnoreCase, then replaces it with a LINQ ToDictionary result that uses the default comparer. The resulting final lookup is case-sensitive. The Rust implementation preserves that behavior; the regression test is authored but not executed.

The feature branch now contains `map-editor-model::ini_codec`, `ini_properties`, and `ini_diff`. The ordered parser/formatter, typed explicit property schemas, diff model, and opaque-section retention are partial mappings; runtime TypeDescriptor discovery, exact .NET Unicode OrdinalIgnoreCase behavior, culture-sensitive conversion, and full plugin load/save orchestration remain open. `rts-core/src/inibin.rs` is not this codec. Eleven INI codec tests, five property-schema tests, and eight INI diff tests are authored but not executed. Remaining parity coverage includes exact converter exception behavior, non-ASCII comparer cases, and full TD/RA plugin lifecycle round trips.

## Shared placed-model boundary

Template is a single-cell occupier with an always-true 1×1 mask; TemplateType owns multi-cell dimensions and IconMask. Overlay is a one-cell object whose occupancy mask comes from OverlayType and whose tint defaults white. Smudge carries Type, Icon, Data and tint but does not implement ICellOccupier. Terrain implements ICellOverlapper and ICellOccupier, delegates overlap bounds/mask to TerrainType, carries Trigger and tint, raises property changes for Type/Icon/Trigger, and clones those three logical fields (tint is not copied by Clone).

Rust CellLayers stores optional numeric IDs and a template icon byte only. It does not yet represent these typed records, masks, notifications, trigger state or clone semantics. Source-body review does not establish Rust mapping or parity.


## Rust editor-record validation tranche

The feature branch now includes `map-editor-model::validation`, a shared validation API for the source dialog's collection and name constraints. TeamTypes validation covers 60 entries, TD/RA name lengths, empty and case-insensitive duplicate names, five class rows, and twenty mission rows. Trigger validation covers TD/RA collection and name limits plus empty and case-insensitive duplicate names. Length checks count UTF-16 code units to match .NET string length for non-ASCII inputs. The validator is explicit and returns structured issues; it does not mutate records or conflate validation with serialization. TD and RA wire schemas remain independent.

The authored validation tests are not evidence of execution. Build, test, formatting, Clippy, UI integration, serializer parity, and retail-asset validation remain open until run in a Rust-enabled checkout.


## Rust TeamTypes writer tranche

The feature branch now includes `map-editor-model::team_type_codec` with separate TD and RA TeamTypes record writers. TD writes the five independent boolean fields, direct mission names, lower-case techno names, and trailing reinforcable/prebuilt flags. RA writes the packed flag bits, signed-byte house ID, origin-minus-one value, trigger index, upper-case techno names, and mission catalog indexes. The RA writer uses case-insensitive trigger-name matching and exact mission-name matching, matching the different source equality paths. Both writers preserve record order and the source writer's removal of empty comma-token fields.

`MapDocument::encode_team_types` dispatches by GameVariant and accepts the ordered RA mission/trigger catalogs from the plugin host. The implementation returns typed errors for missing required house/techno references rather than reproducing a null-reference crash. It is a TeamTypes value-record writer only: no INI parser/section collection, catalog resolver, diagnostics, full scenario save/load, or trigger writer is included. The TD and RA schemas remain deliberately separate.

Validation and codec tests have been authored but not executed. No build, formatting, Clippy, UI, serializer round-trip, or retail validation is claimed.


## Rust trigger writer tranche

The feature branch now includes `map-editor-model::trigger_codec` with distinct TD and RA record writers. TD writes the source's compact six values (Event1 type, Action1 type, Event1 data, house, Action1 team, persistence) and filters empty fields before joining, preserving the original writer's positional compaction quirk. RA emits exactly 18 fields in source order, resolves house/team/trigger names with the source case-insensitive equality paths, resolves event/action catalog strings by exact match, and derives ActionControl from Action2's action index (>0 is And; index zero or missing is Only). `MapDocument::encode_triggers` selects the writer by GameVariant and takes RA catalog slices in source order.

These are record-value writers, not full trigger parsing or INI section support. The RA reader's legacy union repair and Text Trigger 1–209 clamping are not performed by the writer; they are load-time semantics and remain to be ported in a parser. Catalog fallback behavior, diagnostics, full scenario integration, and exact .NET Unicode ordinal comparison remain open. Tests are authored but not executed.


## Rust trigger reader tranche

The feature branch now includes `map-editor-model::trigger_decode` alongside the separate writers. TD parsing accepts at least five comma-separated fields, reads the optional sixth persistence value, defaults to Volatile when absent, and diagnoses/skips short records. RA parsing requires exactly 18 fields, preserves unknown persistence/event-control discriminants, reads the same positional fields as source, ignores the fourth ActionControl token (the source reader does not assign it), repairs legacy union payloads using caller-supplied variant action/event identifiers, clamps the configured Text Trigger action to 1–209, and resolves team/trigger indexes after all triggers are loaded to support forward references. Invalid event/action indexes fall back to the first catalog entry, and malformed numeric references return typed errors.

The plugin host must supply the source-ordered catalogs and the exact TD/RA low-byte event/action identifier sets; the generic model does not hard-code enum names from a particular source catalog. These functions operate on record key/value pairs, not on a complete INI parser or map load lifecycle. Tests are authored but not executed.


## Rust TeamTypes reader tranche

The feature branch now includes `map-editor-model::team_type_decode` alongside the variant-specific writers. TD reads the separate house/boolean/scalar fields, resolves HouseType and ITechnoType names, keeps mission names directly, and accepts the optional trailing reinforcable/prebuilt fields. RA reads the signed-byte house ID, packed flag bits, origin-minus-one field, class and mission counts, and source-ordered catalog indexes; its numeric trigger index is retained until `MapDocument::resolve_team_type_trigger_references` runs after the trigger section has loaded. Both readers cap class/mission iteration at five/twenty, preserve the source's silent skip when a required token is absent, report malformed class/mission shapes and unknown techno names, and return typed errors for numeric conversion failures. RA mission indexes use the source's first-entry fallback for invalid indexes.

The readers take ordered catalog slices from the plugin host and return records plus diagnostics; they do not mutate MapDocument during parsing. The MapDocument dispatch method selects TD or RA based on GameVariant. These are section-record readers only: INI lexical parsing, section extraction/order, unknown-section preservation, full load/update batching, and the plugin diagnostic text boundary remain separate work. Tests are authored but not executed.


## Building.Trigger reference cleanup integration

The trigger transaction now has `commit_triggers_edit_with_building_refs`, which mirrors the original ObservableCollection event path after each individual change. It applies `clear_dangling_building_trigger_references` to the host-supplied building-trigger property slice. The helper uses exact case-sensitive trigger-name matching and replaces non-empty references without a current trigger with `Trigger.None`. Because same-name replacement emits Added before Removed, a building reference remains valid throughout replacement. The Rust map model still does not own the full placed-building model; the application host supplies the live building properties.


## Rust shared INI and section integration tranche

The feature branch now includes `map-editor-model::ini_codec`. `IniDocument` and `IniSection` preserve insertion order, merge duplicate section headers case-insensitively, overwrite duplicate keys without moving or renaming the original key, ignore pre-section content and full-line comments, apply the source's first-semicolon value truncation, and serialize empty sections with the final newline and Windows CRLF default. `extract_section` and removal are available to the plugin host.

`MapDocument` now has section-level TeamTypes and Triggers decode/encode entry points, plus a section-save operation that updates those records in an existing INI while retaining unrelated sections and their order. Loading also captures all non-TeamTypes/non-trigger sections as opaque ordered sections, so a later save into a fresh INI can reconstruct the unmodeled parts of the input. TD uses `[TeamTypes]` and `[Triggers]`; RA uses `[TeamTypes]` and `[Trigs]`. These call the previously added variant-specific record codecs and use the source-compatible RA trigger union-fix set. This is not yet the full `INI.cs` port: runtime TypeDescriptor/reflection discovery, exact converter context/culture behavior, and automatic plugin-wide unknown-section handling and preservation of unmodeled keys inside rewritten known sections remain open. Typed property schemas and INIDiff have partial Rust mappings documented below. Eleven INI codec tests and seven MapDocument section integration tests (variant section names, TD record round-trip, RA cross-section reference resolution, failure atomicity, and TD/RA opaque-section preservation into fresh output documents) are authored but not executed. The section loader retains every non-TeamTypes/non-trigger section as an opaque ordered section until a full domain model is available.


## Atomic TeamTypes/Triggers section orchestration

`MapDocument::load_team_and_trigger_sections` now connects the ordered INI document to both variant-specific readers in source order. It reads `[TeamTypes]` first; for RA it retains each numeric TeamType.Trigger reference, then reads `[Trigs]` using the complete TeamTypes list so event/action team indexes resolve. After the complete trigger collection is decoded, it resolves the deferred TeamType.Trigger indexes. Only after every parse and reference-resolution step succeeds does it replace the document's TeamTypes, triggers, and internal trigger identities. A malformed later Trigs record therefore leaves the existing document unchanged.

`MapDocument::encode_team_and_trigger_sections` returns the matching variant sections as a pair. TD uses `[TeamTypes]` and `[Triggers]`; RA uses `[TeamTypes]` and `[Trigs]`. The full plugin lifecycle still owns the remaining section ordering, preservation of unmodeled keys inside rewritten sections, map/house/building serialization, and file/container handling. The RA cross-section load and failure-atomicity tests are authored but not executed.


## INI comparison and property conversion mapping

The Rust model now includes `IniDiff`, `IniSectionDiff`, and the source-valued `IniDiffType` discriminants (None=0, Added=1, Removed=2, Updated=4, AddedOrUpdated=5). It matches sections case-insensitively while constructing the diff, then reproduces the source's final LINQ `ToDictionary` rebuild: final section lookup is case-sensitive. Per-section key-diff membership is also case-sensitive, matching the default `Dictionary<string, INIDiffType>`. A changed section is marked Updated whether its changed keys are additions, removals, or updates. Report prefixes and tab indentation follow the source helper. Eight tests are authored and not executed.

The Rust `IniSectionSchema<T>` API supplies the explicit typed counterpart to source `ParseSection` and `WriteSection`. It supports ordered property declarations, separate parser/writer availability, non-serialized properties, custom context-aware converters, Boolean yes/no input, and omission of nullable references on write. Runtime TypeDescriptor discovery is not reproduced; each Rust model/plugin record must define its property schema. Built-in primitive number formatting is invariant rather than .NET current-culture formatting. Five tests are authored and not executed.
