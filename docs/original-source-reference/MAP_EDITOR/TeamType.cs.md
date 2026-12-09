# TeamType.cs — editor team composition and mission sequence

> **Source status: Body reviewed. Rust mapping: integrated.** The shared records and deep-clone behavior are implemented in `crates/map-editor-model/src/team_type.rs` and stored in MapDocument; the TD/RA scenario serializers and property dialog remain pending.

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

Map owns List<TeamType>. The game-specific GamePlugin implementations serialize team records and mission entries; this shared editor model does not establish identical TD and RA wire/INI schemas. Rust mapping: TeamTypeClass and TeamTypeMission preserve the u8 count and i32 argument widths; TeamType preserves all scalar flags, null-capable name/house/trigger fields, ordered vectors and the default Trigger.None value. Clone recursively copies class/mission rows. HouseType and ITechnoType object references are represented by nullable stable catalog names and resolved by the game-specific boundary. matches_name implements the source's case-insensitive string comparison; Rust does not overload record equality, preserving the distinction from the source's reference-equality path. MapDocument::replace_team_types provides the replace-all accepted-transaction boundary. Editor JSON interchange v2 persists the records while v1 defaults missing lists to empty.

Deterministic Rust tests cover defaults, deep clone isolation and case-insensitive name matching. Test definitions were added but were not executed in this session; TD/RA INI serialization and dialog parity remain unverified.
