# Aircraft object persistence — TD/RA comparison (Run 22)

**Target repository:** `hasnocool/CnC_Remastered`, branch `main`  
**Authoritative upstream:** `electronicarts/CnC_Remastered_Collection` at `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
**Run-start target:** `7c013d250c5da6831d09d2b5625c929a404fee3d`  
**Target tree:** `19b0d7f1b3d5e93e22140b60d61e9c420cf1ea8b` (619 entries, complete)  
**Upstream tree:** `04a18029c7f15ec50860ec4a01848904500d7f3c` (1,375 entries / 1,331 blobs, complete)

## 1. Critical heap-template distinction

### Red Alert: raw object image

Pinned `REDALERT/HEAP.CPP`, blob `e6fc5d9361c369406a065b29763cd2992728b1ac`, defines `TFixedIHeapClass<T>::Save(Pipe&) const` to write ActiveCount, then each active object's physical `ID(Ptr(i))`, then `file.Put(Ptr(i), sizeof(T))`. Its Load reads count and slot index, activates the slot, reads `sizeof(T)` bytes, then placement-constructs `T(NoInitClass())`. The `ptr->Load(file)` call is explicitly commented out. The byte-read return value is ignored.

RA `AIRCRAFT.H` nevertheless declares `AircraftClass::Save(Pipe&) const` and `Load(Straw&)`. The instantiated heap template does not call those methods in the inspected Save/Load bodies. Their other use, if any, is not established. Do not describe RA AircraftClass persistence as callback-driven merely because these declarations exist.

The RA AircraftClass NoInit constructor explicitly delegates to NoInit constructors for FootClass, FlyClass, Class, SecondaryFacing and SightTimer. This is the containing-object reconstruction path after raw bytes are read. The exact preservation behavior of each subobject requires its own constructor audit and runtime test.

### Tiberian Dawn: per-object callbacks

Pinned `TIBERIANDAWN/HEAP.H`, blob `690dd70c23b59a9f84ac8d129fb8657ec15ed34f`, contains the active template implementation. Save writes ActiveCount and each physical slot ID, then calls `Ptr(i)->Save(file)`; Load reads count and slot ID, activates the slot, then calls `ptr->Load(file)` and returns false immediately if that callback fails. The duplicate template implementation in TD HEAP.CPP is under `#if (0)`; it is not the active implementation.

TD `AIRCRAFT.H` declares FileClass Save/Load and explicit Code_Pointers/Decode_Pointers overrides. The complete TD AIRCRAFT.CPP body fetched for this tranche does not contain matching method definitions. The exact implementation location and linkage remain unresolved; do not claim the callbacks are fully audited yet.

## 2. Global save/load order

Both variants' SAVELOAD.CPP call Map save/load before the object heap sequence. Aircraft is included after Triggers and before Anims. The order is significant because map loading initializes theatre/type data before objects are restored.

- TD object save/load uses a short-circuit boolean chain. Any failed heap callback closes the file and returns false; on save failure it calls Decode_All_Pointers before returning.
- RA's Put_All invokes Aircraft.Save(pipe) in the object sequence. Its load sequence calls Aircraft.Load(straw) among the object heaps; the displayed RA sequence does not check each heap result at those individual call sites. The outer save/load and stream pipeline need complete audit before characterizing recovery.
- Both Code_All_Pointers and Decode_All_Pointers traverse Aircraft. RA Code_All_Pointers codes Houses last because other objects use HouseClass::Class->House while encoding house references. Decode_All_Pointers decodes Houses before the other object arrays so object House pointers can resolve.
- RA Save_Game decodes pointers again after writing to restore the live in-memory graph. TD also performs post-save decoding and has a save-error decode path.

## 3. Pointer-fixup boundary

The heap template loops active objects and invokes each object's virtual Code_Pointers/Decode_Pointers. RA AircraftClass does not redeclare these methods; the declarations are inherited from FootClass. TD AircraftClass explicitly redeclares overrides. The TD definitions were not found in the complete AIRCRAFT.CPP body, so locate them through all source translation units and build/link references. Then enumerate every pointer-bearing AircraftClass and base-class member, its encoded representation, decode dependency and null/sentinel handling.

## 4. Source-confirmed hazards versus unproven reachability

- RA heap Load does not reject negative count, does not validate physical slot index before indexing, and ignores the raw object-byte read length. RA heap Save ignores individual Put results and returns true. These are source-confirmed robustness gaps; external reachability through a malformed save is not established here.
- TD heap Load checks count upper bound and slot-index read length but does not validate negative count or slot index range before indexing. It propagates per-object Load failure after heap state has already been mutated; rollback is not shown in the template body.
- The two formats are not byte-compatible: RA persists native object images; TD dispatches object-specific FileClass codecs. A portable Rust representation should use explicit variant/versioned fields and stable object/target IDs, not native pointers or `sizeof(T)` images.

## 5. Concrete Rust boundary

Existing `crates/rts-core/src/heap.rs` provides fixed/indexed heap abstractions and separate raw/callback codec helpers. Existing aircraft helper/type modules represent selected simulation calculations and partial plans. They do not yet implement:

1. RA AircraftClass native-layout-compatible restore semantics or a proven compatible replacement format;
2. TD AircraftClass field codec and resolved pointer-code overrides;
3. complete object-graph Code_All_Pointers/Decode_All_Pointers ordering;
4. House-before-other-object decode dependencies;
5. transactional load rollback and malformed-stream recovery;
6. executable save/load round-trip and differential fixtures.

No Rust or C++ code changed in this tranche. No Cargo tests, C++ build or retail/runtime save/load test was executed. These files are source/header review only, not Tested or Complete.

## 6. Exact source references

| Source | Evidence |
|---|---|
| `REDALERT/AIRCRAFT.H` | 252-line header; blob `719419c8d7ce1eb1b00482569df03b2016f60e63`; Load/Save declarations and inherited pointer hooks |
| `TIBERIANDAWN/AIRCRAFT.H` | 262-line header; blob `0abf3439c87c2d14d569efc282f97887d9a4f6d6`; FileClass callbacks and explicit pointer overrides |
| `REDALERT/HEAP.CPP` | 664-line body; blob `e6fc5d9361c369406a065b29763cd2992728b1ac`; raw object image and disabled callback call |
| `TIBERIANDAWN/HEAP.H` | 349-line header; blob `690dd70c23b59a9f84ac8d129fb8657ec15ed34f`; active object callback template |
| `REDALERT/SAVELOAD.CPP` | blob `5e4d8365afb3c5315b2969c5e8d109d4cf562c8f`; Aircraft heap order and pointer pass |
| `TIBERIANDAWN/SAVELOAD.CPP` | blob `8f477c23fbc10034ac35c00c495139089ccb7ffc`; checked heap chain and pointer pass |


## Pointer-fixup resolution follow-up — Run 23

See [Aircraft pointer-fixup resolution audit](AIRCRAFT-POINTER-FIXUP-Run23.md). The complete TD and RA aircraft translation units and the Foot/Techno/Object/Radio implementation candidates were re-fetched at the pinned commit. The declared pointer virtuals were not found as qualified definitions in those candidate files. This is a bounded negative result, not proof that no definition exists elsewhere in the full source/build inputs. The global save/load ordering is established, but per-field transformations remain unproven.
