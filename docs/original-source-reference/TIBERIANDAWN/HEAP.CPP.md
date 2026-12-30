# TIBERIANDAWN/HEAP.CPP — fixed and indexed heap implementation

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `6817e7a50bcbb499afec99d69e28805698f06832` · 556 lines.

## Purpose and scope

Complete translation-unit body review. Implements base fixed-block allocation and active-pointer indexing. TD typed object Save/Load/pointer traversal definitions are active inline in HEAP.H. Duplicate template implementations in this .CPP are inside #if (0) and are not active compiled definitions.

## FixedHeapClass

Constructor stores Size and initializes ownership/counts/Buffer. Destructor calls Clear. Set_Heap clears old state, rejects zero Size, treats count zero as successful disabled heap, resizes FreeFlag, allocates count*Size bytes when no external buffer is supplied, records ownership and TotalCount. Allocate selects first false FreeFlag, marks it, increments ActiveCount and returns physical slot. Free computes ID and checks only index < TotalCount before clearing the flag and decrementing count. ID divides pointer difference by Size without alignment/ownership validation. Clear deletes only owned storage and resets fields. Free_All resets ActiveCount and allocation flags without zeroing slot bytes.

## FixedIHeapClass

Free_All clears ActivePointers then invokes base Free_All. Clear clears base storage and active vector. Set_Heap clears, initializes base heap, resizes ActivePointers and returns true without checking Resize. Allocate obtains base slot, appends pointer, zeroes Size bytes and returns slot; Add result is unchecked. Free removes the pointer only when base Free succeeds but returns false unconditionally. This matches the RA source defect.

## TFixedIHeap template implementation location

The duplicate TFixedIHeap Save/Load/Code_Pointers/Decode_Pointers block in this .CPP is disabled by #if (0), near lines 404–555. Active TD definitions are inline in [HEAP.H](HEAP.H.md). TD Save writes count and physical ID with checked FileClass::Write results, then calls each object Save and propagates failure. TD Load reads count and rejects only count > TotalCount, reads physical ID without range/duplicate validation, activates the slot and appends its pointer, then calls object Load; a failed object load returns false after partial mutation. Code/Decode iterate active order and call object virtual methods.

The disabled duplicate implementation must not be mistaken for the active compiled template definition.

## Rust mapping and evidence

`crates/rts-core/src/heap.rs` provides FixedHeap/FixedIndexHeap and callback-based TD object codecs. This is a concrete structural mapping. The TD source row remains Body reviewed because per-object Save/Load and pointer-fixup parity are object-specific and not all traced. Tests were not executed.