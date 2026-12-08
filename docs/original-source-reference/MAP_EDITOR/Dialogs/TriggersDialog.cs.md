# TriggersDialog — variant-specific event/action editor

Pinned upstream: electronicarts/CnC_Remastered_Collection at f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.

Verified source blobs:
- Dialogs/TriggersDialog.cs: 6ca1f625b1af3de7d5037ad1e2bac6062b6eee6c (511 lines, complete body read).
- Dialogs/TriggersDialog.Designer.cs: 0611d82b36a7051d9c4e53394a15382ba4a2058d (687 lines, complete generated body read).
- Dialogs/TriggersDialog.resx: dcfb1502c690e9ad112bffa62e5740f1fe36a66d (123 lines, parsed after comment removal).
- Related Trigger.cs model is already Body reviewed.
- Host transaction: MainForm.cs lines 531–592.

## Working state and variant controls

The dialog edits a private list of deep-cloned Trigger records and exposes it through Triggers. The live Map.Triggers collection is not changed until MainForm receives DialogResult.OK.

TD relabels Existence as Loop, Event1 as Event and Action1 as Action; it hides EventControl, Event2 and Action2. RA hides the Team selector but retains persistence, EventControl and two event/action pairs. Persistence labels map enum ordinals to TD No/And/Or and RA Temporary/Semi-Constant/Constant. EventControl labels represent Only, And, Or and Linked.

House choices are None plus map houses. Event/action lists filter empty names. Team choices are None plus the map's existing TeamTypes. These data sources are snapshots from the original map, not the staged trigger list; newly added triggers are not offered to Force Trigger/Destroy Trigger selectors during the same dialog session.

## Selection, defaults and names

Selection clears prior bindings, binds House, persistence, Event1 and Action1, then invokes UpdateTriggerControls. TD binds Action1.Team. RA additionally binds EventControl, Event2 and Action2 and configures their value controls.

Right-click offers Add over empty space while below maxTriggers and Remove over an item; F2 starts label editing. New names are repeated lowercase letters a–z then digits 0–9, four characters each. Trigger defaults are Volatile persistence, Only event control, two None events, two None actions and the first HouseType name. TD names are limited to 4 characters; RA names to 23. Empty and case-insensitive duplicate names are rejected.

As in TeamTypesDialog, the generator does not explicitly reject exhaustion of all 36 names, and Add relies on menu visibility rather than repeating the maximum check in the handler. The duplicate-message format string has the same closing-bracket placeholder typo. These are source risks, not reproduced failures.

## Event value editors

UpdateTriggerControls hides and clears numeric/combo bindings and data sources before selecting a control for the current event.

TD numeric payloads are shown for Time, Credits, Units Destroyed and Buildings Destroyed. Build exposes a building-ID selector. Other TD events have no specialized value editor in this dialog.

RA mappings:
- Leaves Map binds the event Team string to existing team names.
- Player Entered, Cross Horizontal/Vertical, Enters Zone, Low Power, Thieved, House Discovered, Buildings Destroyed, Units Destroyed and All Destroyed expose house IDs, with None=-1.
- Building Exists and Build expose building IDs.
- Build Unit filters UnitTypes by IsUnit; Build Infantry uses InfantryTypes; Build Aircraft filters UnitTypes by IsAircraft.
- Units Destroyed, Buildings Destroyed, Credits, Time, Global Set and Global Clear expose numeric Data.
- Other event codes have no specialized value control.

## Action value editors

The action numeric editor is reset to Int64 bounds before specialized handling. RA mappings:
- Create Team, Destroy Team and Reinforcements bind team names.
- Win, Lose, Begin Production, Fire Sale, Autocreate and All Hunt bind house IDs with None=-1.
- Force Trigger and Destroy Trigger bind names from the original Map.Triggers.
- DZ, Reveal Some and Reveal Zone bind waypoint indices with None=-1.
- 1 Special/Full Special use SpecialWeaponType; Play Music uses ThemeType; Play Movie uses VQType; Play Sound uses VocType; Play Speech uses VoxType; Preferred Target uses QuarryType.
- Text Trigger is numeric and restricted to 1..209.
- Add/Sub/Set Timer, Set/Clear Global and Base Building use numeric Data without a narrower range here.

The TD branch does not build these specialized action value selectors; its action Team field is bound separately. The dialog does not validate serializer token limits or cross-field combinations.

## Designer and resources

The designer contains the trigger ListView/context menu, house/persistence/type selectors, event/action selectors, and paired numeric/value controls. It wires selector changes to refresh dynamic controls, type changes to Event2 visibility, ListView label/selection/key/mouse events and Add/Remove clicks. The form uses standard OK/Cancel DialogResult buttons and disposes its component container.

After removing comments, the ResX has four actual headers, zero data entries and one typed metadata entry: triggersContextMenuStrip.TrayLocation, System.Drawing.Point value 17, 17. No embedded resources are present.

## MainForm commit and Rust gap

MainForm.cs 531–592 computes old, new and same trigger sets by exact Name string joins. It removes old records, adds clones of new records, then replaces same-name records by adding the new clone before removing the old object. Map.Triggers is ObservableCollection, so notification order is observable. MainForm and Map have collection-change consumers. The join uses default string equality (case-sensitive), while Trigger.Equals(string) is case-insensitive; a case-only rename is old+new. MainForm sets Dirty=true after OK; Cancel leaves the map untouched.

No Trigger/TriggerEvent/TriggerAction types, variant trigger schema, staged transaction or observable replacement operation exists in map-editor-model. No Rust source changed and no tests were executed. Port requirements include typed variant payloads while retaining unknown raw codes, wide signed payload storage, explicit name comparison, draft/commit/cancel, and deterministic collection notifications. Serializer parity is a separate TD/RA fixture gate.

Source anchors: constructor/catalog setup 32–105; selection and bindings 107–178; add/remove/name validation 180–250; dynamic event/action value mapping 252–511; MainForm transaction 531–592.


## Collection-change side effects

Map subscribes to Map.Triggers.CollectionChanged. Its handler (Model/Map.cs line 667) scans every placed Building; if a nonempty building.Trigger no longer matches any remaining trigger Name using case-sensitive string equality, it rewrites the building reference to Trigger.None. MainForm also subscribes and refreshes available tools (MainForm.cs line 1148). The host detaches/re-attaches its handler around plugin replacement/load. Therefore the trigger commit's add/remove order is not cosmetic: same-name replacement adds first, so the reference remains resolvable during both notifications. A case-only rename follows old-remove then new-add and can clear existing building references before the new spelling is inserted. This is source-derived behavior, not a reproduced runtime test.
