# RA TemplateTypes tranche 6S-C-M — IDs384–400

**Pinned source:** [RedAlert/TemplateTypes.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/TemplateTypes.cs), blob `027bb5658e2297cf2ade84f9a01567acc8238db8`, lines408–424.

| ID | Field | Name | Footprint | Theatre | Flag |
|---:|---|---|---:|---|---|
|384|Xtra0001|xtra0001|1×1|Interior|None|
|385|Xtra0002|xtra0002|2×1|Interior|None|
|386|Xtra0003|xtra0003|1×1|Interior|None|
|387|Xtra0004|xtra0004|1×2|Interior|None|
|388|Xtra0005|xtra0005|1×1|Interior|None|
|389|Xtra0006|xtra0006|2×1|Interior|None|
|390|Xtra0007|xtra0007|1×1|Interior|None|
|391|Xtra0008|xtra0008|1×2|Interior|None|
|392|Xtra0009|xtra0009|1×1|Interior|None|
|393|Xtra0010|xtra0010|1×1|Interior|None|
|394|Xtra0011|xtra0011|1×1|Interior|None|
|395|Xtra0012|xtra0012|1×2|Interior|None|
|396|Xtra0013|xtra0013|1×2|Interior|None|
|397|Xtra0014|xtra0014|3×2|Interior|None|
|398|Xtra0015|xtra0015|3×2|Interior|None|
|399|Xtra0016|xtra0016|2×4|Interior|None|
|400|AntHill|hill01|4×3|Temperate|None|

All 17 use the five-argument TemplateType constructor, which defaults to TemplateTypeFlag.None. IDs384–399 are Interior-only; ID400 is Temperate-only.

## ID400 build gate

The C# editor entry is unconditional. C++ gates TEMPLATE_HILL01 and its descriptor with FIXIT_ANTS, but the pinned REDALERT/DEFINES.H defines FIXIT_ANTS unconditionally at line87. RedAlert.vcxproj declares Debug|Win32 and Release|Win32; both compile CDATA.CPP. CDATA.CPP includes FUNCTION.H, which includes DEFINES.H at line286. Neither project PreprocessorDefinitions list needs to define the macro because the header does. Both pinned configurations therefore include AntHill.

With FIXIT_ANTS enabled, TEMPLATE_HILL01 is ordinal400 and TEMPLATE_COUNT is401. CDATA.CPP declares AntHill with THEATERF_TEMPERATE and INI name HILL01. Its final allocation comment incorrectly says TEMPLATE_ROAD36; the expression and enum identify AntHill/ID400. See [DEFINES.H/build guide](../../REDALERT/DEFINES.H.md).

## Rust mapping

The target Rust RA catalog has IDs0–399 and omits ID400. Its comment calls FIXIT_ANTS non-default, contradicted by the pinned header/project include chain. Required asset row: type_id400, symbolic_name TEMPLATE_HILL01, asset_stem HILL01, theater_mask1 (RA Temperate bit). Editor metadata separately needs 4×3, Flag=None and runtime IconMask/thumbnail behavior.

No Rust code, C++ build, C# runtime, tests or retail HILL01.TEM validation were executed. Declaration enumeration is now TD216/216 and RA401/401; consumers and parity remain open. See [RA registry body](TemplateTypes.cs.md), [comparison](../Variant-TemplateTypes-6S-C-M.md) and [serialization](../Serialization-Contract.md).
