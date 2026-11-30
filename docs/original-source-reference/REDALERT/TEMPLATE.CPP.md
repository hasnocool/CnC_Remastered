# REDALERT/TEMPLATE.CPP — body reviewed

**Status:** Complete 239-line body inspected. **Blob:** `83777ae3f0b773192f540be2d939c5ca739b6d8d` at [pinned source](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/TEMPLATE.CPP).

The file implements placed TemplateClass objects, not the reusable TemplateTypeClass registry in CDATA.CPP. It includes function.h and template.h; FUNCTION.H includes DEFINES.H, where MAP_CELL_W=128.

Functions: Init calls Templates.Free_All. Mark applies/removes the populated icon cells. operator new allocates from Templates and sets IsActive on success. operator delete clears IsActive and frees the slot. Constructor initializes ObjectClass ID and TemplateTypes.Ptr(type), then calls Unlimbo unless pos==-1. Header Load/Save declarations are not defined here; their implementations/callers remain open.

Mark flow:
1. Assert pool ID and active state; use function-static noup guard.
2. Get image data and call ObjectClass::Mark; continue only if both succeed.
3. Get icon-set map; loop Y then X over descriptor Height/Width.
4. Compute cell Coord_Cell(Coord) + y*MAP_CELL_W + x; pinned MAP_CELL_W=128.
5. Skip cells outside Map.In_Radar and icon-map holes (-1). Logical icon index is y*Width+x.
6. MARK_UP clears only matching type+icon cells to TEMPLATE_NONE and icon0.
7. MARK_DOWN writes TEMPLATE_NONE for Clear1, otherwise type+icon; clears smudge/overlay type and data.
8. Redraw and recalculate each real in-radar cell.
9. MARK_DOWN sets noup, delete-this, resets noup; the inline destructor's Limbo cannot undo the just-written map cells.
10. Return false when image data is absent or base Mark declines.

Rust rts-core/src/red_alert_template.rs is a concrete partial host-adapted mapping, but has two direct mismatches:

| Contract | C++ | Rust |
|---|---:|---:|
| Row stride | MAP_CELL_W=128 | MAP_CELL_WIDTH=64 |
| Empty/removed value | TEMPLATE_NONE=65535 | TEMPLATE_CLEAR_TYPE=0 |

Rust tests use row-one cells164–166 from origin100 (stride64); C++ computes228–230. C++ Clear1 placement and MARK_UP removal write TEMPLATE_NONE, not Clear ID0. C# RA MapPack also writes ushort.MaxValue for null. Rust TemplateCellState.template_type is i16 and cannot directly represent65535; no translation is visible in this module. Rust asks for icon map before object_mark, while C++ obtains image data, calls base Mark, then gets the map. Verify whether order is observable. No Rust tests were executed.
