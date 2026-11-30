# TD TemplateTypes.cs — complete source-body guide

**Status:** Body reviewed; complete 257-line file inspected. **Blob:** `97fdfd2109d241da8b51139d974028ed1198b140` at [pinned source](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/TemplateTypes.cs).

The static class declares 216 public static readonly TemplateType fields, contiguous IDs0–215; TD has no IDs216–400. Each carries ID, tile name, logical dimensions, theatre whitelist and optional flag. The five-argument constructor defaults to None; Clear supplies its explicit flag. See [declaration ranges A–G](TemplateTypes-6S-C-G.md).

The private Types array is populated by a static constructor (lines242–250): reflect public static fields, keep init-only TemplateType fields, read values and materialize a LINQ array. GetTypes() (252–255) returns it. No explicit ID sort exists.

Dependencies: shared TemplateType, TD TheaterTypes, reflection and LINQ. TD GamePlugin passes the array into Map; TemplateTool consumes theatre, dimensions, thumbnail and IconMask. TemplateType.Init iterates Y then X, advances logical indices row-major and marks positions only when theatre tile lookup succeeds.

Rust TD asset metadata covers IDs0–215 but not the complete editor contract: dimensions, flags, reflection semantics, IconMask and thumbnail lifecycle remain separate mapping work. No Rust code, runtime, retail assets or tests executed. Body reviewed does not imply Rust-mapped, Tested or Complete.
