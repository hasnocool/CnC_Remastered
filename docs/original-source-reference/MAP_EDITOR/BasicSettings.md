# BasicSettings control — complete source-family audit (6U-B-A)

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Files and exact source identities

- [BasicSettings.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BasicSettings.cs) — blob `a6426ff95b55dae5c58b1e41da857d4e8d1f413b`, 81 lines.
- [BasicSettings.Designer.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BasicSettings.Designer.cs) — blob `91b4f7dea0aeaa1f33be834fa977c55a5d201d7f`, 519 lines.
- [BasicSettings.resx](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BasicSettings.resx) — blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`.

## Purpose and runtime contract

`MobiusEditor.Controls.BasicSettings` is a WinForms `UserControl` that binds the editor's basic scenario section to controls. Its public constructor is `BasicSettings(IGamePlugin plugin, dynamic basicSection)`; it calls `InitializeComponent`, derives selector data from the plugin map, attaches WinForms data bindings, then applies game-specific visibility/bindings.

### Selector sources

- Player and Base selectors receive arrays of house type names from `plugin.Map.Houses.Select(h => h.Type.Name)`.
- Intro, Brief, Action, Win, Win2, Win3, Win4 and Lose selectors each receive `plugin.Map.MovieTypes.ToArray()`.
- All selectors are populated before bindings are attached.

### Bound properties

| Control | Binding member |
|---|---|
| Carry-over numeric control | `CarryOverMoney` |
| Name text box | `Name` |
| Percent numeric control | `Percent` |
| Player selector | `Player` |
| Author text box | `Author` |
| Single-player checkbox | `SoloMission` |
| Intro / Brief / Action | `Intro` / `Brief` / `Action` |
| Win / Lose | `Win` / `Lose` |

The binding source is the supplied dynamic `basicSection`; the control does not clone or own that section.

### Variant branches

- **Tiberian Dawn:** binds the build-level numeric control to `BuildLevel`; hides Base and Win2/Win3/Win4 labels and selectors.
- **Red Alert:** hides build-level label/control; binds Base to `BasePlayer` and Win2/Win3/Win4 to their matching properties.
- There is no default switch branch. An unrecognized enum value receives neither variant-specific setup.

### Single-player enablement

The constructor initializes the enabled state of Intro, Brief, Action, Lose and all four Win selectors from the checkbox's current `Checked` value. `isSinglePlayerCheckBox_CheckedChanged` repeats that assignment after a user change. It does not clear disabled selector values; disabling the controls is a UI affordance, not a data-normalization operation.

## Designer control tree and disposal

The designer builds one auto-sized two-column `TableLayoutPanel` with 17 rows, filling a 300×403 control. It contains labels, text boxes, numeric controls, eight movie selectors plus player/base selectors, and the single-player checkbox. Combo boxes use `DropDownList`; the single-player checkbox is the only designer-wired event and invokes the code-behind handler. The component container is disposed when requested, followed by `base.Dispose(disposing)`.

The designer field is spelled `buidLevelNud` (missing the second “l” in “build”); code-behind uses that exact identifier. Preserve source compatibility only at the legacy boundary; use a correctly named Rust field internally.

## ResX XML audit

The actual XML (after removing XML comments before counting elements) contains exactly four `resheader` records: `resmimetype`, `version`, `reader`, `writer`. It contains **zero** `data`, `metadata`, or `assembly` elements. The illustrative Name1/Color1/Bitmap1/Icon1 elements occur only inside the schema's explanatory XML comment and are not resources. No payload or runtime resource lookup exists for this control.

## Dependencies, callers and Rust mapping

Depends on `IGamePlugin`, its `Map.Houses` and `MovieTypes`, the TD/RA `BasicSection` models, WinForms data binding and the designer. Rust currently has no equivalent scenario-settings view model or desktop control. The port should expose a typed basic-section editor model with game-variant capabilities and explicit enablement rules; disabled fields must retain their values. Keep UI state separate from scenario serialization.

## Evidence and gaps

Complete code-behind, designer and XML bodies were inspected at the pinned commit. No runtime, binding, designer-generation or Rust tests were executed. Property conversion behavior ultimately depends on the concrete BasicSection implementations and WinForms binding semantics; those are separate model/serializer audits.
