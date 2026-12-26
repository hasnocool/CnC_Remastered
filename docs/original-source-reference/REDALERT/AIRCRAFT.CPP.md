# REDALERT/AIRCRAFT.CPP

**Review status:** Partially reviewed — selected complete method bodies inspected; the translation unit remains incomplete.
**Pinned upstream:** `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
**Upstream blob:** `729ecd1a983006da02df42aba7d060d4c4fb032c`
**Rust support:** `crates/rts-core/src/red_alert_aircraft_helpers.rs` (partial).

## Source scope

The pinned file defines `AircraftClass` behavior for aircraft object lifecycle, flight/landing, movement, combat, passenger transport, radio coordination, rendering, scenario INI loading and mission state machines. It contains 60 distinct `AircraftClass::...` method names in the retrieved body. This tranche does not claim a complete file audit.

## Methods inspected in this tranche

### `AircraftClass::AI()`

The method asserts the object is the registered aircraft and active. It conditionally calls `Commence()` before `FootClass::AI()` when neither landing nor taking off. It then calls the base AI and immediately returns if the object became inactive. It repeats the landing/takeoff gate and may call `Commence()` again.

The remaining ordered operations are:

1. `Rotation_AI()`, then `Movement_AI()`.
2. `Mark()` when `In_Which_Layer() != LAYER_GROUND`.
3. `Look()` followed by setting `SightTimer = TICKS_PER_SECOND` only when the owning House is human, class sight range is nonzero and the timer is zero.
4. `Landing_Takeoff_AI()`; a true result returns immediately.
5. If the aircraft cell is in view, call `Map.Flag_To_Redraw(false)` and set `Map.DisplayClass::IsToRedraw = true`.
6. Call `Edge_Of_World_AI()`; a true result returns.

The second Commence gate observes state after base-class AI, so it cannot be merged with the first gate. The base-AI destruction check precedes every aircraft-specific operation.

### `AircraftClass::Receive_Message()`

The inspected switch handles:

- `RADIO_PREPARED`: rejects when the current target is legal; otherwise accepts only a fully armed landed aircraft or an airborne aircraft with ammunition.
- `RADIO_RUN_AWAY`: aborts landing by switching to takeoff; fixed-wing aircraft choose a good landing zone and Move/Retreat mission, while rotorcraft scatter.
- `RADIO_MOVE_HERE`: delegates to FootClass first; building targets require a successful `RADIO_CAN_LOAD` exchange and Enter mission, other targets use Move; destination is assigned and `Commence()` is called.
- `RADIO_NEED_TO_MOVE`: delegates to FootClass and acknowledges only when no legal NavCom exists and aircraft is neither taking off nor landing.
- `RADIO_IM_IN`: closes the door when full; qualifying civilian evacuation cargo changes mission to Retreat; returns Attach.
- `RADIO_DOCKING`: for a transport with free capacity, delegates to FootClass, opens the door only while landed and untethered, negotiates a passenger staging cell, issues Move Here/Tether exchanges and unselects the contacted passenger on successful handoff.
- `RADIO_CAN_LOAD`: returns Static for no capacity, null sender, non-ally or airborne state; otherwise acknowledges only when capacity remains.
- Unhandled messages delegate to `FootClass::Receive_Message`.

The method mutates mission, landing/takeoff flags, NavCom, destination, doors, radio contact, selection and caller-provided `param`; these side effects require a future engine-level radio adapter.

### `AircraftClass::Read_INI()`

Iterates entries in the aircraft section in INI order. Each entry is copied into a 128-byte buffer and tokenized by commas. It resolves House name, then aircraft type name; unknown names and missing House objects are skipped. Strength defaults to zero, cell defaults to `0xFFFFFFFF`, direction defaults north. The cell is converted to coordinates and checked with `Map.In_Radar`. A new aircraft is allocated only after valid House/type/pointer checks. Strength is set using the source fixed-point scaling `MaxStrength * fixed(strength, 256)`. Failed radar bounds or `Unlimbo` delete the allocated aircraft; successful Unlimbo assigns the parsed mission name. The original uses `strtok` and `atoi`, so exact token mutation, empty-token and numeric-prefix behavior need differential fixtures.

### `AircraftClass::Mission_Unload()`

Fixed-wing aircraft assign NavCom as target and delegate to Hunt. Rotorcraft use five stages: Search for landing zone, Fly to landing zone, Land, Unload passengers and Take Off. Search accepts an already grounded destination; otherwise it selects a team-origin waypoint or reinforcement waypoint fallback. Flight uses strict distance thresholds `< 0x0100` and `< 0x0010`. Landing waits for Process_Landing. Unloading detaches passengers, temporarily picks the aircraft up from the map, attempts Exit_Object, deletes a passenger on failure, restores the aircraft to the map, and enters idle mode when no passenger remains. Takeoff either retries the landing-zone search when cargo remains or enters idle mode; radio contact with the origin building is broken on the retry path.

### Voice responses

`Response_Select` selects one of six entries: VEHIC, REPORT, three YESSIR entries and AWAIT. Attack and Move each select uniformly from AFFIRM/ACKNOWL. All three use Sim_Random_Pick and only emit Sound_Effect when AllowVoice is true, with volume fixed(1) and sound channel `-(ID+1)`.

## Rust mapping added in this tranche

`aircraft_ai_tick_plan` and its input/step/outcome types model the exact ordering and early-return gates of `AircraftClass::AI`. Six deterministic tests are authored for complete ordering, base-AI destruction, landing/takeoff early return, conditional Commence/Mark/Look behavior and the source-equivalent debug assertions for registry identity and an inactive start.

This is deliberately a pure command plan, consistent with the existing isolated aircraft helper architecture. It does not call FootClass, Map, renderer, sight, mission or object scheduler services. Therefore it is not a complete or live AircraftClass::AI port and does not qualify the translation unit as Rust-mapped.

## Outstanding work

- Complete the remaining method bodies and all class/header member dependencies.
- Port the live AI scheduler integration and base FootClass callback semantics.
- Port radio state, contact lifetime, target conversion and all Receive_Message side effects.
- Port INI tokenization and spawn/delete behavior with source-compatible atoi/strtok semantics.
- Port mission, movement, combat, rendering, save/load and damage lifecycle.
- Audit TD AIRCRAFT.CPP independently; no TD behavior may be inferred from RA.
- Execute Rust tests, format, Clippy and differential tests on a Rust 1.95+ toolchain. No such execution is claimed in this run.


## Delegated AI tick operations — Run 15 (2026-12-26)

Pinned source: `REDALERT/AIRCRAFT.CPP`, blob `729ecd1a983006da02df42aba7d060d4c4fb032c`, commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`. Complete method bodies at source lines 4205–4451 and AI at lines 882–958 were read. The translation unit remains **Partially reviewed** because many of its 60 method bodies, class dependencies and integration paths remain open.

### `AircraftClass::Rotation_AI()`

- If `PrimaryFacing.Is_Rotating()`, mark `MARK_CHANGE_REDRAW` before adjustment; call `Rotation_Adjust(Class->ROT)`; mark again only when it reports a change.
- For fixed-wing classes, copy `PrimaryFacing` into `SecondaryFacing` before secondary adjustment.
- If `SecondaryFacing.Is_Rotating()`, apply the same pre-mark / adjust / conditional post-mark sequence. The copy precedes this check; rotation is independent of translational Speed.

### `AircraftClass::Movement_AI()`

- Repair an inconsistent command state first: legal `NavCom` plus `MISSION_GUARD` and no queued mission assigns `MISSION_MOVE`.
- Movement is gated by `Speed != 0`.
- Ground path: `Mark(MARK_UP)`, `Physics(Coord, PrimaryFacing)`, then `Mark(MARK_DOWN)` unconditionally.
- Air path: mark `MARK_CHANGE_REDRAW`, run Physics, and issue a second change-redraw mark only when Physics returns non-`RESULT_NONE`. These paths must not be collapsed into one generic redraw operation.

### `AircraftClass::Edge_Of_World_AI()`

- Tests `Map.In_Radar(Coord_Cell(Coord))`.
- Outside radar with a non-retreat mission: returns false, does not delete the aircraft, and does not set `IsLocked`.
- Outside radar while retreating: repeatedly detaches every attached object. Each object is checked by `_Counts_As_Civ_Evac`; qualifying objects set their owning House's `IsCivEvacuated`. Valid attached Teams get `IsLeaveMap=true`; each detached object is deleted.
- Then the aircraft's own valid Team is marked `IsLeaveMap`; it is stunned, `delete this` executes, and true is returned. The caller must immediately stop using the object.
- Inside radar, `IsLocked=true`; returns false. The commented Cargo exception and `#ifdef OLD` refund block are not active in the pinned body.

### `AircraftClass::Look(bool incremental)` and layer selection

- Look asserts active and not in limbo. It starts with `Techno_Type_Class()->SightRange`; Height==0 overrides to one cell. A nonzero range calls `Map.Sight_From(Coord_Cell(Coord), sight_range, House, incremental)`.
- `In_Which_Layer` returns `LAYER_TOP` only for fixed-wing aircraft with Height>0; otherwise delegates to `FootClass::In_Which_Layer()`.
- AI calls Look only for a human House, nonzero class SightRange and zero SightTimer, then sets the timer to `TICKS_PER_SECOND`. The ground override does not bypass the AI's declared-SightRange gate.

### `AircraftClass::Assign_Destination(TARGET dest)`

- Asserts active; exact equality with NavCom returns before any base call.
- A legal destination on fixed-wing aircraft triggers `Process_Take_Off()` and `Status=0` when landing or when an existing NavCom is legal.
- It then delegates to `FootClass::Assign_Destination(dest)`. Preserve this order and the equality early return.

### `AircraftClass::Overlap_List(bool redraw)` and per-cell callback

- Static standard and Badger offset lists terminate with `REFRESH_EOL`; Badger has the wider 26-offset footprint, standard has 16 entries including terminator.
- If redraw is requested or Height is nonzero, the source normally returns the aircraft-specific list. Under `PARTIAL`, unselected fixed-wing aircraft with dimension data use shape-derived spill rectangles, expanded by five pixels and unioned with the height-shifted rectangle.
- Grounded non-redraw queries delegate to `Class->Overlap_List()`.
- `Per_Cell_Process(PCPType why)` pairs `BStart(BENCH_PCP)`, `FootClass::Per_Cell_Process(why)`, and `BEnd(BENCH_PCP)`.

### Rust comparison and gaps

The current `rts-core/src/red_alert_aircraft_helpers.rs` has isolated counterparts for overlap offsets, sort-Y wrapping, pose direction, top-layer selection and other aircraft calculations. `overlap_offsets` represents normal static lists and grounded fallback, but not the source's `PARTIAL` shape-dimension spill branch. `aircraft_ai_tick_plan` remains a pure ordered plan: it does not connect rotation, movement Physics, Mark lifecycle, sight service, radar deletion, attached-object ownership, team evacuation flags or FootClass callbacks to a live scheduler.

No Rust code changed. No Rust test, formatter, Clippy, C++ build or runtime scenario was executed. These methods are source-body reviewed only; `REDALERT/AIRCRAFT.CPP` remains Partially reviewed and is not Rust-mapped, Tested or Complete.

### Next bounded source work

1. Trace `Landing_Takeoff_AI` and complete Process_Landing / Process_Take_Off call chains, including Height/Speed/facing mutations.
2. Trace `Rotation_Adjust`, `Physics`, `Mark` and FootClass callbacks to owning implementations and headers.
3. Port callback effects behind an explicit deterministic aircraft-tick host interface; represent self-deletion as a terminal outcome, never as a stale object reference.
4. Add source-derived tests for ground/air Mark paths, fixed-wing facing copy, retreat detach/delete order and non-retreat edge behavior. Do not claim execution until run in a Rust-enabled environment.
