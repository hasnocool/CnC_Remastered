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


## Landing/takeoff state machine — Run 16 (2026-12-27)

Pinned source: `REDALERT/AIRCRAFT.CPP`, blob `729ecd1a983006da02df42aba7d060d4c4fb032c`; relevant declarations are in `REDALERT/AIRCRAFT.H`, blob `719419c8d7ce1eb1b00482569df03b2016f60e63`. The source file is 4,451 lines; the method entry points are `Process_Take_Off` line 2932, `Process_Landing` line 2997, `Landing_Takeoff_AI` line 4073 and `In_Which_Layer` line 4398.

### `AircraftClass::Process_Take_Off`

- Entry asserts registry identity (`Aircraft.ID(this) == ID`) and `IsActive`; then clears `IsLanding` and sets `IsTakingOff`.
- Fixed-wing branch always calls `Set_Speed(0xFF)`. If already at `FLIGHT_LEVEL`, it returns true without clearing `IsTakingOff`. This is an intentional source quirk: the completion return and state flag are not equivalent.
- Rotorcraft stage actions are exact-height comparisons: at 0, `Close_Door(5,4)` and copy SecondaryFacing to PrimaryFacing; at FLIGHT_LEVEL/2, set primary desired direction from NavCom; at FLIGHT_LEVEL-FLIGHT_LEVEL/3, copy primary desired facing to secondary and set speed 0x20; at FLIGHT_LEVEL-FLIGHT_LEVEL/5, set speed 0x40; at FLIGHT_LEVEL, set speed 0xFF, clear `IsTakingOff`, and return true. Other heights leave the transition active without an action.
- Returns false for all non-completion stages. The source uses integer expressions in the exact order shown; do not replace the stage predicates with percentage ranges.

### `AircraftClass::Process_Landing`

- Asserts registry identity and active state, clears `IsTakingOff`, then sets `IsLanding`.
- Fixed-wing: compute `Distance(NavCom)`; only when distance > 0x0100 set SecondaryFacing's desired direction from `Fire_Coord(0)` toward NavCom. At Height 0, set speed 0, clear `IsLanding`, and return true. Otherwise set speed to `Class->LandingSpeed / House->AirspeedBias` and remain in the landing transition.
- Rotorcraft: Height 0 clears `IsLanding` and returns true without changing speed; Height == FLIGHT_LEVEL/2 sets speed 0; other heights retain the landing state and current speed. Returns false except at Height 0.
- The commented-out fixed-wing distance-based speed algorithm is inactive and must not be ported as behavior.

### `AircraftClass::Landing_Takeoff_AI`

The method is a multi-effect state transition, not merely a height calculation:

1. It runs only when the door is closed and either transition flag is set. It captures the old `In_Which_Layer()` before changing height.
2. Landing marks `MARK_UP`, subtracts one `Pixel_To_Lepton(1)` step while Height is nonzero, and clamps Height to zero when it crosses the ground. On touchdown it clears `IsLanding`, sets speed zero, and clears NavCom if the current center cell equals NavCom's cell.
3. A fixed-wing aircraft that touches down outside `MISSION_ENTER` is forced to Strength 1, removed from its old layer, and passed to forced AP damage. The method returns true immediately; notably it does not execute the paired `MARK_DOWN` or later layer/radio handling on this path.
4. Otherwise, if NavCom targets the current radio contact, the aircraft is in contact, and `RADIO_IM_IN` does not receive `RADIO_ROGER`, it scatters forcibly. The landing mark is then closed with `MARK_DOWN`.
5. Takeoff marks up, adds one pixel-to-lepton step, clamps to FLIGHT_LEVEL and clears `IsTakingOff` at the ceiling, then marks down.
6. If the layer changed, a rotorcraft entering ground checks `Is_LZ_Clear`. A blocked landing starts takeoff, applies one corrective upward step with its own UP/DOWN marks, and skips Map.Remove/Submit for this transition.
7. On an accepted layer change, it removes from the old layer and submits to the new one. Ground entry clears NavCom, sends `RADIO_TETHER`, and calls `Look()`. Airborne entry sends `RADIO_UNTETHER`; if an existing legal NavCom differs from the current contact target, it sends `RADIO_OVER_OUT`.

### Rust correspondence and exact gaps

The current `red_alert_aircraft_helpers.rs` contains `process_take_off` (lines 274–361), `process_landing` (374–429), and `landing_takeoff_ai` (1265–1347). The pure plans preserve the fixed-wing early-return quirk, rotorcraft exact-height stage checks, landing-speed bias calculation, landing/takeoff height steps, fixed-wing crash outcome, blocked-landing corrective lift, and ordered map/radio/render actions.

The planner is not a live engine implementation. Its caller must still apply door, map-layer, Mark, speed/facing, damage, Scatter, radio, sight and map submission operations on the simulation thread. The current layer transition input/output is represented as a ground/non-ground Boolean; confirm against the complete FootClass layer contract before using it as a general LayerType replacement. Inputs such as radio-contact identity and landing-zone clearance are snapshots supplied by the caller; their acquisition and mutation ordering are not implemented by these pure helpers.

Existing source-derived unit tests cover fixed-wing/rotorcraft takeoff stages and fixed-wing/rotorcraft landing behavior in the helper module. They are authored tests only: no Cargo execution, formatting, Clippy, C++ build or retail scenario run occurred in this tranche. `REDALERT/AIRCRAFT.CPP` remains Partially reviewed, not Rust-mapped, Tested or Complete.

### Next dependencies

- Inspect `FootClass::In_Which_Layer`, `FootClass::Physics`, `Mark`, `Map.Remove/Submit`, `Is_LZ_Clear`, radio contact and `Take_Damage` implementations before replacing the Boolean layer boundary.
- Audit the state transition's interactions with `AI`, `Process_Fly_To`, mission dispatch and save/load flags.
- Integrate an explicit deterministic host interface with terminal destruction outcomes; preserve source order and do not access an aircraft after forced damage destroys it.


## Movement dependency trace — Run 17 (2026-12-27)

Pinned dependency blobs: FOOT.CPP `3e813c68d3265ae92ca36d024f19bd4e099835c9`; TECHNO.CPP `a29078577ac77218d2cff4e2dcd549455ac27f48`; OBJECT.CPP `2e3a38df26b561f0d500e08f28e70a658985cff2`; FLY.CPP `584c781abe818acee79f4d5ded5f1620aaa5d176`; FOOT.H `244833b8fb58458327826a7b28edf64f0e1c6e86`; FLY.H `b02163e4640749cef92eeed26d7696a6962bb255`.

### Layer contract resolved

AircraftClass::In_Which_Layer returns LAYER_TOP for fixed-wing aircraft whenever Height>0; otherwise it delegates through FootClass to ObjectClass::In_Which_Layer. ObjectClass returns LAYER_GROUND when Height < FLIGHT_LEVEL - FLIGHT_LEVEL/3 and LAYER_TOP otherwise. Thus this aircraft path has only ground/top outcomes: the Run 16 ground/non-ground Boolean is sufficient for this specific transition, but is not a general LayerType replacement.

### Mark callback chain

- FootClass::Mark (FOOT.CPP:253) asserts active and calls TechnoClass::Mark; false from the base suppresses map work.
- Non-PARTIAL builds rewrite non-ground MARK_UP/MARK_DOWN to MARK_CHANGE.
- MARK_UP calls Map.Pick_Up; MARK_DOWN calls Map.Place_Down; MARK_CHANGE_REDRAW refreshes Overlap_List(true) and Occupy_List; default refreshes Overlap_List() and Occupy_List().
- TechnoClass::Mark (TECHNO.CPP:851) delegates to RadioClass::Mark and, on success, sends RADIO_REDRAW when tethered.
- This is why the ground UP/Physics/DOWN and airborne CHANGE_REDRAW/Physics/conditional CHANGE_REDRAW sequences must remain distinct. PARTIAL also changes the non-ground mark normalization and enables the aircraft's shape-dimension overlap spill branch.

### FlyClass physics

FlyClass::Physics(COORDINATE&, DirType), FLY.CPP:59, returns ImpactType. MPH_IMMOBILE bypasses movement. Otherwise it adds SpeedAdd + SpeedAccum, divides by PIXEL_LEPTON_W, stores the remainder, and moves only when the quotient is nonzero. Coord_Move computes the candidate; unchanged coordinate returns IMPACT_NONE. A candidate outside HIGH_COORD_MASK restores the old coordinate and returns IMPACT_EDGE; valid movement returns IMPACT_NORMAL. The accumulator remainder is retained even when the edge coordinate is rolled back.

FlyClass::Fly_Speed(int speed, MPHType maximum), line 125, sets SpeedAdd = maximum * fixed(speed, 256). Normal construction initializes SpeedAccum=0 and SpeedAdd=MPH_IMMOBILE; NoInit construction leaves these fields for the containing load/fixup path.

### Rust mapping and gaps

aircraft_movement_ai preserves when to call Physics and the ground/air mark order; it does not implement the persistent SpeedAccum integrator, Coord_Move, edge rollback or ImpactType. effective_flight_speed models AircraftClass class/house speed adjustment, not FlyClass::Fly_Speed. No live FootClass/TechnoClass Map/Radio/Mark callbacks are integrated. FootClass::AI calls TechnoClass::AI; its extra destination-clearing block is under OBSOLETE. The inspected Per_Cell_Process body was only partial.

No Rust/C++ source changed and no tests/builds ran. AIRCRAFT.CPP remains Partially reviewed, not Rust-mapped/Tested/Complete.
