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
