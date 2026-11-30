# TD/RA TemplateTypes comparison — 6S-C-M

| Variant | Entries | IDs | Body status |
|---|---:|---|---|
| TD |216|0–215|Body reviewed|
| RA |401|0–400|Body reviewed|

TD has no IDs216–400. RA IDs384–399 are Interior XTRA entries; ID400 AntHill is4×3, Temperate-only, Flag=None. See [RA tranche](RedAlert/TemplateTypes-6S-C-M.md), [RA body guide](RedAlert/TemplateTypes.cs.md) and [TD body guide](TiberianDawn/TemplateTypes.cs.md).

Both C# registry files use public static readonly TemplateType fields, a private cached array, a static reflection constructor and GetTypes(). Reflection filters public/init-only TemplateType fields and materializes an array; neither source explicitly sorts by ID. Rust should define deterministic ID ordering explicitly.

TemplateType.Init creates a theatre-specific thumbnail and bool[IconWidth,IconHeight] mask, iterating Y then X and advancing logical icon indices row-major. A mask position is true only when theatre-specific tile lookup succeeds; declared footprint and populated mask differ.

The pinned FIXIT_ANTS macro is unconditional in REDALERT/DEFINES.H and reaches CDATA.CPP through FUNCTION.H. Debug and Release Win32 both compile CDATA.CPP, so AntHill is enabled. The macro also gates ant structure, unit, animation, weapon and voice enum entries; an alternate build without it is a coherent build profile, not a single template toggle.

Rust gaps: ID400 absent; red_alert_template uses stride64 vs C++128 and empty value0 vs TEMPLATE_NONE65535; its type field is i16; RA atlas loading passes raw 65535 to catalog lookup. Static findings only; no tests executed. See [TemplateClass audit](../REDALERT/TEMPLATE.CPP.md).
