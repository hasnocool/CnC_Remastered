# PlayerSettings control — complete source-family audit (6U-B-A)

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Files and exact source identities

- [PlayerSettings.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/PlayerSettings.cs) — blob `cbd0e54641d6ab51b20fd3a910b9aa9a0a73f37e`, 87 lines.
- [PlayerSettings.Designer.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/PlayerSettings.Designer.cs) — blob `1758f0ab3531bc1ba7fc8f6f2fb41ab814cd4ffc`, 376 lines.
- [PlayerSettings.resx](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/PlayerSettings.resx) — blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`.

## Purpose and state ownership

`MobiusEditor.Controls.PlayerSettings` edits one house/player through a `PropertyTracker<House>`. It retains the tracker in a private readonly field and assigns the same tracker object to a `dynamic house` field used for the Allies property. The public constructor is `PlayerSettings(IGamePlugin plugin, PropertyTracker<House> houseSettingsTracker)`.

The control populates the edge selector with North, South, West and East, then binds Credits, MaxBuilding, MaxUnit and Edge to the tracker. It does not create a replacement House; property changes flow through the supplied tracker/proxy.

### TD/RA property differences

- **Tiberian Dawn:** hides the Max Infantry, Max Vessels, Tech Level, IQ and Player Control label/control pairs. The common Credits, MaxBuilding, MaxUnit and Edge controls remain.
- **Red Alert:** binds MaxInfantry, MaxVessel, TechLevel, IQ and PlayerControl. The switch has no default branch.

### Allies selection and bitmask

The list is populated from `plugin.Map.Houses` in map order using each house type's name. It uses `SelectionMode.MultiSimple`. Before attaching the selection-change handler, the constructor iterates the current `house.Allies` mask and calls `SetSelected(id, true)`. Subscribing after initialization avoids the initial selection replay rewriting the model.

On user selection change, the handler iterates `SelectedIndices`, ORs `1 << selectedIndex` into an integer, wraps it in `AlliesMask` and assigns it to `house.Allies`. The bit positions are therefore list indices, not house type IDs or names. This requires the house-list ordering to match the original AlliesMask convention.

The source allocates `selectedIndices = new List<int>()` but never reads or writes it; it is dead local state. There is no explicit bounds check when applying existing ally IDs to the ListBox. Invalid IDs may therefore surface as a WinForms argument error. The handler also assumes selected indices fit the integer bitmask width; no range guard is present.

## Designer control tree and numeric ranges

The designer builds a two-column, ten-row TableLayoutPanel. It contains Edge, Credits, Max Buildings, Max Units, Max Infantry, Max Vessels, Tech Level, IQ, Player Control and Allies controls. NumericUpDown controls use a maximum of 2,147,483,647; the allies ListBox uses MultiSimple selection. The designer has no event hookup for the allies handler because code-behind subscribes at runtime after initial selections. Component disposal is conditional and followed by base disposal.

## ResX XML audit

After stripping XML comments, the file contains four ResX headers and zero data, metadata or assembly elements. The illustrative Name1/Color1/Bitmap1/Icon1 XML appears only in the explanatory comment. There are no payloads or designer resource lookups. This ResX is byte-identical to BasicSettings and BriefingSettings (blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`).

## Dependencies, callers and Rust mapping

Depends on `IGamePlugin.Map.Houses`, `House`, `PropertyTracker<House>`, `AlliesMask`, WinForms ListBox/ComboBox/NumericUpDown and the TD/RA game variant. Rust has no matching property-tracked player settings panel. Port the semantic contract as a typed player-edit transaction: variant-gated fields, house-order-derived ally bit positions, validated bitmask width and explicit commit/dirty notification. Avoid making the UI list order an undocumented source of truth; bind it to the canonical house ordering.

## Evidence and gaps

Complete code-behind, generated designer and resource XML were inspected at the pinned commit. No runtime tests or Rust tests were executed. The AlliesMask implementation, PropertyTracker notifications/commit semantics, House property bounds and actual serialized key mapping remain separate dependencies to audit. The source's unused `selectedIndices` allocation is recorded as dead code, not assigned behavior.
