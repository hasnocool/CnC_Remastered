# MainForm.resx — embedded form resources

> **Status: Resource reviewed.** The XML document was inspected with its schema/comments distinguished from actual root children. Resource keys were traced to the generated MainForm designer. Binary payloads were counted and their declared types/mimetypes recorded; the large icon payload was not decoded or visually compared.

- Upstream: [MainForm.resx](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/MainForm.resx)
- Pinned commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
- Source blob: `91a5d50614cc766c0d5f5214ae838d3dc75a3892`
- Consumer: [MainForm.Designer.cs](MainForm.Designer.cs.md), using `ComponentResourceManager(typeof(MainForm))`.

## XML structure

The root contains the standard ResX schema and four actual `resheader` elements:
- `resmimetype=text/microsoft-resx`
- `version=2.0`
- `reader=System.Resources.ResXResourceReader` from System.Windows.Forms v4
- `writer=System.Resources.ResXResourceWriter` from System.Windows.Forms v4

The introductory XML comment contains illustrative `data` examples named Name1/Color1/Bitmap1/Icon1. Those are comment text, not actual resource records; they must not be counted as payloads.

There are four actual `metadata` records, all typed `System.Drawing.Point`, recording designer tray positions:
| Key | Value |
|---|---|
| mainMenuStrip.TrayLocation | 17, 17 |
| mainStatusStrip.TrayLocation | 152, 17 |
| mouseToolTip.TrayLocation | 289, 17 |
| mainToolStrip.TrayLocation | 418, 17 |

The file has one assembly alias, `System.Drawing`, bound to the .NET Framework System.Drawing assembly.

## Actual data payloads

There are 12 actual `data` elements:

| Resource keys | Count | Declared representation | Designer consumer |
|---|---:|---|---|
| mapToolStripButton.Image; smudgeToolStripButton.Image; overlayToolStripButton.Image; terrainToolStripButton.Image; infantryToolStripButton.Image; unitToolStripButton.Image; buildingToolStripButton.Image; resourcesToolStripButton.Image; wallsToolStripButton.Image; waypointsToolStripButton.Image; cellTriggersToolStripButton.Image | 11 | `System.Drawing.Bitmap`, `application/x-microsoft.net.object.bytearray.base64` | Corresponding ToolStripButton.Image |
| $this.Icon | 1 | `System.Drawing.Icon`, `application/x-microsoft.net.object.bytearray.base64` | MainForm.Icon |

Each toolbar image value is 832 base64 characters after whitespace removal. The form icon value is 524,308 base64 characters after whitespace removal. The resource XML embeds the bytes; there are no external file paths for these entries. The designer requests every key with `resources.GetObject` and casts to the declared drawing type.

The 11 toolbar keys correspond one-to-one with the eleven toolbar buttons. No embedded resource entry exists for the status labels or menu text; those strings are assigned directly in InitializeComponent.

## Rust asset/UI implications

- Extract the 11 toolbar images and form icon as application UI assets during a controlled conversion; do not treat their base64 text as a runtime image format.
- Keep image ownership/lifetime explicit in the Rust GUI framework; avoid repeated decode on every redraw.
- Resource-key lookup failures should be surfaced during startup/asset validation rather than silently producing null images.
- Designer tray-location metadata is IDE layout metadata, not runtime state and need not be carried into the Rust UI.
- Menu captions and control layout are generated code properties, not entries in this ResX.

## Verification boundary

The four actual headers, four metadata entries, assembly alias and twelve data entries were identified; designer lookups were cross-referenced. The binary payloads were not decoded, checksummed independently or visually inspected. No GUI runtime was launched and no Rust UI asset test was executed. This path is Resource reviewed, not Rust-mapped, Tested or Complete.
