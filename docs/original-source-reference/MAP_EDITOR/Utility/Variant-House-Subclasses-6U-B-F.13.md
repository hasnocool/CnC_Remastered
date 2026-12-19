# TD and RA House subclass bodies — 6U-B-F.13

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

This guide audits the complete bodies of the two variant-specific subclasses of the shared map-editor `Model.House`. The shared base class and its `AlliesMaskTypeConverter` are documented separately in [MapContext and house allies codec](MapContext-and-House-Allies-Codec-6U-B-F.11.md).

## Source identity

| Upstream path | Blob SHA | Body |
|---|---|---|
| `CnCTDRAMapEditor/TiberianDawn/House.cs` | `777b05a281b5b04322bfbbec287087c4d16726bc` | 22-line namespace/class/constructor body |
| `CnCTDRAMapEditor/RedAlert/House.cs` | `f08dcac66295480947e810c5a502905dfc739b5d` | 35-line namespace/class/constructor/property body |
| Shared base `CnCTDRAMapEditor/Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | See linked base guide |
| Shared `CnCTDRAMapEditor/Model/HouseType.cs` | `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5` | Already Body reviewed; see HouseType inventory entry |

## Tiberian Dawn subclass

`MobiusEditor.TiberianDawn.House` derives directly from `Model.House`. Its only member is a public constructor accepting `Model.HouseType` and forwarding that exact reference to `base(type)`.

There are no TD-specific properties, fields, overrides, validation branches, or serialization converters in this file. TD house state is therefore the shared base model: immutable Type reference; Enabled (excluded from INI); Allies (custom converter); MaxBuilding and MaxUnit; Edge; Credits.

The subclass itself does not set any additional defaults. Map construction later instantiates the configured runtime house type through reflection and invokes `SetDefault()`; the implementation of that helper is a separate dependency and is not inferred from this subclass.

## Red Alert subclass

`MobiusEditor.RedAlert.House` also derives from `Model.House` and forwards the constructor's `HouseType` unchanged. It adds five public auto-properties:

| Property | CLR type | Attribute metadata | Constructor assignment in this file |
|---|---|---|---|
| `MaxInfantry` | `int` | `DefaultValue(150)` | None |
| `MaxVessel` | `int` | `DefaultValue(150)` | None |
| `TechLevel` | `int` | `DefaultValue(99)` | None |
| `IQ` | `int` | `DefaultValue(5)` | None |
| `PlayerControl` | `bool` | `DefaultValue(false)` | None |

The attributes are metadata; this source body does not assign those values. The C# auto-properties begin with CLR defaults until another operation sets them. The Map constructor's subsequent `SetDefault()` call is therefore a critical dependency: audit its exact implementation before concluding the effective newly-created RA values. Do not implement the attribute values as unconditional constructor assignments without tracing that helper and the INI serializer.

No property has a custom TypeConverter or NonSerializedINIKey attribute in this file. Their serialization is governed by the shared reflection-based INI machinery and the runtime property metadata.

The effective values are established by the Map constructor's subsequent `SetDefault()` call. The helper is defined in `CnCTDRAMapEditor/Utility/ExtensionMethods.cs` (pinned blob `d9b78fef43e456a4b377b50bf1e21b7e9dd23645`). It enumerates `data.GetType().GetProperties(BindingFlags.Public | BindingFlags.Instance)`, keeps properties for which `GetSetMethod()` returns a public setter, retrieves `DefaultValueAttribute`, and invokes `property.SetValue(data, defaultValueAttr.Value)`. It does not inspect `NonSerializedINIKeyAttribute`, sort properties, catch reflection/conversion/setter exceptions, or bypass setters. Therefore the effective newly constructed RA values after `SetDefault()` are MaxInfantry=150, MaxVessel=150, TechLevel=99, IQ=5 and PlayerControl=false, alongside the inherited defaults. These are post-construction assignments through public setters, not constructor assignments.

## Construction and variant selection

The shared `Model.Map` constructor receives a `Type houseType` and the selected `HouseType[]` catalog. It creates one house per catalog entry by invoking the supplied concrete type with that entry, casts the result to the shared `Model.House`, invokes `SetDefault()`, and stores the resulting array.

The TD plugin supplies `typeof(TiberianDawn.House)`; the RA plugin supplies `typeof(RedAlert.House)`. Consequently the same map construction path creates different concrete records while consumers can work against the shared base class.

This is runtime type selection, not two unrelated house collections. The constructor argument order and the post-construction defaulting step are behaviorally significant.

## Rust mapping

The Rust model should use one shared `House` record for common state and an explicit variant-specific extension/state type rather than runtime reflection:

- Common: `HouseTypeId`, enabled state (editor/runtime state, not INI key), `AlliesMask`, max building, max unit, edge, credits.
- RA-only: max infantry, max vessel, tech level, IQ, player-control.
- TD-only: no additional fields in the audited subclass.
- Variant selection: an explicit `GameVariant`-aware house schema/factory, with catalogs passed as validated data.
- Defaults: a single explicit defaults function whose values are established from the actual `SetDefault()` implementation and variant catalogs, not guessed from `DefaultValueAttribute` alone.
- Serialization: preserve the shared Allies codec and per-operation `MapContext` policy matrix already recorded in the base guide.

Do not treat C# `DefaultValueAttribute` as proof that the property constructor initialized the value. Do not serialize `Enabled` as an INI key.

## Verification and open dependencies

- Both variant source bodies were fetched in full at the pinned upstream commit and their blob SHAs match the pinned source tree.
- Shared House and HouseType implementations were fetched and cross-checked.
- The Map constructor's reflective factory and `SetDefault()` call were inspected.
- `SetDefault()` was located and its complete body inspected in `Utility/ExtensionMethods.cs`; effective RA defaults are established by the helper as listed above. The broader `ExtensionMethods.cs` body also contains unrelated helpers and remains a separate source inventory/audit responsibility.
- No Rust house record or codec was changed in this tranche.
- No Cargo tests, .NET tests, or retail scenario round-trip were executed.
- These two original files advance to Body reviewed only; they are not Rust-mapped, Tested, or Complete.

## Next work

Trace all remaining House property consumers and INI call sites, then implement the shared and RA-specific typed house state and source-compatible INI property mapping. Preserve the fact that `SetDefault()` invokes ordinary public setters and propagates exceptions. Add tests for variant field presence, default initialization, absent/present house sections, and round-trip serialization.
