# REDALERT/DEFINES.H — partial FIXIT_ANTS/build audit

**Status:** Partially reviewed; only cited macro, enum, map-constant and include/build sections inspected. **Blob:** `7b941a8635816e0c493603d42d9c7c4be5ab84aa` at [pinned source](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/DEFINES.H).

DEFINES.H is a central build/type header included by FUNCTION.H at line286. Map constants: MAP_CELL_W=128 (line514), MAP_CELL_H=128 (515), MAP_CELL_TOTAL=16384 (516).

Line87 unconditionally defines FIXIT_ANTS. It gates:
| Line | Enum family | Entries |
|---:|---|---|
|1469|StructType|STRUCT_QUEEN, STRUCT_LARVA1, STRUCT_LARVA2|
|1629|UnitType|UNIT_ANT1, UNIT_ANT2, UNIT_ANT3|
|2145|TemplateType|TEMPLATE_HILL01|
|2329|AnimType|three ant-death animations|
|2730|WeaponType|WEAPON_MANDIBLE|
|3287|VocType|VOC_ANTDIE, VOC_ANTBITE; else uses VOC_x9/VOC_x10 placeholders|

TemplateType is unsigned short (enum begins line1740). With the macro enabled, TEMPLATE_HILL01 is ordinal400, TEMPLATE_COUNT=401, TEMPLATE_NONE=65535 and TEMPLATE_FIRST=0. Removing it changes more than the template catalogue.

RedAlert.vcxproj declares Debug|Win32 and Release|Win32 (lines3–11). Both compile CDATA.CPP (148); both list DEFINES.H and FUNCTION.H (461,489). Project PreprocessorDefinitions (71,99) do not list FIXIT_ANTS. CDATA.CPP includes function.h; FUNCTION.H includes defines.h at286; DEFINES.H defines the macro unconditionally at87. Both project configurations therefore include AntHill. This is static evidence; MSBuild was not run.

CDATA.CPP declares AntHill with TEMPLATE_HILL01, THEATERF_TEMPERATE and HILL01. C# declares ID400 hill01,4×3, Temperate. Rust catalog stops at399; expected default row is ID400/TEMPLATE_HILL01/HILL01/Temperate mask1. If an alternate build disables the macro, model all gated enums/data as one build profile. Preserve TEMPLATE_NONE65535 separately from Clear ID0 and preserve row stride128. Remaining header sections are unaudited; no C++ build or Rust tests ran. See [CDATA.CPP](CDATA.CPP.md), [RA registry](../MAP_EDITOR/RedAlert/TemplateTypes.cs.md) and [6S-C-M](../MAP_EDITOR/RedAlert/TemplateTypes-6S-C-M.md).
