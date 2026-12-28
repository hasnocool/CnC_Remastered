# REDALERT/CELL.CPP

**Review status:** Partially reviewed — function index inspected.
**Upstream:** [CELL.CPP](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/CELL.CPP)

## Purpose
Implements Red Alert's individual map cell. It handles terrain appearance and attributes, object lookup, occupancy/overlap, radar color, Tiberium growth, and local gameplay behavior. It is a central part of the map simulation and terrain renderer.

## Main class
`CellClass` represents one cell in the Red Alert world. It connects the static ground/template data with dynamic objects and cell-level state.

## Function inventory (source-index responsibilities)
- **Geometry/lookups:** `Adjacent_Cell`, `Cell_Coord`, `Cell_Find_Object`, `Cell_Building`, `Cell_Infantry`, `Cell_Unit`, `Cell_Vessel`, `Cell_Techno`, `Cell_Terrain`, `Cell_Object`.
- **Appearance:** `Cell_Color`, `Clear_Icon`, `Concrete_Calc`, `Draw_It`, `Flag_Place`, `Flag_Remove`.
- **Occupancy and availability:** `Closest_Free_Spot`, `Occupy_Down/Up`, `Occupy_Unit`, `Overlap_Down/Up`, `Overlap_Unit`, `Reserve_Cell`, `Is_Generally_Clear`.
- **Tiberium simulation:** `Can_Tiberium_Germinate`, `Can_Tiberium_Grow`, `Can_Tiberium_Spread`, `Grow_Tiberium`, plus cell-level Tiberium adjustment and reduction routines.
- **Other behavior:** `Adjust_Threat`, `Goodie_Check`, `Incoming`, `Get_Trigger`, `Read`, `Recalc_Attributes`, `Redraw_Objects`, `Reduce_Wall`, `Shimmer`, `Validate`, `Wall_Update`.

## Key RA-specific distinction
Red Alert adds explicit Tiberium growth/germination/spread behavior and vessel lookup support compared with the TD cell function index. Do not assume identical cell fields, flags, or update order.

## Dependencies
`MAP.CPP` owns the grid; `CDATA.CPP` and icon-set loading provide template definitions; terrain/overlay objects contribute cell appearance; objects and units update occupancy; triggers and display consume cell state.

## Rust mapping
Related modules: `crates/rts-core/src/map.rs`, `coordinate.rs`, `region_size.rs`, `crates/red-alert/src/overlay.rs`. Status: partial foundations only; Tiberium growth and complete cell occupancy/render behavior are not established.

## Remaining audit
Inspect `CELL.H` for every member and flag; trace exact Tiberium tick conditions, adjacency order, save/load layout, and renderer calls.

## Occupancy and overlap bodies — Run 19

Pinned source blob: `6a26debad7f6206bb8067c86b49e65b217934bc7` (3,331 lines). Related header blob: `7754c044ed6d6a2f664faa003fc9aa131bbb6b7e` (340 lines).

### Storage contract

`CellClass` stores a private `ObjectClass * OccupierPtr` and a public overlap pointer array. Its capacity is 10 under `SORTDRAW`, otherwise 6. The header declares `Occupy_Down`, `Occupy_Up`, `Overlap_Down`, and `Overlap_Up`; the class also exposes Save/Load and pointer-code methods that are not audited here.

### `Occupy_Down(ObjectClass *object)` — line 594

- Asserts a valid cell index and active non-null object, then retains a defensive null return.
- Buildings append to the end of the single linked occupant chain when one already exists. The loop asserts that the chain does not already contain the building and that intermediate occupants are not buildings.
- Other objects are inserted at the head: their `Next` becomes the old occupant and `OccupierPtr` becomes the new object.
- Updates the radar pixel.
- Reveals the object to the local player in ordinary/non-GlyphX sessions according to mapped/session conditions. In GlyphX multiplayer, iterates session players and reveals to each house whose cell visibility bit is set.
- Sets the special Building, Vehicle (vessel/aircraft/unit), or Monolith (terrain) occupancy flag according to RTTI.

### `Occupy_Up(ObjectClass *object)` — line 688

Unlinks the object from the occupant chain, either at the head or by finding its predecessor. It clears the removed object's `Next`, updates radar, and clears the matching special occupancy flag. The local `found` value is not used after the loop and its assertion is commented out; the special flag is cleared even when the object was not found. That is source behavior, and a potential stale-removal hazard if callers violate the expected membership invariant.

### `Overlap_Down(ObjectClass *object)` — line 757

- Returns if the object is already present.
- Scans the fixed overlap array and remembers an empty slot.
- If full and the incoming object is a building, scans for the first occupant that is neither a building nor terrain and replaces it.
- Inserts into the remembered empty slot when one exists.
- Reveals the object when the cell is mapped.

**Edge case:** the comment says buildings must always succeed, but if the array is full and every existing entry is a building or terrain, no replacement slot is selected and the incoming building is not inserted. This is a source-confirmed branch outcome; whether game data can reach it is unverified.

### `Overlap_Up(ObjectClass *object)` — line 817

Clears the first matching overlap slot and stops. It does not compact the array or clear any other matching duplicates.

### Rust mapping

The current `rts-core::map::MapDimensions` is a geometry/indexing primitive, not a CellClass implementation. No Rust occupant linked list, overlap array, reveal/radar callbacks or cell-attribute recalculation equivalent is established. No tests were executed. Status remains **Partially reviewed**.
