# Shared HouseType Rust parity boundary — 6U-B-F.18

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Sources inspected

| Source | Blob |
|---|---|
| `CnCTDRAMapEditor/Model/HouseType.cs` | `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5` |
| TD `HouseTypes.cs` | `9c9477bbae056736a85a0bd198fa8602cf8bc0b0` |
| RA `HouseTypes.cs` | `af4f886fd39ea0ad220674df21d55ba07137d8d8` |
| Rust `crates/map-editor-model/src/editor_house.rs` at target `4582219382c2d8326e4f22c6957dd6790a00ede8` | `dff33b71d60cb8142bdd76efcb5e64199fea7194` |

The full C# source bodies and complete Rust implementation were read. The two variant catalog files are concrete Rust mappings; the shared C# HouseType class remains Body reviewed because the Rust catalog record intentionally covers only the static catalog domain, not every behavior of the general-purpose C# class.

## C# HouseType contract

The class has private-set properties for signed-byte ID, name, nullable unit/building team-color strings, and an override dictionary exposed as `IDictionary<string,string>`.

Its three public constructors support:
- independent unit and building colors plus zero or more override tuples;
- one shared color for both unit and building;
- no team color (null).

The full constructor builds the override dictionary with LINQ `ToDictionary`. Duplicate override keys therefore throw during construction. The resulting dictionary remains mutable through the public interface even though the property setter is private.

The `Equals(object)` dispatch is type-sensitive:
- another HouseType: reference identity (`this == obj`; no operator overload exists);
- `sbyte`: compare ID;
- `string`: compare Name using `StringComparison.OrdinalIgnoreCase`;
- other values: base object equality.

`GetHashCode()` returns the ID hash, and `ToString()` returns Name. Distinct HouseType instances can compare unequal by reference while sharing the same ID/hash. Static catalog entries are singleton instances, but the public constructors permit arbitrary additional instances.

## Rust implementation observed

`editor_house.rs` defines:
- `EditorHouseType` with `i8` ID and static string references;
- optional unit/building colors;
- a static slice of override tuples;
- explicit `same_instance`, `equals_id`, and `equals_name` methods;
- explicit ordered TD and RA static arrays;
- `override_team_color` using case-sensitive string equality.

The TD/RA static catalog data, source order, IDs, colors, TD BadGuy `harv`/`mcv` overrides and both `GetBasePlayer` policies are concretely mapped. The six authored tests cover catalog count/IDs, overrides, base-player rules, House defaults/self-alliance, and alliance conversion edge cases. They have not been executed.

## Exact remaining parity boundaries

1. **General construction:** C# accepts arbitrary runtime strings and nullable names/colors. Rust's record uses `&'static str`, so it is suitable for static catalog entries but cannot represent arbitrary owned/dynamic C# instances.
2. **Duplicate override keys:** C# `ToDictionary` rejects duplicates. Rust's public `const fn new` accepts any static tuple slice and lookup returns the first matching key. Static TD/RA catalogs contain no duplicate keys, but the general constructor behavior is not equivalent.
3. **Mutable override map:** C# exposes a mutable dictionary. Rust exposes an immutable slice. This is an intentional static-catalog design restriction, not full class API parity.
4. **Equality adapter:** Rust provides typed methods, not a single object-dispatching `Equals(object)` equivalent. This avoids untyped object semantics but callers must choose the correct comparison explicitly.
5. **Hash/string adapters:** Rust does not implement the C# ID-based `GetHashCode` or Name-returning `ToString` contracts via `Hash`/`Display`. No current catalog consumer requiring these adapters was established in this tranche.
6. **Case folding:** `eq_ignore_ascii_case` matches the actual ASCII catalog names. It is not a general proof of .NET `OrdinalIgnoreCase` parity for arbitrary Unicode names.
7. **Null values:** Rust's non-null static name differs from the C# constructor's runtime ability to receive null despite non-nullable annotations in the original source.

These gaps do not invalidate the concrete static TD/RA catalog mapping. They do mean the shared `HouseType.cs` source must not be marked Rust-mapped or Complete yet.

## Required next work

- Decide whether the Rust API is explicitly a static-catalog adapter or must support arbitrary editor HouseType instances. Keep the narrower API documented if only the catalog domain is needed.
- If general parity is required, add an owned/dynamic HouseType representation, validate duplicate override keys, and specify object identity semantics.
- Add explicit tests for duplicate override keys, case-sensitive override lookup, ID/hash behavior, name formatting, arbitrary IDs and Unicode comparison policy.
- Integrate House serialization into typed TD/RA INI section codecs, including the source converter's context gate and `Enabled` exclusion.
- Execute Cargo tests, formatting and Clippy before marking any path Tested. Differential tests against the pinned C# implementation are still required for Complete.

## Status

- TD `HouseTypes.cs`: Rust-mapped.
- RA `HouseTypes.cs`: Rust-mapped.
- Shared `HouseType.cs`: Body reviewed; not Rust-mapped.
- Shared `House.cs` and concrete TD/RA `House.cs`: Body reviewed; typed INI integration remains open.
- Tests: six authored in `editor_house.rs`; not executed.
- No source inventory row is promoted by this tranche.
