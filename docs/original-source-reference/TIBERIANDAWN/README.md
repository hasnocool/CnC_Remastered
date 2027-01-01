# Tiberian Dawn source guide

Tiberian Dawn's original game code lives under `TIBERIANDAWN/`. It includes the simulation, world/map classes, scenario parsing, units, buildings, interface, file/archive access, and a `WIN32LIB` support layer.

## Runtime and map files reviewed in these tranches

- [Core object hierarchy](CORE-OBJECT-HIERARCHY.md)
- [OBJECT.CPP](OBJECT.CPP.md), [TECHNO.CPP](TECHNO.CPP.md), [FOOT.CPP](FOOT.CPP.md)
- [CELL.CPP](CELL.CPP.md), [BUILDING.CPP](BUILDING.CPP.md), [UNIT.CPP](UNIT.CPP.md), [INFANTRY.CPP](INFANTRY.CPP.md), [AIRCRAFT.CPP](AIRCRAFT.CPP.md), [BULLET.CPP](BULLET.CPP.md)
- [HOUSE.CPP](HOUSE.CPP.md), [TRIGGER.CPP](TRIGGER.CPP.md), [TERRAIN.CPP](TERRAIN.CPP.md), [OVERLAY.CPP](OVERLAY.CPP.md), [DISPLAY.CPP](DISPLAY.CPP.md), [SCENARIO.CPP](SCENARIO.CPP.md), [EVENT.CPP](EVENT.CPP.md)

## Terrain/map files reviewed in this tranche

- [MAP.CPP](MAP.CPP.md) and [MAP.H](MAP.H.md): map grid and map runtime.
- [TEMPLATE.CPP](TEMPLATE.CPP.md) and [TEMPLATE.H](TEMPLATE.H.md): individual template objects on the map.
- [CDATA.CPP](CDATA.CPP.md): static template-type definitions and theatre asset initialization.
- [INI.CPP](INI.CPP.md): scenario INI parsing and object placement.
- [MIXFILE.CPP](MIXFILE.CPP.md) and [MIXFILE.H](MIXFILE.H.md): archive lookup and file retrieval.

The complete path inventory is in [02-original-file-inventory.md](../02-original-file-inventory.md). This guide will grow to cover every source/header pair and all remaining files. The map and template files must be read together; none is a standalone “terrain atlas” implementation.


## Flying-object movement primitives — Run 18

- [FLY.CPP and FLY.H](FLY.CPP.md): TD FlyClass movement accumulator, edge rollback, 8-bit Fixed_To_Cardinal throttle conversion, and TD-only Code_Pointers/Decode_Pointers declarations. Compare with Red Alert's distinct [FLY.CPP](../REDALERT/FLY.CPP.md) and [FLY.H](../REDALERT/FLY.H.md).


## Object heap and persistence — Run 21

- [HEAP.CPP](HEAP.CPP.md) and [HEAP.H](HEAP.H.md) — fixed/indexed heap implementation and active inline TFixedIHeap Save/Load/pointer traversal. The disabled duplicate template block in HEAP.CPP is not the active implementation.


## Object heap and persistence — Run 21

- [HEAP.CPP](HEAP.CPP.md) and [HEAP.H](HEAP.H.md) — fixed/indexed heap implementation and active inline TFixedIHeap Save/Load/pointer traversal. The disabled duplicate template block in HEAP.CPP is not the active implementation.


## Aircraft class contract and persistence — Run 22

- [AIRCRAFT.H](AIRCRAFT.H.md) — complete declaration/access/member contract, including explicit pointer-code override signatures.
- [Aircraft persistence comparison](../AIRCRAFT-PERSISTENCE-Run22.md) — active per-object FileClass Save/Load dispatch and cross-variant pointer-fixup order.


## Aircraft pointer-fixup boundary — Run 23

See the [cross-variant pointer-fixup audit](../AIRCRAFT-POINTER-FIXUP-Run23.md). TD AircraftClass declares FileClass Save/Load and explicit pointer overrides, but no matching definitions occur in the complete AIRCRAFT.CPP body. The base-class pointer implementation location and concrete field transforms remain open.
