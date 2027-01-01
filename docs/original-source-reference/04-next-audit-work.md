## Tranche 6S-C-E — TemplateTypes IDs128–159 (completed)

- Refreshed target `main` at `ab1100306d26e43ae6961730cd925facf94000af`; target commit tree `bbc6e3547254fd44958bdf5f6e47402bba533144`; recursive tree: 490 entries, complete (`truncated=false`). Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree was fetched and verified complete (1,375 entries).
- Re-fetched inventory, roadmap, Rust cross-reference, MAP_EDITOR README and TypeCatalog-Contracts, plus current Rust editor model/runtime TemplateClass. Exact TD/RA TemplateTypes, shared TemplateType model, Map and both GamePlugin files were fetched at the pinned upstream commit.
- TD/RA TemplateTypes blob SHAs matched the pinned recursive tree: TD `97fdfd2109d241da8b51139d974028ed1198b140`; RA `027bb5658e2297cf2ade84f9a01567acc8238db8`.
- Parsed exactly 32 contiguous declarations IDs128–159 in each variant.
- TD: Road36–Road43 (2×2, all three theatres); River1–River13 (Winter/Temperate); River14–River24 (Desert-only; River20 6×8, River21 5×8).
- RA: Falls2a, Ford1/2, Bridge1/1d/2/2d and Slope01–Slope25; all Temperate/Snow. Slope21 is 1×2, Slope22 2×1; Slope02/06/16/20 are 2×3 and Slope09/13/23 are 3×2.
- All 64 entries use the five-argument TemplateType constructor; the pinned overload delegates with TemplateTypeFlag.None. No 0×0 declarations occur in this slice; previously documented RA IDs100–102 and 111 remain unchanged.
- Reconfirmed theatre path: both plugin theatre-change handlers call Map.InitTheater(GameType); Map.InitTheater iterates every TemplateType and calls Init(Theater). TemplateType.Init sizes the thumbnail from max(IconWidth, IconHeight), allocates/clears the mask and sets mask cells only when theatre-specific tile lookup succeeds.
- Added three guides/comparison and updated inventory, Rust cross-reference, MAP_EDITOR README, TypeCatalog-Contracts and this roadmap. Both registry paths remain Partially reviewed; cumulative declaration coverage is IDs0–159 (160/216 TD, 160/401 RA).
- Inventory counts recomputed from all 1,331 path rows: 17 legacy Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0.
- Rust editor model still stores `CellLayers.template: Option<u16>`; no typed catalog mapping. The Rust Red Alert TemplateClass module is runtime object behavior, not the editor registry. No Rust code or tests changed/executed.

## Tranche 6S-C-F — TemplateTypes IDs160–191 (completed)

- Run-start main: 3fb4ea3965111066fc419cf93ef0ef061aaf856c; target tree 0efbd5dfc23b7f73fd3ca037672ff70473313494, recursive count 493, complete. Pinned upstream tree: 1,375 entries, complete.
- Re-fetched inventory, roadmap, cross-reference, MAP_EDITOR README and TypeCatalog-Contracts. Exact TD/RA TemplateTypes and shared TemplateType/Map implementations were inspected at the pinned commit.
- Source blobs matched the pinned tree: TD 97fdfd2109d241da8b51139d974028ed1198b140; RA 027bb5658e2297cf2ade84f9a01567acc8238db8. Shared TemplateType blob f62e53665e9a45ddebba9e1f7d01ca61045fae64; Map blob 1b478aebee005a8db2b4b7bfb4e044356829bd5d.
- Parsed exactly 32 contiguous IDs160–191 per variant, retaining field, ID, tile key, width, height, theatre array, implicit flag and line.
- TD: River25; fords/falls; bridge variants; Desert Shore24–31 and Shore36–39; Winter Patch16–20; Temperate/Winter Shore34/35. Shore32/33 are earlier IDs51/52. RA: Slope26–38 then Road01–19, all Temperate/Snow. Slope27 is 3×2; Road05 is 3×4; other road exceptions are recorded in the guide. All 64 flags are None.
- Re-read shared TemplateType members, constructors, equality/hash/string and Init, plus Map.InitTheater. Init creates a max-dimension square thumbnail and width×height mask, loops y-major/x-minor, and marks successful theatre-specific tile lookups. There is no positive-dimension guard before Bitmap allocation; this tranche has no zero-sized records. RA IDs100–102 and 111 remain an untested source hazard.
- Added three guides/comparison; updated inventory, cross-reference, README, TypeCatalog-Contracts and roadmap. Both TemplateTypes rows remain Partially reviewed; coverage is IDs0–191 (192/216 TD, 192/401 RA).
- Inventory counts recomputed from 1,331 path rows: 17 Reviewed, 121 Partially reviewed, 1094 Inventory only, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed. Rust-mapped/Tested/Complete remain 0.
- Rust CellLayers.template remains Option<u16>; runtime Red Alert TemplateClass is not the editor catalog. No Rust code/tests changed or executed.

## Tranche 6S-C-G — TemplateTypes IDs192–215 TD / 192–223 RA (completed)

- Run-start target main `24a37c2e21d31591e530175ccddb6a43b3f75486`; target recursive tree 496 entries, complete. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1375 entries, complete.
- Re-fetched inventory, roadmap, cross-reference, MAP_EDITOR README, TypeCatalog-Contracts and both full TemplateTypes sources. Source blobs matched the pinned upstream tree: TD `97fdfd2109d241da8b51139d974028ed1198b140`, RA `027bb5658e2297cf2ade84f9a01567acc8238db8`.
- Parsed exactly 24 TD declarations IDs192–215 (lines216–239) and 32 RA declarations IDs192–223 (lines216–247); field, explicit ID, key, dimensions, theatre whitelist and source-line anchor documented.
- TD final slice Shore40–63, keys sh40–sh63, Desert-only. TD declaration enumeration complete: 216/216.
- RA slice Road20–43 (IDs192–215), then Rough01–08 (IDs216–223), keys d20–d43/rf01–rf08, all Temperate/Snow. RA coverage 224/401.
- All 56 use the five-argument constructor, verified to delegate with TemplateTypeFlag.None. No zero-sized dimensions occur in this slice.
- Re-read TemplateType constructors/properties/equality/hash/string/Init and Map.InitTheater. Init allocates a max-footprint square bitmap and width×height mask, iterates y-major/x-minor, and sets mask cells only for successful theatre tile lookups. Map initializes every template before smudge/overlay/terrain/object registries. No positive-dimension guard exists; RA IDs100–102 and 111 remain an untested source-confirmed hazard.
- Registry static constructors reflect public static readonly TemplateType fields and materialize with ToArray without explicit sorting; GetTypes returns the backing array as IEnumerable.
- Rust editor model stores CellLayers.template as Option<u16>; runtime Red Alert TemplateClass is a distinct engine-object layer. No typed editor catalogue mapping, Rust code change or test execution is claimed.
- Added three guides/comparison; updated inventory, Rust cross-reference, MAP_EDITOR README, TypeCatalog-Contracts and roadmap. Both rows remain Partially reviewed pending dependencies, consumers and GamePlugin serializer audit.
- Inventory recomputed from 1,331 path rows: 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0.

## Next batch — Tranche 6S-C-H (RA TemplateTypes IDs224–255)

1. Refresh main/ref/tree, both recursive trees, inventory, roadmap, cross-reference, README and exact pinned RA source.
2. Parse exactly IDs224–255 from Red Alert TemplateTypes.cs; TD has no further declarations because its registry ends at ID215.
3. Document each field, ID, tile key, dimension, theatre whitelist, flag and source-line anchor; add an RA-focused guide and comparison.
4. Keep RA TemplateTypes Partially reviewed until complete body, consumers, initialization and GamePlugin serialization are audited. TD declaration enumeration is complete, but its source row remains Partially reviewed pending dependency/consumer/serializer review.
5. Continue RA IDs256–287, then IDs288–400; afterwards audit both GamePlugin bodies and serialization call chains.
6. Continue editor map models, designer/resource XML, Steamworks/native bindings, shared libraries, engine systems and second-pass audits. Catalogue enumeration is not Rust mapping or parity testing.

## Persistent verification rules

- The 1,331 individual inventory path rows remain the source of truth; recompute status counts from those rows every run.
- Body reviewed, Rust-mapped, Tested and Complete are separate evidence states. Catalog tables alone do not advance a registry to Body reviewed.
- Commit through a base-tree update and expected-SHA ref lease with force=false; fetch the new ref, commit/tree, full recursive tree and each changed blob after update.


## Tranche 6S-C-H — Red Alert TemplateTypes IDs224–255 (completed)

- Run-start target `main`: `a278d4d52c570309f164cca103d42218c4f3aa13`; commit tree `dffc982ad40eb98d61ff3fc19dd401db2889b8af`; recursive target tree 554 entries, `truncated=false`. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, `truncated=false`.
- Re-fetched current inventory, roadmap, Rust cross-reference, MAP_EDITOR README and TypeCatalog-Contracts. Full RA `TemplateTypes.cs` fetched at the pinned commit; blob `027bb5658e2297cf2ade84f9a01567acc8238db8` matches the upstream recursive tree.
- Parsed exactly 32 contiguous declarations, IDs224–255, source lines248–279. Field, explicit ID, key, dimensions, theatre whitelist, default flag and source-line anchors are recorded.
- IDs224–226 Rough09–11: 1×2, 2×1, 2×1; Temperate/Snow. IDs227–228 Road44/45: 1×1; Temperate/Snow. IDs229–230 River14/15: 1×2 and 2×1; Temperate/Snow.
- IDs231–234 RiverCliff01–04: 2×2; Temperate/Snow. IDs235–237 Bridge1a–1c: 4×3; IDs238–240 Bridge2a–2c: 5×3; IDs241–246 Bridge3a–3f: 4×2; all Temperate/Snow.
- IDs247–252 F01–F06: 3×3; Temperate/Snow. IDs253–255 ARRO0001–0003: 1×1; Interior only.
- All 32 use the five-argument constructor, which delegates with `TemplateTypeFlag.None`. TD has 216 declarations (IDs0–215); RA has 401 (IDs0–400). Coverage: TD216/216 and RA256/401. Both inventory rows remain Partially reviewed pending complete body/dependency/consumer/serializer review.
- Inventory reconciliation: the upstream recursive tree contains 1,331 blobs. The inventory markdown has 1,341 `- `` bullets because ten are status-key definitions, not source paths. Comparing path names to the upstream tree yields 1,331/1,331 exact matches, no missing paths and no extra source paths. Status counts remain 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only; Rust-mapped/Tested/Complete=0.
- No Rust code changed; no tests or runtime bitmap/tile lookup were executed. Rust `CellLayers.template: Option<u16>` remains an untyped identifier, not a concrete RA registry mapping.

## Tranche 6S-C-I — Red Alert TemplateTypes IDs256–287 (completed)

- Run-start target main was refreshed to `d944532f54384a276bc4751e533d47ca4f2bc00f`; commit tree `b2ff7614dfaf1d0f02e897401da23db3fb3502b0`; complete recursive target tree 556 entries, `truncated=false`. Pinned upstream recursive tree contains 1,375 entries and is complete.
- Re-fetched inventory, roadmap, Rust cross-reference and MAP_EDITOR README; fetched exact RA TemplateTypes blob `027bb5658e2297cf2ade84f9a01567acc8238db8` from pinned upstream.
- Parsed exactly 32 contiguous declarations IDs256–287 at source lines280–311: ARRO0004–0015, FLOR0001–0007, GFLR0001–0005 and GSTR0001–0008.
- Every declaration has a 1×1 footprint, explicit `TheaterTypes.Interior` whitelist and Flag=None through the five-argument constructor. No Temperate/Snow compatibility is declared for these IDs.
- Added the RA slice guide and TD/RA comparison; updated inventory, Rust cross-reference, MAP_EDITOR README, TypeCatalog-Contracts and roadmap. Both TemplateTypes inventory rows remain Partially reviewed.
- Inventory status counts recomputed from 1,331 path rows: 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0.
- No Rust code changed and no tests were run. Full initializer/consumer/serializer audit remains open.

## Tranche 6S-C-J — Red Alert TemplateTypes IDs288–319 (completed)

- Run-start refresh: target `main` was `4aeb2cb78795289240aadc6456bb9bb5a8fc4bdb` (the supplied 480eb checkpoint was not the current branch head); commit tree `4fefad4dcac995da10854fb4e7e10ff488b90efa`; recursive target tree 558 entries, complete. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, complete.
- Refreshed inventory, cross-reference, roadmap, root README, MAP_EDITOR README, TypeCatalog-Contracts and serialization/type guides. Re-fetched exact RA `TemplateTypes.cs` blob `027bb5658e2297cf2ade84f9a01567acc8238db8`.
- Parsed exactly 32 contiguous declarations IDs288–319 at source lines312–343: GSTR0009–0011, LWAL0001–0027 and STRP0001–0002. All are 1×1, explicitly Interior-only and Flag=None through the five-argument constructor.
- Static source cross-check against Rust `rts-core/src/template_catalog.rs`: 32/32 IDs, asset stems and Interior mask=4 match. The C# editor registry has 401 IDs0–400; Rust RA metadata has 400 IDs0–399. C# ID400 AntHill is missing from Rust metadata. The pinned RA header defines `FIXIT_ANTS` at line87, while enum/CData declarations are guarded; reconcile the Rust non-default-macro comment with the actual build/include configuration.
- Traced `TemplateTypes.GetTypes` reflection construction, `Map.InitTheater`, `TemplateType.Init`, TilesetManager/Tileset lookup and TemplateTool filtering/placement. Tile payload existence for these keys was not runtime-validated. `Tileset.Load` retains at most one frame in its active branch; the manager's Join uses the dictionary as the outer sequence, so theatre search order is not explicitly primary.
- Re-traced RA MapPack UInt16 type plane + icon plane and TD interleaved byte pairs. Rust has TD/RA raw decoders and partial template asset resolution, but no full GamePlugin serializers/writers or C#-equivalent editor TemplateType. Rust atlas builders currently send raw empty-cell sentinels (TD255/RA65535) into catalog lookup; the call path reaches UnknownTemplateType before atlas construction. This is source-level defect evidence, not an executed runtime failure.
- Updated inventory, Rust cross-reference, root README, MAP_EDITOR README, TypeCatalog-Contracts, Serialization-Contract, TemplateType.cs guide and this roadmap; added the RA slice guide and TD/RA comparison. The two TemplateTypes source rows remain Partially reviewed.
- Inventory path reconciliation: 1,331/1,331 source paths match the pinned upstream tree, no missing/extra/duplicate paths. Counts remain 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0 because no C#-equivalent registry or full serializer was completed.
- No Rust code changed. Rust unit tests exist in the decoder/catalog modules but were not executed; no retail MIX/ICON assets or C# runtime validation were used.

## Tranche 6S-C-K — Red Alert TemplateTypes IDs320–351 (completed)

- Run-start refresh: target `main` was `65d98f2df5acd1daf535661743752d619c166338`, commit tree `945b306a3f714668c1b051f25e22b341cd420942`; complete recursive target tree had 560 entries, `truncated=false`. Pinned upstream recursive tree had 1,375 entries, `truncated=false`.
- Re-fetched inventory, roadmap, Rust cross-reference, root README, MAP_EDITOR README, TypeCatalog-Contracts and Serialization-Contract. Inspected pinned RA TemplateTypes, TemplateType, TemplateTool and Template source bodies plus Rust template catalog/renderer mapping.
- Parsed exactly 32 contiguous C# declarations IDs320–351 at source lines344–375. IDs320–328 are STRP0003–0011; IDs329–350 are WALL0001–0022; ID351 is WALL0023.
- All 32 explicitly whitelist only `TheaterTypes.Interior` and use the five-argument constructor that forwards with `TemplateTypeFlag.None`. IDs320–350 are 1×1; ID351 is 2×2 and has four logical row-major icon positions. Runtime `IconMask[x,y]` is populated only where theatre-specific tile lookup succeeds.
- Re-read `TemplateType.Init`, `TemplateTool` selector/placement/picking and the one-cell `Template` model. The selector filters missing thumbnails, wrong-theatre entries and Clear. Whole-template placement loops the declared dimensions, increments icon indices row-major, skips mask-false positions and writes per-cell Template instances. The 2×2 WALL0023 footprint must not be collapsed to one cell.
- Static Rust comparison: `template_catalog.rs` has matching IDs320–351, `TEMPLATE_<field>` names, uppercase asset stems and Interior mask=4 (32/32). `TemplateAssetMetadata` does not include editor dimensions, flags, IconMask or thumbnail lifecycle. The separate runtime `TemplateTypeInfo` is not connected to the editor catalog. Existing Rust tests are generic and do not assert this tranche/ID351 dimensions; no tests were executed.
- Added the RA tranche guide and TD/RA comparison; updated inventory, Rust cross-reference, root README, MAP_EDITOR README, TypeCatalog-Contracts, TemplateType.cs guide, Serialization-Contract and roadmap. Both TemplateTypes inventory rows remain Partially reviewed.
- Inventory reconciled against the pinned upstream tree: 1,331 unique path rows, exact 1,331/1,331 match, no missing/extra paths. Status counts recomputed: 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0.
- No Rust code changed; no Rust tests, C# runtime initialization or retail ICON/MIX asset validation were executed.

## Tranche 6S-C-L — Red Alert TemplateTypes IDs352–383 (completed)

- Run-start refresh: target main was 52815ec2ee1cb2e36f197f8e6493a1812140c0e6; commit tree bbd4100a3eefc39fb80051a0752cb559b5dea595; complete recursive target tree had 562 entries. Pinned upstream f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae has a complete recursive tree of 1,375 entries.
- Re-fetched inventory, roadmap, Rust cross-reference, root/MAP_EDITOR README, TypeCatalog-Contracts, TemplateType.cs guide, Serialization-Contract and exact pinned RA TemplateTypes.cs blob 027bb5658e2297cf2ade84f9a01567acc8238db8.
- Parsed exactly 32 contiguous declarations IDs352–383 at source lines376–407. IDs352–377 are WALL0024–WALL0049, Interior-only; IDs378–383 are six Temperate/Snow-only bridges. All use Flag=None.
- Footprints: IDs352–366 2×2; 367–370 2×3; 371–376 3×2; 377 3×3; bridge IDs378–383 respectively 5×3, 5×2, 5×3, 5×1, 5×4 and 5×5.
- Cross-checked Rust rts-core/src/template_catalog.rs at blob 3421a4150067b88c6312c880ccdc43d461a654ba: all 32 IDs, uppercase asset stems and theatre masks match (Interior=4; Temperate+Snow=3). Rust symbolic names for IDs380–381 normalize C# Bridge1ax/Bridge2ax to TEMPLATE_BRIDGE_1AX/TEMPLATE_BRIDGE_2AX; asset stems BR1X/BR2X match.
- Re-read the shared TemplateType initialization contract, one-cell Template model, TemplateTool placement contract and RA GamePlugin MapPack load/save loops. Multi-cell bridges expand to per-cell Template instances, mask-true positions only; MapPack stores per-cell type IDs and icon bytes and does not reconstruct a bridge object on load. The full logical icon grid/mask and theatre restriction must be preserved.
- Added RA slice and TD/RA comparison guides; updated inventory, Rust cross-reference, root README, MAP_EDITOR README, TypeCatalog-Contracts, TemplateType.cs guide, Serialization-Contract and roadmap. Both TemplateTypes rows remain Partially reviewed.
- Inventory status counts recomputed from 1,331 source-path rows: 17 Reviewed, 121 Partially reviewed, 20 Header reviewed, 67 Body reviewed, 12 Resource reviewed, 1,094 Inventory only. Rust-mapped/Tested/Complete remain 0. The ten status-key definition bullets are not inventory paths.
- No Rust code changed and no tests, C# runtime, or retail ICON/MIX validation were executed.

## Next tranche — 6S-C-M: Red Alert TemplateTypes IDs384–400

1. Refresh target main/ref, commit/tree and both complete recursive trees; re-fetch inventory, roadmap, cross-reference, root/MAP_EDITOR README and exact pinned RA source.
2. Parse IDs384–400, including exact dimensions, theatre lists, flags and line anchors. Pay special attention to ID400 AntHill and reconcile its editor declaration with the pinned C++ FIXIT_ANTS macro, conditional enum/CData registration and actual project/build defines.
3. Compare the final 17 declarations with Rust metadata IDs384–399 and determine the precise missing ID400 behavior without guessing whether the feature is default-enabled.
4. After catalogue enumeration, finish both TemplateTypes initializer/consumer audits and both GamePlugin serialization/INI bodies. Address TD255/RA65535 empty-cell atlas sentinel handling with executed TD/RA regression tests, keeping retail validation separate.
5. Continue editor map models, .resx/designer resources, Steamworks/native bindings, shared libraries and remaining engine systems.

## Persistent verification rules

- Reconcile inventory path rows against the pinned upstream recursive tree; exclude the ten status-key definition bullets from the 1,331 source paths.
- Body reviewed, Rust-mapped, Tested and Complete remain separate evidence states. Catalogue declaration slices do not promote either TemplateTypes source beyond Partially reviewed.
- Commit using a base-tree update and expected-SHA lease with `force=false`; verify the updated ref, commit/tree, complete recursive target tree and every changed blob after the update.


## 6S-C-M completed — RA TemplateTypes IDs384–400

Run-start main `68ccb4f0f4d83895e2b56d51fc61695e59e34c4a`, tree `dd87d4a1c67f36ffe7b56090949c7bf0b3639e35`; target recursive tree 564 entries. Pinned upstream recursive tree 1375 entries, complete.

Full registry parse: RA401 contiguous IDs0–400; TD216 IDs0–215. Both complete C# TemplateTypes bodies, including reflection constructors/GetTypes, are Body reviewed. RA384–399 are Interior XTRA; ID400 AntHill is hill01,4×3, Temperate-only, Flag=None.

FIXIT_ANTS is unconditional at DEFINES.H:87 and gates StructType, UnitType, TemplateType, AnimType, WeaponType and VocType. Debug/Release Win32 both compile CDATA.CPP, whose include chain reaches DEFINES.H through FUNCTION.H. TEMPLATE_HILL01 is ordinal400, COUNT401. CDATA.CPP's ordered heap uses209 direct allocations plus192 in _Watcom_Ugh_Hack; AntHill is last, though its trailing comment incorrectly says TEMPLATE_ROAD36. TemplateTypeClass::Init loads theatre-compatible ICON sets and reads dimensions from ICON-set maps.

Full 239-line TEMPLATE.CPP and 93-line TEMPLATE.H inspected. Mark uses row-major icons, skips -1 holes, bounds checks, clears overlays/smudges on MARK_DOWN and guards destructor-driven unmark. C++ MAP_CELL_W=128. Rust red_alert_template uses64 and empty value0 instead of128/65535; i16 cannot represent65535. Rust RA catalog omits ID400. No Rust code changed; tests/build/retail assets not executed.

Added six source guides (RA/TD TemplateTypes bodies, 6S-C-M, comparison, DEFINES.H, TEMPLATE.H); updated inventory, xref, roadmap, root/MAP_EDITOR/REDALERT indexes, TypeCatalog, TemplateType, Serialization-Contract, CDATA.CPP and TEMPLATE.CPP guides.

Inventory exact: 1,331 upstream paths. Statuses: Reviewed17, Partially reviewed122, Header reviewed21, Body reviewed70, Resource reviewed12, Inventory only1089; Rust-mapped0, Tested0, Complete0.


## Tranche 6T-A completed — complete Red Alert GamePlugin body audit

- Run-start target main was refreshed to `5b36f26b702086172721c311a97e81ed0140c52b`; target tree `356701e16ca090234d581ac22b8e6a75dba8da71`; complete recursive target tree contained 570 entries. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae` has a complete recursive tree of 1375 entries.
- Re-fetched inventory, roadmap, Rust cross-reference, root/MAP_EDITOR README, TypeCatalog-Contracts, Serialization-Contract, IGamePlugin guide and existing RA GamePlugin guide. Pinned RA GamePlugin blob `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57` matched the upstream tree and contains 1,774 lines.
- Read all 1,774 lines: movie list, static constructor, constructors, New, Load, complete LoadINI, Save, complete SaveINI, preview/JSON, Validate, property handlers, base-player update, LCW compression/decompression and IDisposable.
- Documented recognized load sections in exact order: Basic, Map, Steam, TeamTypes, Trigs, MapPack, Terrain, OverlayPack, Smudge, Units, Aircraft, Ships, Infantry, Structures, Base, Waypoints, CellTriggers, Briefing and enabled house sections. Documented writer sections, token layouts, packed flags, 18-token Trigs, collision diagnostics, validation limits, unknown-section preservation and MEG/PGM output.
- Traced MainForm plugin replacement/disposal, extension-based game detection, load exception handling, dirty-state reset after successful load/save and temporary preview generation.
- Confirmed MapPack type plane UInt16 then icon byte plane; null pair `0xFFFF/0xFF`; Clear ID0 is a real type. OverlayPack is one signed byte per cell with -1 empty. C# LCW decode ignores the header high-word decoded length and lacks exact final output-size validation; Rust raw decoder validates framing and exact sizes.
- Confirmed LoadINI calls BeginUpdate without finally-protected EndUpdate. Map.EndUpdate decrements updateCount and flushes only at zero, so thrown parse/codec errors can leave updates batched. Malformed numeric/index/short-payload paths can throw instead of returning diagnostics.
- Confirmed RA atlas null integration gap: `build_ra_terrain_atlas` collects raw IDs including `u16::MAX`, requests each catalog ICON set and maps every cell to Some; empty cells can reach `UnknownTemplateType(65535)`. Raw decoder sentinel preservation is correct; semantic normalization is missing. No runtime failure was executed.
- Advanced inventory path `CnCTDRAMapEditor/RedAlert/GamePlugin.cs` from Partially reviewed to Body reviewed. Updated inventory, xref, root/MAP_EDITOR indexes, IGamePlugin guide, TypeCatalog-Contracts, Serialization-Contract and roadmap. No Rust-mapped/Tested/Complete promotion.
- Inventory reconciliation remains exactly 1,331 pinned upstream paths. No Rust source changed; no tests, build, C# runtime, C++ build or retail assets were executed.

## Next priority — 6T-B: complete Tiberian Dawn GamePlugin body audit

1. Refresh main, commit/tree and both complete recursive trees; re-fetch inventory, roadmap, xref, READMEs and exact pinned TD GamePlugin source.
2. Read the entire `CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs` body. Inventory every member, INI section, paired BIN reader/writer, record schema, validation path, side effect and error.
3. Trace TD INI/BIN through shared INI helpers, Map model, binary helpers and MainForm. Preserve TD interleaved two-byte-per-cell records and `0xFF/0xFF` null pair; do not reuse RA plane-oriented MapPack.
4. Produce line-anchored TD/RA serializer comparison for every section, record token count, map payload, container, validation, exception and sidecar behavior.
5. Reconcile Rust TD decoder/atlas sentinel handling. Add and execute focused tests only when the Rust toolchain is available; keep retail scenario validation separate.
6. Continue .resx XML payload/use audits, designer control/event/disposal audits, Steamworks/native bindings, shared libraries and remaining engine systems.

## Persistent verification rules

- Reconcile all 1,331 inventory path rows against the pinned upstream recursive blob tree every run.
- Keep Inventory only, Partially reviewed, Header reviewed, Body reviewed, Resource reviewed, Rust-mapped, Tested and Complete distinct. Documentation alone never promotes Rust-mapped, Tested or Complete.
- Commit from refreshed main using a base-tree update, current-head parent, `expected_sha` and `force=false`; verify ref, commit/tree, complete recursive target tree and every changed blob readback.

## Tranche 6T-B completed — complete Tiberian Dawn GamePlugin body audit

- Run-start main refreshed to `3b4c40bfb7127340bd8dbec8cad8472e3317e518`. Pinned TD GamePlugin blob `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`, 1,345 lines, read in full.
- Reviewed constructors/static registry, MOVIES_TD.MEG enumeration, New, INI/BIN and MEG/PGM dispatch, every LoadINI section, binary reader, Save, every SaveINI section, binary writer, preview/JSON, Validate, event handlers, base-player updates and IDisposable.
- TD binary is row-major interleaved type/icon bytes, two bytes per cell, null FF/FF. It differs from RA UInt16 type plane + icon plane LCW MapPack. Unknown/theatre-incompatible types and invalid non-Clear icons become null; truncated reads throw; trailing bytes are not checked.
- TD INI sections and TeamTypes/Triggers schemas differ from RA. TD has no Ships section. TD SaveINI writes Steam for PGM, unlike RA.
- LoadINI has BeginUpdate without finally-protected EndUpdate. Malformed numeric/index operations can escape; malformed Smudge token counts silently skip. These are source observations, not executed runtime failures.
- Advanced `CnCTDRAMapEditor/TiberianDawn/GamePlugin.cs` from Partially reviewed to Body reviewed. Inventory, xref, indexes and serialization contract updated. Rust-mapped/Tested/Complete remain unchanged.
- No Rust source, tests, C# runtime, C++ build or retail assets changed/executed.

## Next priority — 6T-C: line-anchored TD/RA serializer comparison and shared model contracts

1. Refresh main and both recursive trees; re-fetch both plugin bodies and all current guides.
2. Compare every INI section, token count/order, defaults, diagnostics, occupancy ordering, validation and archive/sidecar behavior.
3. Audit shared `Utility/INI.cs`, `Model/Map.cs`, `Model/MapMetrics.cs`, `Model/Template.cs`, `Model/Overlay.cs`, `Model/Smudge.cs`, `Model/Terrain.cs`, `Model/InfantryGroup.cs` and `Model/Building.cs` bodies where not fully reviewed.
4. Trace MainForm preview/bitmap ownership and plugin disposal on success/failure paths.
5. Specify raw TD FF/FF and RA FFFF/FF semantic normalization at Rust atlas boundaries; execute focused tests only when toolchain is available.
6. Continue .resx payload/use and designer control/event/resource/disposal audits, Steamworks/native integration and remaining engine files.


## Tranche 6T-C-A — shared INI codec and placed-model contracts (completed)

- Refreshed main: fc11e052984928e07e497b08f7e31505f0e01203; commit tree dee75105d3f544ebc68148dce31e2c13113f7135. Target recursive tree: 570 entries, truncated=false; pinned upstream recursive tree: 1,375 entries, truncated=false.
- Read complete pinned CnCTDRAMapEditor/Utility/INI.cs (blob 644962ee1633100acb4e1c9e5733b480f8bdaa9d), including INIHelpers, ordered key/section collections, document parsing/formatting, INIDiff/INISectionDiff, NonSerializedINIKeyAttribute, and reflection ParseSection/WriteSection overloads.
- Lexical rules: section regex accepts a bracketed name after leading whitespace; key regex captures text before first '=' and truncates value at first semicolon; full-line #/; comments are skipped only by document Parse after a section is active. Lines before the first section are ignored. Duplicate section headers reuse the existing section; duplicate keys overwrite in the case-insensitive OrderedDictionary. Output preserves insertion order, uses Environment.NewLine and ends with a newline.
- Reflection codec: public instance writable properties are parsed; public readable properties are written; NonSerializedINIKey excludes either direction. TypeDescriptor converters receive supplied context. Parse catches FormatException only and has a bool yes/no fallback; unsupported conversions are skipped, while other converter/property errors propagate. Write emits value types and non-null reference values.
- Diff finding: section/key comparisons suppress identical entries. INIDiff initializes sectionDiffs with OrdinalIgnoreCase, then replaces it with a LINQ ToDictionary result using the default comparer. Later lookup can therefore become case-sensitive. This source inconsistency is documented for regression coverage; it was not executed.
- Read complete compact bodies for MapSection, SteamSection, Template, Overlay, Smudge and Terrain. MapSection/SteamSection/Template/Overlay/Smudge were already Body reviewed; Terrain advanced from legacy Reviewed to Body reviewed. MapSection converter falls back to first theatre when a supplied name does not match. Template is one-cell occupancy; multi-cell footprint belongs to TemplateType.IconMask. Overlay occupancy delegates to OverlayType. Smudge is a data record, not an occupier. Terrain implements overlapper and occupier, exposes trigger/tint and clone/notifications; Clone copies Type/Icon/Trigger but not Tint.
- Rust cross-check: MapDocument CellLayers stores optional numeric IDs and a logical template icon byte; no ordered INI document/reflection codec, SteamSection, typed placed Overlay/Smudge/Terrain instances, or equivalent notification/converter contract was found. Raw TD/RA binary decoders are not the INI serializer. No Rust code changed and no tests were executed.
- Inventory advances: Utility/INI.cs Partially reviewed → Body reviewed; Model/Terrain.cs legacy Reviewed → Body reviewed. Recomputed status totals from 1,331 path rows: Inventory only 1,089; Partially reviewed 119; Header reviewed 21; Body reviewed 74; Resource reviewed 12; Legacy Reviewed 16; Rust-mapped 0; Tested 0; Complete 0.
- Added complete INI and Terrain guides; updated inventory, Rust cross-reference, roadmap, root README, MAP_EDITOR README and Serialization-Contract. Map.cs remains open: only theatre initialization and update/derived-layer excerpts were inspected, not its complete body.

## Next priority — 6T-C-B: Map aggregate and metrics

1. Refresh target main/tree and pinned upstream tree; fetch complete Map.cs, CellMetrics.cs, CellGrid.cs, OccupierSet.cs and OverlapperSet.cs at the pinned commit.
2. Document Map collections, constructor initialization order, BeginUpdate/EndUpdate nesting, invalidation queues, derived resource/wall overlays, overlap index rebuild, bib lifecycle, clone behavior, bounds and preview generation.
3. Trace MapContext/MapSection and collection events/callers; distinguish editor model coordinates from engine map storage.
4. Compare with Rust MapDocument and map-editor-model; do not promote to Rust-mapped without concrete implementation.
5. Then audit MainForm lifecycle/preview ownership and finish shared model records before resx/designer and Steamworks/native passes.


## Tranche 6T-C-B — Map aggregate and spatial contracts reconciled (completed)

- Refreshed target main at `50c1ce08b3fa2102bbb15e670fd5b655dc6162ae`; re-fetched the inventory, Rust cross-reference, roadmap and both indexes. Re-fetched pinned upstream `Map.cs`, `CellMetrics.cs`, `CellGrid.cs`, `OccupierSet.cs` and `OverlapperSet.cs`; their source blob SHAs match the existing per-file guides.
- Re-read the complete source guides and cross-checked their claims against the pinned bodies. All five paths are already Body reviewed in the inventory; no artificial status promotion was made. Map aggregate, constructor/subscription order, nested update counter, derived resource/wall icon refresh, overlapper rebuild, bib lifecycle, mixed clone semantics and preview path are documented. CellMetrics, CellGrid, OccupierSet and OverlapperSet contracts and Rust gaps are documented individually.
- Confirmed current Rust `MapDocument` is a flat Vec<CellLayers> with waypoints; `CellMetrics` is a partial concrete geometry port. There is no typed Map aggregate, generic evented CellGrid, mask occupancy index, overlap closure, update transaction, bib ownership or derived resource/wall icon engine. Existing source-level tests are not evidence of execution in this audit.
- Important source edge contracts retained: C# CellGrid.CopyTo compares only total Length, not dimensions; OccupierSet masks extend only down/right from an anchor and Clear emits one Cleared event rather than per-object removal; OverlapperSet closure is transitive and does not clip to map bounds; Map.Clone shares many object references and omits resource multipliers; EndUpdate can underflow and Map.Update lacks try/finally.
- No source inventory status changed in this reconciliation because the five files were already Body reviewed. No Rust source changed and no tests were run.

## Tranche 6T-D-A — MainForm coordinator body (completed)

- Run-start main was refreshed via the repository commit history: `50c1ce08b3fa2102bbb15e670fd5b655dc6162ae`. The supplied historical checkpoint was not used as the branch head. The complete pinned upstream MainForm.cs was fetched at `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`: blob `9ad747826f6641ef3075462ba259e7788d59559d`, 50,213 characters, 1,416 lines.
- Read the complete code-behind in bounded line ranges. Reviewed ToolType flags, active/available tool state, static/instance initialization, 500 ms Steam timer, keyboard shortcuts, undo/redo, new/open/save/export, settings dialogs, trigger replacement, status-bar hit testing, extension/game detection, plugin construction/disposal, tool/dialog construction, theatre filters, layer visibility, developer preview, Steam publish and form close/save prompting.
- Source-derived findings: PromptSaveMap treats Yes as success without checking whether Save/Save As actually completed; failed non-DEVELOPER LoadFile returns false after disposing the old plugin but does not dispose the newly constructed failed plugin; SaveFile warns on MaxMapSize but still clears Dirty and returns true; MEG export ignores plugin.Save's bool; developer batch preview lacks per-file finally/disposal protection; publish always invokes Save after SteamDialog closes, regardless of DialogResult. These are source observations, not reproduced runtime failures.
- Promoted `CnCTDRAMapEditor/MainForm.cs` from Partially reviewed to Body reviewed. MainForm.Designer.cs, resources and UI runtime validation remain separate.
- Updated the MainForm guide, inventory, roadmap and root/MAP_EDITOR indexes. Status counts recomputed from all 1,331 inventory path rows: Inventory only 1,089; Partially reviewed 118; Header reviewed 21; Body reviewed 75; Resource reviewed 12; Legacy Reviewed 16; Rust-mapped 0; Tested 0; Complete 0.
- No Rust code changed; no C# UI, Rust build/test or Steam runtime validation was executed.

## Next priority — 6U-A: MainForm designer and resource audit

1. Fetch pinned `MainForm.Designer.cs` and `MainForm.resx`; inspect every control field, InitializeComponent construction, layout/property values, event hookup, component disposal and resource-manager lookup.
2. Parse .resx XML exactly: resheaders, data names, types, mimetypes, payload sizes/encoding, metadata and linked designer use. Do not infer resource content from keys.
3. Trace each generated event hookup back to the now Body-reviewed MainForm.cs handlers; identify designer-only events and controls with no code-behind behavior.
4. Reconcile the MainForm inventory rows and status counts from all 1,331 path rows. Keep designer Header reviewed/Body reviewed and Resource reviewed separate.
5. Continue Settings.Designer/Settings.resx and remaining dialogs/controls in bounded batches, then Steamworks/native integration and shared libraries.


## Tranche 6U-A — MainForm designer, resources and settings (completed)

- Refreshed actual target `main`: `11c1ff5c9dcac56c67e6ec98998265539c90ff7c`; commit tree `e8891be6ca3da3da1c1f817232b06f418a9f0410`. Recursive target tree: 570 entries, `truncated=false`. Pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`, tree `04a18029c7f15ec50860ec4a01848904500d7f3c`; recursive upstream tree: 1,375 entries, `truncated=false`.
- Re-fetched inventory, Rust cross-reference, roadmap and both indexes. Inspected pinned MainForm.Designer.cs (blob `b82bbdef4aac97ba84efcfd3fa7f37768f279072`, 661 lines), MainForm.resx (blob `91a5d50614cc766c0d5f5214ae838d3dc75a3892`), Settings.Designer.cs (blob `82df2e01a334bf61cac61bfc030865689fc66469`) and Settings.settings (blob `68b48b45cc08678ea33806e2d47ef40f91309bf4`).
- MainForm designer: documented generated component lifecycle, full menu/toolbar/status/map-panel control tree, properties, all event hooks and disposal. MainForm remains Header reviewed; code-behind is separately Body reviewed.
- MainForm.resx: four actual resheaders, one System.Drawing assembly alias, four Point tray-location metadata records and twelve actual data payloads: eleven toolbar Bitmap payloads and one form Icon. The four generic Name1/Color1/Bitmap1/Icon1 examples occur only inside an XML comment and are not resources. Toolbar payload values are 832 base64 characters each; form icon payload is 524,308 characters. All twelve designer lookups traced. Payloads were not decoded or visually verified.
- Settings: generated synchronized singleton exposes Quality (Int32, application scope, default 2), ToolDialogPosition (Point, user scope, default 0,0), ShowInviteWarning (Boolean, user scope, default true). Settings XML matches. MapPanel reads Quality; GenericToolDialog restores position and synchronously calls Settings.Save() on every move. ShowInviteWarning call site remains unresolved in this bounded pass. No Settings.resx exists in the pinned tree.
- Rust requirement: typed preference storage and serialized/debounced asynchronous writes; do not persist every pointer-move synchronously. Keep UI layout semantics separate from format/model code. No Rust source changed and no UI/resource/settings tests were executed.
- Inventory promotions: MainForm.Designer.cs Inventory only → Header reviewed; MainForm.resx Inventory only → Resource reviewed; Settings.Designer.cs Inventory only → Body reviewed; Settings.settings Inventory only → Resource reviewed. Recomputed totals from 1,331 path rows: Inventory only 1,085; Partially reviewed 118; Header reviewed 22; Body reviewed 76; Resource reviewed 14; Legacy Reviewed 16; Rust-mapped/Tested/Complete 0.
- Added MainForm designer, MainForm resource and settings contract guides; updated inventory, Rust cross-reference, this roadmap and both indexes. MainForm.resx binary assets were not decoded/visually compared; ShowInviteWarning consumer remains open.

## Next priority — 6U-B: dialog/control designer and resource tranches

1. Refresh main/tree and pinned upstream tree, inventory, roadmap and indexes.
2. Finish paired designer + resx passes for ErrorMessageBox, InviteMessageBox, MapSettingsDialog, NewMapDialog, TeamTypesDialog and TriggersDialog; inspect control trees, property values, event hooks and Dispose paths, then parse actual XML data/metadata and trace every resource lookup.
3. Resolve ShowInviteWarning consumer with whole-tree source tracing; inspect SteamworksUGC and Steam publishing callers.
4. Continue BasicSettings, BriefingSettings and PlayerSettings designer/resource/code-behind as complete units; distinguish shared identical resx files from unique resources.
5. Then continue remaining tool dialogs, Steamworks.NET/native interop, project/build files and shared libraries. Keep generated designer Header reviewed, resource Resource reviewed, and code-behind Body reviewed as separate evidence states.


## Tranche 6U-B-A — BasicSettings, BriefingSettings and PlayerSettings (completed)

- Run-start `main`: `b7aae0d2bf439c57726a58e172afc446d35ea5de`; commit tree `08976498e59aeb4131f8b54369753365859dc809`. The current target recursive tree and pinned upstream recursive tree were fetched before the batch; pinned upstream is `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.
- Fetched the inventory, Rust cross-reference, roadmap, both indexes, and all nine exact source/designer/ResX paths from the pinned upstream commit. Code and designer blob SHAs were captured in the three per-family guides.
- Body-reviewed BasicSettings.cs (81 lines): house/movie selector population, dynamic BasicSection bindings, TD BuildLevel versus RA BasePlayer/Win2–Win4 branches, and SinglePlayer enablement. Disabled fields retain values; no clearing/normalization is done.
- Body-reviewed BriefingSettings.cs (30 lines): the constructor binds briefingTxt.Text to Briefing; plugin parameter is unused; no local validation or text normalization exists.
- Body-reviewed PlayerSettings.cs (87 lines): PropertyTracker<House> bindings, variant-specific TD/RA controls, canonical map-house list ordering, initialization of existing AlliesMask selection before event subscription, and selection-index-to-bitmask handler. Found unused selectedIndices allocation and no explicit guard around legacy ally indices/bit width.
- Header-reviewed all three generated designers: BasicSettings (519 lines, two-column 17-row layout, single CheckedChanged event); BriefingSettings (76 lines, single text box); PlayerSettings (376 lines, ten-row player controls, MultiSimple allies list and Int32-max numeric limits). Designer disposal paths inspected.
- Parsed each ResX after removing XML comments. All three files are byte-identical (blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`); each has exactly four actual headers and zero actual data, metadata or assembly entries. The apparent Name1/Color1/Bitmap1/Icon1 records are examples inside the comment and are not resources. This corrects the common counting trap when scanning ResX with regex without stripping comments.
- Added three per-family guides and updated inventory, cross-reference, roadmap and both indexes. Inventory remains exactly 1,331 paths; recomputed status totals: Inventory only 1,081; Partially reviewed 113; Header reviewed 25; Body reviewed 79; Resource reviewed 17; Legacy Reviewed 16; Rust-mapped/Tested/Complete 0.
- Rust mapping remains absent for these UI controls. Port requirements: typed settings view models; variant capability gates; preserve disabled values; model allies as validated house-order bitsets; separate UI bindings from scenario serialization. No Rust code or tests changed/executed.

## Next priority — 6U-B-B: ErrorMessageBox and InviteMessageBox

1. Refresh `main`, target/upstream recursive trees, inventory, cross-reference, roadmap and indexes.
2. Audit each dialog code-behind and designer completely; inspect modal result/owner behavior, button event paths, copy/clipboard or exception display behavior, and component disposal.
3. Parse actual ResX XML after removing comments; trace all resource-manager lookups.
4. Then continue MapSettingsDialog and NewMapDialog as paired code/designer/resource families, followed by TeamTypesDialog and TriggersDialog.
5. Trace ShowInviteWarning through the whole pinned tree and finish Steamworks callback/publish ownership.


## Tranche 6U-B-C — MapSettingsDialog and NewMapDialog

- Target main at run start: 529f39f54dd7cbd429e5562a55b34fe7f4e3fc51; tree 2f125694ebb811316a3ec319207231ebfea318b2. Complete target recursive tree: 576 entries, not truncated. Pinned upstream f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae; tree 04a18029c7f15ec50860ec4a01848904500d7f3c; upstream recursive tree: 1,375 entries, not truncated.
- Audited full code-behind/designers: MapSettingsDialog.cs 48f35d3f51edc56c0226aaa6d11d4ce6157f1376, designer 1ff91b85c7c236e1b787c13e7c4af50c8a68c5d7; NewMapDialog.cs b433837270c2d1ba04d37b30b60083bbcd9d0904, designer 8c13b32a9be006cd82eaa789876538faf00b6ed9. Both ResX blobs are 1af7de150c99c12dd67a509fe57c10d63e4eeb04, four headers and no actual payload entries.
- MapSettingsDialog builds BASIC/BRIEFING and per-house nodes, initializes checks from House.Enabled, dynamically replaces the right panel and writes AfterCheck to the corresponding tracker. Non-player checkbox glyphs are hidden via TVITEM/TVM_SETITEM. Source leaks HGlobal memory in HideCheckBox and does not dispose the SolidBrush in DrawNode; Rust must not reproduce these leaks.
- NewMapDialog defaults to TD/slot 1. TD labels Desert/Temperate/Winter; RA labels Temperate/Snow/Interior. Variant changes relabel controls without resetting the selected slot. Getter returns selected label or null. MainForm caller blob 9ad747826f6641ef3075462ba259e7788d59559d shows OK-only flow: dispose old plugin, reset tile/texture managers, load variant team colors, construct TD/RA plugin, call New(theaterName), optionally set Author from Steam persona.
- Implemented NewMapSelection and TheaterSlot in map-editor-model/src/new_map.rs with four unit tests authored. Only selection semantics are mapped; frontend and MainForm lifecycle are not.
- Six inventory rows advanced: two code-behind Body reviewed, two designers Header reviewed, two ResX Resource reviewed. Totals: Inventory only 1,077; Partially reviewed 111; Header reviewed 27; Body reviewed 81; Resource reviewed 19; Legacy Reviewed 16; Rust-mapped/Tested/Complete 0.
- cargo, rustc and rustfmt are absent. Tests are authored but not executed; formatting, compilation, Clippy, GUI tests and retail validation are not claimed.

Next: audit TeamTypesDialog and TriggersDialog source, designers, resources and MainForm callers; compare transaction/commit semantics with Rust records and port a bounded model slice where source behavior is fully established.


## Tranche 6U-B-D — TeamTypesDialog and TriggersDialog (completed)

- Run-start main refreshed to f8821cbcb45dffc71220b122f4bb5474a8bceb54; commit tree 63f90b8e2d60bd4c1eff575f7b0fb32ee807930d; complete recursive target tree 577 entries, truncated=false. Pinned upstream f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae; recursive upstream tree 1,375 entries, truncated=false.
- Re-fetched inventory, cross-reference, roadmap, indexes, complete dialog code-behind/designers/ResX, TeamType.cs, Trigger.cs, IGamePlugin.cs and MainForm.cs. Six dialog blobs match the pinned upstream recursive tree.
- Read complete TeamTypesDialog.cs (505 lines), TriggersDialog.cs (511), both designers (713 and 687), and both ResX files after stripping XML comments. TeamType.cs and Trigger.cs were cross-checked; their inventory rows were already Body reviewed.
- TeamTypesDialog stages cloned TeamType graphs. Scalar bindings target clones; virtual class/mission grids use mock rows and RowValidated/CancelRowEdit/Delete handlers. TD hides trigger/waypoint/learning/mercenary controls; RA hides learning/mercenary. Name limits: TD 8, RA 23. Class counts clamp to byte 0..255; mission arguments parse Int32 or become zero. MainForm replaces Map.TeamTypes only after OK.
- TriggersDialog stages deep-cloned triggers. TD has one event/action and Action1.Team; RA has EventControl and two event/action pairs, with payload selectors for teams, houses, buildings, units, infantry, aircraft, triggers, waypoints and enum-backed media/weapon values. Name limits: TD 4, RA 23. RA Text Trigger action is constrained to 1..209.
- MainForm caller: TeamTypes OK clears and repopulates the map list with clones. Triggers OK computes old/new/same sets by exact Name joins; same-name replacement adds the new clone before removing the old object, raising ObservableCollection notifications in that order. Cancel leaves live collections unchanged. Dirty is set after OK. The join is case-sensitive despite Trigger.Equals(string) being case-insensitive.
- TeamTypes ResX: four headers, no data, five metadata entries (four Boolean UserAddedColumn=True and one Point tray location 17,17). Triggers ResX: four headers, no data, one Point tray location 17,17. Comment examples are not payloads. Designer trees, event hookups and component disposal inspected.
- Advanced six inventory rows: two code-behind Partially reviewed to Body reviewed; two designers Inventory only to Header reviewed; two ResX Inventory only to Resource reviewed. TeamType.cs and Trigger.cs remain Body reviewed. Recomputed from all 1,331 rows: Inventory only 1073; Partially reviewed 109; Header reviewed 29; Body reviewed 83; Resource reviewed 21; Legacy Reviewed 16; Rust-mapped 0; Tested 0; Complete 0.
- No Rust source changed. map-editor-model has no typed team/trigger records, staged edit transaction or variant trigger schema. Cargo/rustc/rustfmt and runtime validation were not executed; no tests are claimed.
- Port requirements: preserve nested clone isolation and order; model byte counts and signed 32-bit mission arguments; retain variant-specific trigger payloads and unknown codes; stage until OK; specify case-sensitive host diff and add-before-remove notifications. Empty catalogs can trigger First() failures, name-generator exhaustion is not rejected, and trigger action selectors use original-map snapshots; these are source risks, not reproduced failures.

## Next priority — 6U-B-E

1. Refresh both trees and all documentation inputs.
2. Audit ErrorMessageBox and InviteMessageBox code-behind, designers, ResX and callers; resolve ShowInviteWarning and clipboard/error display behavior.
3. Compare TeamTypes/Triggers UI fields with TD six-field and RA 18-token serializers using source fixtures; do not infer serializer parity from controls.
4. Continue remaining dialogs, controls, model records, Steamworks/native bindings, project/build files and shared libraries.
5. Start Rust typed scenario records only after field widths, variant semantics, mutation transactions and serializer round trips are specified.

- Follow-up detail from the complete caller/subscriber trace: Map.Triggers.CollectionChanged scans placed Buildings and clears unresolved Building.Trigger names (Map.cs line 667); MainForm's subscriber refreshes available tools (MainForm.cs line 1148). A case-only trigger rename can clear building references because the host diff removes the old name before adding the new spelling. Preserve and test this source behavior explicitly.


## Tranche 6U-B-E — ErrorMessageBox and InviteMessageBox (completed)

- Refreshed target main at `c78d857524acdbf077416e38b42c3339b3ada7ed`, tree `932b75040f588e6bc377afc7e9c6912388403d0d`; recursive target tree 578 entries, complete. Verified pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, complete (1,331 blobs).
- Re-read inventory, cross-reference, TODO, status, README, next-work and both recursive trees. Fetched all six dialog paths at the pinned commit; blob SHAs match the upstream tree.
- Body-reviewed ErrorMessageBox.cs (56 lines): Message setter assigns label text; Errors setter enumerates once through string.Join(Environment.NewLine, value); constructor initializes controls; Copy calls Clipboard.SetText(txtErrors.Text) directly. Clipboard exceptions are not caught. The Errors setter has no null guard.
- Header-reviewed ErrorMessageBox.Designer.cs (158 lines): one-column, three-row table layout; top message label; read-only multiline textbox with both scrollbars and WordWrap=false; right-to-left OK/Copy flow; OK is both AcceptButton and CancelButton with DialogResult.Cancel; Copy Click is wired; fixed dialog, centered on screen, not in taskbar; component container disposed before base Dispose.
- Body-reviewed InviteMessageBox.cs (39 lines): DontShowAgain reads checkbox state; constructor initializes controls; Load creates a resized SystemIcons.Information Icon using PictureBox dimensions, converts it to Bitmap, assigns Image, then disposes the temporary Icon via using. The assigned Bitmap is not explicitly disposed by code-behind; PictureBox/form ownership governs cleanup.
- Header-reviewed InviteMessageBox.Designer.cs (153 lines): top-down FlowLayoutPanel contains a nested horizontal flow panel, OK button (DialogResult.OK), unchecked opt-out checkbox, 32×32 PictureBox and fixed explanatory label. Accept/Cancel both use OK; Load event wired. The generated form/control name is CheckMessageBox despite class InviteMessageBox. Component disposal path inspected.
- Parsed both ResX XML documents after excluding comments: each has exactly four resheaders and zero data, metadata or assembly entries. Commented Name1/Color1/Bitmap1/Icon1 examples are not payloads. Both share blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`.
- MainForm.cs uses ErrorMessageBox only after plugin.Load returns a non-empty error sequence; it assigns Errors and calls ShowDialog. No Message assignment is made at this call site. Repository-wide code search did not find InviteMessageBox, ShowInviteWarning or DontShowThisAgain references. The form's invocation and persistence contract therefore remain unresolved; do not infer that checkbox state is saved.
- Advanced six inventory rows: two code-behind Body reviewed, two designers Header reviewed, two ResX Resource reviewed. Recomputed totals from all 1,331 upstream blob paths: Inventory only 1,071; Partially reviewed 105; Header reviewed 31; Body reviewed 85; Resource reviewed 23; Legacy Reviewed 16; Rust-mapped/Tested/Complete 0.
- Added combined per-dialog guide and updated inventory, Rust cross-reference, MAP_EDITOR README and this roadmap. No Rust source was changed: there is no proven InviteMessageBox caller/preference contract and no existing clipboard/UI host abstraction to integrate safely. Rust code, tests, formatting and Clippy were not executed. cargo/rustc/rustfmt availability was not checked in this remote-only run.
- Port requirements: represent error lines as ordered owned strings joined with platform-compatible line separators; isolate clipboard access behind a fallible host capability rather than synchronous UI coupling; preserve empty/error-list behavior explicitly. Model invite warning content and opt-out state, but defer persistence/invocation until a real source caller or product requirement is found.

## Next priority — 6U-B-F

1. Refresh both recursive trees and all inventory/index/roadmap inputs again.
2. Continue the remaining MapPanel invalidation/render callback contract, then ObjectProperties and PropertiesComboBox bodies/designers/resources; trace each MainForm/tool caller and event mutation.
3. Audit project/resource build metadata and remaining dialog resource payloads, then Steamworks/native boundaries.
4. Keep Rust mapping separate from documentation; only add host-neutral contracts where complete source behavior and integration ownership are established.
5. Resume typed team/trigger model and serializer work only after comparing the six-field TD and 18-token RA serializers and exact read/write behavior against existing records.


## Implementation tranche 6U-B-F.1 — MapPanel camera/navigation (2026-12-09)

- Refreshed target main at 484c9bc81cfbd567daa33e864ac20af2071342f4, tree 6a6b92518284372b20a684116fe86d0ba2f0f556, and verified the pinned upstream commit f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae. Both recursive trees were fetched completely with truncated=false (target 579 entries; upstream 1,375 entries / 1,331 file blobs).
- Re-read MapPanel.cs and its source guide, MapPanel.Designer.cs and MapPanel.resx. The body is 536 lines; the designer is component-only (component container, Dispose, InitializeComponent suspend/resume); the resource XML has four headers and one Boolean metadata entry $this.TrayLargeIcon=False.
- Implemented MapCamera in the existing crates/engine/rts-render/src/lib.rs and integrated it into MapCanvas. This ports positive configurable min/max zoom, step rounding, integer 1..8 default zoom, wheel-sign semantics, cursor-anchored zoom, aspect-fit camera bounds, per-axis clamp/centering, inverse map/screen transforms, middle-button panning, viewport clip, visible-cell culling, transformed selection and pointer-to-cell mapping.
- Updated the map editor frontend to render into the available viewport rather than a content-sized ScrollArea; the former cell-size slider is now explicitly labelled Cell size. Middle-button drag is the portable pan gesture; WinForms AutoScrollPosition is not copied.
- Added deterministic tests for affine transform round trips, anchored zoom, wheel sign/step/limits, invalid configuration, and clamped panning. These tests were added but **not executed** because this session has no mounted checkout and no cargo/rustc/rustfmt.
- Advanced MapPanel.cs from Partially reviewed to Body reviewed and MapPanel.Designer.cs from Partially reviewed to Header reviewed. Recomputed the 1,331-file inventory: Inventory only 1,071; Partially reviewed 103; Header reviewed 32; Body reviewed 86; Resource reviewed 23; Legacy Reviewed 16; Rust-mapped 0; Tested 0; Complete 0.
- This source path remains only partially ported: partial/full invalidation with Overlapper expansion, render event ordering, Quality behavior, FocusOnMouseEnter, map image ownership/replacement, developer overlap diagnostics and source-equivalent scroll events remain open. No UI parity, runtime compilation, tests, Clippy, formatting, or retail validation is claimed.

## Next implementation priority

1. Port the immutable full/partial invalidation batch and Overlapper expansion contract using an explicit model interface, then connect it to the egui repaint scheduler.
2. Add the ordered pre-render/map-image/post-render overlay lifecycle without allowing handler failure to leave stale invalidation or render state.
3. Audit and port ObjectProperties and PropertiesComboBox with exact Infantry/Unit/Building and TD/RA differences; do not add a property panel before its object models and change transactions exist.


## Implementation tranche 6U-B-F.2 — Team/trigger records and mission catalogues (2026-12-09)

- Refreshed target main at 26bb8c64f2ee27b7493bcae1c7dd60348a4cd07a and verified the pinned upstream baseline f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae.
- Re-read complete pinned source bodies for TeamType.cs (159 lines), Trigger.cs (155), TD/RA MissionTypes.cs (53/54), TD/RA TeamMissionTypes.cs (43/48), Map.cs collection initialization/cleanup and MainForm.cs TeamTypes/Triggers OK handlers.
- Added team_type.rs: TeamType/TeamTypeClass/TeamTypeMission; nullable names/house, all flags, exact i32/u8 widths, default trigger "None", stable catalog-name references for ITechnoType/HouseType, ordered lists, recursive Clone and separate case-insensitive matches_name.
- Added trigger.rs: source-spelled TriggerPersistantType, TriggerMultiStyleType, signed i64 event/action payloads, nullable text fields, distinct two event/action pairs, "None" initializers, private nested-object replacement with mutable nested accessors, deep Clone and case-insensitive UI name matching.
- Added mission_catalogs.rs: four exact ordered static catalogues (TD object 22, RA object 23, TD team 12, RA team 17) and variant selection functions. RA-only object missions QMove/Harmless and RA-only team commands remain distinct.
- Integrated team and trigger vectors into MapDocument. replace_team_types is an accepted-dialog replace-all boundary. replace_triggers reproduces MainForm's exact, case-sensitive name join and sequence: old-only removals, new-only additions, then same-name additions before old-reference removals; indexed deltas are returned for future collection observers.
- Updated editor JSON interchange to v2 and retained v1 loading with absent team/trigger arrays defaulting empty. This is the application's JSON interchange only; it does not claim TD BIN/INI or RA INI/Trigs serializer parity.
- Added deterministic tests for model defaults, clone isolation, mission catalogue counts/variant differences, trigger collection event order and JSON v1/v2 behavior. Test definitions were added but not executed (no checkout or Rust toolchain available).
- Advanced six inventory rows to Rust-mapped: TeamType.cs, Trigger.cs, four TD/RA mission catalogue files. Recomputed counts: Inventory only 1,067; Partially reviewed 103; Header reviewed 32; Body reviewed 84; Resource reviewed 23; Legacy Reviewed 16; Rust-mapped 6; Tested 0; Complete 0 (1,331 total).
- Remaining gaps: source TeamTypesDialog and TriggersDialog UI/virtual row semantics; TD TeamTypes and Triggers serializers; RA TeamTypes and 18-token Trigs serializer; trigger payload interpretation for each variant; MainForm dirty/commit host; Map.Triggers_CollectionChanged cleanup of placed Building.Trigger references; real scenario round-trip tests.

## Next implementation tranche

1. Audit and port TD TeamTypes and Triggers section parsing/writing separately from RA TeamTypes and 18-token Trigs parsing/writing; retain unrecognized values and parse errors exactly.
2. Add typed placed Building references, then connect trigger collection notifications to the source's Building.Trigger reset rule (do not clear CellTrigger or TeamType.Trigger fields; Map.cs does not do so).
3. Implement the staged TeamTypesDialog/TriggersDialog commands and virtual row edit/cancel behavior against the new typed models.
4. Continue 6U-B-F MapPanel invalidation/render callbacks, then ObjectProperties/PropertiesComboBox.


## Implementation tranche 6U-B-F.3 — TD/RA TeamTypes and trigger row codecs (2026-12-09)

- Re-read complete TD/RA EventTypes.cs and ActionTypes.cs, comparing every public constant, reflected field order, literal/non-readonly/string filter and GetTypes return. Pinned source blobs: TD events d2e94b5305ddb18d534e4cfc028d4308aa2a90f4; TD actions 1abac72f4972a04c79dafed5bd1ae1ec36a4706c; RA events 25c4944256eb4e4bbdf7e9d3b23e86080373dd08; RA actions 2bb272e1e56d617f1326dbfce2ca85b636ba9d4b.
- Re-read TD and RA GamePlugin TeamTypes, Triggers/Trigs parsing/writing and RA legacy event/action normalization. Compared index fallback and TeamType/Trigger string-comparison behavior.
- Added catalogs: TD 17 events/18 actions, RA 33 events/37 actions. The RA ActionTypes empty-string entry at index 14 is preserved because Trigs indexes depend on it.
- Added team_trigger_codec.rs: TD TeamTypes and six-field Triggers reader/writer; RA TeamTypes and strict 18-token Trigs reader/writer; ignored-reader/derived-writer ActionControl behavior; delayed RA team/trigger reference resolution; unknown enum integer preservation; all source low-byte union masks; Text Trigger 1..209 clamp; class/mission caps 5/20; malformed-pair and unknown-techno diagnostics; typed numeric errors.
- Added MapDocument load/encode methods with variant matching. Parsing builds a complete staged result before replacing collections; malformed numeric input leaves the previous map state unchanged.
- Added deterministic tests for TD/RA rows, RA index fallback, normalization, unknown enums, row shape, MapDocument atomicity and variant mismatch. Tests were added, not run. This session has no checkout or cargo/rustc/rustfmt.
- Four static catalog source paths advanced to Rust-mapped. GamePlugin.cs remains Body reviewed because only two sections per file are ported. Counts: Inventory only 1,063; Partially reviewed 103; Header reviewed 32; Body reviewed 84; Resource reviewed 23; Legacy Reviewed 16; Rust-mapped 10; Tested 0; Complete 0 (1,331 total).
- Remaining: full INI section extraction/writing and plugin lifecycle; other scenario sections; Building.Trigger cleanup; staged dialogs; full UI; retail fixture parity verification.

## Next bounded tranche

1. Integrate row codecs into the existing ordered INI parser/writer after auditing duplicate keys, case, whitespace, comments, and round-trip behavior.
2. Add typed placed Building.Trigger references and source-exact cleanup when the last exact case-sensitive trigger name disappears. Do not clear TeamType.Trigger or CellTrigger.
3. Continue MapPanel invalidation/render callbacks, then ObjectProperties/PropertiesComboBox and TeamTypesDialog/TriggersDialog.


## Implementation tranche 6U-B-F.4 — ordered INI document primitives (2026-12-09)

- Refreshed target main at `b764a06923b6f8c912f2f54d659306850c5d7ff9`, commit tree `9ae73bc7a615488e9baca07ad7637935095cf366`; fetched the complete recursive target tree (578 entries, truncated=false) and pinned upstream recursive tree (1,375 entries, truncated=false; 1,331 blobs). Re-read current inventory, roadmap, Rust cross-reference and index.
- Fetched the complete pinned `CnCTDRAMapEditor/Utility/INI.cs` body (18,330 bytes; blob `644962ee1633100acb4e1c9e5733b480f8bdaa9d`). Inspected all ordered collection operations, parser regex behavior, encoding, diff constructors/formatting, TypeDescriptor conversion, bool yes/no fallback, and NonSerializedINIKey handling.
- Confirmed lexical source behavior: section regex accepts leading whitespace and text after closing bracket; key regex accepts leading whitespace, trims whitespace before '=', and captures value through but excluding first semicolon without trimming; comments are skipped only after a section exists; preamble is ignored; duplicate sections merge case-insensitively; duplicate keys replace values without changing insertion order/spelling.
- Added `crates/map-editor-model/src/ini_document.rs`: ordered case-insensitive section/key collections, add/remove/extract, repeated-section merge, lexical parser and deterministic encoder. Added five unit tests for ordering/case replacement, preamble/comments/repeated sections, value whitespace/semicolon, permissive section headers, and extraction/removal. Registered the module in the existing crate.
- Updated the inventory note, Rust cross-reference, README and roadmap. The source inventory row remains Body reviewed, not Rust-mapped: reflection-based TypeDescriptor conversion, NonSerializedINIKey, INIDiff/INISectionDiff, and GamePlugin integration remain incomplete.
- No Rust tests, cargo check, rustfmt or Clippy were executed: this remote GitHub-only run has no mounted checkout/toolchain execution. No test pass is claimed.
- Next: port the complete INIDiff/INISectionDiff semantics (including source dictionary ordering and comparer behavior), then add explicit typed conversion adapters for scenario records; integrate INI document extraction/encoding into TD and RA plugin paths only after their section lifecycle and duplicate/unknown-section behavior are fully reconciled.


## Implementation tranche 6U-B-F.5 — INIDiff and INISectionDiff (2026-12-09)

- Refreshed main: 3b75e07508c499011d1bf98b423d1495ec6ba6b9; commit tree ad25d88e6c7f40a9969855127b78c2aeeb9aa788; recursive target tree 589 entries, complete. Re-verified pinned upstream commit f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae, tree 04a18029c7f15ec50860ec4a01848904500d7f3c; recursive upstream tree 1,375 entries, complete.
- Re-read the full pinned CnCTDRAMapEditor/Utility/INI.cs body (blob 644962ee1633100acb4e1c9e5733b480f8bdaa9d) and current Rust INI module plus inventory, cross-reference, index and project roadmap.
- Implemented source INIDiffType numeric values, section/key Added/Removed/Updated classification, unchanged-key filtering, left-first/right-only section ordering, source prefixes and indented formatting in crates/map-editor-model/src/ini_document.rs.
- Preserved the source comparer behavior: key-diff lookup is case-sensitive; INIDiff's final LINQ ToDictionary loses its initially configured OrdinalIgnoreCase comparer, so final section lookup is also case-sensitive. This quirk is explicitly regression-tested in authored tests rather than silently normalized.
- Added four deterministic tests for key classifications, section add/remove/unchanged behavior, case-sensitive lookup, and diff formatting. Tests have not been run.
- The inventory row remains Body reviewed, not Rust-mapped: TypeDescriptor/PropertyDescriptor conversion, contextual converters, NonSerializedINIKeyAttribute, and TD/RA GamePlugin lifecycle integration remain unimplemented. No source status transition is claimed.
- No cargo/rustc/rustfmt, compilation, tests, formatting, Clippy, or retail asset validation ran in this remote GitHub-only run.

## Next bounded tranche — 6U-B-F.6

1. Audit INI.ParseSection/WriteSection conversion behavior against actual SteamSection and MapSection property metadata, including converters, default values, nullability and context-sensitive map references.
2. Implement explicit typed conversion adapters in Rust without inventing runtime reflection; preserve unsupported-property omission, bool yes/no fallback, nonserialized fields and error distinctions.
3. Trace both GamePlugin INI section extraction/retention and serializer call chains before integrating scenario read/write. Preserve unknown sections and section order.
4. Do not advance the source inventory row to Rust-mapped until all applicable INI source responsibilities are concretely mapped; do not mark Tested/Complete without executed commands and differential fixtures.


## Audit tranche 6U-B-F.6 — typed INI conversion and MapContext (completed source audit)

- Run-start target main refreshed to `d428b269cbae7aa0d33a71a4b303efff1201e3fc`; complete recursive target tree: 589 entries, `truncated=false`. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; complete recursive upstream tree: 1,375 entries, `truncated=false`, containing 1,331 blobs. The supplied 480eb checkpoint and older 3b75 checkpoint were not current.
- Re-fetched current inventory, roadmap, Rust cross-reference and both indexes. Inventory contains exactly 1,331 source-path bullets; recomputed status counts: Inventory only 1,067; Partially reviewed 103; Header reviewed 32; Body reviewed 84; Resource reviewed 23; legacy Reviewed 16; Rust-mapped 6; Tested 0; Complete 0.
- Re-read pinned INI.cs reflection bridge, MapSection.cs, SteamSection.cs, TD GamePlugin and RA GamePlugin. Source blob SHAs: INI 644962ee1633100acb4e1c9e5733b480f8bdaa9d; MapSection 26859015b37286681ea444f1371131afc7e295ee; SteamSection c264012f2a441a06b8e157d91d68b2f10eaf2822; TD GamePlugin ae24699eb1e213ad19ba09f55e50f42aa1a809dc; RA GamePlugin c7e4f0ef32ceb50c7e31676f98cf01ca62179e57.
- Documented ParseSection public-setter filtering, descriptor converter precedence, context-aware CanConvertFrom, present-key-only assignment, FormatException-only bool yes/no fallback, and NonSerializedINIKey exclusion. Documented WriteSection public-getter filtering, value-type/non-null gate, converter gate, omission of null references, no DefaultValueAttribute suppression and no clearing of existing keys.
- Audited MapContext and call-site differences: TD load uses FractionalPercentages=false; RA load uses true; inspected Basic/Map/Steam calls and house parsing. Both save paths use false for Basic/Map/Steam; RA house write passes true. MapContext.GetService returns null; OnComponentChanging returns true; OnComponentChanged is empty.
- Audited MapSection X/Y/Width/Height Int32 defaults, nullable Theater, synchronous change-only PropertyChanged notification and TheaterTypeConverter's MapContext gate, name lookup and first-theatre fallback (no empty-list guard). Audited SteamSection's three nullable strings, public-visibility default and UInt64 PublishedFileId; Steamworks enum numeric mapping remains binding-specific.
- Traced TD/RA LoadINI: Basic, Map and Steam are extracted then parsed; both parse named house sections; TD additionally extracts Briefing and converts @ to/from newlines. Both assign remaining INI sections to extraSections. SaveINI re-adds extraSections before overlaying Basic/Map and conditionally Steam (not PGM). This is required unknown-section retention behavior; collection duplicate semantics/order must be ported explicitly.
- Added `MAP_EDITOR/Utility/INI-Section-Conversion-6U-B-F.6.md`; updated inventory note, Rust cross-reference, root README, MAP_EDITOR README and roadmap. MapSection/SteamSection/INI remain Body reviewed; no inventory status was promoted by documentation alone.
- Rust module remains lexical document + diff only. No Rust code changed, no tests or cargo/rustc/rustfmt/Clippy executed, and no scenario/retail parity is claimed.

## Next bounded implementation tranche — 6U-B-F.7

1. Inspect exact Rust MapDocument fields, existing scenario codec boundaries and current INI API at the refreshed main head.
2. Implement explicit typed codecs for BasicSection, MapSection and SteamSection, preserving TD/RA context differences and exact field widths/defaults.
3. Add an ordered unknown-section retention container and prove Extract/AddRange duplicate/order behavior with source-derived tests.
4. Inspect every converter used by BasicSection and house records before adding their codecs; do not claim a generic reflection replacement based only on MapSection/SteamSection.
5. Add differential fixtures for missing keys, null strings, default-valued fields, invalid booleans, unknown theatres, u64 PublishedFileId and unknown-section round trips. Execute only when a Rust toolchain/checkout is available; otherwise record commands as not run.


## Audit tranche 6U-B-F.7 — shared BasicSection and scalar converters (completed source review)

- Run-start target main refreshed: `c194eec71e1f664fa432ca56fb01f74cf8c0d23d`; target tree `3e643136d3294e9c217b22b1c71affeebb3aee7b`; recursive target tree 590 entries, complete (`truncated=false`). Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive tree 1,375 entries, complete. The supplied historical checkpoint was not current.
- Re-fetched inventory, roadmap, cross-reference, root README and MAP_EDITOR README. The inventory contains 1,331 status-bearing source path rows; recomputed counts: Inventory only 1,067; Partially reviewed 103; Header reviewed 32; Body reviewed 84; Resource reviewed 23; legacy Reviewed 16; Rust-mapped 6; Tested 0; Complete 0.
- Fetched complete pinned `CnCTDRAMapEditor/Model/BasicSection.cs` body; source blob `570b41ed1a60a537a86a8f29b551dda787365f79` matched the pinned upstream recursive tree. Inspected BooleanTypeConverter, PercentageTypeConverter, every BasicSection property/backing field/attribute, SetField and PropertyChanged dispatch.
- Promoted only the shared `Model/BasicSection.cs` inventory row from legacy Reviewed to Body reviewed. Variant-specific `TiberianDawn/BasicSection.cs` and `RedAlert/BasicSection.cs` remain Inventory only; they were not conflated with the shared model.
- Key findings: PercentageTypeConverter is MapContext-gated and parses fractional decimal strings only when they contain a period; it multiplies by 100 then casts to Int32. ConvertTo fractional path uses decimal `ToString("D2")`, whose exact runtime result requires a .NET differential test. BooleanTypeConverter accepts only first-character T/Y/1 as true and otherwise false, but this class's properties do not attach it via TypeConverterAttribute; actual usages must be searched. BasicSection attaches PercentageTypeConverter only to CarryOverCap, CarryOverMoney and Percent. BasePlayer has NonSerializedINIKey; DefaultValue attributes are not consulted by the generic writer. SetField suppresses equal assignments and synchronously invokes subscribers; subscriber exceptions are not caught.
- Added [BasicSection and INI scalar converters — 6U-B-F.7](MAP_EDITOR/Utility/BasicSection-INI-Scalar-Converters-6U-B-F.7.md); updated inventory, Rust cross-reference, root README, MAP_EDITOR README and this roadmap.
- No Rust code changed and no tests/compilation/formatting/Clippy/.NET runtime/retail fixture executed. The Rust INI document layer remains lexical/diff only; no BasicSection Rust mapping is claimed.

## Next bounded tranche — 6U-B-F.8

1. Inspect both variant-specific BasicSection.cs files independently and compare declarations/attributes against the shared model.
2. Search all pinned source references to BooleanTypeConverter, PercentageTypeConverter, SetDefault and every BasicSection property; inspect extension methods and call sites.
3. Re-read exact TD/RA LoadINI/SaveINI Basic-section call sites and establish actual culture/runtime settings.
4. Audit all converters used by house and BasicSettings fields before implementing codecs; distinguish conversion returning null from thrown exceptions.
5. Build explicit typed Rust BasicSection codec only after those contracts are reconciled; add differential .NET fixtures for percentage `D2`, decimal culture, malformed/overflow values, bool first-character semantics and notification behavior.
6. Do not mark Rust-mapped or Tested without concrete implementation and executed tests.


## Audit tranche 6U-B-F.8 — TD/RA BasicSection extensions (completed source review)

- Refreshed the actual target head to `3aa840945d53f5e955385048953fb698f9a1327d` (the supplied older checkpoint is stale); fetched the commit and the five current documentation files. The base tree used for the documentation update is `64d11ddaeeb257fc65e170094915dd0cbbec27e1`. Pinned upstream remained `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.
- Fetched complete TD and RA variant BasicSection source bodies at the pinned upstream commit. TD blob `889c990be747cd037ee33c05f1bbb8f873c5a951`; RA blob `ba8ffef4fe38adcb4738b649c73a11fbe710f657`; shared base blob `570b41ed1a60a537a86a8f29b551dda787365f79`.
- TD derives shared BasicSection and adds only private Int32 backing field/public BuildLevel property with DefaultValue(99); no explicit constructor, initializer, converter, validation or clamp.
- RA derives shared BasicSection and adds three nullable string win fields (DefaultValue("x")) plus eleven bool flags (ToCarryOver, ToInherit, TimerInherit, EndOfGame, CivEvac, NoSpyPlane, SkipScore, OneTimeOnly, SkipMapSelect, TruckCrate, FillSilos). Each RA bool is explicitly decorated with BooleanTypeConverter and DefaultValue(false). This resolves the prior ambiguity: BooleanTypeConverter is actually consumed by these RA properties, not by shared SoloMission or TD BuildLevel.
- All variant setters use inherited SetField, preserving equality suppression and synchronous PropertyChanged dispatch. No constructor/field initializer means CLR zero/null defaults precede plugin SetDefault processing. DefaultValue attributes do not cause the audited generic INI writer to omit default values.
- Added per-variant comparison guide and updated inventory, cross-reference, root README, MAP_EDITOR README and this roadmap. Only the two variant rows advanced Inventory only -> Body reviewed. No Rust mapping/test status changed.
- No Rust toolchain/checkout or .NET runtime execution occurred; no tests, cargo check, rustfmt, Clippy, or retail validation are claimed.

## Next bounded tranche — 6U-B-F.9

1. Locate and inspect the exact extension method implementing SetDefault and every call site; fetch its containing source file body and dependencies.
2. Audit BasicSettings.cs plus designer/resource to reconcile UI bindings, disabled fields, and actual model defaults.
3. Trace exact TD/RA BasicSection LoadINI and SaveINI invocations, property descriptor selection, context flags, and runtime culture configuration.
4. Search every BooleanTypeConverter and PercentageTypeConverter attribute/reference in the pinned upstream source, including house/model types.
5. Only then implement a typed Rust BasicSection aggregate/codec with explicit TD/RA extensions and documented default initialization; add source-derived tests and .NET differential fixtures when runtimes are available.


## Audit tranche 6U-B-F.9 — ExtensionMethods and BasicSettings integration (completed source review)

- Refreshed actual `main`: `168a7d1a0357e85ecb684fb2715e5428f5b4a2e8`; commit tree `cd85d33e41bb989f87c31bd6ced5d543e3f32ba3`. The supplied historical checkpoint is stale. Upstream pinned commit remains `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; its recursive tree contains 1,375 entries with `truncated=false`. Target recursive tree was refreshed before this batch; see verification record for final count.
- Fetched the complete pinned `CnCTDRAMapEditor/Utility/ExtensionMethods.cs` body (blob `d9b78fef43e456a4b377b50bf1e21b7e9dd23645`). Audited ToLinear(float/byte), ToSRGB(float), SetDefault, CopyTo, Rectangle.Points, Yield, ToHashSet, byte[]/string Split, GetAdjustedFont and Bitmap.Sharpen.
- `SetDefault<T>` reflects public instance properties with public setters, then applies each `DefaultValueAttribute.Value` using `PropertyInfo.SetValue`. It does not consult `NonSerializedINIKeyAttribute`, does not sort properties, does not catch reflection/conversion/setter exceptions, and invokes normal property setters. Thus inherited BasicSection properties participate, including BasePlayer even though that field is excluded from INI serialization. Both TD and RA GamePlugin constructors call SetDefault immediately after creating the variant BasicSection, before setting Player to the first house. The initialized defaults therefore flow through SetField and synchronous PropertyChanged events.
- `CopyTo<T>` enumerates public instance properties requiring public getter and setter, copies values via reflection, and does not use DefaultValueAttribute despite reading it into an unused local. It also uses setters, so notifications fire for changed properties. This is a source fact, not a recommendation to reproduce reflection order.
- Geometry/string/byte split methods are lazy iterators. Rectangle.Points enumerates y outer/x inner with exclusive Right/Bottom. Split(byte[], length) and Split(string, length) increment by length and have no explicit positive-length guard; zero or negative lengths can fail to make progress. Rust APIs should reject non-positive lengths rather than reproduce an unbounded iterator, while documenting this safety divergence.
- GetAdjustedFont searches maxSize down to minSize, constructs a new Font for each candidate, measures text, and accepts only when width > Convert.ToInt32(measured width). It throws ArgumentOutOfRangeException when minSize > maxSize; fonts allocated on unsuccessful iterations are not disposed in the source body. The final fallback returns a new min-size Font only when smallestOnFail, otherwise originalFont.
- Sharpen clones the bitmap, locks the clone as 24bpp RGB, copies bytes, applies the fixed 5x5 convolution to interior pixels, clamps channels to 0..255, writes pixels back, and unlocks. The loop nests filterY inside filterX but writes the destination pixel inside the outer filterX loop, so the output is repeatedly overwritten with partial accumulation; this exact control flow must be preserved or explicitly treated as a source defect, not silently corrected. Edge pixels remain clone originals. UnlockBits is not protected by finally if an exception occurs after LockBits.
- BasicSettings integration cross-check: constructor populates player/base choices from House names and movie choices from plugin.MovieTypes; binds shared fields; TD binds BuildLevel and hides Base/Win2-4; RA hides BuildLevel and binds BasePlayer/Win2-4. SinglePlayer checkbox controls enablement of Intro/Brief/Action/Win1-4/Lose selectors; initial enablement is set after binding and the CheckedChanged handler repeats the same assignment. BasicSettings designer is a 2-column/17-row TableLayoutPanel with one checkbox event hookup and component disposal. Its ResX has four resheaders and no actual data, metadata or assembly elements (schema examples are comments). These three BasicSettings paths were already correctly classified and were not promoted again.
- Promoted only `CnCTDRAMapEditor/Utility/ExtensionMethods.cs` from Inventory only to Body reviewed. Inventory remains 1,331 paths; status counts changed by -1 Inventory only, +1 Body reviewed. No Rust mapping or test status changed.
- No Rust source was changed and no Cargo/.NET runtime tests, compiler, rustfmt, Clippy or retail fixture were executed. The Rust default model/codec remains outstanding.
- Added the ExtensionMethods guide and updated inventory, cross-reference, root README, MAP_EDITOR README and this roadmap.

## Next bounded tranche — 6U-B-F.10

1. Trace the full TD and RA BasicSection property set through plugin construction, LoadINI, SaveINI and MainForm BasicSettings lifetime; include exact call-site context flags and exception boundaries.
2. Inspect the source-side project/runtime culture configuration and every TypeConverter consumer before implementing typed conversion.
3. Reconcile BasicSection default initialization with C# DefaultValueAttribute values and distinguish CLR zero/null defaults from SetDefault-applied values.
4. Implement concrete Rust TD/RA BasicSection records and explicit default constructors/codecs in the existing map-editor-model architecture; preserve the RA eleven bool flags and TD BuildLevel.
5. Add source-derived tests for default application, BasePlayer non-serialization, property change notification ordering, fractional percentage behavior and RA boolean first-character semantics. Execute only when the toolchain is available; otherwise record tests as unexecuted.


## Audit tranche 6U-B-F.10 — BasicSection load/save integration (completed call-chain audit)

- Refreshed actual `main` at `8b99671ddf0363b90351d5dc8a671fcd593cd705`; commit tree `85fd82beac5103edc57a9a97678d6dc758e2942a`. The complete target recursive tree was fetched (589 entries, not truncated) and the pinned upstream recursive tree was fetched (1,375 entries, not truncated). The supplied historical checkpoint is stale.
- Re-fetched inventory, this roadmap, Rust cross-reference, reference README and MAP_EDITOR README. Recomputed status counts from the inventory's 1,331 source-path rows: Reviewed=15, Partially reviewed=103, Header reviewed=32, Body reviewed=88, Resource reviewed=23, Inventory only=1064, Rust-mapped=6. No source status changed in this call-chain tranche; Rust-mapped/Tested/Complete remain 0.
- Re-read the exact TD and RA GamePlugin Basic load/save call sites and the complete shared INI ParseSection/WriteSection implementations. TD loads Basic with MapContext(false); RA loads Basic with MapContext(true). Both variants save Basic with MapContext(false). Both append extraSections before writing known sections; both omit Steam for PGM. RA overwrites Basic NewINIFormat with 3 after generic writing.
- TD canonicalizes Player after Basic parsing, falling back to first house. RA does the same and then derives BasePlayer from the canonical Player. Both plugin constructors call SetDefault and assign initial Player before constructing/subscribing the Map BasicSection change handler.
- INI ParseSection uses public setters, excludes NonSerializedINIKey, converts only present keys, and catches FormatException solely for generic Boolean yes/no fallback. WriteSection uses public getters, excludes NonSerializedINIKey, writes value types regardless of default and non-null reference values, and uses the property converter or type converter fallback.
- The inspected .NET Framework 4.6.2 project/App.config has no explicit culture override. Conversion call sites do not pass an explicit CultureInfo; effective TypeConverter culture remains a runtime/process context question and is not guessed here.
- Added [BasicSection scenario load/save integration — 6U-B-F.10](MAP_EDITOR/Utility/BasicSection-Load-Save-Integration-6U-B-F.10.md); updated inventory was re-read and reconciled but no status changed, plus Rust cross-reference, root reference README, MAP_EDITOR README and roadmap.
- No Rust source changed; no Cargo/.NET runtime tests, formatter, Clippy or retail fixture executed. No Rust-mapped/Tested/Complete promotion.

## Next bounded tranche — 6U-B-F.11

1. Locate and body-audit the concrete MapContext implementation and its service/provider methods; document the exact Map, GameType and FractionalPercentages contract.
2. Search and inspect every TypeConverter attached to BasicSection and adjacent scenario models, including all converter call sites.
3. Inspect the remainder of both LoadINI/SaveINI paths for BeginUpdate/EndUpdate, exceptions, partial state and unknown-section lifecycle.
4. Implement typed Rust BasicSection defaults/codecs only after the context contract is explicit; add TD/RA and PGM differential fixtures.
5. Execute Rust tests when a checkout/toolchain is available; otherwise keep Tested and Complete unchanged.


## Audit tranche 6U-B-F.11 — MapContext, update batching, and house allies codec (completed source review)

- Run-start branch refresh via GitHub commit search: latest main commit was `9612767062c0e6b57923e32559da5a3b17ee5685` (2026-12-14T20:05:04Z); its parent is the prior BasicSection audit commit. The earlier supplied 480eb checkpoint is stale. Re-fetched the 1,331-path inventory, roadmap, cross-reference, root README and MAP_EDITOR README from main. Pinned upstream remains `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.
- Fetched complete pinned source bodies for Model/Map.cs, Model/House.cs, Model/HouseType.cs, Utility/INI.cs, and both GamePlugin.cs files. Source blob identities are recorded in [the tranche guide](MAP_EDITOR/Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md).
- Located MapContext as a public class in Model/Map.cs implementing ITypeDescriptorContext. Its constructor assigns Instance=Map and the readonly FractionalPercentages flag; Container and PropertyDescriptor remain null; GetService returns null; OnComponentChanged is a no-op; OnComponentChanging returns true.
- Completed full House.cs body review. AlliesMask is a signed Int32 bitfield with checked Set/Clear IDs 0..31 and ascending bit enumeration. AlliesMaskTypeConverter is context-gated and maps mask bits to canonical HouseType names joined by commas; parsing splits commas, resolves HouseType.Equals(string) case-insensitively and silently ignores unknown names. House.Enabled is NonSerializedINIKey with DefaultValue(true); Allies uses the converter; MaxBuilding/MaxUnit default 150, Edge defaults North, Credits defaults 0; constructor seeds self-alliance.
- TD and RA LoadINI house-section parsing use MapContext(false) and MapContext(true), respectively; both SaveINI paths use MapContext(false). Present sections set House.Enabled=true; absent sections set false. Generic INI serialization excludes Enabled but includes Allies through its converter.
- Map.BeginUpdate increments updateCount; EndUpdate decrements and calls Update only at exactly zero. There is no unmatched-EndUpdate guard. LoadINI's normal path balances the calls, but the source body has no try/finally around the full parse; exceptions can leave the update depth elevated. Map.Update also lacks try/finally around updating=true and its queued derived-update work, so an exception may leave stale updating/pending state. These are source facts; the proposed Rust scoped guard is a deliberate safety improvement, not byte-for-byte reproduction of failure behavior.
- Promoted only CnCTDRAMapEditor/Model/House.cs from Partially reviewed to Body reviewed. Map.cs was already Body reviewed. Recomputed status counts from all 1,331 path rows: Inventory only 1,064; Partially reviewed 102; Header reviewed 32; Body reviewed 89; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 6; Tested 0; Complete 0. Total remains 1,331.
- Added [MapContext and house allies codec — 6U-B-F.11](MAP_EDITOR/Utility/MapContext-and-House-Allies-Codec-6U-B-F.11.md); updated inventory, Rust cross-reference, root README, MAP_EDITOR README and roadmap. Markdown link checks are limited to links touched in this batch; full recursive tree/path SHA verification is not exposed by the connector in this run.
- No Rust source changed; no Cargo/.NET tests, formatter, Clippy or retail scenario validation executed. No Rust-mapped/Tested/Complete promotion.

## Next bounded tranche — 6U-B-F.12

1. Trace every remaining TypeConverter attached to scenario records, especially house numeric/string properties and any converters on map/team/trigger types; distinguish converter null returns from thrown exceptions.
2. Audit the full TD and RA LoadINI error accumulation and partial-state behavior around BeginUpdate/EndUpdate, including all early returns and exception boundaries.
3. Inspect the MainForm load/save call sites and user-visible error handling to establish whether exceptions escape or are converted into ErrorMessageBox reports.
4. Define Rust scenario load transaction semantics: staged parse, diagnostics, commit/rollback policy, and RA/TD context; retain source-compatible successful-path behavior while avoiding stuck batch depth.
5. Implement and test typed House/AlliesMask codecs and scoped map-update batching in existing crates only after checking current Rust workspace contracts.


## Tranche 6U-B-F.12 — scenario converter call-site correction (source audit)

- Run-start target `main` ref was freshly fetched as `6490c63978d974c42c9946d24a6646d68b5502c2`; commit tree `707123ebc705bacbab5211ef28f5a2054c41211c`. Complete recursive target tree: 595 entries, `truncated=false`. Pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae` verified with tree `04a18029c7f15ec50860ec4a01848904500d7f3c`; complete recursive upstream tree: 1,375 entries, `truncated=false`.
- Re-fetched TODO, inventory, Rust cross-reference, original-source README, MAP_EDITOR README and this roadmap. Inventory has 1,331 unique source-path rows; compared with the pinned upstream tree's 1,331 blobs, there are no missing, extra or duplicate paths. Recomputed statuses: Inventory only 1,064; Partially reviewed 102; Header reviewed 32; Body reviewed 89; Resource reviewed 23; Reviewed 15; Rust-mapped 6; Tested 0; Complete 0.
- Re-read pinned `MapSection.cs` (`26859015b37286681ea444f1371131afc7e295ee`), `TheaterType.cs` (`7929dfd7e2a9d0900dda08c78b5054a15061b3d2`), TD and RA `GamePlugin.cs`, shared BasicSection and variant BasicSection sources. `TheaterTypeConverter` is attached to `MapSection.Theater`: it accepts only MapContext/string conversion, emits the TheaterType.Name, resolves input names using TheaterType.Equals(string) / OrdinalIgnoreCase, and silently falls back to `Map.TheaterTypes.First()` for unknown strings (empty catalog throws).
- **Corrected a prior source-guide error:** RA `SaveINI` writes Basic/Map/Steam with `MapContext(false)`, but writes each enabled House with `MapContext(true)` (RA GamePlugin.cs around line 1476). TD writes House with `MapContext(false)`. RA parses MapSection with true and writes it with false; RA House load and save both use true. The flag is ignored by the current TheaterType and AlliesMask converters, but the context value must remain exact for future/property-specific converters. The prior 6U-B-F.11 statement that both variants save House with false was incorrect.
- Updated the House/MapContext guide and MapSection guide with the verified per-section context matrix. No source inventory status changed; these files were already Body reviewed. No Rust implementation was changed, no tests were run, and no Rust-mapped/Tested/Complete promotion is claimed.
- Next implementation gate remains a writable local checkout and Rust toolchain so typed TheaterType, AlliesMask, House and Basic/Map section codecs can be integrated and tested. Do not port only converter names or flatten operation-specific contexts.


## Automation run 8 — AlliesMask primitive implementation

- Refreshed `main` to `2eec9ac00862e6f284d45314465fd24e1d53ff4f`; commit tree `5d868c5110c349134f01f4c7c5145add9a64796d`. Target recursive tree: 595 entries / 546 blobs, complete. Pinned upstream commit verified: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`, tree `04a18029c7f15ec50860ec4a01848904500d7f3c`; upstream recursive tree: 1,375 entries / 1,331 blobs, complete.
- Re-fetched TODO, PORTING_STATUS, root README, inventory, Rust cross-reference, MAP_EDITOR README, this roadmap, map-editor-model Cargo manifest and current Rust model sources. Existing House inventory row is already Body reviewed; TD/RA subclass rows remain Inventory only. No status was promoted.
- Re-read pinned shared `Model/House.cs` (blob `7723d921757338ddcb82a0f97e82c6c66db178d1`), TD House (blob `777b05a281b5b04322bfbbec287087c4d16726bc`) and RA House (blob `f08dcac66295480947e810c5a502905dfc739b5d`). Shared AlliesMask stores raw signed Int32; valid IDs 0–31; bit 31 is valid; enumeration is ascending. Converter requires MapContext and resolves house names using the map's House collection. Common House defaults and nonserialized Enabled behavior remain as recorded in the earlier source guide; TD adds no properties, RA adds five properties.
- Implemented `crates/map-editor-model/src/allies_mask.rs`: signed 32-bit storage, raw constructor/accessor, checked set/clear, deterministic ascending iterator, error type, and five deterministic unit tests. Exported the module/type from `lib.rs`. This is an integrated primitive, not the contextual converter or full House codec.
- Updated the Rust cross-reference, MAP_EDITOR README and added this implementation guide. Inventory path set/count unchanged; shared House remains Body reviewed, TD/RA subclass files remain Inventory only. No Rust-mapped/ Tested/Complete promotion is justified for the original House source as a whole.
- Tests were authored but not executed: no `cargo` or `rustc` binary is installed in this execution environment. No compilation, formatting, Clippy, .NET differential, or retail validation is claimed.
- Next: inspect exact TD/RA HouseType IDs/names/equality and plugin House construction order; implement the context-aware AlliesMask name codec and common/variant House records, then integrate House INI parse/write with the operation-specific context matrix.


## Tranche 6U-B-F.13 — TD/RA House subclass bodies (completed)

- Refreshed target `main`: `f557dfd867c426a835658f289df1b6879c735340`; commit tree `65b02d40013e8e3f266372daf7adf8f474691d0d`. Recursive target tree: 597 entries / 548 blobs, `truncated=false`.
- Pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree: 1,375 entries / 1,331 blobs, `truncated=false`.
- Re-fetched inventory, Rust cross-reference, roadmap, root README, MAP_EDITOR README, shared House/HouseType sources, both variant House sources, both GamePlugin sources, Map.cs, current AlliesMask Rust module and crate exports/manifest.
- Upstream blobs: shared HouseType `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5`; shared House `7723d921757338ddcb82a0f97e82c6c66db178d1`; TD House `777b05a281b5b04322bfbbec287087c4d16726bc`; RA House `f08dcac66295480947e810c5a502905dfc739b5d`.
- TD subclass has only a constructor forwarding Model.HouseType to the shared base; it adds no members or behavior.
- RA subclass forwards the same base constructor and adds MaxInfantry (int, DefaultValue 150), MaxVessel (int, 150), TechLevel (int, 99), IQ (int, 5), PlayerControl (bool, false). The body contains no explicit assignments to these properties. DefaultValue attributes are metadata; do not mistake them for constructor initialization.
- Shared Map constructor selects the concrete subclass through its Type argument, creates one instance per HouseType catalog entry with Activator.CreateInstance, calls SetDefault(), and stores the base-typed House array. TD and RA plugins supply their respective subclass Type.
- The SetDefault helper's definition remains untraced; effective default initialization is therefore an explicit dependency, not inferred from attributes. Rust mapping requires a GameVariant-aware schema and explicit defaults after helper audit.
- Promoted exactly TD/RA House subclass inventory rows from Inventory only to Body reviewed. Recomputed snapshot from 1,331 rows: Inventory only 1,062; Partially reviewed 102; Header reviewed 32; Body reviewed 91; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 6; Tested 0; Complete 0.
- Added [Variant House Subclasses — 6U-B-F.13](MAP_EDITOR/Utility/Variant-House-Subclasses-6U-B-F.13.md); updated inventory, Rust cross-reference, root README, MAP_EDITOR README and this roadmap.
- No Rust implementation changed; no Cargo/.NET tests or retail round-trip executed. No Rust-mapped, Tested or Complete promotion.
- Next: locate and audit the exact SetDefault extension/helper and its callers; establish effective TD/RA defaults, then implement typed common/variant House records and codecs with regression tests.


## Tranche 6U-B-F.14 — TD/RA HouseType catalogs (completed source review)

- Refreshed `main` before work: commit `32f9aabbb5764dda5b4363b0351ed368c9e7e7ac`, tree `ddd6eddea5290e805b07898ff295bbdb494a7f2c`. Target recursive tree: 598 entries, `truncated=false`. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`: 1,375 entries, `truncated=false`; 1,331 blobs.
- Read complete TD HouseTypes.cs (blob `9c9477bbae056736a85a0bd198fa8602cf8bc0b0`), RA HouseTypes.cs (blob `af4f886fd39ea0ad220674df21d55ba07137d8d8`) and shared HouseType.cs (blob `75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5`). Both catalog rows were already Body reviewed; no inventory status changed.
- TD catalog has 10 entries IDs 0–9; RA has 20 entries IDs 0–19. Both static constructors reflect public static readonly HouseType fields into Types and expose the array through GetTypes without sorting or copying. Rust should use explicit ordered catalog data, not rely on reflection field enumeration order.
- TD BadGuy uses BAD_UNIT/BAD_STRUCTURE and overrides harv/mcv to BAD_STRUCTURE. Other TD named colors are as tabulated in the tranche guide. RA has eight named national factions, GoodGuy/BadGuy, Neutral/Special and Multi1–Multi8; named faction colors are used for both unit and building. No RA override tuples are supplied.
- TD GetBasePlayer returns GoodGuy only for BadGuy, otherwise BadGuy. RA returns GoodGuy for USSR, Ukraine or BadGuy, otherwise BadGuy. These rules must remain variant-specific.
- Shared HouseType equality compares object references for HouseType operands (no == overload), IDs for sbyte operands, and names using OrdinalIgnoreCase for string operands. HashCode uses ID. This distinction is important for Rust equality/lookup semantics.
- Corrected the previous tranche's obsolete statement that SetDefault remained untraced: its exact implementation is documented in ExtensionMethods-6U-B-F.9.md and its use on the reflected House instances is confirmed in the current Variant-House-Subclasses-6U-B-F.13.md. RA defaults are applied by public-setter reflection after construction.
- Added the focused catalog comparison guide and updated cross-reference, indexes and roadmap. No Rust code changed and no tests executed; no Rust-mapped/Tested/Complete promotion.

## Next bounded tranche — 6U-B-F.15

1. Implement explicit variant HouseType catalog data and GetBasePlayer rules in map-editor-model, preserving TD override colors and nullable colors.
2. Add a typed House record with common fields and RA-only fields/defaults; model Enabled as runtime/editor state excluded from INI serialization.
3. Implement active-map HouseType name resolution and AlliesMask text codec with exact TD/RA MapContext call-site flags.
4. Add tests for catalog IDs/names, color overrides, equality/lookup semantics, self-alliance initialization, bit 31, unknown/duplicate names and House default values.
5. Execute cargo tests/format/clippy when a usable Rust toolchain is available; do not mark Tested from authored tests.


## Tranche 6U-B-F.15 — House construction and effective defaults (completed source audit)

- Refreshed target main at `102945bdcaef69af681d0b222fba36d16f4e7f2c`; commit tree `18268e03b9d855e2f56ff2179d186f8bcf596336`; recursive target tree 599 entries, 550 blobs, `truncated=false`. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, 1,331 blobs, complete.
- Re-fetched inventory, cross-reference, roadmap and both documentation indexes. Re-read shared House.cs, TD/RA House.cs, HouseType.cs, Map.cs and ExtensionMethods.cs at the pinned commit. Source blob identities and exact behavior are recorded in [House construction and effective defaults](MAP_EDITOR/Utility/House-Construction-and-Defaults-6U-B-F.15.md).
- Confirmed Map snapshots HouseTypes in catalog order and constructs one concrete House per entry through Activator.CreateInstance(HouseType,t), casts to Model.House, invokes SetDefault and materializes House[]. TD and RA plugins supply their respective concrete House Type.
- Confirmed common effective defaults: Enabled=true, MaxBuilding=150, MaxUnit=150, Edge="North", Credits=0. Allies has no DefaultValueAttribute and retains the self-alliance bit initialized by the base constructor. Type is a readonly field and is not part of SetDefault.
- Confirmed RA effective defaults: MaxInfantry=150, MaxVessel=150, TechLevel=99, IQ=5, PlayerControl=false. These are assigned by reflection-based SetDefault after construction, not in the RA subclass constructor.
- SetDefault visits public instance properties with public setters on the runtime type, including inherited properties; assigns DefaultValueAttribute.Value through setters; does not filter NonSerializedINIKey; and catches no reflection/setter errors. Reflection enumeration order is not treated as a Rust contract.
- Inventory remains 1,331 unique paths; no original-source status promotion occurred because the House/variant/helper paths were already Body reviewed. Rust-mapped=6, Tested=0, Complete=0. Existing AlliesMask is only the raw bitfield primitive.
- Added House-Construction-and-Defaults-6U-B-F.15.md and updated inventory annotations, Rust cross-reference, root README, MAP_EDITOR README and this roadmap.
- No Rust implementation changed; no Cargo/.NET tests, formatter, Clippy, differential fixture or retail round-trip executed. No Rust-mapped/Tested/Complete promotion.

## Next bounded tranche — 6U-B-F.16

1. Implement explicit ordered TD/RA HouseType catalogs and variant-specific GetBasePlayer behavior.
2. Implement common House plus RA-only fields and the verified defaults, preserving constructor self-alliance.
3. Integrate active-map House catalog lookup and contextual AlliesMask parse/write.
4. Test catalog ordering, default values, self-alliance, unknown/duplicate names, bit 31, serialization exclusion of Enabled and variant context flags.
5. Only promote Rust-mapped/Tested after concrete implementation and executed test evidence.


## Tranche 6U-B-F.16 — editor/runtime House domain boundary (completed audit)

- Refreshed target `main` at `5bc1311d4a11057611dc5e37db55c3e1d68daffa`; commit tree `0e7470eabf50a4b7573ce3e5dd22bf070fb0bc2b`. Pinned upstream remains `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; its complete recursive tree contains 1,375 entries and 1,331 blobs.
- Inspected the complete current Rust `crates/rts-core/src/house.rs` body and compared its public types, constructors, catalogs, lookup and one-time mutation against the pinned map-editor HouseType/House guides from F.14/F.15.
- Confirmed the existing Rust module is a TD runtime `HouseTypeClass`/palette/gameplay-bias catalog sourced from `TIBERIANDAWN/HDATA.CPP`; it is not the editor's C# `HouseType`/editable `House` contract. Editor TD and RA catalogs differ (10 vs 20 entries), and editor fields include named nullable team colors, TD per-object overrides, AlliesMask and RA-only settings.
- Recorded the identity mismatch at TD ID3 (runtime enum `JurassicPark`; editor canonical name `Special`) and the distinct purpose of the engine's one-time JP radar recolor versus editor BadGuy object-color overrides.
- Added [Editor House model boundary — 6U-B-F.16](MAP_EDITOR/Utility/Editor-House-Model-Boundary-6U-B-F.16.md); updated Rust cross-reference and MAP_EDITOR README. No original-source inventory status changed because the audited Rust engine file is outside the 1,331 pinned C# source paths and the C# House files were already Body reviewed.
- No Rust code changed; no Cargo tests, formatting, Clippy, .NET differential or retail scenario validation executed. No Rust-mapped/Tested/Complete promotion.

## Next bounded tranche — 6U-B-F.17

1. Implement a separate editor-domain HouseType/catalog module in `map-editor-model`; do not reuse `rts_core::house::HouseTypeClass` as the editor record.
2. Encode TD 10-entry and RA 20-entry catalog order, nullable named colors, TD BadGuy `harv`/`mcv` overrides and the two variant-specific GetBasePlayer rules.
3. Add common House state, RA-only fields and explicit defaults while preserving constructor self-alliance.
4. Implement active-map contextual AlliesMask name parse/write and keep Enabled out of INI serialization.
5. Add and execute tests for catalog identities, lookup, overrides, base-player rules, defaults, bit 31, unknown names and variant-specific contexts before claiming Rust-mapped/Tested.


## Tranche 6U-B-F.17 — editor House model and alliance primitive integration

- Refreshed target main at f2442d49c2e5921ffa0e336e484c4b872b5d3429; target recursive tree response reports 601 entries and truncated=false. Pinned upstream f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae; recursive tree reports 1,375 entries and truncated=false (1,331 blobs).
- Re-read complete pinned bodies: shared HouseType.cs (75a4a14ab3c2ef27a46a1b9ae7a95df4bcc94ce5), House.cs (7723d921757338ddcb82a0f97e82c6c66db178d1), TD HouseTypes.cs (9c9477bbae056736a85a0bd198fa8602cf8bc0b0), RA HouseTypes.cs (af4f886fd39ea0ad220674df21d55ba07137d8d8), TD House.cs (777b05a281b5b04322bfbbec287087c4d16726bc), and RA House.cs (f08dcac66295480947e810c5a502905dfc739b5d).
- Implemented crates/map-editor-model/src/editor_house.rs: source-ordered 10-entry TD and 20-entry RA catalogs; nullable named unit/building colors; TD BadGuy harv/mcv overrides; variant-specific GetBasePlayer; common defaults and self-alliance; RA-only five settings; contextual AlliesMask parse/write with first-match map ordering, unknown-name omission, ascending bit order and missing-ID omission.
- Integrated the editor House catalog into MapDocument construction, exposed ordered House access, and added parse_allies/format_allies boundaries. Exported the module and public types from lib.rs. Existing rts_core runtime HouseTypeClass remains separate.
- Added six deterministic unit tests for catalog IDs/order, color overrides, base-player behavior, defaults, self-alliance and alliance conversion edge cases. Tests are authored but not executed because this environment does not provide cargo/rustc or a mounted repository checkout. No formatting, compile, Clippy, .NET differential or retail validation is claimed.
- Promoted exactly two inventory rows from Body reviewed to Rust-mapped: CnCTDRAMapEditor/TiberianDawn/HouseTypes.cs and CnCTDRAMapEditor/RedAlert/HouseTypes.cs. The static catalogs and variant-specific GetBasePlayer functions have concrete integrated Rust mappings. No Tested/Complete promotion because the authored tests were not executed. Existing inventory path set is unchanged.
- Review caveat: Rust name matching uses ASCII-insensitive comparison; all names in the two pinned static catalogs are ASCII. General arbitrary Unicode behavior of .NET OrdinalIgnoreCase is not claimed. The public HouseType constructor in C# permits arbitrary names, so broader parity remains a future test/implementation requirement.
- Next: integrate these House records with the existing ordered INI document and TD/RA GamePlugin serialization paths; verify Enabled exclusion, exact conversion context matrix and round-trip behavior with executed tests.


### Inventory reconciliation after 6U-B-F.17

- Inventory file: docs/original-source-reference/02-original-file-inventory.md. Exact source path set preserved: 1,331 unique paths, no duplicates.
- Compared against the pinned upstream recursive tree: 1,331 blobs; inventory missing paths 0; extra paths 0.
- Recomputed row counts after two justified Rust-mapped promotions: Inventory only 1,062; Partially reviewed 102; Header reviewed 32; Body reviewed 89; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0. Total 1,331.


## Tranche 6U-B-F.18 — shared HouseType Rust parity boundary (completed source/code comparison)

- Refreshed target main at `4582219382c2d8326e4f22c6957dd6790a00ede8`; commit tree `405b5cd918c1ad06b8f8b711f243a768095eeec4`; complete recursive target tree 603 entries, `truncated=false`. Pinned upstream remains `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; complete recursive upstream tree 1,375 entries, `truncated=false`.
- Re-read complete pinned shared `HouseType.cs`, shared `House.cs`, TD/RA HouseTypes and concrete TD/RA House subclasses. Re-read complete target `map-editor-model/src/editor_house.rs`, crate exports and MapDocument House initialization/access/conversion methods.
- Confirmed the TD/RA catalog mappings are concrete and integrated: 10 and 20 ordered entries, nullable named colors, TD BadGuy object overrides, separate base-player policies, common House defaults, RA-only settings, self-alliance and active-map AlliesMask name conversion.
- Identified precise shared-class parity gaps: C# public arbitrary/dynamic constructors and nullable values; duplicate override-key rejection by `ToDictionary`; mutable exposed dictionary; object-dispatch equality; ID-based HashCode; Name-returning ToString; and general Unicode `OrdinalIgnoreCase` semantics. Rust currently models immutable static catalog entries with `&'static str`, static override slices and explicit typed comparison methods. This is sufficient for the observed static catalogs, not a general replacement for every public C# HouseType construction behavior.
- Added [Shared HouseType Rust parity boundary — 6U-B-F.18](MAP_EDITOR/Utility/HouseType-Rust-Parity-Gaps-6U-B-F.18.md); corrected stale House mapping descriptions in the cross-reference and appended this tranche to the roadmap.
- No original-source inventory status changed. TD/RA HouseTypes.cs remain Rust-mapped; shared HouseType.cs and shared/concrete House.cs rows remain Body reviewed. Six Rust tests remain authored but unexecuted; no Tested/Complete promotion.
- Next: typed House INI section codec integration, including exact TD/RA MapContext flags, Enabled exclusion, and successful/failed load/save behavior. Then run Cargo tests/format/Clippy and pinned-source differential fixtures when a toolchain is available.


## Tranche 6U-B-F.19 — House serialization context matrix (completed call-site audit)

- Refreshed target main `44fe423e866f36527f08f36de7e633dd1b42ed71`, parent `807fd90b31f3563c70af29d5d9998089a910f934`, tree `52318188d19b5126a600e64af6bb5204c9ba1b47`; recursive target tree 604 entries, complete. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, complete.
- Re-fetched inventory, roadmap, cross-reference, indexes, current Rust editor_house.rs/MapDocument, and pinned House.cs, Map.cs, INI.cs, TD GamePlugin.cs and RA GamePlugin.cs. Exact blob identities are in the new guide.
- Confirmed House contexts: TD parse false/write false; RA parse true/write true. Basic/Map/Steam use TD parse/write false and RA parse true/write false.
- Confirmed a present House section sets Enabled true; absent sets false. Negative-ID Houses are skipped on parse; negative-ID or disabled Houses are skipped on save.
- Re-traced generic INI reflection behavior and AlliesMask converter. AlliesMask itself ignores FractionalPercentages, but a generic codec must preserve operation-specific context for other property converters.
- Rust has static catalogs, House state/defaults and active-map AlliesMask helpers; no typed INI section codec or plugin load/save integration invokes them.
- Added `MAP_EDITOR/Utility/House-Serialization-Context-Matrix-6U-B-F.19.md`; updated inventory reconciliation note, Rust cross-reference, root README, MAP_EDITOR README and roadmap.
- Recounted 1,331 inventory source bullets: Inventory only 1,062; Partially reviewed 102; Header reviewed 32; Body reviewed 89; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0. No source path status changed.
- No Rust implementation changed. No Cargo/.NET tests, formatter, Clippy, differential fixtures or retail round-trip executed. No Tested/Complete promotion.
- Next: implement a typed ordered House-section codec with explicit operation/variant context; wire TD/RA parse/save; test section presence, Enabled filtering, context matrix, malformed properties and AlliesMask parity.


## Run 11 — 6U-B-F.20 House INI codec implementation (2026-12-23)

- Refreshed target main: 5318d1570f0b535b6fd7b01c4287f16abbc688f6; target commit tree 0ee6f98346573db81d803d6f58fa10ee93e10386; recursive target tree 605 entries / 556 blobs, complete (truncated=false).
- Verified pinned upstream commit f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae, tree 04a18029c7f15ec50860ec4a01848904500d7f3c; recursive upstream tree 1,375 entries / 1,331 blobs, complete.
- Reconciled all 1,331 inventory paths against upstream blobs: 0 missing, 0 extra, 0 duplicate.
- Re-read Model/House.cs, both variant House subclasses, both GamePlugin House section loops and Utility/INI.cs ParseSection/WriteSection. TD House parse/write uses MapContext(false); RA House parse/write uses MapContext(true). Present sections parse then set Enabled=true; absent sections set Enabled=false. Save skips negative IDs and disabled Houses. Enabled is excluded by NonSerializedINIKeyAttribute.
- Added house_ini_codec.rs for shared and RA-specific typed fields, contextual AlliesMask conversion, Enabled omission and unknown-key retention. Added MapDocument section extraction/writing methods.
- Added three deterministic tests; authored, not executed. No cargo, rustc, rustfmt, Clippy, .NET differential or retail validation result is claimed.
- Inventory rows unchanged. Recomputed row-derived counts: 1,062 Inventory only; 102 Partially reviewed; 32 Header reviewed; 89 Body reviewed; 23 Resource reviewed; 15 Reviewed; 8 Rust-mapped; 0 Tested; 0 Complete.
- Next: integrate into the full TD/RA import/export coordinator, preserve MapContext flags and extra-section ordering, then run executable parity tests.

## Run 12 — 6U-B-F.21 House codec source-to-Rust review (2026-12-24)

- Refreshed target main at `870ed6346ad3a74b9c9edd84edf298e9cc32a53b`, tree `cd57d47a6c83ff14012e0ee8fbd59aa53657c193`; recursive target tree 607 entries, complete. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive upstream tree 1,375 entries, complete.
- Re-fetched inventory, roadmap, Rust cross-reference, both READMEs, complete Rust House codec/editor House/INI document files, pinned INI.cs, shared House.cs and both complete GamePlugin files. Verified upstream blobs: INI `644962ee1633100acb4e1c9e5733b480f8bdaa9d`; House `7723d921757338ddcb82a0f97e82c6c66db178d1`; TD plugin `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`; RA plugin `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57`.
- Confirmed generic ParseSection sequential reflection mutation, NonSerialized skip, converter capability gate, immediate setter invocation and FormatException-only Boolean yes/no fallback. WriteSection uses getter enumeration, null-reference omission, converter capability gate and immediate key writes.
- Confirmed TD House parse/write MapContext(false), RA House parse/write MapContext(true); present sections enable after parse, absent sections disable; negative-ID Houses are skipped; save skips disabled Houses. Enabled is NonSerialized.
- Audited Rust `house_ini_codec.rs` and `MapDocument` integration. Concrete typed codec exists for five shared fields and five RA-only fields; active-map Allies conversion, Enabled omission, unknown-key preservation and ordered House iteration are present. Three tests are authored. No Cargo/CI execution is evidenced; push workflow query for run-start commit returned no runs.
- Recorded remaining generic-context, schema-maintenance, failure-order, section-extraction and integration test gaps. No code or original-source inventory row was changed/promoted. Inventory remains 1,331 rows; current row-derived snapshot remains Inventory only 1,062; Partially reviewed 102; Header reviewed 32; Body reviewed 89; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0.
- Added `MAP_EDITOR/Utility/House-INI-Codec-Source-Comparison-6U-B-F.21.md`; updated inventory note, Rust cross-reference, root README, MAP_EDITOR README and this roadmap.
- Next: explicit operation/variant context boundary; add partial-mutation and section-extraction failure tests plus all-field/enable/filter tests; integrate codec into TD/RA coordinator; execute Cargo tests, workspace tests, formatting and Clippy in a Rust-enabled environment.




## Run 12 follow-up — Boolean converter whitespace parity

- Source comparison exposed a mismatch in `house_ini_codec.rs`: Rust rejected surrounding whitespace for Boolean `true`/`false`, while the .NET Boolean converter accepts it. Corrected the parser to trim only for `true`/`false`; retained exact (case-insensitive) `yes`/`no` fallback behavior because upstream catches FormatException and compares `value.ToLower()` without trimming.
- Added a focused regression test covering both sides of this distinction. Test authored, not executed. No Tested promotion.
- Updated the 6U-B-F.21 guide. No original-source inventory row or status changed.


## Run 13 — 6U-B-F.22 House codec failure semantics and context boundary (2026-12-25)

- Refreshed target main at `a26718977d30b755eeac8a15af27bc45f6223711`; commit tree `e42561572b03f16074bb5467fe038c90eb9711e2`; recursive target tree 608 entries, complete.
- Re-fetched the 1,331-path inventory, this roadmap, Rust cross-reference, both documentation indexes, House codec, INI document, MapDocument integration and exact pinned upstream INI/House/TD GamePlugin/RA GamePlugin bodies.
- Reconfirmed upstream blob identities: INI `644962ee1633100acb4e1c9e5733b480f8bdaa9d`; House `7723d921757338ddcb82a0f97e82c6c66db178d1`; TD GamePlugin `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`; RA GamePlugin `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57`. Rust blobs: codec `6a197c3327ebefa7513cdad1cda591ab1f921f44`; MapDocument/lib `cc726a86caf8796307945c8f7b97b64979c19b26`; INI document `11afca28264c5337375cf39fb6d450e58c9bf3f8`.
- New finding: `load_house_sections` extracts before parsing; failure leaves the section extracted and current House not enabled, while earlier mutations remain. `write_house_sections` creates the section before fallible conversion; failures can leave empty/partially written sections. These are code-order findings, not executed tests.
- Confirmed explicit context gap: all four Rust House codec/MapDocument entry points omit variant/operation context even though upstream TD uses false/false and RA true/true for parse/write. The House fields currently audited do not prove that the percentage flag changes their conversion; retaining the context is nevertheless required for faithful shared codec architecture.
- Added `MAP_EDITOR/Utility/House-Codec-Failure-Semantics-6U-B-F.22.md`; updated this roadmap, Rust cross-reference and MAP_EDITOR index.
- No original-source inventory status changed. Existing row-derived counts remain 1,062 Inventory only; 102 Partially reviewed; 32 Header reviewed; 89 Body reviewed; 23 Resource reviewed; 15 legacy Reviewed; 8 Rust-mapped; 0 Tested; 0 Complete (1,331 total).
- No Cargo/rustc/rustfmt/Clippy/.NET differential or retail round-trip execution is claimed.
- Next: implement typed variant/operation context at the House codec boundary; add failure-order and map-level section state tests; then integrate into a TD/RA scenario coordinator. Keep the 1,331 source-path inventory unchanged until an original source file's own status evidence advances.


## Run 14 — Red Alert AircraftClass::AI orchestration slice (2026-12-25)

- Refreshed target main at `fdd56886f7d630f8c137e105295a28604502347f`, parent `3339c34cebbba00f9a1e82c8a4ca937daeaedbec`, tree `78727baa190800ed3c0f3d1a61d83f7de2e75c31`; recursive target tree 609 entries / 560 blobs, complete.
- Verified pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`, tree `04a18029c7f15ec50860ec4a01848904500d7f3c`; recursive upstream tree 1,375 entries / 1,331 blobs, complete.
- Reconciled all 1,331 upstream blob paths against `02-original-file-inventory.md`: 1,331 unique rows, no duplicates, missing paths or extra paths. Status counts after the justified review transition: Inventory only 1,061; Partially reviewed 103; Header reviewed 32; Body reviewed 89; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0.
- Parsed `docs/CPP_PORT_INVENTORY.md`: 494 C++ translation-unit rows; 281 Complete, 2 Partial, 211 Not started. The 281 figure is the repository's declared C++ inventory status, not independently revalidated implementation parity in this run. REDALERT/AIRCRAFT.CPP remains Partial; TIBERIANDAWN/AIRCRAFT.CPP remains Not started in that ledger.
- Verified upstream AIRCRAFT blobs: RA `729ecd1a983006da02df42aba7d060d4c4fb032c`; TD `739c06d9bd774e60c67b327d95413c418ffb12c4`.
- Inspected complete RA method bodies for `AircraftClass::AI`, `Receive_Message`, `Read_INI`, `Mission_Unload`, `Response_Select`, `Response_Attack`, and `Response_Move`. AI source order and early returns are documented in the per-file guide. TD source was retrieved but its behavior was not inferred from RA.
- Added `aircraft_ai_tick_plan` to `rts-core/src/red_alert_aircraft_helpers.rs`, modelling both Commence gates, FootClass AI destruction check, rotation/movement, airborne Mark, human-house Look/timer reset, landing/takeoff early return, in-view redraw and edge-of-world handling. Added five deterministic unit tests.
- This is a pure ordered operation plan, not live engine integration; it does not implement FootClass, Map, renderer, sight, mission or object scheduler callbacks. No source row is Rust-mapped or Tested.
- Promoted only the RA AIRCRAFT source inventory row from Inventory only to Partially reviewed based on the selected full method-body inspections. TD remains Partially reviewed based on its existing function index only. No Complete/Rust-mapped/Tested promotion.
- Execution limitation: container has Git 2.47.3 but no cargo, rustc or rustfmt; GitHub DNS from the container failed. The Rust code and tests were committed through GitHub Git objects, but no compile, test, fmt or Clippy command ran. The code must be treated as uncompiled until verified on a Rust 1.95+ environment.
- Next: audit RA AIRCRAFT::AI delegated method bodies and connect the ordered plan to a real deterministic aircraft scheduler; then port Receive_Message radio state and Read_INI spawn/cleanup semantics. Independently begin the TD AIRCRAFT body audit; do not infer TD from RA.


- Run 14 review correction: the upstream `AI` method uses an assertion for active-at-entry, not a release-mode early return. The Rust planner now uses ordered `debug_assert!` checks for registry identity and active-at-entry, then continues with the source operation plan in release builds; debug-only tests expect each assertion. The earlier inactive-start early-return representation was removed. This correction is not compiled or executed in this environment.


## Run 15 — Red Alert AircraftClass delegated AI operations (2026-12-26)

- Refreshed current main commit search: latest commit was `452cc19ffde42ddff50189bc0229fbb174464715`, a follow-up correcting the Rust AI planner's registry-identity assertion. Preserved that concurrent commit by basing the new tree on the previously verified `fdd56886` tree, reapplying the exact latest versions of its three changed paths, and creating the new commit with `452cc19` as parent. Expected-SHA update uses `452cc19`, force=false.
- Re-fetched pinned upstream RA `AIRCRAFT.CPP` blob `729ecd1a983006da02df42aba7d060d4c4fb032c` (4,451 lines), `AIRCRAFT.H` blob `719419c8d7ce1eb1b00482569df03b2016f60e63` (252 lines), and TD `AIRCRAFT.CPP` blob `739c06d9bd774e60c67b327d95413c418ffb12c4` to keep variant behavior isolated. Pinned upstream commit: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.
- Read complete RA bodies for Rotation_AI, Movement_AI, Edge_Of_World_AI, Look, In_Which_Layer, Assign_Destination, Overlap_List and Per_Cell_Process; cross-checked AI order and class declarations.
- Source findings: ground/air Movement_AI use different Mark sequences; fixed-wing Rotation_AI copies primary facing before secondary rotation; retreat-only out-of-radar handling detaches/deletes cargo, sets civilian evacuation/team departure flags, stuns and deletes the aircraft; in-radar sets IsLocked; Look's ground override is still gated by AI's nonzero declared SightRange; destination equality with NavCom returns before base delegation; PARTIAL builds add a shape-dimension spill branch to Overlap_List.
- Compared Rust helpers: static overlap lists and top-layer predicate have partial counterparts; live physics, marks, sight, radar/ownership, attached-object deletion, FootClass delegation and PARTIAL spill are not integrated. No Rust code or tests changed/executed.
- Extended RA AIRCRAFT.CPP guide, inventory row description (status remains Partially reviewed), Rust cross-reference, root README and roadmap. Inventory counts remain: 1,061 Inventory only; 103 Partially reviewed; 32 Header reviewed; 89 Body reviewed; 23 Resource reviewed; 15 legacy Reviewed; 8 Rust-mapped; 0 Tested; 0 Complete (1,331 total).
- Next: trace Landing_Takeoff_AI and Process_Landing/Process_Take_Off, then Rotation_Adjust/Physics/Mark/FootClass callbacks. Keep self-delete terminal and never dereference after deletion.

## Persistent gates

- Recompute all status counts from the 1,331 unique source-path rows; status-key definitions are not source paths.
- Do not promote RA AIRCRAFT.CPP beyond Partially reviewed until all method bodies, header members, dependencies/callers/callees and build-conditional branches are inspected.
- Rust-mapped requires concrete live integration; Tested requires executed evidence; Complete requires full source-to-Rust parity.
- Commit with a base-tree update and expected-SHA ref lease, force=false. Verify ref/commit, full recursive tree and every changed blob. On lease conflict, refresh/reconcile; never force-push.


## Run 16 — Red Alert landing/takeoff transition audit (2026-12-27)

- Refreshed current main via GitHub commit search: `5473f1c63e89893c8446c7938bc817e3dba70b0d`; its parent chain includes the Run 15 aircraft audit and concurrent follow-up fixes. The preceding verified tree checkpoint was `3f337fce9d6db228e0b001d5f2a2638db84c4485`.
- Reconfirmed pinned upstream commit `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`. RA AIRCRAFT.CPP blob `729ecd1a983006da02df42aba7d060d4c4fb032c` (4,451 lines), AIRCRAFT.H blob `719419c8d7ce1eb1b00482569df03b2016f60e63` (252 lines).
- Read complete bodies of Process_Take_Off (line 2932), Process_Landing (line 2997), Landing_Takeoff_AI (line 4073), and In_Which_Layer (line 4398). Re-read Rust process_take_off (274–361), process_landing (374–429), landing_takeoff_ai (1265–1347), and the existing aircraft AI planner/tests.
- Source findings: fixed-wing Process_Take_Off returns true at FLIGHT_LEVEL while leaving IsTakingOff set; rotorcraft uses exact height equality stages; fixed-wing landing only adjusts secondary facing beyond distance 0x0100 and uses LandingSpeed / House AirspeedBias; rotorcraft midpoint stops; Landing_Takeoff_AI gates on closed door, marks altitude changes, can destroy fixed-wing aircraft at touchdown before MARK_DOWN, performs blocked-landing corrective lift, changes map layers, and sends tether/un-tether/radio/sight effects.
- Rust plans preserve the major state predicates and ordered effects, but do not perform engine callbacks. The layer boundary is reduced to ground/non-ground and needs validation against FootClass's full LayerType contract. All radio/map/damage/mark effects remain caller-supplied or unintegrated.
- Extended REDALERT/AIRCRAFT.CPP.md, inventory row method list, Rust cross-reference, root and Red Alert indexes, and this roadmap. No original-source status transition; RA AIRCRAFT.CPP remains Partially reviewed. Recomputed status counts remain 1,061 Inventory only; 103 Partially reviewed; 32 Header reviewed; 89 Body reviewed; 23 Resource reviewed; 15 legacy Reviewed; 8 Rust-mapped; 0 Tested; 0 Complete (1,331).
- No Cargo/rustc/rustfmt/Clippy/C++/retail test execution is claimed. Existing unit tests in the Rust helper file are authored only.
- Next: inspect FootClass::In_Which_Layer and the full Map/Mark/Physics/radio/damage call chain; determine whether the Boolean layer transition adapter is sufficient or must become a LayerType-valued transition. Then wire the plans into the live deterministic aircraft scheduler.


## Run 17 — Red Alert movement primitives and layer contract (2026-12-27)

- Audited complete REDALERT/FLY.CPP (132 lines; blob `584c781abe818acee79f4d5ded5f1620aaa5d176`) and FLY.H (74 lines; blob `b02163e4640749cef92eeed26d7696a6962bb255`).
- Inspected FootClass::Mark (FOOT.CPP:253), TechnoClass::Mark (TECHNO.CPP:851), ObjectClass::In_Which_Layer (OBJECT.CPP:342), and relevant FOOT.H declarations.
- Resolved Run 16: aircraft's layer domain is ground/top only; the ground/non-ground helper boundary is sufficient for this AircraftClass transition.
- Mark chain preserves base gating, tether redraw, PARTIAL-specific normalization and Map pick-up/place-down/refresh behavior.
- FlyClass::Physics uses persistent SpeedAccum remainder, Coord_Move, edge coordinate rollback and ImpactType. Fly_Speed applies maximum * fixed(speed,256). No integrated Rust equivalent exists; aircraft_movement_ai only plans ordering.
- FLY.CPP promoted Inventory only → Body reviewed; FLY.H promoted Inventory only → Header reviewed. FOOT.CPP, OBJECT.CPP and TECHNO.CPP remain Partially reviewed; selected bodies only.
- Updated aircraft guide, added FLY.CPP.md and FLY.H.md, updated inventory/xref/indexes/roadmap. Counts: Inventory only 1,059; Partially reviewed 103; Header reviewed 33; Body reviewed 90; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0 (1,331).
- No Rust/C++ source changed. No Cargo/rustfmt/Clippy/C++ build/retail tests executed.
- Next: trace Map.Pick_Up/Place_Down/Refresh_Cells, Occupy_List and Coord_Move; then implement persistent FlyClass integrator and connect ImpactType to aircraft edge/retreat handling.


## Run 18 — Tiberian Dawn FlyClass parity correction (2026-12-27)

- Refreshed target main: `f2d551ffba49d65b4fb005e844184e96ffaec02e`, parent `536cd9adc471f3245d27143c0eeee3e7a3de05e1`, tree `f6cc317855d7d8be75115d964d37ebfd6fae965e`; recursive target tree 612 entries / 563 blobs, complete.
- Verified pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`; recursive tree 1,375 entries / 1,331 blobs, complete. Exact blobs: RA FLY.CPP `584c781abe818acee79f4d5ded5f1620aaa5d176`, RA FLY.H `b02163e4640749cef92eeed26d7696a6962bb255`, TD FLY.CPP `d68ab5d2d172ecb809fb36903d1287f316bea00e`, TD FLY.H `e0818ed88ac567d6a4da5bde26e50f1d2a4e9bac`, TD COORDA.ASM `398ab7c02116f5dcfda475a8f67f0a49d596edc9`.
- Read both complete FLY.CPP bodies and both FLY.H contracts. Physics shares the accumulator/quantization/edge rollback flow; TD uses literal `0xC000C000L`. TD has an initializing constructor and Code_Pointers/Decode_Pointers declarations but no NoInit constructor. RA has an empty NoInit constructor that leaves SpeedAccum/SpeedAdd untouched and no TD pointer-code declarations.
- Found a concrete TD speed bug: Rust accepted a Q16.16 speed and shifted by 16, but TD assembly accepts integer throttle and computes low-32-bit `base * speed + 0x80`, saturates to `0xFFFF` if mask `0xFF000000` is set, else shifts right by eight. Corrected the Rust helper; replaced the invalid test with 128/254/255/256 vectors and added saturation and accumulator-preservation tests.
- Added TD FLY.CPP/H per-file guide; updated TD subsystem README, cross-reference, inventory, TODO, C++ TU ledger and this roadmap.
- TD FLY.CPP moved Inventory only → Body reviewed; TD FLY.H moved Inventory only → Header reviewed. RA FLY.CPP remains Body reviewed; RA FLY.H remains Header reviewed.
- Exact inventory path reconciliation: upstream 1,331 blobs; inventory 1,331 rows and 1,331 unique paths; missing 0, extra 0; upstream tree not truncated. Recomputed statuses: Inventory only 1,057; Partially reviewed 103; Header reviewed 34; Body reviewed 91; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0 (1,331 total).
- Corrected separate C++ TU ledger: both FLY.CPP rows Complete → Partial because persistence, integration and executed verification are outstanding. Totals: 279 Complete, 4 Partial, 211 Not started (494 total); REDALERT 146 complete/129 remaining; TIBERIANDAWN 63 complete/98 remaining.
- `command -v cargo` and `command -v rustc` returned no path; Git is `/usr/bin/git`. New tests are authored, not executed. No fmt, Clippy, C++ build, .NET differential or retail validation is claimed.
- Next: trace TD Code_Pointers/Decode_Pointers and RA NoInit containing-object restore; verify Coord_Move's third-parameter type/narrowing; connect FlyState to a real object and scheduler. Keep both translation units Partial until persistence, call sites and executed parity tests are complete.


## Run 20 — Red Alert object heap and aircraft persistence (2026-12-29)

- Refreshed current target branch head through GitHub commit search: `b7176f13998d70e55a486aba2a17475970d515af` (latest main commit at run start). Re-fetched the inventory, Rust cross-reference, roadmap and both README indexes from that head. The preceding verified tree object recorded for this commit is `371516a58e60bae11904e3265756770549de5c6f`; the GitHub connector does not expose recursive tree retrieval or commit tree metadata, and direct GitHub API tree access failed in this run. Therefore no fresh recursive tree-completeness claim is made.
- Re-fetched exact pinned upstream sources at `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`: RA HEAP.H blob `ac07df5f1a026235b17f5dd85fdcdada289bfda0` (196 lines), HEAP.CPP blob `e6fc5d9361c369406a065b29763cd2992728b1ac` (664 lines), SAVELOAD.CPP blob `5e4d8365afb3c5315b2969c5e8d109d4cf562c8f` (1,654 lines), RA FLY.H blob `b02163e4640749cef92eeed26d7696a6962bb255`, RA AIRCRAFT.H blob `719419c8d7ce1eb1b00482569df03b2016f60e63`, and RA FLY.CPP blob `584c781abe818acee79f4d5ded5f1620aaa5d176`.
- Inspected HEAP.H's FixedIHeapClass/TFixedIHeapClass declarations and HEAP.CPP's complete TFixedIHeapClass Save, Load, Code_Pointers and Decode_Pointers method bodies (lines 524–664), plus FixedIHeapClass::Free and Logical_ID (470–520). HEAP.CPP and HEAP.H are Partially reviewed, not Body reviewed/Header reviewed, because the rest of their translation-unit/header contracts remain open.
- Proven RA FlyClass scalar persistence: TFixedIHeapClass::Save writes `sizeof(T)` raw object bytes after saving each active object's physical heap index. TFixedIHeapClass::Load reads those bytes into the preallocated slot, then placement-constructs `T(NoInitClass())`. RA AircraftClass(NoInitClass) delegates to FootClass(NoInit) and FlyClass(NoInit); FlyClass(NoInit) is empty. Thus the serialized SpeedAccum and SpeedAdd bytes survive that constructor and are restored as part of the containing AircraftClass object image. This corrects the Run 19 statement that scalar restoration was still unproven.
- Pointer coding is a separate transformation: Save_Game calls Code_All_Pointers before Put_All; the Aircraft heap's Code_Pointers loops active objects and invokes each object's virtual Code_Pointers. Decode_All_Pointers decodes Houses first, then DLL data, object heaps including Aircraft, Logic and map layers, Score and Base. Save_Game decodes pointers again after serialization to restore the live process graph. Do not conflate pointer fixup with scalar byte persistence.
- Source-confirmed load robustness gaps in TFixedIHeapClass::Load: negative a_count is not rejected; idx is not range-checked before `(*this)[idx]` and `FreeFlag[idx]`; the object-byte `file.Get(ptr,sizeof(T))` return length is ignored. These are code-level hazards if malformed/truncated data reaches this routine; exploitability/reachability under the enclosing save digest/decrypt pipeline is not established. Save likewise does not check individual file.Put results and returns true unconditionally.
- Save format is ABI/layout dependent: raw `sizeof(T)` object bytes plus physical heap index. Any Rust format must not assume a portable field-by-field encoding is equivalent. Pointer-bearing fields are coded before raw bytes are written and decoded afterward.
- Updated HEAP.CPP.md, HEAP.H.md and SAVELOAD.CPP.md; corrected FLY.CPP.md and REDALERT README; updated inventory, Rust cross-reference, root README and this roadmap. HEAP.CPP and HEAP.H moved Inventory only → Partially reviewed; SAVELOAD.CPP remains Partially reviewed. Counts recomputed from 1,331 inventory rows: Inventory only 1,048; Partially reviewed 108; Header reviewed 36; Body reviewed 93; Resource reviewed 23; legacy Reviewed 15; Rust-mapped 8; Tested 0; Complete 0.
- No Rust source changed; no Cargo/rustc/rustfmt/Clippy/C++/.NET/retail tests executed. The persistence contract is source-proven, not runtime parity-tested.
- Next: inspect FixedHeapClass allocation/slot initialization and all relevant NoInit member constructors; inspect the remaining SAVELOAD error/validation path and object pointer methods; trace TD FlyClass pointer-code declaration resolution separately; then implement a versioned Rust object snapshot with explicit scalar fields and stable IDs rather than raw native object bytes. Do not promote HEAP.CPP/HEAP.H or SAVELOAD.CPP further until their remaining bodies and dependencies are audited.


## Run 21 — Fixed/indexed heap completion and TD/RA comparison

- Refreshed target main at `44efb7f7eafb49a034dbfc43ed366bda54dd76d1`; target tree `2bb0bf86606db9036d7d9d7d6adc6cd7609921ed`. The recursive target tree had 617 entries and was complete (`truncated=false`). Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae` tree had 1,375 entries and was complete, including 1,331 blobs.
- Re-read inventory, roadmap, Rust cross-reference, root README, both variant READMEs and existing RA heap guides. Re-fetched exact pinned RA/TD HEAP.CPP and HEAP.H sources.
- Completed RA HEAP.CPP (664 lines) and HEAP.H (196 lines). Documented FixedHeapClass constructor/Set_Heap/Allocate/Free/ID/Clear/Free_All; FixedIHeapClass Set_Heap/Allocate/Free/Free_All/Clear/Logical_ID; RA typed Save/Load raw object image; Code_Pointers/Decode_Pointers. Source blobs: RA HEAP.CPP `e6fc5d9361c369406a065b29763cd2992728b1ac`, HEAP.H `ac07df5f1a026235b17f5dd85fdcdada289bfda0`.
- Completed TD HEAP.CPP (556 lines) and HEAP.H (349 lines). TD active TFixedIHeap template Save/Load/Code_Pointers/Decode_Pointers bodies are inline in HEAP.H; duplicate implementations in HEAP.CPP are under `#if (0)`. TD object Save/Load callbacks differ from RA raw `sizeof(T)` object images. Source blobs: TD HEAP.CPP `6817e7a50bcbb499afec99d69e28805698f06832`, HEAP.H `690dd70c23b59a9f84ac8d129fb8657ec15ed34f`.
- Source-confirmed defects/robustness gaps: both variants' FixedIHeapClass::Free mutates the base heap and active pointer vector after successful base Free but returns false unconditionally; both ignore ActivePointers.Resize/Add outcomes; FixedHeap ID/Free do not validate pointer alignment/ownership and Free checks only the upper index bound; both loaders reject only count>capacity and do not validate physical slot indices or duplicate IDs before indexing; TD Load propagates per-object Load failure after partial state mutation; RA raw Load ignores object-byte read length and Save ignores Put results. No exploitability claim: outer archive validation/reachability is not established.
- Rust mapping inspected in `crates/rts-core/src/heap.rs`: FixedHeap, FixedIndexHeap, byte-offset HeapHandle, HeapError, RA raw codec, TD callback codecs and active-object visitor. Rust preserves successful-Free/false-return quirk while adding count/index/duplicate/truncation and checked-size validation. RA HEAP.CPP/H rows are Rust-mapped; TD HEAP.CPP is Body reviewed and TD HEAP.H Header reviewed because per-object Save/Load and pointer-fixup parity is split across object implementations.
- Inventory source-path rows remain exactly 1,331. Reconciled statuses: Inventory only 1,046; Partially reviewed 106; Header reviewed 37; Body reviewed 94; Resource reviewed 23; Legacy Reviewed 15; Rust-mapped 10; Tested 0; Complete 0.
- Added TD HEAP.CPP.md and HEAP.H.md; expanded both RA heap guides; updated inventory, Rust cross-reference, roadmap and root/variant README indexes. No C++ or Rust source was modified. Cargo tests were not executed.
- Next: trace complete TD/RA AircraftClass Save/Load/Code_Pointers/Decode_Pointers bodies and object-member pointer transforms; compare TFixedIHeap restoration ordering, failure rollback and save compatibility. Run existing `rts-core::heap` tests in a Rust-enabled environment before any Tested promotion.


## Run 22 — Aircraft header and persistence contract

- Refreshed target main `7c013d250c5da6831d09d2b5625c929a404fee3d`, tree `19b0d7f1b3d5e93e22140b60d61e9c420cf1ea8b`, recursive target tree 619 entries / 570 blobs, complete; pinned upstream tree 1,375 entries / 1,331 blobs, complete.
- Inspected both complete AIRCRAFT.H declarations and exact pinned AIRCRAFT.CPP, HEAP and SAVELOAD bodies/call sites. Added [RA AIRCRAFT.H](REDALERT/AIRCRAFT.H.md), [TD AIRCRAFT.H](TIBERIANDAWN/AIRCRAFT.H.md) and [cross-variant persistence contract](AIRCRAFT-PERSISTENCE-Run22.md).
- Critical correction: RA TFixedIHeap Save/Load serializes raw sizeof(T) bytes; its ptr->Load call is commented out despite AircraftClass Pipe/Straw declarations. TD active HEAP.H template calls per-object Save/Load. TD AircraftClass explicitly declares Code_Pointers/Decode_Pointers overrides; matching definitions were not found in TD AIRCRAFT.CPP. RA inherits pointer hooks through FootClass.
- Both SAVELOAD implementations include Aircraft in ordered heap save/load and global pointer traversal. TD checks per-heap results in a short-circuit chain; RA's shown load sequence does not check each heap result at the individual call site. Houses decode before other object arrays.
- Promoted REDALERT/AIRCRAFT.H and TIBERIANDAWN/AIRCRAFT.H Inventory only → Header reviewed. AIRCRAFT.CPP rows remain Partially reviewed. Inventory recomputed: 1,044 Inventory only; 106 Partially reviewed; 39 Header reviewed; 94 Body reviewed; 23 Resource reviewed; 15 Reviewed; 10 Rust-mapped; 0 Tested; 0 Complete (1,331).
- No Rust/C++ source changes or tests/builds executed. Next: locate TD aircraft pointer override definitions and RA Pipe/Straw callback use; trace base/aircraft pointer fields, member NoInit constructors, load rollback and stable target-ID encoding. Then implement explicit per-variant Rust aircraft snapshots and run heap/round-trip tests.



## Run 23 — Aircraft pointer-fixup resolution

- Refreshed main at `10db52c0057a221b1c1323e5650e000dcb35bfa9`; commit tree `ff3ad13fef9c23fdf85fb37200eb025bc2a4577d`. Complete recursive target tree: 622 entries / 573 blobs, `truncated=false`. Pinned upstream `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`: 1,375 entries / 1,331 blobs, `truncated=false`.
- Re-fetched complete TD/RA AIRCRAFT.CPP, FOOT.CPP and TECHNO.CPP bodies, plus OBJECT.CPP, RADIO.CPP, ABSTRACT.CPP candidates and corresponding declarations. TD AIRCRAFT.CPP (3,591 lines) contains no matching AircraftClass Save/Load/Code_Pointers/Decode_Pointers member definitions. No qualified pointer-fixup definitions were found in the inspected TD/RA Aircraft, Foot, Techno, Object and Radio implementation candidates. This is a bounded negative search, not proof of global absence; remaining translation units, macros, conditional build inputs and generated/link objects must be searched.
- Verified virtual pointer-hook declarations in ObjectClass, RadioClass, TechnoClass and FootClass headers; TD AircraftClass additionally declares explicit overrides. RA AircraftClass inherits pointer hooks. Both SAVELOAD global passes dispatch Aircraft heap Code_Pointers/Decode_Pointers. Houses are coded last and decoded first. The heap iterates active objects and invokes virtual pointer methods. Field-level encodings/null/sentinel behavior remain unresolved.
- Confirmed RA AircraftClass Pipe/Straw methods are not found in the complete RA AIRCRAFT.CPP; the active RA fixed-index heap raw-image path bypasses object Load callback. TD AircraftClass FileClass methods and pointer overrides are declarations without matching definitions in the complete TD AIRCRAFT.CPP. Do not infer callback implementation from the declarations.
- Added `AIRCRAFT-POINTER-FIXUP-Run23.md`; updated Run 22 persistence comparison, Rust cross-reference, inventory reconciliation and root/variant README indexes. No source status promotions: all affected translation units remain at their existing partial/inventory states. Inventory path count remains 1,331 unique paths.
- No Rust/C++ code changed; no Cargo, C++ or runtime parity tests executed.
- Next: search the remaining pinned upstream source tree and project/build inputs for pointer-fixup definitions, macros, conditional compilation and generated objects; inspect every candidate body; then document concrete field transformations and decode failure semantics. Only after that design stable typed IDs and variant-specific codecs, followed by executable round-trip and malformed-reference tests.
