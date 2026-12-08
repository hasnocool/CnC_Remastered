# TeamTypesDialog — staged team editor

Pinned upstream: electronicarts/CnC_Remastered_Collection at f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.

Verified source blobs:
- Dialogs/TeamTypesDialog.cs: 58ee56d3affb3daccf800703adc7226796b5d88a (505 lines, complete body read).
- Dialogs/TeamTypesDialog.Designer.cs: d386a8d5efde9dfdeb1802ca60708a95b76c2923 (713 lines, complete generated body read).
- Dialogs/TeamTypesDialog.resx: 54b3b9328f8e2cdc615dd9f2a8f82d370c5bc92c (135 lines, parsed after comment removal).
- Related TeamType.cs model is already Body reviewed.
- Host transaction: MainForm.cs lines 500–529.

## Ownership and construction

The dialog edits a private working list. Its constructor clones every Map.TeamTypes record; TeamType.Clone also clones each TeamTypeClass and TeamTypeMission row. The public TeamTypes property exposes the staged list as IEnumerable. MainForm commits only on DialogResult.OK.

Fields retain the plugin, variant maximum, concatenated InfantryType then UnitType selector, staged teams, selected ListView item/model, and one mock row plus row index for each virtual grid. Catalogs are snapshots: houses come from Map.Houses, waypoints are "(none)" plus waypoint names, triggers are Trigger.None plus trigger names, class types are infantry then units, and mission names come from Map.TeamMissionTypes.

TD hides trigger and waypoint controls; RA hides learning and mercenary. Selection clears every binding, binds scalar controls to the staged clone, resets both mock rows, sets each virtual grid row count to stored rows plus one placeholder, and shows the details panel.

## Team list behavior

Right-click offers Add only over empty list space while below maxTeams; Remove is shown over an item. F2 begins label editing. Add searches repeated four-character lowercase letters a–z then digits 0–9, using TeamType.Equals(string) for case-insensitive duplicate detection. A new team uses the first HouseType, is appended, selected and placed into label edit.

AfterLabelEdit rejects null/empty labels, names longer than 8 characters for TD or 23 for RA, and case-insensitive duplicates. A valid label updates the staged model and tooltip. The duplicate-message format string contains a closing-bracket typo in its placeholder, but the validation branch itself is present.

The generator does not explicitly reject exhaustion of all 36 candidate names: the last candidate remains assigned. Add also relies on menu visibility rather than repeating the maxTeams check in its handler. These are source-level risks, not reproduced failures.

## Virtual class grid

The virtual grid has a techno-type combo and count text column. CellValueNeeded reads the active mock row or stored TeamTypeClass. CellValuePushed lazily copies an existing row or creates a default using the first techno type. Type is cast to ITechnoType. Count parses Int32, clamps to 0..255 and casts to byte; invalid input becomes zero.

NewRowNeeded initializes a mock row. RowValidated appends a non-placeholder new row or replaces the existing row. RowDirtyStateNeeded reports IsCurrentCellDirty. CancelRowEdit preserves a default mock when canceling the new-row placeholder; otherwise it clears edit state. UserDeletingRow removes the stored row and clears a matching mock. UserAddedRow/UserDeletedRow recalculate the placeholder against Globals.MaxTeamClasses.

## Virtual mission grid

The mission grid follows the same mock/validate/cancel/delete pattern. New rows default to the first TeamMissionTypes entry and argument zero. Argument parses Int32 or falls back to zero. The placeholder is limited by Globals.MaxTeamMissions. There is no mission-specific argument-range or mission/argument compatibility validation in this dialog.

The first-techno, first-mission and first-house defaults use First(); empty catalogs can throw. Serializer limits remain separate from UI grid limits.

## Designer and ResX

The designer creates the team ListView/context menu, scalar metadata controls and two virtual DataGridViews. The class grid has Type and Count columns; the mission grid has Mission and Argument columns. It wires ListView selection/label/key/mouse events, Add/Remove clicks, and grid value-needed/value-pushed, new-row, dirty-state, validate, cancel, add and delete events. Dispose releases the component container before base disposal.

After removing XML comments, the ResX contains four actual headers, zero data entries and five metadata entries: four Boolean UserAddedColumn=True flags and teamTypesContextMenuStrip.TrayLocation, typed System.Drawing.Point value 17, 17. There are no embedded image/string payloads.

## MainForm commit and Rust gap

MainForm.cs 500–529 selects MaxTeams by variant, opens the dialog and on OK clears Map.TeamTypes then appends clones of all staged records and sets Dirty=true. Cancel leaves the live list unchanged. This is replace-all, not a diff.

No TeamType/TeamTypeClass/TeamTypeMission model or equivalent staged transaction exists in current map-editor-model. No Rust source changed and no tests were executed. Port requirements: typed references, u8 class counts with explicit 0..255 validation, ordered mission rows with signed 32-bit arguments, deep draft isolation, and commit/cancel semantics. TD and RA serializer fixtures remain independent parity gates.

Source anchors: constructor and variant/catalog setup 32–83; selection and bindings 85–143; list operations/name validation 145–235; class grid 237–340; mission grid 342–503; MainForm commit 500–529.
