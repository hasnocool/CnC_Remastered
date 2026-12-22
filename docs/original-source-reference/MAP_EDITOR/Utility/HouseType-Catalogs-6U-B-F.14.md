# TD and RA HouseType catalogs — 6U-B-F.14

Upstream: [electronicarts/CnC_Remastered_Collection](https://github.com/electronicarts/CnC_Remastered_Collection/tree/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae)

Pinned sources:
- TD `CnCTDRAMapEditor/TiberianDawn/HouseTypes.cs`, blob `9c9477bbae056736a85a0bd198fa8602cf8bc0b0`.
- RA `CnCTDRAMapEditor/RedAlert/HouseTypes.cs`, blob `af4f886fd39ea0ad220674df21d55ba07137d8d8`.
- Shared `CnCTDRAMapEditor/Model/HouseType.cs`, blob `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5`.

## Scope and status

Both complete static class bodies were read at the pinned commit. Both inventory rows were already Body reviewed, so this tranche adds a focused comparative guide and does not promote their status. The TD and RA HouseTypes.cs source paths are now Rust-mapped to the concrete catalog and GetBasePlayer implementation in crates/map-editor-model/src/editor_house.rs. Their tests are authored but not executed; Tested/Complete are not claimed. The shared HouseType.cs path remains Body reviewed because arbitrary constructor, hash, and ToString parity are not yet complete.

## TD catalog

The class declares ten public static readonly `HouseType` instances:

| ID | Field | Canonical name | Unit color | Building color | Overrides |
|---:|---|---|---|---|---|
| 0 | Good | GoodGuy | GOOD | GOOD | — |
| 1 | Bad | BadGuy | BAD_UNIT | BAD_STRUCTURE | harv→BAD_STRUCTURE; mcv→BAD_STRUCTURE |
| 2 | Neutral | Neutral | null | null | — |
| 3 | Special | Special | null | null | — |
| 4 | Multi1 | Multi1 | MULTI1 | MULTI1 | — |
| 5 | Multi2 | Multi2 | MULTI2 | MULTI2 | — |
| 6 | Multi3 | Multi3 | MULTI3 | MULTI3 | — |
| 7 | Multi4 | Multi4 | MULTI4 | MULTI4 | — |
| 8 | Multi5 | Multi5 | MULTI5 | MULTI5 | — |
| 9 | Multi6 | Multi6 | MULTI6 | MULTI6 | — |

The four-argument constructor is used for BadGuy to distinguish unit and building colors and provide two per-object overrides. All other entries use either the two-argument or three-argument overload.

TD `GetBasePlayer(player)` returns GoodGuy only when the input equals BadGuy; every other input returns BadGuy. It is not a general faction-pair lookup.

## RA catalog

The class declares twenty public static readonly instances:

| ID | Field | Canonical name | Unit/building team color |
|---:|---|---|---|
| 0 | Spain | Spain | SPAIN |
| 1 | Greece | Greece | GREECE |
| 2 | USSR | USSR | USSR |
| 3 | England | England | ENGLAND |
| 4 | Ukraine | Ukraine | UKRAINE |
| 5 | Germany | Germany | GERMANY |
| 6 | France | France | FRANCE |
| 7 | Turkey | Turkey | TURKEY |
| 8 | Good | GoodGuy | GOOD |
| 9 | Bad | BadGuy | BAD |
| 10 | Neutral | Neutral | null |
| 11 | Special | Special | null |
| 12 | Multi1 | Multi1 | MULTI1 |
| 13 | Multi2 | Multi2 | MULTI2 |
| 14 | Multi3 | Multi3 | MULTI3 |
| 15 | Multi4 | Multi4 | MULTI4 |
| 16 | Multi5 | Multi5 | MULTI5 |
| 17 | Multi6 | Multi6 | MULTI6 |
| 18 | Multi7 | Multi7 | MULTI7 |
| 19 | Multi8 | Multi8 | MULTI8 |

RA uses the three-argument overload for named factions and multiplayer entries, assigning the same color to unit and building rendering. No RA entry supplies per-object override tuples.

RA `GetBasePlayer(player)` returns GoodGuy for USSR, Ukraine or BadGuy; all other inputs return BadGuy. This differs materially from TD and must remain variant-specific.

## Static catalog construction

Each class has a private static `HouseType[] Types`. Its static constructor:
1. Calls `typeof(HouseTypes).GetFields(BindingFlags.Static | BindingFlags.Public)`.
2. Keeps fields that are init-only and whose declared field type is assignable to HouseType.
3. Reads each field value and casts it to HouseType.
4. Materializes the sequence with `ToArray()`.

`GetTypes()` returns the stored array as `IEnumerable<HouseType>`; it does not clone or sort it. The source therefore derives catalog order from reflection field enumeration. The declarations have ascending IDs, but the C# reflection API does not make metadata enumeration order a portable ordering contract. Rust should declare explicit ordered slices and validate IDs rather than emulate reflection ordering.

## Shared HouseType behavior

The shared class stores:
- `ID`: signed byte, private setter.
- `Name`: string, private setter.
- `UnitTeamColor` and `BuildingTeamColor`: nullable strings, private setters.
- `OverrideTeamColors`: mutable `IDictionary<string,string>` exposed through a private-set property; constructed with `ToDictionary` from the optional tuples.

Constructors:
- `HouseType(sbyte, string, string, string, params (string type, string teamColor)[])` sets distinct unit/building colors and builds the override dictionary.
- `HouseType(sbyte, string, string)` uses one color for both.
- `HouseType(sbyte, string)` delegates with null color.

Equality has three distinct contracts:
- HouseType-to-HouseType calls `this == obj`; because this class defines no equality operator, this is reference identity, not ID equality.
- HouseType-to-sbyte compares IDs.
- HouseType-to-string compares canonical names with `StringComparison.OrdinalIgnoreCase`.
- Other object types fall back to `object.Equals`.

Hash code is ID-based even though HouseType-to-HouseType equality is reference identity. Distinct HouseType objects with the same ID can therefore have equal hashes without being equal, which is legal but important when translating equality into Rust. The type is a class and catalog entries are singleton instances in these static catalogs.

`ToString()` returns Name.

## House and alliance implications

TD has 10 IDs (0–9); RA has 20 IDs (0–19). Both fit the source AlliesMask domain 0–31. The House constructor seeds self-alliance with `1 << Type.ID`. House-name conversion resolves names through the map's actual House array and compares names case-insensitively; it is not a cross-variant global lookup.

The two GetBasePlayer functions are separate variant rules. Do not replace them with one shared heuristic. HouseType ID/name/color catalogs should be explicit data tables, while the contextual converter should resolve against the active map's selected catalog.

## Rust mapping and verification requirements

Current `crates/map-editor-model/src/allies_mask.rs` implements only the signed 32-bit bitfield primitive. No HouseType catalog or House model was found in the inspected crate export/source. The existing `GameVariant` type can select a variant catalog, but a concrete mapping has not yet been implemented.

Required Rust work:
1. Add explicit TD and RA HouseType catalog records in ascending ID order.
2. Preserve nullable team-color fields and TD's two BadGuy override entries.
3. Implement name lookup with ASCII/Unicode behavior matching .NET OrdinalIgnoreCase for the actual catalog strings.
4. Implement variant-specific GetBasePlayer semantics.
5. Resolve AlliesMask names only against the active map's House instances/catalog.
6. Add tests for every ID/name, duplicate or unknown names, case-insensitive lookup, team-color overrides and base-player differences.
7. Execute tests and compare serialized results with pinned .NET behavior before advancing Rust-mapped/Tested.

No Cargo, .NET, formatting, Clippy or retail scenario tests were executed in this run.


## Rust mapping evidence — 6U-B-F.17

The TD and RA catalog declarations and both GetBasePlayer implementations are integrated in `map-editor-model::editor_house`. Explicit ordered arrays replace the source's reflection-derived field enumeration while preserving the observed declaration/ID order. Catalog colors, nullable color entries, and TD BadGuy's case-sensitive `harv`/`mcv` override dictionary entries are represented. Six authored tests cover catalog counts/IDs, overrides, base-player rules, defaults and alliance conversion. They have not run, so these two source paths are Rust-mapped only, not Tested or Complete.
