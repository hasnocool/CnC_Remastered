# REDALERT/COORD.CPP — selected movement audit

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `cbeb4bf632436abf4a90a8035e485ad5e635b371` · 705 lines.

## Purpose and reviewed bodies

This translation unit implements packed coordinate conversion, distance and movement helpers. This tranche inspected `Coord_Cell`, `Coord_Move`, and the complete `Move_Point` body; the rest of the file is not body-reviewed.

### Coord_Move — line 348

`COORDINATE Coord_Move(COORDINATE start, register DirType dir, unsigned short distance)` mutates the low/high 16-bit halves of the packed coordinate through `Move_Point`, then returns the packed coordinate. The distance ABI is 16-bit unsigned.

### Move_Point — line 468

The method owns static 256-entry cosine and sine byte tables. The active path casts their storage to signed-char pointers and passes selected table entries and the unsigned-short distance to `calcx` and `calcy`. The older inline-assembly arithmetic is inside `#ifdef OBSOLETE` and is inactive. The helpers perform signed 16-bit multiplication/shift assembly; the Y helper applies the sign inversion required by the table convention.

### Caller boundary

`FlyClass::Physics` computes an integer pixel-quantized distance and passes it to `Coord_Move`. The implicit conversion to `unsigned short` truncates to 16 bits. The returned coordinate is then checked by FlyClass against `HIGH_COORD_MASK`; coordinate movement itself does not perform that world-edge rollback.

## Rust mapping

- `crates/rts-core/src/coordinate.rs`: packed coordinate and table-driven movement.
- `crates/rts-core/src/fly.rs`: quantized distance is cast to `u16` at the Coord_Move boundary and edge rollback is performed afterward.

This is source-derived code with authored tests. No Rust test or C++ differential was executed in this run. Remaining work: audit the rest of COORD.CPP, verify exact assembly/compiler narrowing with differential vectors, and integrate movement into live object scheduling.
