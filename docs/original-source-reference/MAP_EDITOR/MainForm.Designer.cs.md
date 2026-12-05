# MainForm.Designer.cs — generated host form structure

> **Status: Header reviewed.** The complete 661-line generated file was inspected. Its control declarations, construction order, properties, containment tree, event subscriptions, resource lookups and disposal path are documented here. This generated partial is intentionally not promoted to Body reviewed: behavior of event handlers belongs to `MainForm.cs`.

- Upstream: [MainForm.Designer.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/MainForm.Designer.cs)
- Pinned upstream commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
- Source blob: `b82bbdef4aac97ba84efcfd3fa7f37768f279072`
- Namespace/type: `MobiusEditor.MainForm`, partial WinForms Form.
- Related code-behind: [MainForm.cs](MainForm.cs.md); resource payloads: [MainForm.resx](MainForm.resx.md).

## Generated lifecycle

The partial declares a nullable `IContainer components`. `InitializeComponent()` constructs it, creates a `ComponentResourceManager(typeof(MainForm))`, instantiates all controls, suspends layout on the menu/status/tool strips and form, configures child collections and properties, performs resource lookups, subscribes events, resumes layouts and performs final layout.

The override `Dispose(bool disposing)` checks both `disposing` and `components != null`; in that branch it disposes `activeTool` if present and disposes the component container, then always calls `base.Dispose(disposing)`. The component container owns the nonvisual `ToolTip`; visual controls are disposed through the Form control hierarchy. This explicit active-tool disposal is an ownership edge: a Rust host should make tool ownership singular and idempotent rather than rely on GUI framework disposal ordering.

## Control tree

The Form's direct child controls are added in this order:

1. `mapPanel` — fills the central workspace.
2. `mainToolStrip` — editing-tool buttons.
3. `mainStatusStrip` — tool, cell and copyright status.
4. `mainMenuStrip` — application commands.

The menu strip contains five top-level menus:

- **File:** New, Open, Save, Save As, Export, Publish, Recent Files and Exit, separated by generated separators.
- **Edit:** Undo and Redo.
- **Settings:** Map Settings, Team Types and Triggers.
- **View:** Layers submenu with Boundaries, Overlay, Terrain, Waypoints, Object Triggers and Cell Triggers.
- **Developer:** map preview, directory preview, Go to INI and Debug/Show Overlap Cells.

The toolbar contains eleven `ToolStripButton` controls: Map, Smudge, Overlay, Terrain, Infantry, Units, Structures, Resources, Walls, Waypoints and Cell Triggers. Each routes Click to `mainToolStripButton_Click`; the strip MouseMove routes to `mainToolStrip_MouseMove`.

The status strip contains `toolStatusLabel`, `cellStatusLabel` and `copyrightStatusLabel`. The form also owns a `ToolTip` component and the custom `Controls.MapPanel`.

## Important configured properties

- Main form client size: 1369×676; startup WindowState: Maximized; KeyPreview=true; title `CnC TDRA Map Editor`.
- Main menu image scaling: 24×24; top menu order is File/Edit/Settings/View/Developer.
- All six layer menu items start checked and use CheckOnClick. Each CheckedChanged event routes to the shared `viewLayersMenuItem_CheckedChanged`.
- MapPanel: MapImage=null; MinZoom=1; MaxZoom=8; Zoom=1; ZoomStep=1; Quality=2 in designer initialization; MouseMove routes to `mapPanel_MouseMove`.
- Tool strip buttons have text labels and resource-backed Image values. The copyright label is spring-sized and right-aligned.
- File/undo/redo/settings/developer command items route to their matching MainForm handlers. FormClosing routes to `MainForm_FormClosing`.

## Event wiring inventory

The generated file wires:
- File: New, Open, Save, Save As, Export, Publish, Exit.
- Edit: Undo, Redo.
- Settings: Map Settings, Team Types, Triggers.
- View: six CheckedChanged handlers sharing one callback.
- Developer: preview, directory preview, Go to INI, overlap-debug CheckedChanged.
- Toolbar: strip MouseMove and eleven button Click events.
- Map panel: MouseMove.
- Form: FormClosing.

The Recent Files item has no generated Click handler here; MainForm code-behind subscribes to its ItemClicked event separately. Keyboard handling is implemented in code-behind through Form key processing, not designer KeyDown events.

## Resource binding

A single `ComponentResourceManager(typeof(MainForm))` is used. It loads the Form Icon from `$this.Icon` and each toolbar button's `.Image` entry. The exact key set and payload inventory are recorded in [MainForm.resx.md](MainForm.resx.md). No other designer resource lookups occur in this file.

## Rust port requirements

Do not port this generated WinForms layout line-for-line. Preserve the semantic containment and event contracts in a desktop UI adapter:
- menus and command dispatch must call the same application use cases as keyboard shortcuts;
- eleven tool selections map to typed tool IDs, not menu indices;
- six layer visibility toggles share a model-driven visibility state;
- map pointer movement feeds cell/status inspection;
- form close must await a save outcome and deterministic tool/plugin disposal;
- toolbar icons and form icon are assets, not serialized UI state.

The Rust UI must not inherit the original save-prompt and plugin-lifecycle failure paths merely for visual compatibility; those are documented in the [MainForm coordinator guide](MainForm.cs.md) as defects requiring safer behavior.

## Verification boundary

This is a source inspection of generated declarations and initialization. No WinForms runtime was launched, no resource was rendered in a designer, no UI automation was run, and no Rust GUI parity test was executed. The inventory status is Header reviewed, not Body reviewed, Rust-mapped, Tested or Complete.
