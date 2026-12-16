# MapContext, batched map updates, and house-alliance INI conversion — 6U-B-F.11

Pinned upstream: `electronicarts/CnC_Remastered_Collection@f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

This guide records the source contracts needed by the typed scenario codec. It does not claim Rust parity or executed tests.

## Exact source files and identities

| File | Blob SHA | Scope |
|---|---|---|
| `CnCTDRAMapEditor/Model/Map.cs` | `1b478aebee005a8db2b4b7bfb4e044356829bd5c` | MapContext and Map update batching |
| `CnCTDRAMapEditor/Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | AlliesMask, converter, House |
| `CnCTDRAMapEditor/Model/HouseType.cs` | `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5` | House identity/equality used by converter |
| `CnCTDRAMapEditor/Utility/INI.cs` | `644962ee1633100acb4e1c9e5733b480f8bdaa9d` | ParseSection/WriteSection converter dispatch |
| TD `GamePlugin.cs` | `ae24699eb1e213ad19ba09f55e50f42aa1a809dc` | Load/save call sites |
| RA `GamePlugin.cs` | `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` | Load/save call sites |

## MapContext contract

`MapContext` is a public class in the Map model source implementing `ITypeDescriptorContext`.

- `Container`, `PropertyDescriptor`: public getters/private setters; not assigned by its constructor, so remain null in the inspected implementation.
- `Instance`: public getter/private setter; constructor assigns the supplied Map.
- `Map`: convenience cast of Instance to Map.
- `FractionalPercentages`: readonly Boolean initialized by the constructor.
- Constructor: `MapContext(Map map, bool fractionalPercentages)`.
- `GetService(Type serviceType)` returns null for every service type.
- `OnComponentChanged()` is a no-op.
- `OnComponentChanging()` always returns true.

This context is not a general service provider. It is a small adapter carrying the Map reference and the percentage interpretation switch. Converters explicitly require the context to be a MapContext before advertising string conversion.

## Percentage and Boolean converter implications

The shared BasicSection converters require MapContext and string source/destination types. The percentage converter reads FractionalPercentages; its numeric parsing uses decimal/int TryParse and therefore returns null for an unparseable value rather than throwing a FormatException itself. The generic INI parser's special FormatException Boolean fallback is a separate path and must not be conflated with converter-returned null.

The RA variant's BooleanTypeConverter emits `1` or `0`; parsing checks the first uppercased character and accepts T, Y or 1 as true. A context of the wrong type makes CanConvertFrom/To false.

## AlliesMask data contract

`AlliesMask` is a value type containing a signed 32-bit integer `Value`.

- Constructor stores the supplied integer without validation.
- `Set(int id)` and `Clear(int id)` accept only IDs 0 through 31; otherwise throw ArgumentOutOfRangeException.
- Set uses bitwise OR with `1 << id`; Clear ANDs with the complement.
- Enumeration scans bit positions 0 through 31 in ascending order.
- Equality compares Value to the supplied object via Int32.Equals; hash code is Value's hash.
- ToString returns the integer mask, not the house-name representation.

The signed storage still represents all 32 bit positions. Rust should use an explicitly sized u32 mask and define conversion at the boundary; do not narrow to 31 bits or use a signed shift with language-dependent overflow assumptions.

## AlliesMaskTypeConverter

The converter is attached to House.Allies.

**ConvertTo** accepts only an AlliesMask and a MapContext targeting string. It enumerates set bits in ascending ID order, searches Map.Houses for each matching HouseType ID, appends the canonical HouseType.Name when found, omits bits for which no house exists, and joins names with commas and no added spaces.

**ConvertFrom** accepts only a string under MapContext. It splits on commas, resolves each token against Map.Houses using HouseType.Equals(string), and sets the matching house ID. Unknown tokens are silently ignored. Duplicate names simply set the same bit again. Empty tokens are also ignored unless a house has an empty name.

HouseType.Equals(string) uses OrdinalIgnoreCase. Thus input house names are case-insensitive, while output always uses canonical catalog spelling/order. This is not a numeric-mask parser.

The converter obtains the Map through context.Instance; a valid MapContext with a null/non-Map Instance would fail when it accesses Houses. The normal constructor always receives Map in the audited call sites.

## House record and serialization

House has a readonly HouseType reference and these properties:

- Enabled: Boolean, DefaultValue(true), NonSerializedINIKey; editor/runtime state, excluded from INI.
- Allies: AlliesMask, converted to/from comma-separated house names.
- MaxBuilding: Int32, DefaultValue(150).
- MaxUnit: Int32, DefaultValue(150).
- Edge: String, DefaultValue("North").
- Credits: Int32, DefaultValue(0), explicitly initialized to zero.

The constructor stores the supplied HouseType and initializes Allies to a mask containing only that house's own ID. It does not initialize the other auto-properties explicitly. The plugin's SetDefault reflection pass subsequently assigns their DefaultValueAttribute values.

## Load/save call-chain findings

TD and RA both wrap LoadINI in Map.BeginUpdate/EndUpdate. Their per-house INI section is found by the canonical HouseType.Name. When present, ParseSection receives a new MapContext with the variant's load flag and the House; then Enabled becomes true. When absent, Enabled becomes false.

**Verified call-site correction:** TD house parsing uses `MapContext(false)` and TD house writing also uses `MapContext(false)`. RA house parsing uses `MapContext(true)`, and RA house writing also uses `MapContext(true)` (the RA `SaveINI` house loop). Do not generalize the RA writer's context from its Basic/Map/Steam calls: those three sections use `MapContext(false)`, while RA house sections use `MapContext(true)`. The RA Map section is parsed with `MapContext(true)` but written with `MapContext(false)`. The `FractionalPercentages` flag has no direct effect on `AlliesMaskTypeConverter`; this distinction is still part of the exact call contract and matters if more converters are added to these records.

The source uses the INI reflection writer for House, so Enabled is omitted by NonSerializedINIKey. Allies is serialized through AlliesMaskTypeConverter, and other public readable/writable properties are converted by their property/type converters.

## Map update batching and failure behavior

Map stores an integer updateCount and a Boolean updating flag.

- BeginUpdate increments updateCount.
- EndUpdate decrements updateCount and invokes Update only when the resulting count is exactly zero.
- Nested batches are supported by the counter.
- There is no guard against EndUpdate without a matching BeginUpdate; the count can become negative, and Update is then not invoked.
- The methods do not themselves use IDisposable/RAII or exception-safe scope management.

Both plugin LoadINI methods call BeginUpdate before parsing and call EndUpdate at the normal end. The audited bodies do not place the entire operation in try/finally. An exception before EndUpdate can leave the Map batch depth elevated, deferring derived updates for subsequent mutations.

Map.Update sets updating=true, processes queued resource/wall invalidations and overlapper refresh, then clears invalidation collections/flags and sets updating=false. The inspected implementation does not use try/finally around this sequence; an exception in a derived update can leave updating=true and pending state uncleared. Event handlers consult updating/updateCount to avoid recursively applying derived updates during a batch.

This behavior is a source defect/robustness concern, not a desirable Rust API. The Rust design should use a scoped batch guard that always balances depth and a recoverable derived-update phase, while tests must verify observable successful-load ordering and define deliberate error semantics.

## Rust mapping requirements

1. Define MapContext-equivalent typed conversion context with explicit variant and load/save mode; do not pass a bare Boolean whose meaning is easy to invert.
2. Implement AlliesMask as u32 with checked IDs 0..31 and ascending-bit iteration.
3. Implement house-name resolution using ASCII/Unicode case behavior equivalent to .NET OrdinalIgnoreCase; verify the exact accepted character semantics before broad Unicode claims.
4. Serialize allies as canonical comma-separated names in ascending house-ID order; silently ignored unknown input tokens are a source behavior that needs a compatibility test.
5. Exclude Enabled from scenario output while retaining its runtime default true.
6. Apply House DefaultValue values in explicit Rust construction, then preserve plugin Enabled behavior based on section presence.
7. Replace manual BeginUpdate/EndUpdate with a scoped guard; test nested batches, early-return/error unwinding, and one derived update at outermost completion.
8. Preserve the observed TD/RA conversion flags separately for load and save.

## Verification status

- Source bodies fetched at the pinned commit; blob identities recorded above.
- House.cs advanced from Partially reviewed to Body reviewed. Map.cs was already Body reviewed; this guide deepens its MapContext/update dependency trace without changing its status.
- No Rust source was modified.
- No Cargo, .NET differential, formatting, Clippy, GUI or retail scenario tests were executed.
- Rust-mapped, Tested and Complete were not promoted.
