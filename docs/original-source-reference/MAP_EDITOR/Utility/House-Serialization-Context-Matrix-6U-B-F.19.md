# House section serialization and MapContext matrix — 6U-B-F.19

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Exact source files

| File | Pinned blob SHA | Responsibility |
|---|---|---|
| `Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | AlliesMask, converter, common House properties |
| `Model/Map.cs` | `1b478aebee005a8db2b4b7bfb4e044356829bd5d` | MapContext and ordered House construction |
| `Utility/INI.cs` | `644962ee1633100acb4e1c9e5733b480f8bdaa9d` | Reflection-based section codec |
| `TiberianDawn/GamePlugin.cs` | `ae24699eb1e213ad19ba09f55e50f42aa1a809dc` | TD load/save call sites |
| `RedAlert/GamePlugin.cs` | `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` | RA load/save call sites |

## House section context matrix

| Variant | Operation | MapContext.FractionalPercentages |
|---|---|---:|
| TD | Parse House section | false |
| TD | Write House section | false |
| RA | Parse House section | true |
| RA | Write House section | true |

Call-site anchors: [TD parse](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs#L803-L822), [TD write](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs#L1131-L1138), [RA parse](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L1104-L1122), [RA write](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/GamePlugin.cs#L1469-L1476).

A present House section is parsed and sets `Enabled=true`; an absent section sets `Enabled=false`. Negative-ID Houses are skipped during parsing. Saving skips negative-ID and disabled Houses. The shared INI codec additionally skips `NonSerializedINIKey`, so Enabled is never emitted as an INI key.

## Basic, Map and Steam differ

| Variant | Parse Basic/Map/Steam | Write Basic/Map/Steam |
|---|---:|---:|
| TD | false | false |
| RA | true | false |

Thus RA House writing uses true while RA Basic/Map/Steam writing uses false. A Rust codec must carry context per section operation, not choose a single flag per variant.

The AlliesMask converter does not itself inspect FractionalPercentages. The flag still belongs in the generic codec context because other property converters may inspect it.

## INI reflection codec

[Pinned INI.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Utility/INI.cs) implements these behaviors:

- Parse enumerates public instance properties with public setters.
- `NonSerializedINIKey` properties are skipped.
- PropertyDescriptor's converter is preferred, falling back to TypeDescriptor for the property type.
- Conversion runs only when `CanConvertFrom(context, string)` succeeds.
- Each successful value is assigned immediately through its setter.
- Only FormatException is caught. Boolean values retry lowercased exact `yes` or `no`; otherwise the exception is rethrown.
- Write enumerates public readable properties, skips the same attribute, omits null reference values, and converts only when `CanConvertTo(context, string)` succeeds.
- Parse and write mutate state incrementally; neither operation is transactional.

## AlliesMask converter

[House.cs converter lines 86–144](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Model/House.cs#L86-L144):

- Both conversion capability checks require MapContext; source/destination must be string as appropriate.
- ConvertFrom returns null when the gate fails. With a valid context it obtains Map from context.Instance, splits on literal commas, resolves each token against Map.Houses in array order using HouseType.Equals(string), and sets the matching House ID.
- Tokens are not trimmed. Unknown names are ignored; duplicates are idempotent.
- ConvertTo returns null for wrong value/context/destination. It enumerates set IDs in ascending bit order, resolves against active Map.Houses in array order, omits unresolved IDs and joins canonical names with commas.
- The converter does not use FractionalPercentages.

## Current Rust implementation boundary

Current `editor_house.rs` blob at run start: `dff33b71d60cb8142bdd76efcb5e64199fea7194`.

It contains the static TD/RA catalogs, common EditorHouse state, RA settings, self-alliance, and active-map AlliesMask text helpers. The helpers reproduce the static-catalog token/bit ordering contract. They are not currently called by a typed INI section codec or a plugin load/save pipeline.

The Rust Option-based unsupported-context boundary is safer and more explicit than .NET's null return, but is not a TypeDescriptor dispatcher. ASCII case-insensitive comparison is adequate for the fixed ASCII catalogs; arbitrary dynamic Unicode OrdinalIgnoreCase equivalence is unproven.

## Required Rust work

1. Add explicit codec context with variant, operation and FractionalPercentages.
2. Implement typed House parse/write over the ordered INI document.
3. Preserve TD false/false and RA true/true for House sections.
4. Set Enabled from section presence and omit disabled Houses on save.
5. Resolve names only against the active ordered House array.
6. Preserve literal comma splitting without trimming, unknown-name omission, duplicate idempotence, ascending output bits and omission of unresolved IDs.
7. Record the deliberate difference between source incremental mutation and any staged/transactional Rust parser.
8. Test all context combinations, present/absent sections, malformed scalar values, Enabled exclusion and exact AlliesMask strings.

## Evidence

Pinned source bodies and line ranges were fetched; current Rust model source was fetched. No Cargo/.NET tests, formatting, Clippy, differential fixtures or retail round-trip were executed. No inventory status is promoted.
