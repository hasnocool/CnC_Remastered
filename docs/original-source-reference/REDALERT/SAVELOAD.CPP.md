# REDALERT/SAVELOAD.CPP — global save/load ordering (selected bodies)

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
Blob: `5e4d8365afb3c5315b2969c5e8d109d4cf562c8f` · 1,654 lines.

## Purpose and reviewed scope

This translation unit coordinates global game-state serialization, compression/encryption, object heaps, map/logic layers and pointer fixups. This tranche inspected Put_All, Save_Game's pointer/pipe sequence, the object-load sequence in Load_Game, and Code_All_Pointers / Decode_All_Pointers. The remainder of the file, including all error branches and post-load reconciliation, remains open. Status: **Partially reviewed**.

## Save order

Put_All writes scenario state, then Map, then object heaps in a fixed sequence. The Aircraft heap is written after Triggers and before Anims. Subsequent heaps include Buildings, Bullets, Infantry, Overlays, Smudges, Templates, Terrains, Units, Factories and Vessels. Logic, trigger target lists, map layers, Score and Base follow. Non-network saves call Call_Back between major sections.

Save_Game determines the network-save mode, calls Code_All_Pointers before opening/writing the serialized state, builds the SHAPipe → BlowPipe encryption → LZOPipe compression chain, calls Put_All, finalizes the digest and pipe, then calls Decode_All_Pointers to restore the in-memory graph. The exact error handling and all pipeline failure conditions require further review.

## Load order

Load_Game loads Map before object heaps because Map.Load restores the theatre before objects are created. It then loads Houses, TeamTypes, Teams, TriggerTypes, Triggers and Aircraft, followed by the remaining object heaps. Logic and trigger lists, map layers, Score and Base are loaded later. Decode_All_Pointers runs after the relevant serialized state has been loaded, followed by Map.Init_IO, redraw invalidation and Post_Load_Game.

## Pointer coding order

Code_All_Pointers first codes Map, then team/trigger collections and object heaps including Aircraft, then Logic and each Map.Layer, Score and Base. It also transforms currently selected object pointers and calls DLL_Code_Pointers. The source comments require Houses to be coded last because HouseClass::Class->House is used to encode House pointers held by other objects.

Decode_All_Pointers reverses the dependency priority: Map first, Houses next, DLL data, then object heaps including Aircraft, Logic/layers, Score and Base. Houses are decoded early so other objects can resolve their House references. Selected-object pointers are converted back from TARGET values later in the method.

## Connection to HEAP and FlyClass

The per-heap byte format and NoInit placement construction are documented in [HEAP.CPP](HEAP.CPP.md). The raw object image includes inherited FlyClass data, so RA SpeedAccum and SpeedAdd are restored as scalar bytes. The Code_Pointers/Decode_Pointers calls handle pointer-bearing members separately; they are not the mechanism that restores those scalar fields.

## Rust mapping and evidence

No Rust global save coordinator currently reproduces the complete map/object/layer ordering or the original pointer transformation protocol. A portable Rust implementation should encode explicit records and stable IDs, validate counts and indices, and restore references in dependency order. Do not adopt native sizeof(T) snapshots as a cross-platform format. No tests or runtime save/load parity were executed.
