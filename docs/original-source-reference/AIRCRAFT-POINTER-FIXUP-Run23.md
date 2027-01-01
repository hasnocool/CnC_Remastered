# Aircraft pointer-fixup resolution audit — Run 23

**Target:** `hasnocool/CnC_Remastered`, branch `main`  
**Authoritative upstream:** `electronicarts/CnC_Remastered_Collection`  
**Pinned upstream:** `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

## Scope and evidence boundary

This tranche re-fetched the complete pinned translation units for both variants' `AIRCRAFT.CPP`, `FOOT.CPP`, and `TECHNO.CPP`, plus the related `AIRCRAFT.H`, `FOOT.H`, `TECHNO.H`, `OBJECT.H`, and `RADIO.H` declarations. It also re-read both `SAVELOAD.CPP` pointer traversal functions.

The following are **negative search results within explicitly inspected files**, not a claim that a definition is absent from every file in the upstream repository.

## 1. Aircraft methods and callback declarations

### Tiberian Dawn

Pinned `TIBERIANDAWN/AIRCRAFT.H` declares:

- `bool Load(FileClass& file)`
- `bool Save(FileClass& file)`
- `virtual void Code_Pointers(void)`
- `virtual void Decode_Pointers(void)`

The complete 3,591-line `TIBERIANDAWN/AIRCRAFT.CPP` was fetched and searched for all four matching member definitions. None occurs in that translation unit. This does not establish whether a definition is supplied by another translation unit, macro-generated source, or a different linked object.

The same lookup was performed in the complete `TIBERIANDAWN/FOOT.CPP`, `TECHNO.CPP`, `OBJECT.CPP`, `RADIO.CPP`, and `ABSTRACT.CPP`. No qualified `Code_Pointers` or `Decode_Pointers` member definitions were found in those six candidate implementation files. Their headers do declare virtual methods at multiple levels:

- `ObjectClass` — `OBJECT.H`
- `RadioClass` — `RADIO.H`
- `TechnoClass` — `TECHNO.H`
- `FootClass` — `FOOT.H`
- `AircraftClass` — `AIRCRAFT.H`

The declarations establish a virtual interface chain, but do not reveal the concrete implementation or which level owns each pointer transform. No pointer-field encoding algorithm is inferred from the declarations.

### Red Alert

Pinned `REDALERT/AIRCRAFT.H` declares `Load(Straw&)` and `Save(Pipe&) const`, but does not redeclare pointer-fixup methods. The complete `REDALERT/AIRCRAFT.CPP` contains no matching AircraftClass Save/Load or Code_Pointers/Decode_Pointers definitions.

The pointer virtual declarations are present in `REDALERT/OBJECT.H`, `RADIO.H`, `TECHNO.H`, and `FOOT.H`. No qualified definitions were found in the inspected `OBJECT.CPP`, `RADIO.CPP`, `TECHNO.CPP`, `FOOT.CPP`, or `AIRCRAFT.CPP` files. This remains an unresolved implementation-location question, not proof of a broken upstream link: other translation units and generated/link inputs have not yet been exhaustively searched.

RA's active `TFixedIHeapClass<T>::Save/Load` path remains the raw-object-image path documented in Run 22. The class Pipe/Straw declarations must not be assumed to participate in that heap path.

## 2. Global pointer traversal facts

The TD and RA `SAVELOAD.CPP` implementations both call the Aircraft heap's `Code_Pointers` and `Decode_Pointers` methods from the global pointer passes. The heap template iterates active objects and dispatches the virtual methods on each object.

The verified dependency order is:

1. Global Code pass visits Map and the object arrays, including Aircraft.
2. Base/logic/layer/score/base state and selected-object references are processed.
3. DLL pointer coding occurs.
4. Houses are coded last, because other objects use the HouseClass control-class/House relationship while encoding House references.
5. Decode begins with Map and then Houses before DLL and the other object arrays, including Aircraft.
6. Logic, map layers, Score, Base and selected-object references are decoded afterward.

This is an ordering contract, not a field-level pointer map. The exact member transformations, null/sentinel encodings, invalid-reference behavior and TD Aircraft override implementation remain unresolved.

## 3. Source blob identities

All paths below were fetched at the pinned upstream commit.

| File | Blob SHA | Lines |
|---|---|---:|
| TD AIRCRAFT.CPP | `739c06d9bd774e60c67b327d95413c418ffb12c4` | 3,591 |
| TD AIRCRAFT.H | `0abf3439c87c2d14d569efc282f97887d9a4f6d6` | 262 |
| TD FOOT.CPP | `eeb5989afc63e1acf1024703958cb8df4900e5f2` | 2,098 |
| TD FOOT.H | `3a76c2e28a7c9e0fdd0525a7890be688d4400b8b` | 305 |
| TD TECHNO.CPP | `9d55d0a6284b406fc8948bce8ca86be252a8ad4c` | 4,826 |
| TD TECHNO.H | `ad8f36a6b6f36bcf12d240445afa3767e05aca15` | 400 |
| TD OBJECT.CPP | `36217870fefb86fb12cf5d0b95359b75ca8bd6c4` | 1,714 |
| TD OBJECT.H | `6c9a9516f53dba97a9301a9df797273c470885fe` | 263 |
| TD RADIO.CPP | `3ab7b6fc45ecf704df1313be946b2f88de020800` | 250 |
| TD RADIO.H | `ce0fe051546353a1e7237ca82dd2c6977a96bc72` | 106 |
| RA AIRCRAFT.CPP | `729ecd1a983006da02df42aba7d060d4c4fb032c` | 4,451 |
| RA FOOT.CPP | `3e813c68d3265ae92ca36d024f19bd4e099835c9` | 2,636 |
| RA FOOT.H | `244833b8fb58458327826a7b28edf64f0e1c6e86` | 383 |
| RA TECHNO.CPP | `a29078577ac77218d2cff4e2dcd549455ac27f48` | 6,972 |
| RA TECHNO.H | `f33b8ef03d8ad4d0d6572332e5bd180ce5329fbb` | 410 |
| RA OBJECT.CPP | `2e3a38df26b561f0d500e08f28e70a658985cff2` | 2,505 |
| RA OBJECT.H | `0c9b1eac08f6be92db74acae98092677912b09e3` | 274 |
| RA RADIO.CPP | `8c8291072e2b2c0f771183d5459e6a7fa3c7c14f` | 291 |
| RA RADIO.H | `011d8c6a435308a1b6397cbd57d566ddea81a5d4` | 105 |
| TD SAVELOAD.CPP | `8f477c23fbc10034ac35c00c495139089ccb7ffc` | 1,616 |
| RA SAVELOAD.CPP | `5e4d8365afb3c5315b2969c5e8d109d4cf562c8f` | 1,654 |

## 4. Rust implications

The existing Rust heap and aircraft helpers do not provide the source's virtual object-graph pointer transformation. A correct Rust design should not imitate native pointers or raw C++ vtable/object bytes. It needs:

- stable typed object IDs per heap/domain;
- explicit optional/sentinel reference representation;
- a pre-save reference-validation/encoding pass;
- variant-specific object scalar codecs (TD callback format versus RA raw-image source behavior);
- Houses-before-other-objects decode dependency;
- validation that every decoded ID resolves to the expected object kind;
- transactional load construction so a failed decode cannot leave partially active heaps;
- round-trip and malformed-reference tests.

Do not mark the aircraft classes Rust-mapped or Tested based on heap primitives alone.

## 5. Status and next work

No source inventory status was promoted in this tranche. Existing TD/RA AIRCRAFT.CPP, FOOT.CPP, TECHNO.CPP, OBJECT.CPP, RADIO.CPP and SAVELOAD.CPP rows remain at their prior statuses because the full translation units are not all audited and the pointer method definitions are not located. The inventory remains 1,331 unique source paths.

Next, search the remaining pinned source tree and build/project inputs for pointer-fixup definitions, macros, conditional compilation and link-time generated objects. Then trace the actual field transformations from the concrete implementation. If no definitions exist in the complete source/build inputs, document the unresolved upstream build/link condition rather than inventing behavior.

No Rust or C++ source was changed. No Cargo, C++ or runtime parity tests were executed.
