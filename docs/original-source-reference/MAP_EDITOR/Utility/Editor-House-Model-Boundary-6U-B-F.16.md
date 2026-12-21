# Editor House model boundary — 6U-B-F.16

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

## Finding

The existing Rust `rts_core::house` module is **not** the map editor's C# `MobiusEditor.Model.HouseType` / `House` model. The names are similar, but the responsibilities and data contracts differ.

The inspected Rust module declares the engine/runtime `HousesType` enum (10 TD identities), `HouseTypeClass`, `HouseCatalog`, palette/remap metadata, gameplay bias values, INI-name lookup, and the one-time Jurassic Park radar-color override. Its source documentation explicitly identifies `TIBERIANDAWN/HDATA.CPP` as its authority.

The pinned map-editor source has a separate model:
- `CnCTDRAMapEditor/Model/HouseType.cs`: editor catalog identity, signed-byte ID, canonical name, nullable unit/building team-color names and per-object overrides.
- `CnCTDRAMapEditor/Model/House.cs`: editor-side AlliesMask, contextual TypeConverter, common editable fields and INI metadata.
- `CnCTDRAMapEditor/TiberianDawn/House.cs` and `RedAlert/House.cs`: variant-specific editor records.
- `CnCTDRAMapEditor/TiberianDawn/HouseTypes.cs` and `RedAlert/HouseTypes.cs`: separate 10-entry TD and 20-entry RA editor catalogs.

## Concrete incompatibilities

| Concern | Existing `rts_core::house` | Map-editor model |
|---|---|---|
| Purpose | Runtime house type/palette/gameplay data | Editor house record and scenario serialization |
| Variant coverage | TD engine catalog | TD and RA editor catalogs |
| ID representation | `HousesType` enum with i8 representation | C# `sbyte` HouseType.ID |
| Color data | Numeric radar/remap palette identities | Nullable named unit/building team colors |
| Special overrides | Runtime one-time JP radar recolor | TD BadGuy object-specific `harv`/`mcv` team-color overrides |
| House state | Runtime type-class record | AlliesMask, Enabled, credits, edge and limits; RA adds five properties |
| Serialization | Engine/runtime INI name lookup | Context-gated TypeConverter and editor INI serializer |

The engine enum's TD slot 3 is named `JurassicPark`, while the editor catalog's canonical name is `Special`. This is not evidence that one should replace the other; it is evidence that the two domains must remain explicit.

## Required architecture

Add a separate editor-domain module under `map-editor-model` (for example `editor_house.rs`) rather than extending or repurposing `rts_core::house::HouseTypeClass`.

The editor module should own:
1. `EditorHouseType` with variant, ID, canonical name, optional unit/building team colors and ordered per-object overrides.
2. Explicit TD and RA catalogs in source ID order.
3. Variant-specific base-player selection.
4. `EditorHouse` common state and RA-only fields/defaults.
5. Active-map catalog-based AlliesMask name conversion and INI exclusion of `Enabled`.

Any adapter between runtime and editor house identities must be explicit and partial where names/semantics differ. Do not infer equivalence from matching numeric IDs.

## Evidence and limits

- The Rust `crates/rts-core/src/house.rs` body was inspected in full on the refreshed target branch.
- The pinned C# HouseType catalogs, shared House model and TD/RA House subclasses were previously inspected and their source blob identities are recorded in the F.14/F.15 guides.
- This is a cross-domain architecture finding, not a claim of editor House implementation.
- No Rust source changed and no Cargo tests, formatting or Clippy were executed in this tranche.
- No original-source inventory status is promoted: the engine Rust file is not one of the 1,331 pinned C# source paths.
