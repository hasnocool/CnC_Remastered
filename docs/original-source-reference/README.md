# Original Source Reference Library

This directory explains the original Electronic Arts / Westwood Command & Conquer Remastered Collection source code in plain English, as the reference for the Rust port in this repository.

## Start here

1. [Scope, evidence and documentation rules](00-scope-and-method.md)
2. [System map](01-system-map.md)
3. [Complete original file inventory](02-original-file-inventory.md)
4. [Tiberian Dawn source guide](TIBERIANDAWN/README.md)
5. [Core Tiberian Dawn object hierarchy](TIBERIANDAWN/CORE-OBJECT-HIERARCHY.md)
6. [Red Alert source guide](REDALERT/README.md)
   - [Red Alert core runtime guides](REDALERT/OBJECT.CPP.md), [cell](REDALERT/CELL.CPP.md), [scenario](REDALERT/SCENARIO.CPP.md)
7. [Map editor source guide](MAP_EDITOR/README.md)
   - [Final template tranche — RA IDs384–400](MAP_EDITOR/RedAlert/TemplateTypes-6S-C-M.md) and [TD/RA comparison](MAP_EDITOR/Variant-TemplateTypes-6S-C-M.md)
   - [TD registry body](MAP_EDITOR/TiberianDawn/TemplateTypes.cs.md) · [RA registry body](MAP_EDITOR/RedAlert/TemplateTypes.cs.md)
   - [FIXIT_ANTS/build gate](REDALERT/DEFINES.H.md) · [TemplateClass header](REDALERT/TEMPLATE.H.md)
   - [Complete Red Alert GamePlugin body audit](MAP_EDITOR/RedAlert/GamePlugin.cs.md) · [complete Tiberian Dawn GamePlugin body audit](MAP_EDITOR/TiberianDawn/GamePlugin.cs.md) · [serialization contract](MAP_EDITOR/Serialization-Contract.md)
8. [Shared graphics and asset formats](SHARED/README.md)
9. [Cross-reference: original files to Rust port](03-rust-port-cross-reference.md)

- [Complete shared INI parser/serializer audit](MAP_EDITOR/Utility/INI.cs.md) · [Terrain placed-model audit](MAP_EDITOR/Terrain.cs.md) · [Complete MainForm coordinator audit](MAP_EDITOR/MainForm.cs.md)

- [TD and RA House subclass audit](MAP_EDITOR/Utility/Variant-House-Subclasses-6U-B-F.13.md) — concrete house types, RA-only properties, defaults and Rust mapping.

## What each file guide contains

- The job of the file, in everyday language.
- The important classes, structs, enums, and global data it defines or uses.
- Its functions/methods, explained by responsibility rather than merely repeating names.
- Inputs, outputs, state changes, and important side effects.
- The other original files it depends on and the files that call into it.
- The equivalent Rust module(s), or an explicit statement that the behavior is not yet ported.
- Evidence and confidence notes where the source behavior is not fully established.

## Source baseline

- Original repository: [electronicarts/CnC_Remastered_Collection](https://github.com/electronicarts/CnC_Remastered_Collection)
- Pinned commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
- Original tree: 1,331 files.
- This Rust repository's current port status remains authoritative in [PORTING_STATUS.md](../../PORTING_STATUS.md) and [CPP_PORT_INVENTORY.md](../CPP_PORT_INVENTORY.md).

## Important

This is a living reverse-engineering reference, not a claim that every original file has already been exhaustively explained. The inventory records every upstream path. Detailed pages are added only after inspecting the corresponding source, so unknown functions are not guessed. Tiberian Dawn and Red Alert are documented independently where their behavior differs.


## MainForm generated UI and preferences — 6U-A

The MainForm designer, embedded resources and generated settings have been audited separately from the coordinator code-behind: [designer control/event contract](MAP_EDITOR/MainForm.Designer.cs.md), [embedded resource inventory](MAP_EDITOR/MainForm.resx.md), [application settings contract](MAP_EDITOR/Settings-Contract.md). The designer is Header reviewed, ResX is Resource reviewed, Settings accessors are Body reviewed and Settings.settings is Resource reviewed. No Rust UI/preferences parity is claimed.


## Scenario settings controls — 6U-B-A

The first settings-control family is documented per source family: [BasicSettings](MAP_EDITOR/BasicSettings.md), [BriefingSettings](MAP_EDITOR/BriefingSettings.md) and [PlayerSettings](MAP_EDITOR/PlayerSettings.md). Each guide covers code-behind, generated designer and ResX separately. The three ResX files are identical and have no actual payload entries; XML examples in comments are not resources. These controls are source-reviewed only; no Rust UI parity or tests are claimed.


## Map editor dialog tranche 6U-B-C

MapSettingsDialog and NewMapDialog source audits are in MAP_EDITOR/Dialogs/MapSettingsDialog.cs.md and MAP_EDITOR/Dialogs/NewMapDialog.cs.md. NewMapDialog selection state is implemented in map-editor-model/src/new_map.rs; UI and host lifecycle remain open.


## Team and trigger editor dialogs — 6U-B-D

The TeamTypesDialog and TriggersDialog code-behind, generated designers, resource XML and MainForm commit paths are audited in [TeamTypesDialog](MAP_EDITOR/Dialogs/TeamTypesDialog.cs.md), [TriggersDialog](MAP_EDITOR/Dialogs/TriggersDialog.cs.md), and [transaction comparison](MAP_EDITOR/Dialogs/Team-Trigger-Dialog-Comparison.md). Code-behind is Body reviewed, designers Header reviewed and ResX Resource reviewed. No Rust team/trigger mapping or executed parity test is claimed.


## Ordered INI document primitives — 6U-B-F.4

The first host-neutral portion of `Utility/INI.cs` is implemented in `crates/map-editor-model/src/ini_document.rs`: ordered case-insensitive section/key collections and lexical parse/encode behavior. Reflection-based property conversion, `NonSerializedINIKeyAttribute`, structural diff types, and integration into TD/RA GamePlugin section processing remain outstanding. See [the source-to-Rust cross-reference](03-rust-port-cross-reference.md).


The next bounded INI tranche adds source-compatible structural comparison (IniDiffType, IniSectionDiff, IniDiff) to map-editor-model::ini_document. The reflection/converter half and scenario plugin lifecycle are still outstanding; no parity or executed-test claim is made.


## Typed INI section conversion — 6U-B-F.6

The reflection bridge and concrete MapSection/SteamSection metadata, plus TD/RA GamePlugin section extraction and unknown-section retention, are documented in [INI typed section conversion and map context](MAP_EDITOR/Utility/INI-Section-Conversion-6U-B-F.6.md). The lexical Rust INI document and diff model is not yet the typed scenario section codec; no parity claim is made.


## BasicSection scalar conversion — 6U-B-F.7

The shared BasicSection property model and its MapContext-gated Boolean/Percentage converters are audited in [BasicSection and INI scalar converters](MAP_EDITOR/Utility/BasicSection-INI-Scalar-Converters-6U-B-F.7.md). Typed Rust conversion and .NET differential fixtures remain outstanding.


## Variant BasicSection audit — 6U-B-F.8

The TD and RA derived BasicSection types are body-reviewed in [Variant BasicSection extensions](MAP_EDITOR/Utility/Variant-BasicSection-6U-B-F.8.md). TD adds BuildLevel; RA adds three win-condition strings and eleven BooleanTypeConverter-backed flags. This confirms the converter's concrete RA use and keeps the shared base's SoloMission distinct. Typed Rust codecs and runtime differential tests remain outstanding.


## ExtensionMethods and default initialization — 6U-B-F.9

The complete [ExtensionMethods audit](MAP_EDITOR/Utility/ExtensionMethods-6U-B-F.9.md) documents the reflection-based `SetDefault`/ `CopyTo` helpers, geometry and byte/string iterators, sRGB transfer functions, font fitting and bitmap sharpening. Crucially, both game plugins call `SetDefault` on the variant BasicSection before setting its initial Player. This makes DefaultValueAttribute processing part of the actual scenario-model initialization contract. No Rust mapping or tests are claimed.


## BasicSection scenario serialization — 6U-B-F.10

[BasicSection load/save integration](MAP_EDITOR/Utility/BasicSection-Load-Save-Integration-6U-B-F.10.md) traces the TD/RA plugin constructors, Basic-section parse/write contexts, Player/BasePlayer normalization, preserved unknown sections, PGM Steam omission and RA NewINIFormat override. This remains source review only; no typed Rust BasicSection codec or executed parity tests are claimed.


## MapContext and house alliance serialization — 6U-B-F.11

The [MapContext and house allies audit](MAP_EDITOR/Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md) records the actual conversion context contract, TD/RA house load/save flags, 32-bit AlliesMask behavior, canonical house-name serialization, and the unguarded Map update-batch lifecycle. House.cs is now Body reviewed; typed Rust codecs and executed tests remain outstanding.


## TD and RA HouseType catalogs — 6U-B-F.14

[HouseType catalog audit](MAP_EDITOR/Utility/HouseType-Catalogs-6U-B-F.14.md) records the exact TD/RA IDs, names, team-color defaults and overrides, reflection-built catalog behavior, equality semantics and distinct GetBasePlayer rules. The source files were already Body reviewed; the next requirement is concrete variant-aware Rust catalog and House implementation with executed parity tests.


## House construction and effective defaults — 6U-B-F.15

[House construction and effective defaults](MAP_EDITOR/Utility/House-Construction-and-Defaults-6U-B-F.15.md) traces the shared House constructor, TD/RA concrete factory path and reflection-based SetDefault behavior. It establishes effective common and RA-only defaults, explains why the self-alliance bit survives, and separates Enabled editor state from INI serialization. The static House catalogs and editor House record are implemented in `map-editor-model::editor_house`; typed INI codecs and executed parity remain outstanding.


## Shared HouseType Rust parity boundary — 6U-B-F.18

[Shared HouseType Rust parity boundary](MAP_EDITOR/Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md) compares the full C# HouseType API with the integrated static-catalog adapter in `map-editor-model::editor_house`. The TD/RA static catalogs are Rust-mapped; the shared class's arbitrary constructors, mutable override dictionary, duplicate-key behavior, object equality/hash/string adapters and general Unicode case folding remain explicitly open. Six tests are authored but unexecuted.


- [House section serialization context matrix — 6U-B-F.19](MAP_EDITOR/Utility/House-Serialization-Context-Matrix-6U-B-F.19.md) — TD/RA House parse/write flags, Enabled presence semantics, reflection codec and AlliesMask conversion.

## House INI codec audit — 6U-B-F.21

[House INI codec source comparison](MAP_EDITOR/Utility/House-INI-Codec-Source-Comparison-6U-B-F.21.md) compares the typed Rust House codec and MapDocument integration with the pinned INI reflection methods and both variant plugin call sites. Tests remain unexecuted; the full file/container lifecycle is still open.


The latest House codec follow-up documents non-transactional section parse/write failure behavior and the missing explicit TD/RA operation context: [6U-B-F.22](MAP_EDITOR/Utility/House-Codec-Failure-Semantics-6U-B-F.22.md).

- [REDALERT/AIRCRAFT.CPP](REDALERT/AIRCRAFT.CPP.md) — bounded body audit of AI, radio, INI, unload and voice-response methods; partial Rust tick-order plan and outstanding engine integration.


## Red Alert aircraft AI delegated operations — Run 15

[The RA AIRCRAFT.CPP guide](REDALERT/AIRCRAFT.CPP.md#delegated-ai-tick-operations--run-15-2026-12-26) documents the Rotation_AI, Movement_AI, Edge_Of_World_AI, Look, In_Which_Layer, Assign_Destination, Overlap_List and Per_Cell_Process bodies. The source row remains Partially reviewed; live scheduler/callback integration and executable parity remain outstanding.


## Red Alert aircraft transition audit — Run 16

[The aircraft guide](REDALERT/AIRCRAFT.CPP.md#landingtakeoff-state-machine--run-16-2026-12-27) now documents the complete Process_Take_Off, Process_Landing and Landing_Takeoff_AI bodies with source-line anchors, fixed-wing/rotorcraft differences, exact early returns, map/radio/render side effects and comparison with the current Rust plans. The RA AIRCRAFT.CPP inventory row remains Partially reviewed; tests are authored but not executed.


## Red Alert movement primitive audit — Run 17

- [FLY.CPP](REDALERT/FLY.CPP.md) — complete fixed-point movement and Fly_Speed body audit.
- [FLY.H](REDALERT/FLY.H.md) — complete FlyClass/ImpactType header contract.
- [Aircraft dependency trace](REDALERT/AIRCRAFT.CPP.md#movement-dependency-trace--run-17-2026-12-27) resolves the ground/top layer boundary and traces Mark callbacks; live Rust physics integration and tests remain outstanding.
