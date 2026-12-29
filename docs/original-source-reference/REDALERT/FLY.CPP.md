# REDALERT/FLY.CPP — source audit

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
Blob: `584c781abe818acee79f4d5ded5f1620aaa5d176` · 132 lines.

## Purpose

Implements FlyClass fixed-point movement and throttle speed. The class is a base of AircraftClass; see [FLY.H](FLY.H.md).

## FlyClass::Physics — line 59

Signature: `ImpactType Physics(COORDINATE &coord, DirType facing)`.

- MPH_IMMOBILE returns IMPACT_NONE.
- Adds SpeedAdd and SpeedAccum; divides by PIXEL_LEPTON_W; stores the remainder and subtracts it from actual movement.
- Movement occurs only when the quotient is nonzero. Coord_Move computes a candidate using the supplied facing.
- A candidate equal to the current coordinate yields IMPACT_NONE.
- Otherwise updates coord. HIGH_COORD_MASK restores the old coordinate and returns IMPACT_EDGE; otherwise returns IMPACT_NORMAL.
- No whole-pixel quotient returns IMPACT_NONE.

The accumulator remainder is updated before no-op/edge checks; an edge rollback restores the coordinate but retains the new remainder.

## FlyClass::Fly_Speed — line 125

Signature: `void Fly_Speed(int speed, MPHType maximum)`. Sets `SpeedAdd = maximum * fixed(speed, 256)`. The commented Fixed_To_Cardinal alternative is inactive. Does not reset SpeedAccum.

## Rust mapping

aircraft_movement_ai only plans Physics call order. effective_flight_speed is the AircraftClass class/house adjustment and is not this FlyClass throttle conversion. There is no stateful Rust SpeedAccum/Physics equivalent.

## Verification and required port

Both method bodies in the complete 132-line translation unit were inspected. Status: **Body reviewed**. No Rust implementation or executed test. Implement persistent per-aircraft accumulator state, exact integer remainder behavior, Coord_Move parity, edge rollback and ImpactType; test immobile, subpixel, whole-pixel, no-op and edge cases.

## Coord_Move ABI boundary — Run 19

Pinned RA `COORD.CPP` blob: `cbeb4bf632436abf4a90a8035e485ad5e635b371`.

The exact signature at line 348 is:

`COORDINATE Coord_Move(COORDINATE start, register DirType dir, unsigned short distance)`

The wrapper passes references to the low and high 16-bit halves of the packed coordinate to `Move_Point`, then returns the mutated packed value. The parameter is **unsigned short**, not a 32-bit distance.

`Move_Point(short &x, short &y, DirType dir, unsigned short distance)` begins at line 468. It uses static 256-entry cosine and sine byte tables, reinterprets their bytes as signed values, and calls `calcx` / `calcy` to produce the signed coordinate deltas. The active path uses those helper routines; the older inline-assembly calculation is under `OBSOLETE`.

In `FlyClass::Physics`, `actual - remainder` is an `int` passed to this 16-bit parameter. C++ therefore narrows at the call boundary. Rust `FlyState::physics` currently mirrors that boundary with `quantized as u16`; do not widen it to a 32-bit coordinate delta without an intentional compatibility change.

The movement helper itself does not check the world edge. FlyClass checks `HIGH_COORD_MASK` after the candidate coordinate is returned, restores the old coordinate on edge, and retains the already-updated speed accumulator remainder.

Rust `rts-core::coordinate` contains the lookup-table coordinate movement implementation; `rts-core::fly` owns the current narrowing and edge rollback. These are source-derived implementations with authored tests, not executed parity evidence.


## Save/load scalar restoration — Run 20 correction

The exact scalar restore mechanism is now established from pinned `HEAP.CPP`, not inferred from pointer fixups. `TFixedIHeapClass<T>::Save` writes `sizeof(T)` raw bytes for each active object after its physical heap index. `Load` reads those bytes into the preallocated slot and then runs `new(ptr) T(NoInitClass())`. For RA aircraft, `AircraftClass(NoInitClass)` delegates to `FlyClass(NoInitClass)`, whose constructor body is empty; therefore the raw `SpeedAccum` and `SpeedAdd` bytes remain intact. Pointer-coded fields are transformed in a separate pre-save pass and decoded after all relevant heaps load. This establishes the source contract, not a portable Rust serialization design or executed parity test.
