# Tiberian Dawn AIRCRAFT.H — declaration and object contract

**Pinned upstream:** `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
**Blob:** `0abf3439c87c2d14d569efc282f97887d9a4f6d6`  
**Source size:** 262 lines  
**Status:** Header reviewed; implementation and parity remain open.

## Type and inheritance

`AircraftClass` derives publicly from `FootClass` and `FlyClass`. `Class` is a public const pointer to an `AircraftTypeClass` control record. The class has a default constructor with a null Class pointer and a typed constructor taking `AircraftType` and `HousesType`; it declares a virtual destructor, RTTI identity and a fixed `FLIGHT_LEVEL=24` enum constant.

## Public contract

The header declares mission overrides, takeoff/landing/fly-to state helpers, threat/rearm/cell/layer/action/load-direction/pip queries, landing-zone and fire-location helpers, coordinate/rendering hooks, Unlimbo, click/order/radio/AI methods, optional CHEAT_KEYS diagnostics and INI support.

Persistence is declared as `bool Load(FileClass& file)` and `bool Save(FileClass& file)`. Unlike RA, TD explicitly declares virtual `Code_Pointers(void)` and `Decode_Pointers(void)` overrides on AircraftClass. The full AIRCRAFT.CPP body inspected for this tranche did not contain definitions matching these methods; their implementation/call resolution remains a separate dependency audit.

## State and access

- Public: `Class`, `SecondaryFacing`, `Altitude`.
- Private bitfields: `IsLanding`, `IsTakingOff`, `IsHoming`, `IsHovering`.
- Private scalars/timers: `Jitter`, `SightTimer`, `AttacksRemaining`, `ReinforcementStart`, `SaveLoadPadding[28]`.
- SightTimer is a `TCountDownTimerClass`; ReinforcementStart supports delayed cargo-plane entry. The padding is explicitly described as save/load compatibility reserve.

## Variant differences

TD exposes Altitude publicly; RA does not expose that member in its header and instead uses the inherited flight/height model. TD uses FileClass callbacks and explicit aircraft pointer-code overrides. The header declares `operator AircraftType()`, whereas RA's control-type handle is `CCPtr<AircraftTypeClass>`. Do not unify these layouts or declarations by name alone.

## Dependencies and open work

Direct includes are radio.h, fly.h and target.h. The class depends on FootClass and FlyClass, type catalogs, target/coordinate/facing services, map occupancy and rendering, radio, combat and file I/O. AIRCRAFT.CPP remains Partially reviewed; the declared callback and pointer-fixup bodies must be located and traced before claiming a complete TD aircraft persistence implementation.

## Rust mapping and tests

Current Rust aircraft modules contain selected helper calculations and partial tick plans. They do not implement this complete object state, source inheritance contract, per-object FileClass codec or pointer-fixup overrides. No Rust-mapped/Tested/Complete promotion is claimed.
