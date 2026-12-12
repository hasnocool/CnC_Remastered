# Variant BasicSection extensions — 6U-B-F.8

## Source identity

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

- TD `CnCTDRAMapEditor/TiberianDawn/BasicSection.cs`, blob `889c990be747cd037ee33c05f1bbb8f873c5a951`.
- RA `CnCTDRAMapEditor/RedAlert/BasicSection.cs`, blob `ba8ffef4fe38adcb4738b649c73a11fbe710f657`.
- Shared base `CnCTDRAMapEditor/Model/BasicSection.cs`, blob `570b41ed1a60a537a86a8f29b551dda787365f79`.

Both variant classes inherit the shared `MobiusEditor.Model.BasicSection`; neither replaces it. Their public properties are discovered by the same reflection-based INI serializer because it enumerates public instance properties on the runtime object.

## Tiberian Dawn extension

The complete file is a single derived class with one private backing field:

| Member | Type | Metadata | Setter |
|---|---|---|---|
| `BuildLevel` | `int` | `[DefaultValue(99)]` | `SetField(ref buildLevel, value)` |

There is no constructor, explicit initializer, converter attribute, validation, range clamp, or additional method. The CLR field default is zero until a default-setting path assigns another value. The DefaultValue attribute is metadata; the generic INI writer inspected in `Utility/INI.cs` does not use it to suppress default-valued output.

## Red Alert extension

The complete file adds fourteen properties over the shared base:

| Member | Type | Metadata | Wire conversion |
|---|---|---|---|
| `Win2`, `Win3`, `Win4` | nullable string | DefaultValue("x") | ordinary string |
| `ToCarryOver` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `ToInherit` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `TimerInherit` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `EndOfGame` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `CivEvac` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `NoSpyPlane` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `SkipScore` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `OneTimeOnly` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `SkipMapSelect` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `TruckCrate` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |
| `FillSilos` | bool | BooleanTypeConverter; DefaultValue(false) | converter emits 1/0 |

All fourteen setters call inherited protected `SetField`, so equality suppression and synchronous `PropertyChanged` behavior are inherited. There is no constructor, validation, clamping, custom event, or explicit initialization in this file.

The BooleanTypeConverter is therefore not merely an unused declaration: it is explicitly attached to these eleven RA bool properties. It is not attached to TD BuildLevel or shared BasicSection.SoloMission.

## Behavioral comparison

| Concern | Shared base | TD extension | RA extension |
|---|---|---|---|
| Inheritance | common fields/converters | derives shared base | derives shared base |
| Additional fields | none | one Int32 | three strings + eleven bools |
| Boolean converter | not attached to SoloMission | none | attached to eleven bools |
| Default metadata | per shared property | BuildLevel=99 | strings="x", bools=false |
| Validation/clamping | none in base setters | none | none |
| Change notification | SetField | inherited SetField | inherited SetField |

## Serializer implications

The reflection writer enumerates public instance properties of the concrete runtime object. Thus the variant properties participate in serialization alongside inherited public properties. The writer consults `NonSerializedINIKeyAttribute` but not `DefaultValueAttribute`; default metadata does not itself omit TD BuildLevel or RA flags. The RA BooleanTypeConverter is selected from the property descriptor, but only when the MapContext conversion gate is satisfied.

The converter's parser returns false for any first character other than T/Y/1, including empty strings. This permissive behavior applies to RA's eleven attributed flags, not to shared `SoloMission` or unrelated bool properties.

## Defaults and remaining evidence gaps

The two source files have no explicit constructor/field initializers. This establishes CLR zero-initialization, not the final map defaults. The exact `SetDefault` extension implementation, runtime property enumeration order, and all property-level defaults must still be traced before documenting complete initialized records. The ambient culture used by `decimal.TryParse`, `int.TryParse`, and decimal `ToString("D2")` also remains unverified.

The GamePlugin sources were fetched again at the pinned commit, but their previously completed body guides remain the detailed source-of-truth for load/save flows. This tranche does not claim a new full GamePlugin review.

## Rust mapping requirements

- Represent TD BuildLevel as an explicit variant extension field with source-compatible Int32 width.
- Represent RA Win2/Win3/Win4 as nullable strings and all eleven flags as bools.
- Keep the shared SoloMission separate from RA's BooleanTypeConverter-backed flags.
- Apply the RA 1/0 conversion only to the eleven attributed properties.
- Preserve DefaultValue metadata as documentation/default initialization inputs, not as implicit omission rules.
- Keep BasePlayer editor-only and excluded from INI output.
- Do not copy synchronous .NET event dispatch into async persistence callbacks; expose an explicit model-change boundary.

No Rust model/codec was added in this tranche. No tests, Cargo commands, .NET runtime, formatting, Clippy, or retail fixture validation were executed.
