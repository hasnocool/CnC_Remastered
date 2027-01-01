# Red Alert source guide

Red Alert's original game implementation lives under `REDALERT/`. It shares a large amount of lineage with Tiberian Dawn, but its map, terrain, type registry, and gameplay code evolved. Treat its files as an independent source of truth.

## Terrain/map files reviewed in this tranche

- [MAP.CPP](MAP.CPP.md) and [MAP.H](MAP.H.md): Red Alert's map grid, zones, bridge behavior, and binary persistence.
- [TEMPLATE.H](TEMPLATE.H.md) and [TEMPLATE.CPP](TEMPLATE.CPP.md): placed-template contract and complete Mark/pool implementation.
- [CDATA.CPP](CDATA.CPP.md): template descriptors, ordered heap registration and theatre initialization (partial body review).
- [DEFINES.H](DEFINES.H.md): FIXIT_ANTS enum/build gate and 128×128 map constants.
- [INI.CPP](INI.CPP.md): scenario setup and INI processing.
- [MIXFILE.CPP](MIXFILE.CPP.md) and [MIXFILE.H](MIXFILE.H.md): archive access.

The complete original path inventory is in [02-original-file-inventory.md](../02-original-file-inventory.md). Differences from Tiberian Dawn are recorded explicitly; similar filenames are not proof of identical behavior.


## Aircraft state machine

- [AIRCRAFT.CPP](AIRCRAFT.CPP.md#landingtakeoff-state-machine--run-16-2026-12-27): Run 16 source-body audit of fixed-wing/rotorcraft takeoff and landing stages, altitude/layer transitions, forced touchdown destruction, blocked landing correction and radio/map side effects. Rust plans exist but are not live engine integration.


## Movement primitives

- [FLY.CPP](FLY.CPP.md): complete FlyClass Physics and Fly_Speed audit.
- [FLY.H](FLY.H.md): complete FlyClass public/private state contract.
- [MAP.CPP](MAP.CPP.md) / [CELL.CPP](CELL.CPP.md): Run 19 selected occupancy and overlap body audit.
- [COORD.CPP](COORD.CPP.md) / [COORDA.ASM](COORDA.ASM.md): packed movement ABI and TD/RA fixed-point assembly comparison.

## Fixed-point assembly and restore boundary — Run 19

Pinned blobs:
- RA `COORDA.ASM`: `d9510b73e1904eaeb89904042cdfd67234e5a1cd` (127 lines).
- TD `COORDA.ASM`: `398ab7c02116f5dcfda475a8f67f0a49d596edc9` (132 lines).
- Shared `COORDA.h`: `912c662ed5e6038db56209f0698695e5fe22363e` (141 lines).

### Tiberian Dawn assembly

`Cardinal_To_Fixed` returns `0xFFFF` when base is zero; otherwise it computes `(cardinal << 8) / base`. `Fixed_To_Cardinal` computes the low 32-bit product `base * fixed`, adds `0x80`, returns `0xFFFF` when mask `0xFF000000` is set, and otherwise shifts right eight bits. The assembly uses 8.8 fixed-point scaling and saturation.

### Red Alert assembly

`Cardinal_To_Fixed` returns `0xFFFFFFFF` when base is zero; otherwise it computes `(cardinal << 16) / base`. `Fixed_To_Cardinal` multiplies base by fixed, adds `0x8000`, and shifts right 16 bits. There is no corresponding high-byte saturation branch. This is 16.16 scaling.

### Shared header discrepancy

The shared `COORDA.h` describes 1/256 precision and includes commented-out 8-bit assembly examples. The active RA `COORDA.ASM` is 16.16. Treat the header comment as stale/inaccurate for RA's active assembly implementation, not as authority over the assembled body. RA `FlyClass::Fly_Speed` separately uses the C++ `fixed(speed, 256)` expression; it does not call the active `Fixed_To_Cardinal` assembly routine in the inspected body.

### FlyClass state and save/load boundary

- RA `FLY.H` initializes `SpeedAccum=0` and `SpeedAdd=MPH_IMMOBILE` in its normal constructor; `FlyClass(NoInitClass const &)` is empty, leaving both scalar members untouched by that constructor.
- RA `AircraftClass(NoInitClass const &)` delegates to `FlyClass(x)`.
- RA `SAVELOAD.CPP` calls `Aircraft.Save` during save and `Aircraft.Load` during load; `Code_All_Pointers` includes `Aircraft.Code_Pointers`, and `Decode_All_Pointers` includes `Aircraft.Decode_Pointers`. Save pointer coding occurs before `Put_All`; the save path decodes pointers again afterward. Load decodes after the object collections and other state are loaded.
- This establishes the containing-object save/load and pointer-fixup sequence, but does **not** by itself prove the exact byte-level persistence of FlyClass scalar fields or whether FlyClass pointer-code declarations are implemented elsewhere. The full ArrayOf/stream placement-construction path and TD Code_Pointers definitions remain open.

### Rust comparison

`rts-core::fly::FlyState` contains `speed_accum` and `speed_add`, with variant-specific speed conversion and shared physics. It is not yet connected to live AircraftClass persistence or the deterministic object scheduler. The source-to-Rust implementation has authored tests, but no tests or runtime differential checks were executed in this run.


## Object heap and save/load — Run 20

- [HEAP.H](HEAP.H.md) / [HEAP.CPP](HEAP.CPP.md): typed fixed-index heap contract, raw object image format, NoInit placement reconstruction and pointer traversal.
- [SAVELOAD.CPP](SAVELOAD.CPP.md): object-heap save/load ordering, pointer coding/decoding and the aircraft persistence proof.


## Object heap and persistence — Run 21

- [HEAP.CPP](HEAP.CPP.md) and [HEAP.H](HEAP.H.md) — complete fixed/indexed heap audit, raw object-image serialization, active pointer ordering, pointer traversal and Rust mapping. The false return from successful FixedIHeapClass::Free and unchecked loader/allocation paths are recorded as source defects.


## Object heap and persistence — Run 21

- [HEAP.CPP](HEAP.CPP.md) and [HEAP.H](HEAP.H.md) — complete fixed/indexed heap audit, raw object-image serialization, active pointer ordering, pointer traversal and Rust mapping. The false return from successful FixedIHeapClass::Free and unchecked loader/allocation paths are recorded as source defects.


## Aircraft class contract and persistence — Run 22

- [AIRCRAFT.H](AIRCRAFT.H.md) — complete declaration/access/member contract.
- [Aircraft persistence comparison](../AIRCRAFT-PERSISTENCE-Run22.md) — RA raw heap object image versus declared but bypassed Pipe/Straw callbacks; global pointer-fixup order and remaining uncertainties.


## Aircraft pointer-fixup boundary — Run 23

See the [cross-variant pointer-fixup audit](../AIRCRAFT-POINTER-FIXUP-Run23.md). RA Aircraft inherits pointer hooks through FootClass; its declared Pipe/Straw aircraft callbacks were not found in AIRCRAFT.CPP and the active heap path uses raw object images. The base-class pointer method implementations remain unresolved in the inspected candidate translation units.
