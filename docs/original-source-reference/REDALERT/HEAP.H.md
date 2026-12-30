# REDALERT/HEAP.H — fixed indexed heap declarations

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `ac07df5f1a026235b17f5dd85fdcdada289bfda0` · 196 lines.

## Complete header contract

Declares the Red Alert fixed-block heap, typed adapter, active-index heap and typed serializable active-index adapter. Includes vector.h; implementation bodies are in HEAP.CPP. Concrete Rust mapping: `crates/rts-core/src/heap.rs`.

### FixedHeapClass

Public: constructor FixedHeapClass(int size), virtual destructor; const Count/Length/Avail accessors; virtual ID(void const*) const, Set_Heap, Allocate, Clear, Free and Free_All; public mutable/const physical slot operators.

Protected: IsAllocated bit, Size, TotalCount, ActiveCount, Buffer and FreeFlag BooleanVectorClass bitmap. Private copy construction/assignment are unsupported.

### TFixedHeapClass<T>

Constructs FixedHeapClass with sizeof(T); typed ID, Alloc, Free and typed reference indexing. This adapter adds no object lifecycle or serialization.

### FixedIHeapClass

Derives from FixedHeapClass and adds DynamicVectorClass<void *> ActivePointers. Overrides Set_Heap, Allocate, Clear, Free and Free_All; exposes Logical_ID overloads and Active_Ptr accessors. ActivePointers preserves logical iteration order independent of physical slot number. Header comments estimate four bytes per potential object for the 32-bit target.

### TFixedIHeapClass<T>

Constructs indexed heap with sizeof(T). Exposes typed ID/Logical_ID, Alloc, Free, Save, Load, Ptr and Raw_Ptr, plus Code_Pointers/Decode_Pointers. Ptr indexes ActivePointers unchecked; Raw_Ptr validates physical index against Length before indexing.

## Rust mapping

`crates/rts-core/src/heap.rs` supplies FixedHeap and FixedIndexHeap with byte-offset HeapHandle values, checked slot access, active-order storage and variant-specific serialization hooks. It avoids native pointer persistence. Red Alert is Rust-mapped; tests remain unexecuted.