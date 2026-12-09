# MissionTypes.cs — Tiberian Dawn MissionTypes catalogue

> Source status: Body reviewed. Rust mapping: integrated in map-editor-model/src/mission_catalogs.rs.

- Pinned upstream file: [CnCTDRAMapEditor/TiberianDawn/MissionTypes.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/TiberianDawn/MissionTypes.cs)
- Pinned upstream blob: 87175ca6dc70cdc343fc01f6d8242802fde8e05c
- Source length: 53 lines.
- Namespace: MobiusEditor.TiberianDawn.
- Source type: static class MissionTypes.
- Field: private static readonly string[] Types, initialized in literal source order.
- Public method: IEnumerable<string> GetTypes(), which returns the Types array directly. It does not sort, filter, copy, localize or validate the labels.

## Exact ordered catalogue (22 entries)

1. Sleep
2. Attack
3. Move
4. Retreat
5. Guard
6. Sticky
7. Enter
8. Capture
9. Harvest
10. Area Guard
11. Return
12. Stop
13. Ambush
14. Hunt
15. Timed Hunt
16. Unload
17. Sabotage
18. Construction
19. Selling
20. Repair
21. Rescue
22. Missile

The Rust port exposes this complete literal as an immutable fixed-size static array. mission_types(GameVariant) and team_mission_types(GameVariant) return the correct ordered static slice. These values are editor labels, not engine opcode definitions or proof of scenario serialization parity.

Deterministic Rust tests assert catalogue lengths, order-sensitive endpoints and representative variant-only differences. They were added but were not executed in this session because no Rust toolchain/checkout is available.
