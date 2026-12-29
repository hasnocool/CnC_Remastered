# REDALERT/HEAP.H — fixed indexed heap declarations

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `ac07df5f1a026235b17f5dd85fdcdada289bfda0` · 196 lines.

## Purpose and reviewed scope

The header defines the fixed-size heap hierarchy and a typed adapter for collections whose allocated objects are iterated in active order. This tranche inspected the FixedIHeapClass and TFixedIHeapClass declarations; the preceding FixedHeapClass/FixedIHeapClass contracts and all inherited members still require a complete header audit. Status: **Partially reviewed**.

## Relevant declarations

### FixedIHeapClass

Derives from FixedHeapClass and adds a `DynamicVectorClass<void *>` named `ActivePointers`. The public API includes Set_Heap, Allocate, Clear, Free, Free_All, Logical_ID overloads, and Active_Ptr overloads. The vector is explicitly documented as an array of allocated-object pointers that supports efficient active-object iteration and custom sorting; its per-potential-object pointer overhead is stated as four bytes in this 32-bit source.

### TFixedIHeapClass<T>

The template derives from FixedIHeapClass and constructs the base with `sizeof(T)`. It exposes typed ID/Logical_ID, Alloc, Free, Ptr and Raw_Ptr wrappers, plus virtual Save, Load, Code_Pointers and Decode_Pointers. `Ptr(index)` indexes ActivePointers directly and casts to T*. `Raw_Ptr(index)` checks `0 <= index < Length()` before indexing the underlying fixed heap.

The declaration does not itself prove serialized layout or error handling; those bodies are in HEAP.CPP.

## Rust mapping

No equivalent fixed-capacity indexed object heap with stable physical slots, active pointer ordering and virtual pointer fixup is established. `rts-core::map::MapDimensions` is unrelated geometry storage. A Rust save format should use explicit typed records and stable IDs rather than native pointer-bearing object bytes.

## Remaining audit

Inspect the complete FixedHeapClass and FixedIHeapClass member layouts, initialization, allocation/free invariants, template instantiations and callers. No tests executed.
