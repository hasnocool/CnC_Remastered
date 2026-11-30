# RA TemplateTypes.cs — complete source-body guide

**Status:** Body reviewed; complete 442-line file inspected. **Blob:** `027bb5658e2297cf2ade84f9a01567acc8238db8` at [pinned source](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/TemplateTypes.cs).

The static class declares 401 public static readonly TemplateType fields, contiguous IDs0–400. Each contains ID, editor asset name, logical width/height, theatre whitelist and optional flag. The five-argument overload defaults to TemplateTypeFlag.None. All declaration ranges are linked from [6S-C-M](TemplateTypes-6S-C-M.md).

Private static TemplateType[] Types caches the registry. The static constructor (lines428–434) calls GetFields(BindingFlags.Static | BindingFlags.Public), filters IsInitOnly and fields assignable to TemplateType, reads values with GetValue(null), then ToArray(). GetTypes() (436–439) returns the cached array. No explicit ID sort exists.

Dependencies: shared Model.TemplateType, TheaterTypes, reflection and LINQ. RedAlert.GamePlugin passes GetTypes() into Map (GamePlugin.cs line192). TemplateTool filters by theatre and uses dimensions, thumbnail and IconMask. This registry does not itself load MIX/ICON payloads.

ID400 line424: AntHill = new TemplateType(400, "hill01", 4, 3, Temperate). Twelve logical icon positions; no explicit flag. C++ TEMPLATE_HILL01/HILL01 is enabled in the pinned build by unconditional FIXIT_ANTS; see [build guide](../../REDALERT/DEFINES.H.md).

Rust template_catalog has IDs0–399, not400. Expected asset row: ID400, TEMPLATE_HILL01, HILL01, Temperate mask1. Current asset metadata lacks editor dimensions, flags, IconMask and thumbnail lifecycle. No Rust code, runtime initialization, retail asset check or tests executed. Body reviewed is not Rust-mapped, Tested or Complete.
