# REDALERT/COORDA.ASM — variant fixed-point audit

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`  
RA blob: `d9510b73e1904eaeb89904042cdfd67234e5a1cd` · 127 lines.  
TD comparison blob: `398ab7c02116f5dcfda475a8f67f0a49d596edc9` · 132 lines.  
Shared header blob: `912c662ed5e6038db56209f0698695e5fe22363e`.

## Red Alert active routines

### Cardinal_To_Fixed

Signature: `unsigned int Cardinal_To_Fixed(unsigned base, unsigned cardinal)`. Initializes EAX to `0xFFFFFFFF`; when base is zero, returns that sentinel. Otherwise shifts cardinal left 16 and divides by base. This is 16.16 scaling.

### Fixed_To_Cardinal

Signature: `unsigned int Fixed_To_Cardinal(unsigned base, unsigned fixed)`. Multiplies base by fixed, adds `0x8000`, shifts right 16 and returns. Unlike TD, there is no explicit high-byte saturation test.

## Tiberian Dawn comparison

TD uses 8.8 scaling: zero base returns `0xFFFF`; Cardinal_To_Fixed shifts cardinal by 8; Fixed_To_Cardinal adds `0x80`, tests `0xFF000000`, saturates to `0xFFFF` when set, otherwise shifts right 8.

## Header discrepancy

Both variants use the same `COORDA.h` blob. Its prose and disabled sample assembly describe 1/256 (8.8) precision, which matches TD but not active RA COORDA.ASM. The active RA assembly is 16.16. RA FlyClass::Fly_Speed does not call this Fixed_To_Cardinal routine in its inspected body; it uses C++ `maximum * fixed(speed, 256)`.

## FlyClass state persistence boundary

RA FLY.H's normal constructor initializes SpeedAccum and SpeedAdd; its NoInit constructor is empty. RA AircraftClass's NoInit constructor delegates to FlyClass(NoInit). SAVELOAD.CPP calls Aircraft.Save/Load and includes Aircraft.Code_Pointers/Decode_Pointers in global pointer fixup. This confirms the containing collection participates in save/load and fixup, but exact scalar field restoration still requires the ArrayOf/stream load implementation. Do not infer that FlyClass's scalar fields are pointer-coded.

TD FLY.H declares Code_Pointers/Decode_Pointers, but the complete TD FLY.CPP does not define them. The exact definition/call resolution remains unresolved and must be traced through the build and base/containing-object implementation.

## Rust mapping and evidence

`rts-core::fly::FlyState` has variant-specific speed helpers. The TD path implements 8.8 rounding/saturation; RA path models its C++ fixed(speed,256) behavior. No tests, C++ builds or runtime differential checks were executed in this run.
