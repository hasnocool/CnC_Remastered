# AlliesMask Rust primitive — tranche 8

## Pinned source

- Upstream: `CnCTDRAMapEditor/Model/House.cs`
- Commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
- Blob: `7723d921757338ddcb82a0f97e82c6c66db178d1`

## Source behavior audited

`AlliesMask` is a value type containing a private-set `int Value`. Its constructor stores the supplied signed 32-bit value unchanged. `Set(id)` and `Clear(id)` reject IDs below 0 or above 31 with `ArgumentOutOfRangeException`; valid IDs set or clear the corresponding two's-complement bit. Its iterator scans IDs 0 through 31 in ascending order and yields each set bit. Bit 31 is valid and makes the signed value negative. The original object `Equals` compares `Value.Equals(obj)`, so it compares against a boxed Int32 rather than another boxed AlliesMask; the Rust type's derived equality is ordinary value-to-value equality and is not claimed as a direct object-model emulation.

The separate `AlliesMaskTypeConverter` is not implemented in this tranche. It requires `MapContext`, resolves comma-separated names against `Map.Houses`, ignores unknown names, and emits canonical names in ascending bit order. That conversion depends on HouseType equality and the map's ordered house collection.

## Rust implementation

- `crates/map-editor-model/src/allies_mask.rs`
- Public raw signed value constructor/accessor.
- Checked mutation returning `InvalidAllyId` rather than panicking.
- Iterator scans the complete 32-bit pattern in ascending ID order.
- Uses a u32 bit pattern internally so bit 31 is handled without signed-shift ambiguity.

## Tests added (not executed in this environment)

- Bit 31 and signed representation.
- Ascending enumeration across low and high bits.
- Set/clear behavior.
- Constructor preservation of all 32 bits.
- Rejection of negative and greater-than-31 IDs without mutation.

## Remaining port requirements

- Implement the MapContext-dependent name converter against the Rust house registry.
- Implement common House and TD/RA House records with exact defaults.
- Integrate House codecs into INI load/save while preserving per-section conversion context.
- Differential-test unknown names, duplicate names, signed bit 31, empty tokens and house ID resolution against the pinned .NET implementation.

This primitive alone does not promote the source inventory row beyond Body reviewed and does not establish Rust-mapped or Tested status for the complete House source.
