# Team and trigger dialog transactions — source comparison

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.

## Shared editing pattern

Both dialogs receive IGamePlugin and a variant-specific maximum, clone records into dialog-owned working collections, store model references in ListViewItem.Tag, expose staged collections through IEnumerable, support F2 label editing and right-click Add/Remove, and reject empty or case-insensitive duplicate names. Neither mutates the live map before DialogResult.OK.

## TeamTypes transaction

MainForm.cs 500–529 chooses MaxTeams, opens TeamTypesDialog and on OK clears Map.TeamTypes then appends deep clones of all staged records. This is replace-all. TeamType.Clone deep-copies TeamTypeClass and TeamTypeMission rows but shares HouseType. Class Count is byte and the UI clamps 0..255; mission Argument is Int32 and invalid text becomes zero. TD hides trigger/waypoint, learning and mercenary fields; RA hides learning and mercenary. Names allow 8 TD or 23 RA characters.

## Trigger transaction

MainForm.cs 531–592 performs a three-way diff by exact Name strings. Old names are removed, new names added as clones, and same-name records replaced by adding the new clone before removing the old object. ObservableCollection notifications make this order externally visible. The join is case-sensitive even though Trigger.Equals(string) is case-insensitive; a case-only rename is old+new. Trigger.Clone deep-copies Event1/Event2/Action1/Action2.

TD uses one event/action pair and Action1.Team; RA uses EventControl and two pairs. RA UI maps payloads to IDs, indices and enums. The GamePlugin serializers remain separate contracts: TD six-field trigger records and RA 18-token Trigs records are not interchangeable.

## Source-level edge conditions

- Both four-character name generators try 26 lowercase letters and 10 digits but do not reject exhaustion.
- Add-menu visibility enforces maximum counts only at the UI surface; click handlers do not repeat the check.
- TeamTypes defaults call First() on house, techno and mission catalogs; Triggers defaults call First() on house catalogs. Empty catalogs can throw.
- Trigger action selectors use original Map.Triggers and Map.TeamTypes snapshots, not staged collections.
- Trigger host diff uses case-sensitive Name joins, unlike dialog duplicate validation.
- Dirty is set by MainForm only after OK.
- These are source-derived semantics/risks, not reproduced runtime failures.

## Rust port contract

Implement typed TeamType/TeamTypeClass/TeamTypeMission records with exact widths and ordered vectors; typed Trigger/TriggerEvent/TriggerAction with both variant schemas and unknown raw payload preservation; deep draft isolation; explicit commit/cancel; documented name comparison; and deterministic trigger collection notifications. Add TD/RA serializer fixtures independently from UI-model tests.

No Rust code or tests changed/executed in this audit. NewMapSelection is unrelated to these records.


## Trigger collection subscribers

Map.Triggers.CollectionChanged scans placed Buildings and resets a nonempty Building.Trigger to Trigger.None when no remaining trigger has an exactly matching Name (Model/Map.cs line 667). MainForm's subscriber refreshes available tools (MainForm.cs line 1148). Same-name replacement adds the new clone before removing the old object, preserving the name during notifications. A case-only rename is treated as old+new by the case-sensitive LINQ join; the old removal can clear Building.Trigger before the new spelling is added. This order must be covered by Rust transaction tests.
