# TeamMissionTypes.cs — Tiberian Dawn TeamMissionTypes catalogue

> Source status: Body reviewed. Rust mapping: integrated in map-editor-model/src/mission_catalogs.rs.

- Pinned upstream file: [CnCTDRAMapEditor/TiberianDawn/TeamMissionTypes.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/TeamMissionTypes.cs)
- Pinned upstream blob: 3e803c9f39f9e256f2547b8e86ed48fdc5583a58
- Source length: 43 lines.
- Namespace: MobiusEditor.TiberianDawn.
- Source type: static class TeamMissionTypes.
- Field: private static readonly string[] Types, initialized in literal source order.
- Public method: IEnumerable<string> GetTypes(), which returns the Types array directly. It does not sort, filter, copy, localize or validate the labels.

## Exact ordered catalogue (12 entries)

1. Attack Base
2. Attack Units
3. Attack Civil.
4. Rampage
5. Defend Base
6. Move
7. Move to Cell
8. Retreat
9. Guard
10. Loop
11. Attack Tarcom
12. Unload

The Rust port exposes this complete literal as an immutable fixed-size static array. mission_types(GameVariant) and team_mission_types(GameVariant) return the correct ordered static slice. These values are editor labels, not engine opcode definitions or proof of scenario serialization parity.

Deterministic Rust tests assert catalogue lengths, order-sensitive endpoints and representative variant-only differences. They were added but were not executed in this session because no Rust toolchain/checkout is available.
