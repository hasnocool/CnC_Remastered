# House codec failure semantics and integration boundary — 6U-B-F.22

Pinned upstream: `electronicarts/CnC_Remastered_Collection@f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

Run-start target: `a26718977d30b755eeac8a15af27bc45f6223711`; tree `e42561572b03f16074bb5467fe038c90eb9711e2`; recursive target tree: 608 entries, complete. Upstream tree: `04a18029c7f15ec50860ec4a01848904500d7f3c`; 1,375 entries, complete.

## Files re-read

| File | Blob SHA | Review scope |
|---|---|---|
| Upstream `CnCTDRAMapEditor/Utility/INI.cs` | `644962ee1633100acb4e1c9e5733b480f8bdaa9d` | Generic sequential ParseSection/WriteSection behavior |
| Upstream `CnCTDRAMapEditor/Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | House properties, converter and Enabled exclusion |
| Upstream TD `TiberianDawn/GamePlugin.cs` | `ae24699eb1e213ad19ba09f55e50f42aa1a809dc` | House section load/save call sites |
| Upstream RA `RedAlert/GamePlugin.cs` | `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` | House section load/save call sites |
| Rust `house_ini_codec.rs` | `6a197c3327ebefa7513cdad1cda591ab1f921f44` | Typed field conversion |
| Rust `lib.rs` | `cc726a86caf8796307945c8f7b97b64979c19b26` | MapDocument section integration |
| Rust `ini_document.rs` | `11afca28264c5337375cf39fb6d450e58c9bf3f8` | Ordered section extraction/insertion |

## Confirmed control flow

### Parse

`MapDocument::load_house_sections` first clones the ordered House list for Allies name resolution. It then iterates mutable Houses in catalog order:

1. Skip a House whose signed ID is negative.
2. Extract its matching section from the caller's collection (case-insensitive collection lookup).
3. If found, call `parse_house_section`.
4. Only after successful parsing set `enabled = true`.
5. If absent, set `enabled = false`.

Consequences from the actual call order:

- A parse error occurs after section extraction. The section is not restored to the remaining collection.
- The current House is not enabled by the failed parse because the assignment follows the fallible call.
- Earlier House mutations and earlier successfully processed Houses are not rolled back.
- Earlier property mutations within the failing House remain because the field parser uses sequential `?` propagation and direct assignment.

This matches the broad non-transactional shape of the upstream reflection parser, but exact per-property ordering is not equivalent: the Rust codec's fixed field order must be compared against .NET PropertyDescriptor enumeration before claiming exact partial-mutation parity.

### Write

`MapDocument::write_house_sections` skips negative-ID and disabled Houses, then calls `sections.add(name)` before the fallible field writer.

Consequences:

- If Allies conversion fails, an empty House section may already have been inserted.
- If a later field write fails, preceding key writes remain.
- Existing section keys are retained because the writer inserts/replaces individual known keys rather than clearing the collection.
- This is non-transactional and can leave a partially written section.

No rollback or staging buffer exists in this API.

## Context gap

The pinned plugins pass distinct contexts to the same House codec operations:

| Variant | Parse | Write |
|---|---:|---:|
| Tiberian Dawn | `FractionalPercentages=false` | `false` |
| Red Alert | `true` | `true` |

The Rust `parse_house_section`, `write_house_section`, `load_house_sections`, and `write_house_sections` signatures do not accept a variant/operation/context value. The current known House fields do not demonstrate a percentage-valued converter, but dropping the context at this boundary prevents faithful extension to the remaining Basic/Map/Steam codecs and makes the source call-site distinction unrepresentable.

Required design: carry a typed context containing game variant, operation (parse/write), and fractional-percentage policy. Do not infer operation from a mutable global or collapse the TD/RA matrix. A typed House-specific implementation may currently leave the percentage flag unused, but must retain and validate it at the integration boundary.

## Evidence classification

- **Source-confirmed:** order of extraction, parse, Enabled assignment, section insertion and per-field mutation described above.
- **Code-inspection finding:** the Rust APIs are non-transactional and omit explicit operation/variant context.
- **Not established:** exact equivalence of .NET PropertyDescriptor enumeration order to the Rust fixed field order.
- **Not executed:** no Cargo tests, formatter, Clippy, .NET differential test or retail scenario round-trip was run in this audit.

## Required tests and remediation

1. Valid early property followed by invalid later property: assert earlier mutation remains.
2. Map-level parse error: assert extracted section remains absent and failing House remains disabled.
3. Multiple Houses: assert earlier successful House state remains after a later House fails.
4. Write failure after section creation: assert whether partial section mutation is retained; preserve this deliberately or stage writes and document a behavior change.
5. Verify negative-ID House skip, absent-section disable, present-section enable, and disabled House save filtering.
6. Add explicit context constructors/table tests for TD parse=false, TD write=false, RA parse=true, RA write=true.
7. Compare source property order with actual .NET runtime metadata behavior before asserting exact partial-mutation parity.
8. Integrate this codec into a scenario coordinator only after the failure and context contracts are explicit.

The source inventory is unchanged by this Rust-only review. No C# file is promoted to Rust-mapped, Tested or Complete.
