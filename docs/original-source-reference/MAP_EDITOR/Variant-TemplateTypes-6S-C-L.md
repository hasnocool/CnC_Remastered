# Tranche 6S-C-L — TD/RA TemplateTypes comparison

Pinned upstream: **f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae**.

Tiberian Dawn declares IDs0–215 (216 entries); it has no corresponding declarations in the 352–383 range. This tranche advances only Red Alert.

## Red Alert IDs352–383

| IDs | Declarations | Footprints | Theatre |
|---|---|---|---|
| 352–366 | WALL0024–WALL0038 | 2×2 | Interior only |
| 367–370 | WALL0039–WALL0042 | 2×3 | Interior only |
| 371–376 | WALL0043–WALL0048 | 3×2 | Interior only |
| 377 | WALL0049 | 3×3 | Interior only |
| 378 | Bridge1h | 5×3 | Temperate + Snow |
| 379 | Bridge2h | 5×2 | Temperate + Snow |
| 380 | Bridge1ax | 5×3 | Temperate + Snow |
| 381 | Bridge2ax | 5×1 | Temperate + Snow |
| 382 | Bridge1x | 5×4 | Temperate + Snow |
| 383 | Bridge2x | 5×5 | Temperate + Snow |

All 32 use TemplateTypeFlag.None through the five-argument constructor. The explicit theatre split matters: wall entries 352–377 are Interior-only; bridge entries 378–383 are Temperate/Snow-only.

## Cross-variant and Rust interpretation

- TD declaration enumeration remains 216/216.
- RA declaration enumeration advances to 384/401; 17 declarations remain (IDs384–400).
- Both source inventory rows remain Partially reviewed pending full static initialization, dependency/consumer and GamePlugin serializer audits.
- Rust RA asset metadata has matching IDs, stems and theatre masks for this tranche. Its symbolic names insert underscores for Bridge1ax/Bridge2ax; source asset stems remain exact (BR1X, BR2X).
- Rust metadata still omits C# dimensions, flags, IconMask and thumbnail behavior. The existing per-cell map model can store IDs/icons, but it does not implement C# multi-cell template selection/placement semantics.

## Verification

- RA source blob: **027bb5658e2297cf2ade84f9a01567acc8238db8**, pinned at **f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae**.
- Rust catalog blob at target checkpoint: **3421a4150067b88c6312c880ccdc43d461a654ba**.
- Exactly 32 contiguous declarations IDs352–383 at lines376–407.
- Rust catalog contains exactly 32 contiguous metadata rows IDs352–383.
- Rust-mapped=0, Tested=0, Complete=0 for the C# TemplateTypes source.
