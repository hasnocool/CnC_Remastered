# House construction and effective defaults — 6U-B-F.15

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

This tranche closes the default-initialization dependency called out by the House subclass audit. It follows the complete shared House, TD House, RA House, HouseType, Map constructor and `ExtensionMethods.SetDefault<T>` bodies. It documents the effective constructor-to-default sequence; it does not claim a Rust House codec or parity tests.

## Source identities

| Path | Blob SHA | Scope |
|---|---|---|
| `CnCTDRAMapEditor/Model/House.cs` | `7723d921757338ddcb82a0f97e82c6c66db178d1` | Shared constructor, fields, converter and common properties |
| `CnCTDRAMapEditor/TiberianDawn/House.cs` | `777b05a281b5b04322bfbbec287087c4d16726bc` | TD subclass constructor |
| `CnCTDRAMapEditor/RedAlert/House.cs` | `f08dcac66295480947e810c5a502905dfc739b5d` | RA subclass constructor and five properties |
| `CnCTDRAMapEditor/Model/HouseType.cs` | `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5` | House identity and ID |
| `CnCTDRAMapEditor/Model/Map.cs` | `1b478aebee005a8db2b4b7bfb4e044356829bd5c` | Variant type selection and House array construction |
| `CnCTDRAMapEditor/Utility/ExtensionMethods.cs` | `d9b78fef43e456a4b377b50bf1e21b7e9dd23645` | Reflection-based SetDefault implementation |

## Effective construction sequence

The Map constructor receives both a concrete runtime `Type houseType` and an ordered `IEnumerable<HouseType> houseTypes`. It snapshots the catalog with `ToArray()`, then constructs the public House array by enumerating that snapshot:

1. For each catalog entry `t`, invoke `Activator.CreateInstance(HouseType, t)`.
2. Cast the returned object to the shared `Model.House`.
3. Invoke `h.SetDefault()` on the concrete runtime object.
4. Materialize the results as `House[]`.

The TD plugin supplies `typeof(TiberianDawn.House)`; the RA plugin supplies `typeof(RedAlert.House)`. The order of `HouseTypes` is therefore the order of `Map.Houses`. This is relevant to any UI that indexes the House collection and to the AlliesMask converter, which resolves IDs/names against this active collection.

The source does not add a null check around Activator or the cast. Constructor lookup, constructor exceptions, a null result, or an incompatible type can fail construction. No exception is caught in this expression.

## Shared base constructor and defaults

The shared constructor stores the exact HouseType reference and initializes self-alliance:

`Type = type;`
`Allies = new AlliesMask(1 << Type.ID);`

The common public-settable properties and their `DefaultValueAttribute` values are:

| Property | CLR type | Attribute value | Effective value after SetDefault |
|---|---|---:|---:|
| Enabled | bool | true | true |
| MaxBuilding | int | 150 | 150 |
| MaxUnit | int | 150 | 150 |
| Edge | string | "North" | "North" |
| Credits | int | 0 | 0 |
| Allies | AlliesMask | none | Constructor self-bit retained |
| Type | HouseType readonly field | none | Constructor reference retained |

Two details matter:

- `SetDefault` does not reset Allies because Allies has no DefaultValueAttribute. The self-alliance bit written by the base constructor survives.
- `Enabled` has both `DefaultValue(true)` and `NonSerializedINIKey`. SetDefault does not inspect serialization-exclusion attributes, so it sets Enabled to true. The INI writer's separate NonSerializedINIKey check excludes it from serialized keys.

The Type member is a readonly field, not a settable property, and is not visited by SetDefault.

## Red Alert additions

The RA subclass adds these public auto-properties:

| Property | CLR type | Attribute | Effective value after SetDefault |
|---|---|---:|---:|
| MaxInfantry | int | 150 | 150 |
| MaxVessel | int | 150 | 150 |
| TechLevel | int | 99 | 99 |
| IQ | int | 5 | 5 |
| PlayerControl | bool | false | false |

The subclass constructor itself only forwards HouseType to the base constructor. The five values above become effective through the subsequent Map-constructor call to SetDefault, not through explicit assignments in RA House.cs. TD adds no properties, so its effective record consists of the shared properties.

## Exact SetDefault behavior

The extension method obtains the runtime object's public instance properties, filters to properties with a public setter, then loops over them. For each property it retrieves `DefaultValueAttribute`; if present, it invokes `PropertyInfo.SetValue(data, attribute.Value)`.

Consequences:

- Runtime type reflection includes inherited public instance properties, so the shared defaults and RA-specific defaults are both visited on an RA instance.
- The helper does not inspect `NonSerializedINIKey`, converter attributes, or whether the current value already equals the default.
- Assignments use normal property setters; any setter side effects or notifications occur.
- Properties without DefaultValueAttribute are untouched.
- There is no catch or rollback. Reflection lookup, attribute value assignment, or a setter exception propagates and aborts Map construction.
- Reflection property enumeration order is not a stable contract for Rust. No source guarantee establishes a meaningful ordering among these assignments.

## Rust mapping contract

Use explicit deterministic construction rather than runtime reflection:

- `HouseTypeId` is a validated catalog identity; preserve the original signed-byte ID domain and variant catalog order.
- Construct common House state with the catalog identity and self-alliance bit first.
- Apply explicit common defaults: enabled=true, max_building=150, max_unit=150, edge="North", credits=0.
- Do not overwrite the self-alliance mask during default application.
- Apply RA-only defaults: max_infantry=150, max_vessel=150, tech_level=99, iq=5, player_control=false.
- Keep Enabled out of INI serialization even though it participates in editor state.
- Build the House vector in the exact supplied catalog order; resolve AlliesMask names against this active vector/catalog, not a global faction table.
- Treat an invalid catalog ID, duplicate ID, missing constructor-equivalent type, or failed staged parse as a structured error rather than relying on reflection exceptions.

These are explicit typed Rust design requirements, not a claim that they are implemented. The existing Rust AlliesMask module implements the raw signed bitfield only; it does not implement House, HouseType catalogs, default construction or contextual name conversion.

## Evidence and remaining gaps

- The complete pinned bodies for the six source paths above were fetched; blob identities are recorded in the table.
- The Map constructor's runtime type selection, catalog ordering and SetDefault call were inspected.
- Effective defaults are derived from actual DefaultValue attributes plus the complete SetDefault implementation, not from attributes alone.
- No Rust source changed in this tranche.
- No Cargo tests, formatter, Clippy, .NET tests, differential fixtures or retail map round-trip were executed.
- The shared House and both variant House source files remain Body reviewed; this guide adds call-chain/default evidence and does not promote them to Rust-mapped, Tested or Complete.

## Next bounded work

1. Implement explicit TD/RA HouseType catalog records and base-player selection.
2. Implement the shared House model plus RA-only fields and the exact defaults above.
3. Add ordered map House construction and active-map name/ID lookup.
4. Add contextual AlliesMask string parse/write, including unknown names, duplicate names, missing catalog IDs and bit 31.
5. Add source-derived default and serialization fixtures before considering any inventory promotion.
