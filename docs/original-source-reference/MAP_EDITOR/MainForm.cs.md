# MainForm.cs — complete editor coordinator audit

> **Source status: Body reviewed. Rust mapping: no equivalent WinForms host/lifecycle implementation.** The complete 1,416-line, 50,213-character pinned source body was inspected. This is the code-behind only; generated MainForm.Designer.cs and resource payloads remain separate audits.

- Upstream: [CnCTDRAMapEditor/MainForm.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/MainForm.cs)
- Pinned commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
- Upstream blob: `9ad747826f6641ef3075462ba259e7788d59559d`
- Namespace: `MobiusEditor`; partial WinForms Form.
- Dependencies: map model, plugin interface and TD/RA plugins, tools/dialogs, renderer/map panel, undo-redo, MRU, SteamworksUGC/Steamworks, filesystem/process APIs and WinForms.

## State and initialization

Nested `ToolType` is a flags enum: Map, Smudge, Overlay, Terrain, Infantry, Unit, Building, Resources, Wall, Waypoint and CellTrigger occupy bits 0–10; None=0. Static `toolTypes` is built from Enum.GetValues excluding None. `availableToolTypes` and `activeToolType` track availability/selection. Setting ActiveToolType falls back to the first available enum value if the requested bit is unavailable, then calls RefreshActiveTool only on change.

Other state: active layer flags; active ITool and modeless tool Form; current IGamePlugin and filename; readonly MRU; UndoRedoList<UndoRedoEventArgs>; 500 ms WinForms Timer. Constructor initializes controls, creates a ten-entry MRU under the Petroglyph editor registry key, subscribes recent-file and toolbar mouse handlers, conditionally hides developer/export UI when DEVELOPER is absent, wires undo/redo events, and starts the timer configuration. OnLoad refreshes tools/layers, sets publish visibility from Steamworks initialization and starts the timer. OnClosed stops and disposes the timer.

## Input, undo and menus

- ProcessCmdKey maps Q/W/E/R/T/Y/A/S/D/F/G to the eleven editing tools and Ctrl+Z/Ctrl+Y to undo/redo; unhandled keys delegate to Form.
- UndoRedo_Updated refreshes menu enabled state from CanUndo/CanRedo. Undo/Redo construct event args from the current map panel and plugin map.
- New prompts to save; after confirmation it unsubscribes trigger collection events and disposes the old plugin, resets tileset/texture managers and the variant team-color manager, constructs the selected game plugin and calls New(theatre). When Steam is initialized it sets map author from SteamFriends. It subscribes trigger events, assigns MapImage, clears filename/history, clears/rebuilds tools.
- Open prompts to save, configures filters, then LoadFile; success adds MRU, failure removes it and displays an error.
- Save dispatches to Save As when filename is empty; otherwise SaveFile. Save As offers TD INI/BIN or RA MPR plus all-files. Export calls plugin.Save(..., MEG) but does not inspect the returned bool.
- Map settings uses PropertyTracker for Basic, Briefing and each House; commits on OK and marks dirty. TeamTypes replaces the collection with clones. Trigger editing computes removed/new/same-name sets; same-name triggers are replaced with clones, and the map collection events can refresh tool availability.
- MainForm_FormClosing cancels only when PromptSaveMap returns false.

## File detection, load and save

LoadFile maps extensions: INI/MPR→FileType.INI, BIN→BIN, and PGM→PGM only under DEVELOPER. INI is parsed first; a sibling .bin selects TD, otherwise RA. BIN is TD. Developer PGM scans archive members and selects RA if any .mpr exists, otherwise TD. Unsupported extensions return false.

Before loading the new plugin, the current plugin's trigger event is detached and it is disposed; global tileset/texture and team-color managers are reset. The selected plugin is constructed, then Load is called. Returned diagnostics are displayed in ErrorMessageBox. In non-DEVELOPER builds any thrown exception is swallowed into false; in DEVELOPER it is rethrown. On success the trigger handler is attached, MapImage assigned, Dirty cleared, filename/title updated, undo history cleared and tools rebuilt.

SaveFile maps INI/MPR/BIN extensions, fills an empty Steam title from Basic.Name, calls plugin.Save and returns false on failure. If the resulting file exceeds MaxMapSize it displays a warning but continues: it still clears Dirty, updates filename/title and returns true. This is a warning, not a hard validation rejection.

## Tool availability and construction

RefreshAvailableTools derives flags from nonempty catalogs and theatre/placeability predicates. Waypoint is enabled whenever a plugin exists. Map requires template types; Smudge any smudge types; Overlay a placeable theatre-compatible overlay; Terrain a theatre-compatible terrain; Infantry/Unit/Building nonempty respective catalogs; Resources any resource overlay; Wall any wall overlay; CellTrigger any trigger. Buttons are enabled from those flags, then ActiveToolType is revalidated.

ClearActiveTool disposes ITool, detaches ResizeEnd, closes the modeless tool form and clears status text. RefreshActiveTool resets active layers when no prior tool, clears the old tool, then creates a matching dialog/tool pair. Selector sources are filtered: Bib smudges excluded; overlays require placeability and theatre; terrain requires theatre; units exclude fixed-wing aircraft; buildings require theatre and sort fake status then name; wall uses wall overlays; waypoint and trigger combos bind names. It shows the modeless form, clamps it to the screen working area, sets variant-specific map zoom (TD max8/step1; RA max16/step2), synchronizes toolbar checks, focuses MainForm, updates visible layers and invalidates map panel.

Layer visibility starts from MapLayerFlag.All and removes Boundaries, OverlayAll, Terrain, Waypoints, CellTriggers and TechnoTriggers according to menu checks. ActiveLayers setter forwards the flags to the current tool.

## Model/UI event flows

- Trigger collection changes call RefreshAvailableTools.
- Toolbar click maps sender identity to ActiveToolType.
- Tool form ResizeEnd reclamps its desktop bounds.
- MapPanel mouse move converts client coordinates to map pixels, floors by tile dimensions, resolves a cell and displays cell ID plus present Template/Smudge/Overlay/Terrain/Infantry/Unit/Building details. Infantry uses pixel-within-tile coordinates and ClosestStoppingTypes to choose a stopping slot.
- Main toolbar mouse movement focuses the toolbar.
- Tool tabs Selected currently only returns when plugin is null; it performs no other work.

## Developer-only behavior

DEVELOPER gates PGM open and developer menu operations. Single-map preview writes a TGA beside the current file. Go-To-INI prefers sibling MPR, then INI; it tries shell launch, falls back to Notepad on Win32Exception and suppresses other exceptions. Directory preview enumerates INI/MPR files, parses each INI, infers RA from MapPack presence, creates a plugin with initialization disabled, loads, generates preview and disposes. This loop has no try/finally: a load/render exception can bypass Dispose and abort remaining files. Debug overlap checkbox updates the global developer flag.

## Steam publishing and shutdown

Publish requires a plugin, successful PromptSaveMap, Dirty=false and a file size not exceeding MaxMapSize. It opens SteamDialog in a using scope, then invokes Save regardless of the dialog result. Closing the form calls PromptSaveMap and assigns its negation to FormClosingEventArgs.Cancel.

## Source-derived failure/lifecycle findings

1. **Save prompt can permit data loss:** PromptSaveMap returns true for Yes after invoking Save/Save As, but does not check whether the save succeeded or whether Dirty cleared. If Save As is cancelled or SaveFile fails, the caller can still proceed with New/Open/Close and discard the dirty map.
2. **Failed LoadFile leaves the new plugin alive:** the previous plugin is disposed before constructing/loading the replacement. The non-DEVELOPER catch returns false without disposing the failed new plugin or restoring the previous plugin. Trigger subscription and MapImage assignment occur only after successful Load. This can leave an uncommitted plugin/resource lifecycle after failure.
3. **Oversize save still reports success:** exceeding MaxMapSize only displays a warning; Dirty is cleared and filename/title are committed.
4. **Export ignores Save result:** the MEG export handler calls plugin.Save but does not surface a false return.
5. **Developer directory preview lacks per-file isolation:** plugin disposal is not protected by finally; one exception can leak resources and stop the batch.
6. **Publish saves after dialog close unconditionally:** the handler calls fileSaveMenuItem.PerformClick after SteamDialog closes, without branching on DialogResult. This is observed control flow; whether it is intended to persist publish metadata needs the SteamDialog contract.
7. **New/load teardown order matters:** trigger collection subscription is detached before plugin disposal; the active tool is cleared only after successful plugin initialization/load, so failure paths can leave a tool bound to the disposed old map.

These are source-derived risks, not reproduced runtime failures. The compatibility port should preserve file formats and valid workflows while using explicit transactional load/save results and deterministic disposal.

## Rust mapping

There is no Rust WinForms MainForm equivalent. `map-editor-model` owns a document subset; it does not own plugin lifecycle, dialogs, tool windows, MRU, keyboard routing, UI timers, undo/redo integration, map panel or Steam publishing. Keep these host concerns in the eventual desktop application layer. The Rust model should expose explicit load/save outcomes so UI code cannot mistake a cancelled or failed save for success.

## Verification boundary

Complete MainForm.cs body inspected at the pinned commit. This guide does not cover MainForm.Designer.cs control construction, MainForm.resx payloads, Settings persistence, full SteamDialog behavior or runtime UI testing. No C# build, UI execution, Rust build or Rust tests were run.
