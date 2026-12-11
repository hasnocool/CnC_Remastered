# BasicSection and INI scalar converters — 6U-B-F.7

## Source identity and scope

Authoritative source: `CnCTDRAMapEditor/Model/BasicSection.cs` at upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae` (blob SHA verified against the complete pinned recursive tree: **570b41ed1a60a537a86a8f29b551dda787365f79**).

This is the shared model used by both game plugins. The separate paths `TiberianDawn/BasicSection.cs` and `RedAlert/BasicSection.cs` are not substitutes for this shared model; the inventory currently lists those variant paths separately as inventory-only and they must be checked independently before assuming they contain no additional declarations.

## Types and converter contracts

### BooleanTypeConverter

A public `TypeConverter` subclass.

- `CanConvertFrom(context, sourceType)` returns true only when `context is MapContext` and source type is `string`.
- `CanConvertTo(context, destinationType)` returns true only for `MapContext` and destination `string`.
- `ConvertTo` returns null unless the value is a bool and the context/destination gate passes; otherwise it emits exactly `"1"` or `"0"`.
- `ConvertFrom` returns null unless input is a string and the context/source gate passes. It uppercases the string, examines only its first character (or zero for an empty string), and returns true for T, Y or 1. Every other first character returns false; this is not a strict true/false parser.

The converter is declared in this file but the `BasicSection` properties shown below do not attach it through `TypeConverterAttribute`. Its actual uses must be located through repository-wide source references before it is mapped as a BasicSection wire rule.

### PercentageTypeConverter

Also a public `TypeConverter` subclass, gated on `MapContext` plus string conversion.

- Convert-to accepts only an Int32 value. With `FractionalPercentages=true`, it computes decimal `percent / 100M` and calls `ToString("D2")`; otherwise it calls ordinary integer `ToString()`.
- Convert-from accepts only a string. In fractional mode, a string containing a period is parsed as Decimal using the ambient culture; success multiplies by 100 and casts to Int32 (truncation toward zero). Failed decimal parsing returns null. Fractional-mode strings without a period use Int32 parsing. Non-fractional mode always uses Int32 parsing.
- Parse failures return null rather than throwing from this converter. The outer `INI.ParseSection` reflection bridge may then pass that null to a value-type property setter; the precise reflection exception/result must be verified with executable .NET behavior, not guessed.
- The `"D2"` decimal format behavior is runtime-sensitive and must be captured in a differential .NET fixture. Do not replace it with an assumed fixed-point format.

The `PercentageTypeConverter` is attached to `CarryOverCap`, `CarryOverMoney` and `Percent`.

## BasicSection state

`BasicSection` implements `INotifyPropertyChanged`. Its backing fields are private except the public field `player`; properties expose:

| Property | CLR type | Attribute/default metadata | Behavior |
|---|---|---|---|
| Name | string | DefaultValue(null) | SetField notification |
| CarryOverCap | int | PercentageTypeConverter; DefaultValue(-1) | SetField |
| CarryOverMoney | int | PercentageTypeConverter; DefaultValue(100) | SetField |
| Intro | string | DefaultValue(null) | SetField |
| Theme | string | DefaultValue("No Theme") | SetField |
| Percent | int | PercentageTypeConverter; DefaultValue(100) | SetField |
| Player | string | DefaultValue(null) | SetField; backing field is public |
| Action | string | DefaultValue("x") | SetField |
| Lose | string | DefaultValue("x") | SetField |
| Win | string | DefaultValue("x") | SetField |
| Brief | string | DefaultValue("x") | SetField |
| Author | string | DefaultValue(null) | SetField |
| BasePlayer | string | NonSerializedINIKey; DefaultValue(null) | SetField but omitted by generic INI serialization |
| SoloMission | bool | DefaultValue(false) | SetField |

The attributes are metadata; the audited generic `INI.WriteSection` implementation does not consult `DefaultValueAttribute`. Consequently those defaults do not, by themselves, suppress output. `BasePlayer` is explicitly excluded by `NonSerializedINIKeyAttribute`.

No explicit constructor or field initializer appears in this class body. CLR defaults therefore initialize fields (null, zero, false) until the plugin's default-setting path mutates them. The exact `SetDefault` extension implementation and its callers must be audited before treating the metadata defaults as actual runtime initial values.

## Mutation and notification

Every property setter calls protected `SetField<T>` with the caller-member-name property name.

1. Compare old and new values using `EqualityComparer<T>.Default`.
2. If equal, return false without mutation or notification.
3. Otherwise assign the field, invoke `OnPropertyChanged(propertyName)`, and return true.

`OnPropertyChanged` synchronously invokes the event if subscribers exist. There is no batching, dispatcher marshaling, exception isolation, or thread synchronization in this method. Subscriber exceptions propagate through the setter. This synchronous behavior must not be copied into asynchronous UI/persistence callbacks without an explicit host boundary.

## Plugin integration established so far

The pinned TD and RA GamePlugin constructors create a BasicSection, call `SetDefault()`, choose the first house type as Player, and pass the section into Map. The previously audited INI lifecycle invokes `INI.ParseSection(new MapContext(Map, fractionalFlag), section, Map.BasicSection)` for the Basic section and invokes `INI.WriteSection` during save. TD load uses fractional=false; RA load uses fractional=true. Save paths must be rechecked at the exact current call sites before implementation.

The BasicSettings UI binds the model and has variant-specific controls, but UI enable/visibility does not imply serialization omission. In particular, disabled values must not be discarded by a Rust UI adapter.

## Rust mapping and gaps

Current Rust lexical INI support is `crates/map-editor-model/src/ini_document.rs`; it does not yet provide a BasicSection model or this converter contract. The cross-reference must not mark this source Rust-mapped.

Required implementation work:

- Define a typed BasicSection with exact nullable strings, Int32 percentage fields and bool SoloMission.
- Implement explicit, variant/context-aware scalar codecs rather than emulating reflection.
- Preserve BasePlayer as editor-only/nonserialized data.
- Reproduce percentage parsing/formatting with explicit culture policy based on observed application culture; preserve null/failed-conversion and error behavior.
- Reproduce the boolean converter only at call sites that actually attach/use it; do not apply it to every bool.
- Preserve synchronous equality-guarded change notification only if a Rust consumer contract needs it; otherwise isolate model mutation from UI notification.
- Audit `SetDefault`, every converter attribute/reference, and both variant-specific BasicSection source paths.
- Add differential tests against the pinned .NET implementation for empty strings, T/Y/1 and other first characters, integer/fractional percentages, values with commas or periods, negative values, overflow, `D2` formatting, absent keys, null strings, BasePlayer omission and property notification order.

## Evidence and limits

The full shared BasicSection source body was fetched at the pinned upstream commit. The current Rust source tree was inspected for the INI document model and existing map model. No code was changed in this tranche; no Rust compiler, Cargo tests, rustfmt, Clippy, .NET runtime, or retail scenario fixture was executed. The two variant-specific BasicSection paths and all converter usages remain explicit audit gaps.
