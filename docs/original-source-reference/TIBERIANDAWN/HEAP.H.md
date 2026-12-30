# TIBERIANDAWN/HEAP.H — fixed indexed heap and inline object serialization

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `690dd70c23b59a9f84ac8d129fb8657ec15ed34f` · 349 lines.

## Complete header contract

Declares the Tiberian Dawn fixed-block heap, typed wrapper, active-index heap and typed object heap. Unlike the Red Alert header, TD HEAP.H contains active inline template bodies for object Save/Load and pointer traversal.

### FixedHeapClass

Public constructor/destructor; non-const Count, Length, Avail and ID; virtual Set_Heap, Allocate, Clear, Free and Free_All. Slot operator is protected and returns void*. Protected fields: IsAllocated bit, Size, TotalCount, ActiveCount, Buffer and BooleanVectorClass FreeFlag. Copy construction/assignment are private and unsupported.

### TFixedHeapClass<T>

Constructs base with sizeof(T), provides typed ID, Alloc and Free and a protected typed slot operator. Its inline Free calls FixedHeapClass::Free but does not return the int result despite declaring int; callers must not rely on this return value.

### FixedIHeapClass

Adds DynamicVectorClass<void *> ActivePointers and overrides Set_Heap, Allocate, Clear, Free and Free_All. Active_Ptr indexes the vector without an explicit bounds check. Unlike RA, the TD declaration does not expose Logical_ID.

### TFixedIHeapClass<T>

Adds typed ID, Alloc, Free overloads, Save/Load, Code_Pointers/Decode_Pointers and Ptr/Raw_Ptr. Ptr indexes ActivePointers unchecked; Raw_Ptr checks physical index against Length.

## Active inline template bodies

- Save writes ActiveCount and each physical ID, checking each FileClass::Write result; then calls each object's Save and propagates false.
- Load reads ActiveCount and rejects only values greater than TotalCount. It reads physical IDs but does not validate negative/out-of-range/duplicate IDs before indexing `(*this)[idx]` and `FreeFlag[idx]`. It increments ActiveCount, appends the pointer and calls object Load. An object Load failure returns false after partial heap mutation.
- Code_Pointers and Decode_Pointers iterate ActivePointers order and dispatch each object's virtual method.
- Duplicate copies in HEAP.CPP are under #if (0); HEAP.H contains the active definitions.

## Rust mapping and evidence

`crates/rts-core/src/heap.rs` contains FixedHeap/FixedIndexHeap, callback-based TD object Save/Load codecs and active-object visitation for pointer transforms. Stable byte-offset handles and checked slot access replace native pointers. TD remains Body reviewed because exact per-object serialization/fixup parity is distributed across concrete object implementations. Heap tests are authored but unexecuted.