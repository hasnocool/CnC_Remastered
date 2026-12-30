# REDALERT/HEAP.CPP — fixed and indexed heap implementation

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `e6fc5d9361c369406a065b29763cd2992728b1ac` · 664 lines.

## Review scope and purpose

The complete translation unit was inspected, including fixed-block allocation, active-object indexing, typed object serialization and pointer traversal. It explicitly instantiates TFixedIHeapClass for Red Alert runtime object/type classes, including AircraftClass, BuildingClass, HouseClass, InfantryClass, UnitClass, VesselClass and TemplateClass.

The header contract is in [HEAP.H](HEAP.H.md). The concrete Rust counterpart is `crates/rts-core/src/heap.rs`. Status: **Rust-mapped**; parity tests have not been executed.

## FixedHeapClass

- Constructor: stores supplied block Size; initializes IsAllocated=false, TotalCount=0, ActiveCount=0 and Buffer=null.
- Destructor calls Clear.
- Set_Heap(count, buffer) (166): clears prior state; rejects zero Size; count zero succeeds as a disabled heap; resizes FreeFlag; allocates count*Size bytes when no external buffer is supplied; records ownership and TotalCount. It does not explicitly reject negative count/size or check signed multiplication overflow.
- Allocate() (222): when ActiveCount < TotalCount, finds the first false FreeFlag entry, marks it true, increments ActiveCount and returns that physical slot. Exhaustion returns null.
- Free(pointer) (253): computes ID; checks only index < TotalCount, then tests/clears FreeFlag[index] and decrements ActiveCount. It does not test index >= 0 or require slot alignment.
- ID(pointer) (287): returns pointer difference from Buffer divided by Size, or -1 for null/zero Size. It does not independently validate buffer ownership or alignment.
- Clear() (312): deletes Buffer only when owned, resets Buffer/ownership/counts and clears FreeFlag. Caller-owned storage is not deleted.
- Free_All() (343): sets ActiveCount to zero and resets every FreeFlag; object bytes are not zeroed.

## FixedIHeapClass

- Free_All() (369): deletes active-pointer entries, then calls base Free_All.
- Clear() (392): clears base heap and active pointer vector.
- Set_Heap(count, buffer) (417): clears, initializes base heap, calls ActivePointers.Resize(count), and returns true without checking the resize result.
- Allocate() (443): base allocation; appends pointer to ActivePointers, zeroes exactly Size bytes with memset and returns pointer. The Add result is unchecked.
- Free(pointer) (470): when base Free succeeds, deletes the pointer from ActivePointers, but returns false unconditionally. The heap/vector can be mutated even though the caller receives failure.
- Logical_ID(pointer) (497): linear scan of active pointers, returning active-order index or -1; O(ActiveCount).

ActivePointers order is distinct from physical slot order. A freed low slot can be reused by a later allocation but appended at the end of the active iteration order.

## TFixedIHeapClass serialization

Save (524) writes native ActiveCount, then each active object's physical ID and exactly sizeof(T) raw bytes. Iteration follows ActivePointers. Individual Pipe::Put results are not checked; the method returns true unconditionally.

Load (566) reads ActiveCount and checks only short count-read and a_count > TotalCount. Each record reads a physical index, obtains (*this)[idx], sets FreeFlag[idx], increments ActiveCount, appends the pointer, reads sizeof(T) bytes without checking the returned byte count, then performs `new(ptr) T(NoInitClass())`. Negative count, invalid/negative index, duplicate IDs and truncated object payload are not rejected in this body.

Code_Pointers (633) and Decode_Pointers (656) iterate ActivePointers order and dispatch each object's corresponding virtual method. They do not serialize ActivePointers themselves.

## Source-confirmed hazards

1. Negative count bypasses the loop because only the upper bound is checked.
2. Physical index is not validated before heap and FreeFlag indexing.
3. Duplicate IDs are not rejected before ActiveCount increments.
4. Truncated object image length is ignored.
5. ID uses pointer subtraction/division without ownership or alignment validation; Free checks only the upper index bound.
6. Successful FixedIHeap Free mutates storage/vector but returns false.
7. ActivePointers.Resize and Add outcomes are ignored.
8. Save ignores individual Put results.

These are source-level robustness defects. Outer archive authentication/decryption and malformed-input reachability were not established; no exploitability claim is made.

## Rust comparison

`crates/rts-core/src/heap.rs` implements FixedHeap, FixedIndexHeap, HeapHandle and HeapError. It maps first-free allocation, physical slots, active pointer order, zero-on-indexed-allocation, logical IDs, clear/free-all, RA raw records, TD callback codecs and active-object visitation. It preserves the unusual indexed Free=false return.

Rust intentionally rejects negative counts, negative/out-of-range IDs, duplicate active slots and truncated raw records; checked multiplication prevents size overflow; byte-offset handles replace native pointers. Rust does not reproduce undefined C++ behavior from invalid pointer arithmetic. Rust `id` still divides offsets by block size without checking alignment; callers must validate range before slot access.

Seven heap tests are authored in this module, including allocation/reuse, supplied storage, indexed free return behavior, RA raw round-trip, TD callback round-trip and disabled-heap behavior. They were not executed in this run.

## Dependencies and callers

Depends on BooleanVectorClass, DynamicVectorClass<void *>, Pipe, Straw, NoInitClass and each instantiated T's Save/Load/Code_Pointers/Decode_Pointers methods. SAVELOAD.CPP invokes object heaps; Aircraft is one concrete instantiation. The scalar aircraft persistence proof is in [SAVELOAD.CPP](SAVELOAD.CPP.md).