# TeamType.cs — editor team composition and mission sequence

> **Source status: Body reviewed. Rust mapping: partial (records and staged collection transaction); serializer/UI integration and source object-equality semantics remain open.** Complete source body inspected at the pinned upstream commit.

- Upstream: [CnCTDRAMapEditor/Model/TeamType.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Model/TeamType.cs)
- Upstream blob: 9cbb2cf5d0a574290c3113b06b7bcb12ad3096c4
- Namespace: MobiusEditor.Model.
- Imports: MobiusEditor.Interface; System; System.Collections.Generic; System.Linq.

## TeamTypeClass

Public ICloneable record with Type:ITechnoType and Count:byte auto-properties. Clone returns a new record copying Type by reference and Count by value. Explicit ICloneable.Clone delegates to Clone.

## TeamTypeMission

Public ICloneable record with Mission:string and Argument:int auto-properties. Clone returns a new record copying both values. Explicit ICloneable.Clone delegates to Clone.

## TeamType

Public class implementing INamedType and ICloneable. Static readonly None string is "None". Public auto-properties: Name:string; House:HouseType; IsRoundAbout, IsLearning, IsSuicide, IsAutocreate, IsMercenary:bool; RecruitPriority:int; MaxAllowed, InitNum, Fear:byte; IsReinforcable, IsPrebuilt:bool; Origin:int; Trigger:string initialized to Model.Trigger.None. Classes:List<TeamTypeClass> and Missions:List<TeamTypeMission> are get-only lists initialized to empty lists.

Clone copies all scalar/name/house/trigger values into a new TeamType. House is shared by reference. It appends c.Clone() for every Classes entry and m.Clone() for every Missions entry, producing new list entries and containers. TeamTypeClass.Type references remain shared because TeamTypeClass.Clone copies Type directly.

Equals(object) returns this == obj for another TeamType; no operator overload is declared in this file, so this is reference equality. String comparison is case-insensitive against Name; other values use base.Equals. GetHashCode uses Name.GetHashCode() and ToString returns Name. Null Name therefore makes either method throw. Explicit ICloneable.Clone delegates to Clone.

## Map and serializer boundary

Map owns List<TeamType>. The game-specific GamePlugin implementations serialize team records and mission entries; this shared editor model does not establish identical TD and RA wire/INI schemas. The Rust branch `feat/team-types-model-transaction` now contains `map-editor-model::team_types` with TeamType, TeamTypeClass, TeamTypeMission, HouseTypeRef, and category-qualified TechnoTypeRef records. The scalar widths and nullable source properties are represented explicitly: HouseType/ITechnoType IDs are signed bytes, class Count is u8, mission Argument and RecruitPriority/Origin are i32, and MaxAllowed/InitNum/Fear are u8. The TeamType default preserves Trigger.None as "None". `map-editor-model::validation::validate_team_types` now exposes the source dialog's collection limit (60), TD/RA name limits (8/23 UTF-16 code units), empty/duplicate-name checks, and five-class/twenty-mission row limits. Validation is explicit and does not silently prevent a caller from staging or committing data; both edit-session types expose `validate(variant)` so a UI host can check its working copy before acceptance. The new `team_type_codec` module writes the TD separate-boolean/direct-mission schema and the RA packed-flag/catalog-index schema independently. The paired `team_type_decode` module reads both schemas, preserves the distinct field orders and count caps, resolves house/techno/mission references using caller-supplied source-order catalogs, preserves RA's numeric trigger reference until the later post-trigger-load pass, and reproduces the source's truncated-record skip and malformed-item diagnostics. The paired `trigger_codec` module now writes TD's compact six-field trigger record and RA's exact 18-token trigger record. `MapDocument::encode_team_types` selects the correct writer from its GameVariant and accepts the plugin-owned mission catalog because its ordering is part of the RA wire contract, and uses the MapDocument's ordered trigger collection for trigger indexes. Missing required house/techno references return typed errors rather than panicking.

MapDocument now owns an ordered TeamTypes vector and exposes a staged edit: begin deep-clones the collection and nested class/mission records; commit replaces the entire collection; dropping the staged value leaves the map unchanged. This follows TeamTypesDialog's clone-and-replace caller behavior. It does not yet implement the original TeamType.Equals/GetHashCode/ToString object semantics, catalog object identity, TeamTypesDialog UI behavior, MainForm dirty-state integration, or TD/RA serializer schemas. The lightweight references preserve catalog kind/ID/name, not the complete HouseType/InfantryType/UnitType objects.

Four model-level and two aggregate transaction tests were authored for the TeamType records and transaction. A separate eight-test validation tranche covers variant name lengths, duplicate/empty names, collection limits, nested row limits, and .NET-compatible UTF-16 length counting. They have not been executed; no Rust build, formatting, Clippy, or retail validation is claimed. The six TeamTypesDialog/TriggersDialog code-behind, designer, and ResX inventory entries remain unchanged and are not marked Rust-mapped, Tested, or Complete.
