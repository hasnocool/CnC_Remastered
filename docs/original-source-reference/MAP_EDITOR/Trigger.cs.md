# Trigger.cs — scenario trigger, event, and action records

> **Source status: Body reviewed. Rust mapping: partial (records, staged edit, ordered collection delta); serializer/UI integration and original object-equality semantics remain open.** Complete source body inspected at the pinned upstream commit.

- Upstream: [CnCTDRAMapEditor/Model/Trigger.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/Model/Trigger.cs)
- Upstream blob: 90f8ddce8c087a8c24ff111602540bade1d0a60c
- Namespace: MobiusEditor.Model.
- Imports: MobiusEditor.Interface; System.

## Enumerations

- TriggerPersistantType: Volatile=0, SemiPersistant=1, Persistant=2. The misspelling is part of the source identifier contract.
- TriggerMultiStyleType: Only=0, And=1, Or=2, Linked=3.

## TriggerEvent

Public class implementing ICloneable. Static readonly string None is "None". Public auto-properties EventType:string, Team:string, Data:long have no explicit initializers. Clone creates a new TriggerEvent and copies all three values. Explicit ICloneable.Clone delegates to Clone.

## TriggerAction

Public class implementing ICloneable. Static readonly string None is "None". Public auto-properties ActionType:string, Trigger:string, Team:string, Data:long. Clone creates a new TriggerAction and copies all four values. Explicit ICloneable.Clone delegates to Clone.

## Trigger

Public class implementing INamedType and ICloneable. Static readonly None string is "None". Public auto-properties Name:string and House:string have no explicit initializers. PersistantType defaults to Volatile; EventControl defaults to Only. Event1 and Event2 are public getters/private setters initialized to distinct TriggerEvent objects whose EventType is TriggerEvent.None. Action1 and Action2 are public getters/private setters initialized to distinct TriggerAction objects whose ActionType is TriggerEvent.None (the value is the same "None" string as TriggerAction.None).

Clone constructs a new Trigger, copies Name/PersistantType/House/EventControl, and deep-clones each of the four nested event/action objects. Equals(object) uses reference equality for another Trigger (no operator overload is declared here), compares Name to a string case-insensitively, and otherwise delegates to base.Equals. GetHashCode returns Name.GetHashCode(); ToString returns Name. Explicit ICloneable.Clone delegates to Clone.

## Integration and edge cases

Map stores triggers in ObservableCollection<Trigger>. On any collection change, Map scans every Building and resets a non-empty Building.Trigger to Trigger.None when no current Trigger.Name matches it. That handler does not scan CellTrigger cells or TeamType.Trigger references. Trigger names are mutable, and cleanup is collection-change driven rather than property-change driven.

Name is nullable at the type level in this source and has no initializer; GetHashCode throws if it is null. Nested event/action references are initialized and privately set, so callers mutate their public properties rather than replace the nested objects through the Trigger API. The Rust branch `feat/team-types-model-transaction` now contains `Trigger`, `TriggerEvent`, `TriggerAction`, the source-valued persistence/event-control enums, and a deep-cloned `TriggersEdit`. Event/action data uses signed 64-bit integers; nullable source strings remain optional; enum discriminants preserve the upstream numeric values and the original `Persistant` spelling. TD and RA serialization remains deliberately separate.

`MapDocument` owns an ordered trigger collection. Its staged edit computes the same three MainForm passes using exact, case-sensitive name joins: remove old names absent from the staged list; add genuinely new names; then process every same-name pair by adding the staged clone before removing the old record. Stable internal entry IDs ensure a removal targets the original record even after preceding additions. The callback form emits each collection notification synchronously after applying that change and supplies the post-change collection. `commit_triggers_edit_with_building_refs` now also applies the source `Map.Triggers_CollectionChanged` cleanup to a host-supplied slice of `Building.Trigger` properties after every mutation: exact case-sensitive name lookup, clearing non-empty dangling references to `Trigger.None`. The caller still owns the actual Building collection and passes its trigger properties in map order. Name validation remains case-insensitive as in TriggersDialog, intentionally distinct from MainForm's case-sensitive reconciliation. `map-editor-model::validation::validate_triggers` now exposes TD/RA trigger collection limits (80/200), name limits (4/23 UTF-16 code units), and empty/duplicate-name checks. Validation is explicit; the caller decides when to display or reject issues, matching the dialog/host separation.

The new `trigger_codec` module writes TD's compact six-field record and RA's 18-token positional record separately. The paired `trigger_decode` module reads the TD five-or-more-token record and the RA exact-18-token record, preserves unknown numeric enum discriminants, applies RA low-byte union repair and Text Trigger clamping, uses the source's first-catalog fallback for invalid event/action indexes, and resolves forward team/trigger references after the full collection is available. RA's fourth ActionControl token is intentionally ignored by the source reader. The RA writer receives plugin-owned house/event/action catalogs in their source order, resolves team/trigger names with the source case-insensitive equality behavior, resolves event/action strings exactly, and derives the separate ActionControl token from Action2's catalog index (>0 means And, otherwise Only). TD preserves the source writer's empty-token filtering. The Rust record currently derives value equality for Rust-side comparisons; this is not the original C# Trigger.Equals(object) reference-equality behavior. GetHashCode/ToString parity, catalog-backed event/action selectors, TriggersDialog controls/limits, MainForm dirty-state integration, and TD/RA serializer integration remain open.

TD and RA serializers use their own trigger schemas; this shared editor object is not proof that both games serialize identical fields. Model and transaction tests have been authored for defaults, deep cloning, case-sensitive reconciliation, three-pass ordering, add-before-remove replacement, deletion/addition, and cancel isolation. They have not been executed; no Rust build, formatting, Clippy, or retail validation is claimed. The dialog code-behind, designer, and ResX inventory statuses remain unchanged.
