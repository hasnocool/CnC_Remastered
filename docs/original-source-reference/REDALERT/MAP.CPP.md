# REDALERT/MAP.CPP

**Review status:** Reviewed for map-class responsibility and the source function index.  
**Upstream:** [REDALERT/MAP.CPP](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/MAP.CPP)  
**Related declaration:** [MAP.H](MAP.H.md)

## Purpose

Implements Red Alert's world-map manager. It owns the map's cell grid and maintains object placement, overlap, visibility, map zones, bridge state, and binary map persistence.

This file is related to Tiberian Dawn's `MAP.CPP`, but it is not interchangeable with it. Red Alert adds behaviors and has its own map dimensions and serialization rules.

## Main class

### `MapClass`

The manager for the Red Alert game board. It provides cell/region queries, map initialization, object placement/removal, visibility, zone operations, and bridge-related operations.

## Functions in the original source index

| Function | Plain-English responsibility |
|---|---|
| `Base_Region` | Finds the base owner/zone associated with a cell. |
| `Cell_Region` | Maps a cell number to its region. |
| `Cell_Threat` | Reads a house's threat value at a cell. |
| `Close_Object` | Finds an object near a requested screen coordinate for clicking. |
| `Destroy_Bridge_At` | Finds and destroys the bridge at a specified location. |
| `Detach` | Removes an object's references from map bookkeeping. |
| `In_Radar` | Checks whether a cell lies inside radar coverage. |
| `Init` | Clears/initializes map cell state. |
| `Intact_Bridge_Count` | Counts bridges that remain intact. |
| `Logic` | Runs map-specific periodic logic. |
| `Nearby_Location` | Finds a generally clear cell near a requested cell. |
| `One_Time` | Performs one-time map initialization. |
| `Overlap_Down` / `Overlap_Up` | Adds/removes an object's footprint from map occupancy tracking. |
| `Overpass` | Performs final cleanup after map construction. |
| `Pick_Up` / `Place_Down` | Removes or places an object while updating occupancy. |
| `Place_Random_Crate` / `Remove_Crate` | Places or removes a crate on a map cell. |
| `Read_Binary` / `Write_Binary` | Reads/writes the Red Alert map's binary representation. |
| `Set_Map_Dimensions` | Sets the map's playable dimensions and boundaries. |
| `Sight_From` | Marks cells visible around a source cell. |
| `Validate` | Checks map cells for consistency. |
| `Zone_Reset` | Reinitializes zone labels to match the map. |
| `Zone_Span` | Flood-fills a connected map region and labels its zone. |
| `Pick_Random_Location` | Chooses a random valid map location. |

## Differences from Tiberian Dawn

Red Alert includes explicit bridge operations and zone connectivity logic in this class. Its map grid is also larger in the pinned source configuration (see `REDALERT/DEFINES.H` and the repository's `PORTING_STATUS.md`). Do not parse RA map bytes using the TD decoder.

## Rust port mapping

A complete Red Alert runtime map implementation is not present. The existing map editor model is only an initial editor-side data model, not the original `MapClass`.

## Selected placement and overlap bodies — Run 19

Pinned source blob: `193f6db41a45b136969f6bebfe0bcb90ad4a335f` (2,294 lines). Related header blob: `2ca2661ae3351228392ac4114ea368e2a5fd9004` (183 lines).

### MapClass state relevant to placement

The public map window is represented by `MapCellX`, `MapCellY`, `MapCellWidth`, and `MapCellHeight`; the protected backing cell vector is `Array`, with `XSize`, `YSize`, and `Size`. Cell accessors index the array by either packed coordinate via `Coord_Cell` or a `CELL` value. The complete class declaration remains only partially reviewed.

### `Place_Down(CELL cell, ObjectClass *object)` — line 698

- Null object returns immediately.
- Work proceeds only when the object's type reports `IsFootprint` and `In_Which_Layer()==LAYER_GROUND`.
- Copies `Occupy_List()` into a local 32-element short array; walks until `REFRESH_EOL`.
- Each `cell + offset` is accepted only when its unsigned value is less than `MAP_CELL_TOTAL`. For accepted cells it calls `Occupy_Down`, `Recalc_Attributes`, then `Redraw_Objects`.
- Copies and walks `Overlap_List()` with the same bound check; calls `Overlap_Down` then redraw.
- Occupancy is therefore established before visual-overlap entries.

### `Pick_Up(CELL cell, ObjectClass *object)` — line 746

Uses the same null/footprint/ground gates and list traversal. Occupy offsets call `Occupy_Up`, recalculate attributes and redraw; overlap offsets call `Overlap_Up` and redraw. The fixed 32-entry copy buffer and sentinel/list-copy contract are dependencies; maximum-list behavior is not established by this method alone.

### `Overlap_Down` / `Overlap_Up` — lines 797 / 837

These only modify overlap lists and redraw affected cells. They do not change occupant chains or recalculate ground attributes. This distinction is used for visual footprint changes that must not alter logical occupancy.

### Boundary and integration notes

- `FootClass::Mark` invokes `Map.Pick_Up` and `Map.Place_Down` for ordinary marks; `MARK_CHANGE_REDRAW` and default change paths call `Map.Refresh_Cells`.
- The inspected `MAP.CPP`, `MAP.H`, `GSCREEN.CPP`, and `GSCREEN.H` do not establish the implementation/declaration of `Refresh_Cells`; its defining include or translation unit remains an explicit unresolved dependency.
- Rust `rts_core::map::MapDimensions` currently provides dimensions, containment, indexing and region calculations. It does not model object occupancy chains, overlap slots, radar updates, visibility reveals, attribute recalculation or redraw callbacks.
- Status remains **Partially reviewed**: selected bodies and related declarations were inspected; the remainder of MAP.CPP/MAP.H, callers, persistence and runtime parity remain open.
