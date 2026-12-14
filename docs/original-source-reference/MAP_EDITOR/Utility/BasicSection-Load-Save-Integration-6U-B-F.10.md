# BasicSection scenario load/save integration — 6U-B-F.10

Upstream baseline: `electronicarts/CnC_Remastered_Collection` at `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Scope and evidence

This tranche re-traced the Basic section through the complete TD and RA plugin source bodies and the shared INI reflection codec. It does not reclassify the already Body reviewed GamePlugin or INI.cs inventory rows. The relevant pinned source blobs are:

- TD GamePlugin: `CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs`
- RA GamePlugin: `CnCTDRAMapEditor/RedAlert/GamePlugin.cs`
- Shared codec: `CnCTDRAMapEditor/Utility/INI.cs`
- Shared model: `CnCTDRAMapEditor/Model/BasicSection.cs`
- Variant models: `TiberianDawn/BasicSection.cs`, `RedAlert/BasicSection.cs`

The source bodies were fetched at the pinned commit. This is a call-chain audit, not a claim that .NET runtime conversion or retail round-trip tests ran.

## Construction and event ordering

Both plugin constructors create the variant BasicSection, call the shared `SetDefault()` extension, assign the initial Player to the first house name, and then construct the Map. Only after Map construction do they subscribe to `Map.BasicSection.PropertyChanged`.

Consequences:

1. Attribute defaults are applied through ordinary setters before the plugin's BasicSection change handler is subscribed.
2. The first-house Player assignment also occurs before that subscription.
3. The Rust equivalent should initialize typed values directly in variant constructors; it should not simulate startup as a sequence of UI-visible edits.
4. Runtime edits after subscription have different consequences from initial construction and must be tested separately.

## TD load path

TD `LoadINI` calls `Map.BeginUpdate()`, extracts `Basic`, and, when present, invokes `INI.ParseSection(new MapContext(Map, false), section, Map.BasicSection)`. It then canonicalizes Player against the loaded house names, falling back to the first house. TD subsequently extracts Map, Briefing and Steam; the Briefing path maps `@` to the platform newline and falls back to joining key values when a Text key is absent.

The codec only visits public instance properties with public setters. It skips `NonSerializedINIKeyAttribute`, checks whether the section contains the property name, selects the TypeDescriptor property converter (or the type converter fallback), and converts only when `CanConvertFrom(context, typeof(string))` is true. A FormatException is caught only to provide the generic Boolean yes/no fallback; other exception types propagate. The method body shown does not itself provide a per-property error collection around this conversion.

## RA load path

RA follows the same broad order but uses `MapContext(Map, true)` for Basic, Map and Steam. After Basic parsing it canonicalizes Player and derives BasePlayer from that canonical Player. This is materially different from TD and must remain explicit in the Rust variant codec.

RA's later save path also writes `NewINIFormat=3` into Basic after the generic Basic writer. Do not assume the generic property writer is the only producer of Basic keys.

## Save path shared behavior

Both TD and RA SaveINI first append preserved `extraSections` when non-null. They then write Basic and Map using `new MapContext(Map, false)`. Steam is written only when `fileType != FileType.PGM`.

The save context is false in both variants, even though RA uses true for loading. This asymmetry is source behavior. It means RA fractional percentage serialization does not use the same context flag as its load path. Preserve and test this rather than normalizing the flags.

The generic writer visits public instance properties with public getters, skips NonSerializedINIKey, writes value types even when they equal defaults, and writes reference properties only when non-null. It selects the property descriptor converter or type converter fallback and writes only if `CanConvertTo(context, typeof(string))` succeeds. Existing section keys are not cleared by this method.

## Culture and conversion boundary

The project targets .NET Framework 4.6.2. The inspected App.config contains application/user settings but no explicit culture or globalization override. The INI codec calls TypeConverter `ConvertFromString(context, text)` and `ConvertToString(context, value)`; it does not pass an explicit CultureInfo in these calls. Therefore the effective culture is supplied by .NET's TypeConverter/context behavior and process/thread culture, not a culture constant in these call sites.

This source inspection cannot establish the actual culture on every end-user machine. Rust must not silently choose locale-sensitive parsing without an explicit compatibility decision. Use invariant parsing only where source behavior proves invariant semantics; otherwise define and test the intended compatibility culture.

## Rust port contract

The existing Rust INI document layer is lexical/structural; it is not a typed BasicSection serializer. Required next implementation:

- Shared typed BasicSection fields and defaults, plus explicit TD BuildLevel and RA win-condition/boolean fields.
- An explicit `BasePlayer` serialization exclusion.
- TD load conversion context=false and RA load context=true.
- Save conversion context=false for both variants.
- Player canonicalization after load; RA BasePlayer derivation after canonicalization.
- Preserve unknown sections and existing key ordering/duplicate semantics.
- Respect PGM's omission of Steam and RA's post-writer NewINIFormat=3 override.
- Keep constructor initialization distinct from post-construction property-change events.

## Required tests (not executed in this tranche)

- TD and RA defaults before and after plugin-equivalent initialization.
- Missing Basic section leaves constructor defaults intact.
- BasePlayer is excluded from generic INI read/write but is still initialized by SetDefault in the source.
- TD/RA Player canonicalization and RA BasePlayer derivation.
- Context asymmetry: RA load=true versus both variants save=false.
- PGM omits Steam; non-PGM writes Steam.
- RA NewINIFormat is exactly overwritten to 3 after generic writing.
- Malformed values: FormatException behavior, Boolean yes/no fallback, and propagation of non-FormatException failures.
- Unknown section preservation across load/save.

No Rust source was changed. No Cargo, .NET runtime, formatting, Clippy, or retail scenario tests were executed. Accordingly no inventory path advances to Rust-mapped, Tested, or Complete.

## Next tranche — 6U-B-F.11

Audit the concrete MapContext implementation and every converter used by BasicSection and related model properties; inspect the remaining TD/RA load/save tail paths for update-finalization and exception boundaries; then implement the typed Rust BasicSection codec with executable tests when a Rust checkout/toolchain is available.
