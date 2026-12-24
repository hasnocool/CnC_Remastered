# House INI codec source comparison — 6U-B-F.21

Pinned upstream: `electronicarts/CnC_Remastered_Collection@f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

Run-start target: `870ed6346ad3a74b9c9edd84edf298e9cc32a53b`; target tree: `cd57d47a6c83ff14012e0ee8fbd59aa53657c193`; recursive tree: 607 entries, complete. Upstream recursive tree: 1,375 entries, complete.

## Exact files and identities

| File | Blob SHA | Scope |
|---|---|---|
| Upstream `CnCTDRAMapEditor/Utility/INI.cs` | `644962ee1633100acb4e1c9e5733b480f8bdaa9d` | Ordered INI collections, parsing, reflection conversion and diff |
| Upstream `CnCTDRAMapEditor/Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | Common House fields, AlliesMask converter, serialization exclusion |
| Upstream TD `TiberianDawn/GamePlugin.cs` | `ae24699eb1e213ad19ba09f55e50f42aa1a809dc` | House section parse/write call sites |
| Upstream RA `RedAlert/GamePlugin.cs` | `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` | House section parse/write call sites |
| Rust `crates/map-editor-model/src/house_ini_codec.rs` | `eb682d0bd53728198721fccfdf29d08953dad971` | Typed House field codec |
| Rust `crates/map-editor-model/src/ini_document.rs` | `11afca28264c5337375cf39fb6d450e58c9bf3f8` | Ordered case-insensitive INI structure |
| Rust `crates/map-editor-model/src/editor_house.rs` | `dff33b71d60cb8142bdd76efcb5e64199fea7194` | TD/RA editor House catalogs and records |

## Upstream behavior established from bodies

### Generic INI section conversion

`INI.ParseSection<T>` obtains property descriptors and public instance properties with public setters. It iterates that reflection property sequence. For each property it:

1. Skips `NonSerializedINIKeyAttribute`.
2. Checks whether the section contains the property name (the underlying OrderedDictionary is case-insensitive).
3. Selects the property descriptor converter, falling back to `TypeDescriptor.GetConverter`.
4. Checks `CanConvertFrom(context, string)`; unsupported conversions are skipped.
5. Calls `ConvertFromString(context, value)` and immediately invokes the property setter.
6. Catches only `FormatException` specially. For Boolean properties it accepts exact lowercase-normalized `yes` and `no`; other values rethrow the original format error. Other exception types propagate.

This is sequential, non-transactional mutation. A later error does not roll back earlier property setters.

`INI.WriteSection<T>` selects public instance properties with public getters, skips `NonSerializedINIKeyAttribute`, omits null reference values, checks `CanConvertTo(context, string)`, then writes the converted value immediately. Existing unrelated keys are not cleared.

### House and plugin behavior

The House source excludes `Enabled` with `NonSerializedINIKeyAttribute`. The TD plugin iterates the map's ordered Houses, skips negative IDs, extracts each matching section, parses it with `MapContext(Map, false)`, then enables the House; absent sections disable it. The RA plugin has the same section-presence policy but uses `MapContext(Map, true)`. Both writers skip negative-ID and disabled Houses; TD writes with false context and RA with true context.

The generic converter context is part of the upstream API even though the current AlliesMask converter's name resolution is based on the active map House collection rather than the fractional-percentage flag.

## Rust implementation review

`house_ini_codec.rs` now contains typed common fields (Allies, MaxBuilding, MaxUnit, Edge, Credits) and the five RA-only fields (MaxInfantry, MaxVessel, TechLevel, IQ, PlayerControl). It uses active-map House records for Allies conversion, does not parse or write Enabled, preserves unrelated keys on write, and emits Boolean text as `True`/`False`.

The codec applies fields in a fixed explicit order. Missing keys preserve the current/default field value. Integer parsing trims surrounding whitespace before parsing. The initial Boolean implementation did not match .NET whitespace handling for true/false; this run corrected it so true/false are trimmed (matching Boolean.Parse), while the FormatException yes/no fallback remains case-insensitive but untrimmed (matching the source's ToLower comparison). TD records have no RA settings, so RA-only keys are ignored when parsing TD.

`MapDocument::load_house_sections` snapshots the ordered House list for converter resolution, then walks mutable Houses in catalog order. Negative IDs are skipped. Each matching section is extracted before parse; successful parse sets Enabled=true, while absence sets Enabled=false. `write_house_sections` emits only nonnegative enabled Houses in catalog order into existing/additional sections.

The current codec has three unit tests authored in the file. The repository Actions query for the run-start commit returned no push workflow runs; this is not evidence that tests passed. No Cargo execution is claimed in this audit.

## Compatibility assessment and remaining gaps

- The typed codec is a concrete implementation, not merely documentation. It is still a partial replacement for generic reflection conversion: it hardcodes the known House schema and does not expose a generic `ITypeDescriptorContext`/converter capability contract. That is acceptable for a typed House-specific layer only if the operation/variant context policy remains explicit at the plugin boundary.
- The TD/RA House section call sites have different context values (TD false, RA true) for both parse and write. The current House codec API has no context parameter. Current House properties do not use fractional-percentage conversion, but the context difference must not be generalized away when adding Basic/Map/Steam codecs.
- Parsing is intentionally sequential and can partially mutate a House before an error, matching the upstream reflection loop's mutation timing. At the map level, the section has already been extracted when parsing begins, so an error leaves it removed from the remaining INI collection. Preserve this if strict failure-path parity is the goal; a transactional alternative must be recorded as an intentional behavior change.
- Rust's `write_house_section` writes a fixed field list rather than reflecting over properties. New C# House properties require an explicit Rust schema update.
- A source-parity regression test was added for whitespace around Boolean true and yes tokens. The true/false case should succeed after trimming; the yes/no fallback intentionally rejects surrounding whitespace. Tests remain unexecuted. Remaining gaps include all per-field malformed inputs, property-order partial mutation, extracted-section state after parse failure, disabled/negative House filtering, case-variant duplicate keys, and TD/RA plugin-level end-to-end integration.
- No source inventory status changes follow from reviewing Rust code. Original C# House/INI/plugin status remains as recorded in the 1,331-path inventory.

## Required next work

1. Add an explicit `HouseIniContext { variant, operation, fractional_percentages }` or equivalent boundary and assert TD parse/write false and RA parse/write true at integration call sites; document that the current House scalar fields do not consume the percentage flag.
2. Add failure-order tests: valid early field followed by invalid later field must retain the earlier mutation; a failed map-level parse must demonstrate the section extraction behavior.
3. Add tests for every RA-only field, malformed Boolean values, case-insensitive key lookup, unknown keys, missing section disablement, present section enablement, negative-ID skipping, disabled-house save filtering and preservation of unrelated section keys.
4. Integrate the codec into a single typed scenario coordinator without pretending that this alone replaces TD/RA INI/BIN/MEG/PGM container workflows.
5. Execute `cargo test -p map-editor-model`, workspace tests, rustfmt and Clippy in a Rust-enabled environment. Until then all tests remain authored/unverified.

