# TIBERIANDAWN/FLY.CPP and FLY.H — source audit

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

- FLY.CPP blob: `d68ab5d2d172ecb809fb36903d1287f316bea00e` (132 lines).
- FLY.H blob: `e0818ed88ac567d6a4da5bde26e50f1d2a4e9bac`.

## Purpose and class contract

`FlyClass` is the common flying-object base. Its private state is `unsigned SpeedAccum` (residual lepton movement) and `MPHType SpeedAdd` (per-frame movement increment). `ImpactType : unsigned char` is ordered None, Normal, Edge.

TD's only constructor initializes SpeedAdd to MPH_IMMOBILE and SpeedAccum to zero. The destructor is empty. Public methods are `Fly_Speed(int speed, MPHType maximum)`, `Physics(COORDINATE&, DirType)`, `Get_Speed() const`, `Code_Pointers()` and `Decode_Pointers()`. The last two are declared as file-I/O/pointer-fixup methods; their definitions and call sites were not located in the inspected FLY.CPP and remain unresolved. TD has no NoInitClass constructor.

## FlyClass::Physics

1. Return IMPACT_NONE immediately when SpeedAdd is MPH_IMMOBILE; do not change SpeedAccum.
2. Compute signed `actual = (int)SpeedAdd + SpeedAccum`.
3. Divide by PIXEL_LEPTON_W; store the signed remainder in SpeedAccum and subtract it from actual to quantize to whole pixels.
4. If quotient is zero, return IMPACT_NONE after retaining the updated remainder.
5. Save the old coordinate and call Coord_Move with the quantized distance.
6. If the new coordinate equals the old coordinate, return IMPACT_NONE; retain the remainder.
7. Assign the new coordinate. If `newcoord & 0xC000C000L` is nonzero, restore the old coordinate and return IMPACT_EDGE. The accumulator is not restored.
8. Otherwise return IMPACT_NORMAL.

The radar-boundary check is commented out. The active edge test is the packed-coordinate mask.

## FlyClass::Fly_Speed

TD calls `Fixed_To_Cardinal((int)maximum, speed)` from `TIBERIANDAWN/COORDA.ASM`. This is an 8-bit fixed conversion, not RA's Q16.16 `fixed(speed,256)` expression.

The pinned assembly multiplies base by fixed into EDX:EAX, adds 0x80 to EAX, checks EAX against 0xFF000000, returns 0xFFFF if any masked bit is set, otherwise shifts EAX right by eight. The high product half is not inspected. The Rust implementation therefore uses wrapping 32-bit multiplication/addition before the high-byte test.

## Header contract

- `ImpactType : unsigned char`: None, Normal, Edge.
- The only constructor initializes SpeedAdd=MPH_IMMOBILE and SpeedAccum=0; destructor is empty.
- Public methods: Fly_Speed, Physics, Get_Speed, Code_Pointers and Decode_Pointers.
- Private fields: unsigned SpeedAccum and MPHType SpeedAdd.
- TD has no NoInitClass constructor. Definitions/callers for Code_Pointers/Decode_Pointers remain unresolved.

## Rust mapping and evidence

`crates/rts-core/src/fly.rs` provides FlyState, stateful Physics, and separate RA/TD speed methods. Run 18 corrected the TD method to accept integer throttle and reproduce 8-bit rounding/saturation. Tests cover throttle 128/254/255/256, saturation, and the fact that Fly_Speed does not reset SpeedAccum.

This is partial mapping only. TD pointer-fixup and containing-object persistence, RA NoInit restore, exact Coord_Move argument-width proof, live scheduler integration and executed differential tests remain open. Tests authored in Run 18 are unexecuted.

## Red Alert comparison

RA shares the Physics algorithm but names the edge mask HIGH_COORD_MASK and has an empty `FlyClass(NoInitClass const&)` constructor that leaves SpeedAccum/SpeedAdd untouched. RA omits TD's Code_Pointers/Decode_Pointers declarations. RA Fly_Speed uses Q16.16 `fixed(speed,256)` and rounded integer conversion. Do not share the speed conversion implementation between variants.
