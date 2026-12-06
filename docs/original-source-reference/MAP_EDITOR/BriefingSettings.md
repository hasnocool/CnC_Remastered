# BriefingSettings control — complete source-family audit (6U-B-A)

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Files and exact source identities

- [BriefingSettings.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BriefingSettings.cs) — blob `86b92df26e32ac1b526a35122ee7acdb4920ff09`, 30 lines.
- [BriefingSettings.Designer.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BriefingSettings.Designer.cs) — blob `742395044a1b359fe4f48ec7b9ea581e7f92ec12`, 76 lines.
- [BriefingSettings.resx](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Controls/BriefingSettings.resx) — blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`.

## Purpose and implementation

`MobiusEditor.Controls.BriefingSettings` is a minimal WinForms `UserControl` exposing the scenario briefing text. Its public constructor is `BriefingSettings(IGamePlugin plugin, dynamic briefingSection)`. It calls `InitializeComponent()`, then adds one data binding: `briefingTxt.Text` ↔ `briefingSection.Briefing`.

The `plugin` parameter is not read in this implementation. It remains part of the surrounding settings-control constructor convention, not a dependency of the current behavior. The dynamic section object is the binding source; the control does not own or copy it. No explicit event handler, validation, conversion, normalization, or exception handling is implemented in this file.

## Designer control tree

The designer creates a single text box named `briefingTxt` as the child of the user control. The designer's component container is nullable and disposed conditionally before calling the base disposal method. No additional controls or event handlers are declared. The text box is the sole editable surface. The designer explicitly sets `Multiline = true`, `Dock = Fill`, and a 600×400 size. It does not explicitly assign ScrollBars, MaxLength or AcceptsReturn; framework defaults therefore remain in effect. Preserve the explicit multiline behavior in the UI adapter, not as a scenario-model transformation.

## ResX XML audit

After removing the explanatory XML comment, the resource document contains four headers (`resmimetype`, `version`, `reader`, `writer`) and zero actual `data`, `metadata`, or `assembly` elements. The apparent Name1/Color1/Bitmap1/Icon1 examples in the file are comment text, not resources. There are no embedded payloads and no generated resource lookup to map.

This file is byte-identical to the BasicSettings and PlayerSettings ResX files (same pinned blob SHA `1af7de150c99c12dd67a509fe57c10d63e4eeb04`). Their shared explanatory schema does not imply shared runtime resource objects.

## Dependencies, callers and Rust mapping

Depends on WinForms data binding and the TD/RA BriefingSection implementations' `Briefing` property. No Rust briefing editor control or typed binding adapter is currently mapped. The Rust model should expose the briefing text as scenario data and let a desktop UI edit it through an explicit command/binding layer. Preserve text exactly unless the format layer defines normalization.

## Evidence and gaps

The complete 30-line code-behind, 76-line designer and ResX XML were inspected at the pinned upstream commit. No UI runtime or Rust tests were executed. Round-trip behavior, newline encoding and maximum supported briefing length require inspection of the concrete BriefingSection models, INI parser/writer and representative scenario fixtures.
