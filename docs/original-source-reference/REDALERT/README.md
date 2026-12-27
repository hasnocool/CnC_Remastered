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
