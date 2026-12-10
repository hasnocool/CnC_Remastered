# INI typed section conversion and map context — 6U-B-F.6

**Pinned source:** `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
**Primary source:** `CnCTDRAMapEditor/Utility/INI.cs` (blob `644962ee1633100acb4e1c9e5733b480f8bdaa9d`)  
**Context/model sources:** `Model/MapSection.cs` (blob `26859015b37286681ea444f1371131afc7e295ee`), `Model/SteamSection.cs` (blob `c264012f2a441a06b8e157d91d68b2f10eaf2822`), TD `TiberianDawn/GamePlugin.cs` (blob `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`), RA `RedAlert/GamePlugin.cs` (blob `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57`).

## Scope and evidence

This tranche audits the reflection-based `INI.ParseSection` / `INI.WriteSection` bridge, its concrete MapSection and SteamSection property metadata, and the TD/RA call sites that consume it. It does not claim that every converter used by every scenario model has been enumerated or ported. The complete plugin files were fetched, and the relevant method bodies/call sites were inspected; unrelated plugin sections are outside this tranche.

## INI.ParseSection<T>

The contextual overload accepts `ITypeDescriptorContext context`, an `INISection`, and a target object. It obtains a `PropertyDescriptorCollection` through `TypeDescriptor.GetProperties(data)`, then independently enumerates public instance CLR properties having a public setter.

For each property, in reflection enumeration order:

1. Skip it when it has `NonSerializedINIKeyAttribute`.
2. Do nothing unless the section's case-insensitive key collection contains the exact property name under its own comparer.
3. Prefer the matching PropertyDescriptor's converter; fall back to `TypeDescriptor.GetConverter(property.PropertyType)`.
4. Only convert when `CanConvertFrom(context, typeof(string))` returns true.
5. Call `ConvertFromString(context, section[property.Name])` and assign the result through reflection.

Only `FormatException` is caught. If and only if the destination property type is exactly `bool`, the input is lowercased with parameterless `ToLower()`; literal `no` maps to false and `yes` maps to true. Any other value rethrows the original format exception. Other exception types are not caught here. Missing keys, unsupported converters and properties without public setters are silently left untouched; parsing does not reset the object to defaults.

The overload without a context delegates with null. This distinction matters: a contextual converter may refuse conversion when no MapContext is supplied.

## INI.WriteSection<T>

The writer obtains the same descriptor collection and enumerates public instance properties having a public getter. It skips `NonSerializedINIKeyAttribute`, then reads the property value.

A property is considered only when its declared type is a value type or its reference value is non-null. The descriptor converter is preferred, with TypeDescriptor fallback. If `CanConvertTo(context, typeof(string))` is true, `ConvertToString(context, value)` is assigned to the existing ordered section key collection.

Consequences:

- Null reference properties do not remove an existing key and do not create one.
- Value types are passed to the converter even when equal to their default value; `DefaultValueAttribute` is not consulted by these methods.
- A converter that declines string conversion causes omission without an error.
- Existing unrelated keys survive; this routine is a property overlay, not a section clear/rebuild.
- Conversion exceptions are not caught by WriteSection.

The null-context overload delegates with null.

## NonSerializedINIKeyAttribute

The attribute targets properties only and has no payload. Both parser and writer test it by reflection and skip marked properties. A Rust port needs an explicit field-level serialization policy; merely omitting a field from one writer is insufficient if the same field can be parsed from input.

## MapContext

`MapContext` is declared in `Model/Map.cs` and implements `ITypeDescriptorContext`. It stores the current Map in Instance, exposes it as Map, and stores a readonly `FractionalPercentages` flag. Container and PropertyDescriptor are not initialized by its constructor. `GetService` returns null, `OnComponentChanged` is empty, and `OnComponentChanging` returns true.

The flag is supplied differently by call site:
- TD LoadINI passes false for Basic, Map, Steam and house sections.
- RA LoadINI passes true for those sections.
- Both TD and RA SaveINI pass false for Basic, Map and Steam.
- TD and RA house-section writes pass false (TD call-site inspected); RA house writes pass true in the inspected call site.

Therefore the context is not just a Map pointer. Converter behavior may differ by direction, variant, and section family. The inspected TheaterTypeConverter only tests that the context is a MapContext; it does not read FractionalPercentages.

## MapSection.cs

The model exposes X, Y, Width and Height as mutable Int32 properties, each initialized to zero and annotated `DefaultValue(0)`. Theater is a nullable TheaterType property initialized to null and annotated `DefaultValue(null)` plus `TypeConverter(typeof(TheaterTypeConverter))`.

Each setter delegates to SetField. EqualityComparer<T>.Default prevents notifications for equal assignments. A changed value is stored before PropertyChanged is raised with the caller-member property name. SetField returns whether it changed. OnPropertyChanged invokes subscribers synchronously; no dispatcher, exception handling or thread marshalling is present in this class.

TheaterTypeConverter:
- Accepts string conversion only when context is a MapContext.
- ConvertTo returns the TheaterType.Name for a TheaterType value; unsupported value/context/destination returns null.
- ConvertFrom obtains the context Map, searches Map.TheaterTypes for an item whose Equals(string) matches the input, and falls back to Map.TheaterTypes.First() when no match exists.
- An empty TheaterTypes collection would make that fallback throw; no guard exists in this converter.
- The converter does not validate a missing/null MapContext.Map beyond the context type check.

## SteamSection.cs

Five public auto-properties are serialized through TypeDescriptor:
- Title: nullable string, DefaultValue(null).
- Description: nullable string, DefaultValue(null).
- PreviewFile: nullable string, DefaultValue(null).
- Visibility: ERemoteStoragePublishedFileVisibility, DefaultValue public visibility.
- PublishedFileId: UInt64, DefaultValue 0.

The class has no custom methods, notifications or validation. The enum is supplied by Steamworks; its exact numeric values belong to the pinned Steamworks binding and must not be guessed from display labels. PublishedFileId is unsigned 64-bit and must not be narrowed.

## TD/RA GamePlugin lifecycle and unknown sections

Both plugin LoadINI methods call Map.BeginUpdate, then extract recognized sections from the ordered INI section collection. The inspected common typed calls are Basic, Map and Steam; both plugins also parse each named house section into its matching house model. TD passes MapContext(false); RA passes MapContext(true) during load.

TD additionally extracts Briefing and translates `@` to/from Environment.NewLine. RA's surrounding load flow has its own variant-specific section formats and does not use that TD Briefing block in the inspected path.

At the end of each LoadINI, both plugins assign the remaining `ini.Sections` collection to `extraSections`. This is the evidence for unknown-section preservation: recognized sections have been extracted, while unconsumed sections remain in the collection. SaveINI first AddRange's extraSections when non-null, then overlays Basic and Map, and adds Steam unless FileType.PGM. This means section retention/order is coupled to Extract/AddRange and the collection's duplicate semantics; it is not safe to replace it with a serializer that discards unknown sections or blindly concatenates duplicate names.

The source code shown here does not establish a complete transactional rollback policy for Map.BeginUpdate or converter exceptions. The Rust load path should stage changes before publishing them and preserve the source's per-field omission and failure distinctions deliberately.

## Rust mapping and requirements

Current Rust implementation: `crates/map-editor-model/src/ini_document.rs` provides ordered lexical document primitives and INIDiff/INISectionDiff. It does not yet implement typed property conversion or the TD/RA GamePlugin lifecycle. Existing MapDocument dimensions are not, by themselves, a complete MapSection adapter; no SteamSection equivalent was found in the inspected Rust model.

Required next implementation:
1. Define explicit per-section Rust codecs rather than runtime reflection.
2. Represent field metadata: input key, output key, default/omission policy, nonserialized policy, converter identity, and context requirements.
3. Preserve absent-key behavior (leave staged defaults/current values unchanged), unsupported conversion omission, exact bool yes/no fallback and error distinction.
4. Implement TheaterType conversion against the active variant's ordered theatre catalogue, including the source's first-theatre fallback; explicitly decide and test the empty-catalogue error.
5. Keep PublishedFileId as u64 and model Steam visibility with pinned enum values.
6. Preserve unknown section objects and their order through load/save; test Extract/AddRange duplicate behavior against the source collection.
7. Keep MapContext fractional-percentage semantics explicit at each TD/RA load/save call site.
8. Emit property-change events only after committed model changes if the Rust UI requires them; do not accidentally invoke UI callbacks during partially failed parsing.

## Verification state and limitations

Source bodies and call sites were inspected at the pinned commit. No Rust code was changed in this tranche. No compiler, formatter, Clippy, unit test, differential fixture, retail asset, or runtime scenario test was executed. This guide is source evidence and a port contract, not a parity claim.

