# House INI section codec — 6U-B-F.20

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.

## Source facts

- Shared Model/House.cs exposes Allies, MaxBuilding, MaxUnit, Edge and Credits; Enabled is marked NonSerializedINIKey.
- RA House adds MaxInfantry, MaxVessel, TechLevel, IQ and PlayerControl. TD adds no additional fields.
- The shared Allies converter requires MapContext plus string/AlliesMask, resolves names against active Map.Houses, ignores unknown names, and emits canonical names in ascending mask-ID order.
- INI.ParseSection skips NonSerializedINIKey properties, parses only present keys, and applies properties sequentially. FormatException is rethrown except Boolean properties accept case-insensitive yes/no fallback.
- INI.WriteSection skips NonSerializedINIKey properties and writes every readable value-type property plus non-null reference-type property when its converter supports string output.
- TD GamePlugin parses and writes House sections with MapContext(false). RA uses MapContext(true).
- Both variants extract House sections in Map.Houses order. Present sections are parsed then set Enabled=true; absent sections set Enabled=false. Save skips negative House IDs and disabled Houses.

## Rust mapping

- editor_house.rs: static TD/RA catalogs, common House record, RA settings and contextual AlliesMask conversion.
- house_ini_codec.rs: explicit typed conversion of shared and RA House fields.
- MapDocument::load_house_sections: extracts matching sections in catalog order, applies fields, sets Enabled after successful parsing and disables missing Houses.
- MapDocument::write_house_sections: writes enabled Houses in catalog order into existing/new ordered sections; unrelated existing keys survive.
- Enabled is never read from or written to a House section.

## Compatibility boundaries

- Integer parsing trims surrounding whitespace and then uses Rust i32 parsing. Exact .NET Int32Converter culture/number-style parity still requires differential verification.
- Boolean parsing accepts true/false and yes/no case-insensitively; exact .NET BooleanConverter edge cases remain to be tested.
- The RA/TD MapContext fractional-percentage flag does not affect current House fields, but must be preserved when the full GamePlugin lifecycle is integrated.
- Reflection property enumeration order is not claimed to match Rust write order. Rust writes explicit base-field order followed by RA-only fields.
- MapDocument methods preserve unmatched sections but do not yet implement extraSections transfer, file/container dispatch, or complete SaveINI ordering.

## Tests

Three deterministic tests cover RA field parsing, serialization/Enabled exclusion, unknown-key retention, TD omission of RA-only properties and malformed integer errors. They are authored but have not been executed because this environment has no local Cargo/Rust compiler.

## Next

Integrate these methods into the full TD/RA load/save coordinator, preserve context flags and unknown-section ordering, then run .NET differential tests and Rust workspace verification.
