# REDALERT/HEAP.CPP — fixed indexed heap implementation

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `e6fc5d9361c369406a065b29763cd2992728b1ac` · 664 lines.

## Purpose and reviewed scope

This translation unit implements fixed-size heap allocation and the active-object index used by the game object registries. This tranche inspected FixedIHeapClass::Free and Logical_ID plus the complete TFixedIHeapClass<T>::Save, Load, Code_Pointers and Decode_Pointers bodies (source lines 470–664). The other heap allocation/compaction methods remain unaudited. Status: **Partially reviewed**.

## TFixedIHeapClass<T>::Save — line 524

1. Writes `ActiveCount` as a native int.
2. Iterates active entries from index 0 to ActiveCount-1.
3. Resolves each object's physical heap slot using `ID(Ptr(i))` and writes that native int.
4. Writes exactly `sizeof(T)` bytes beginning at the object pointer.
5. Returns true unconditionally; individual Pipe::Put results are not checked in this body.

The stored physical index preserves the object's heap location, which the source comment ties to TARGET translation.

## TFixedIHeapClass<T>::Load — line 566

1. Reads native-int `a_count`; rejects a short count read.
2. Rejects only `a_count > TotalCount`. There is no explicit negative-count rejection.
3. For each item, reads native-int `idx`; rejects a short index read.
4. Obtains the object slot with `(*this)[idx]`, sets `FreeFlag[idx]=true`, increments ActiveCount and adds the pointer to ActivePointers.
5. Reads `sizeof(T)` raw bytes into that slot. The return length from this object-byte read is ignored.
6. Executes placement construction `new(ptr) T(NoInitClass())` after the raw bytes have been copied. The old per-object `ptr->Load(file)` path is commented out.
7. Returns true.

**Source-confirmed malformed-input hazards:** negative a_count is accepted as an empty loop; idx is not range-checked before heap and FreeFlag indexing; a truncated object image is not detected by checking the Get return. These are code-level robustness defects if malformed input reaches the template. The enclosing digest/decryption validation and reachability of malformed bytes were not proven here, so exploitability is not asserted.

## Pointer traversal — lines 633 and 656

Code_Pointers and Decode_Pointers each iterate ActiveCount and invoke the corresponding virtual method on Ptr(i). They do not encode the heap's ActivePointers vector itself in these methods; the object methods transform pointer-bearing fields.

## Supporting active-index methods

FixedIHeapClass::Free delegates to FixedHeapClass::Free and removes the pointer from ActivePointers only when the base Free reports success. Logical_ID linearly scans active pointers, returning the active-vector index for an exact pointer match or -1 for null/not-found. It is explicitly linear time.

## Aircraft persistence proof

RA SAVELOAD.CPP calls Aircraft.Save/Load as one of the object heaps. TFixedIHeapClass serializes each AircraftClass as a raw `sizeof(AircraftClass)` image. RA AircraftClass(NoInitClass) delegates to FlyClass(NoInitClass); the FlyClass NoInit constructor is empty. Consequently, serialized FlyClass scalar fields SpeedAccum and SpeedAdd are restored by the raw object read and are not overwritten by the NoInit constructor. This is a source-level proof of the persistence mechanism.

The pointer-code pass is separate: Code_All_Pointers invokes Aircraft.Code_Pointers before Put_All writes the heap image; Decode_All_Pointers invokes Aircraft.Decode_Pointers after the object heaps are loaded. Save_Game also decodes pointers after writing to restore the live process graph.

## Rust mapping and evidence

No Rust equivalent of the original pointer-bearing fixed heap or raw object image is established. The safe port should use explicit versioned records, stable object IDs and typed pointer/reference fixups. Do not copy native C++ object bytes as a portable format. No Rust/C++/retail tests executed; source contract only.
