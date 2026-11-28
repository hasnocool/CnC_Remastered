# Tranche 6S-C-K — Tiberian Dawn / Red Alert TemplateTypes comparison

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`.

## Declaration coverage

| Variant | Total declarations | Documented after this tranche | Remaining |
|---|---:|---:|---:|
| Tiberian Dawn | 216 (IDs 0–215) | 216/216 | 0 |
| Red Alert | 401 (IDs 0–400) | 352/401 | 49 (IDs 352–400) |

Tiberian Dawn has no corresponding IDs 320–351. This tranche advances only the RA registry.

## Red Alert IDs 320–351

| IDs | Fields | Footprint | Theatre |
|---|---|---|---|
| 320–328 | STRP0003–STRP0011 | 1×1 each | Interior only |
| 329–350 | WALL0001–WALL0022 | 1×1 each | Interior only |
| 351 | WALL0023 | **2×2** | Interior only |

All 32 use Flag=None through the five-argument constructor. The 2×2 WALL0023 declaration provides four logical row-major icon positions; the runtime IconMask is populated only where theatre-specific tile lookup succeeds.

## Cross-variant interpretation

- IDs are variant-local. TD's declaration set ends at 215; RA's registry continues through 400.
- The C# editor TemplateType contract includes dimensions, flags, theatre whitelist, icon mask and thumbnail. RA ID351 demonstrates why the width/height fields are not optional metadata.
- Rust's RA asset catalog matches all 32 IDs, keys and Interior mask=4, but the metadata does not include the C# editor dimensions/flags/mask or thumbnail/UI behavior. The separate Rust runtime TemplateTypeInfo is not connected to the editor catalog.
- Neither TemplateTypes inventory row is promoted by this declaration slice: both remain Partially reviewed pending full registry dependency/consumer/initialization and GamePlugin serialization review.

## Evidence

- RA TemplateTypes source blob: `027bb5658e2297cf2ade84f9a01567acc8238db8`, declarations at lines 344–375.
- Rust metadata blob: `3421a4150067b88c6312c880ccdc43d461a654ba`, RA entries at lines 581–612.
- TemplateType class blob: `f62e53665e9a45ddebba9e1f7d01ca61045fae64`.
- TemplateTool blob: `8d529ff073c2d8c75458e90c97b65dd17ddd1bbe`.
- Static declaration and metadata comparison: 32/32 ID/name/stem/theatre matches.
- No Rust code changed; no tests or retail asset checks were run.
