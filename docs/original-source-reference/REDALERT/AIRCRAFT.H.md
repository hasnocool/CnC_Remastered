# Red Alert AIRCRAFT.H — declaration and object contract

**Pinned upstream:** `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
**Blob:** `719419c8d7ce1eb1b00482569df03b2016f60e63`  
**Source size:** 252 lines  
**Status:** Header reviewed; implementation and parity remain open.

## Type and inheritance

`AircraftClass` derives publicly from `FootClass` and `FlyClass`. It represents fixed-wing aircraft and helicopters; bullets are not AircraftClass objects. `Class` is a public `CCPtr<AircraftTypeClass>` control-type reference. The class has a normal constructor and an explicit `NoInitClass const&` constructor that delegates NoInit construction to FootClass, FlyClass, Class, SecondaryFacing and SightTimer. It also supplies class-specific allocation, placement-new and delete operators.

## Public contract

The header declares the mission overrides (Attack, Unload, Hunt, Retreat, Move, Enter, Guard, Guard_Area), destination assignment, takeoff/landing/fly-to state helpers, layer/facing and cell queries, landing-zone selection, coordinate and rendering hooks, user click/order handlers, damage/fire operations, AI and radio callbacks, debug dump under CHEAT_KEYS, INI loading, and object persistence.

Persistence signatures are `bool Load(Straw& file)` and `bool Save(Pipe& file) const`. The header does **not** redeclare Code_Pointers or Decode_Pointers; the object inherits those virtual methods through FootClass. Do not infer that the Pipe/Straw methods are the methods used by the active RA fixed-index heap: see [the persistence comparison](../AIRCRAFT-PERSISTENCE-Run22.md).

## State and access

- Public: `Class`, `SecondaryFacing`, `Passenger`. Passenger records that the aircraft was a carrier even after unloading.
- Private transition bits: `IsLanding`, `IsTakingOff`, `IsHoming`, `IsHovering`; they encode flight/landing/target-position phases.
- Private scalar state: `Jitter`, `SightTimer`, `AttacksRemaining`, and `SaveLoadPadding[32]`. SightTimer is a `CDTimerClass<FrameTimerClass>`.
- The header exposes no public altitude field in this variant; do not transplant the TD Altitude member into the RA layout.

## Serialization consequences

The NoInit constructor's explicit member initializers matter because RA heap Load reads raw object bytes before placement-constructing the object. The unlisted scalar members are not explicitly reset in the NoInit initializer list; subobject preservation depends on each delegated NoInit constructor. This is source-level construction evidence, not a runtime byte-preservation test.

## Dependencies and open work

Direct includes are radio.h, fly.h and target.h. The class contract relies on FootClass/TechnoClass/ObjectClass, AircraftTypeClass, facing/timer, map, radio, weapon and target services. Full member-level pointer transformations are inherited or supplied by other translation units and have not been exhaustively traced here. The complete AIRCRAFT.CPP row remains Partially reviewed.

## Rust mapping and tests

Existing `rts-core` aircraft helper/type modules model selected calculations and tick plans, not this full class, its multiple inheritance, object layout, callbacks, pointer graph or save format. No Rust mapping promotion or test execution is claimed.
