# Editor House model and contextual alliance conversion — 6U-B-F.17

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae

## Implemented Rust boundary

- `EditorHouseType` stores the source signed-byte ID, canonical name, nullable unit/building team-color names, and ordered object-specific overrides.
- `TD_HOUSE_TYPES` contains the ten TD catalog entries in ascending ID order. BadGuy has BAD_UNIT/BAD_STRUCTURE colors and harv/mcv overrides.
- `RA_HOUSE_TYPES` contains the twenty RA catalog entries in ascending ID order, with no per-object overrides.
- `get_base_player` preserves the separate TD and RA source predicates.
- `EditorHouse` contains common editable state and self-alliance initialization. `RedAlertHouseSettings` carries the five RA-only properties and their DefaultValue values.
- `convert_allies_from` resolves names against the supplied active map House slice, preserves first-match ordering, ignores unknown names and sets source IDs.
- `convert_allies_to` enumerates mask IDs in ascending order, resolves the first matching active House ID and omits unresolved IDs.
- `MapDocument` now constructs its House array from the active variant catalog and exposes House/alliance conversion methods.

## Source behavior and deliberate limits

The source HouseType class uses reference identity for HouseType-to-HouseType Equals, ID equality for boxed sbyte, and OrdinalIgnoreCase for string names. The Rust catalog exposes explicit identity comparison through `same_instance`, `equals_id`, and `equals_name`. The static catalog names are all ASCII, so ASCII-insensitive matching covers every pinned catalog name. Arbitrary Unicode names passed through custom HouseType instances are not yet proven equivalent to .NET OrdinalIgnoreCase.

The source converter returns null for unsupported context/input types. The Rust free functions represent unsupported context/input with `None`; invalid alliance IDs remain explicit errors. The MapDocument methods provide the typed active-map path.

The source Map constructor creates Houses in HouseTypes.GetTypes order, then calls SetDefault. The Rust MapDocument now creates the same ordered catalog entries and initializes the source effective defaults directly. Enabled is retained as editable state but is not included in any INI writer yet; serializer exclusion remains an integration requirement.

## Tests authored, not executed

Six tests cover catalog counts/IDs, TD color overrides, variant base-player rules, common/RA defaults and self-alliance, active-map conversion ordering, unknown names, bit 31 and unsupported context.

No Cargo, rustfmt, Clippy, .NET differential or retail scenario validation ran in this environment. No inventory status promotion is justified until compilation and tests execute.
