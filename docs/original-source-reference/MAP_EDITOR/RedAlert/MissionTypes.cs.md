# MissionTypes.cs — Red Alert MissionTypes catalogue

> Source status: Body reviewed. Rust mapping: integrated in map-editor-model/src/mission_catalogs.rs.

- Pinned upstream file: [CnCTDRAMapEditor/RedAlert/MissionTypes.cs](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/CnCTDRAMapEditor/RedAlert/MissionTypes.cs)
- Pinned upstream blob: 47aae0f93764d938d23b9f11b71c59495fba4a47
- Source length: 54 lines.
- Namespace: MobiusEditor.RedAlert.
- Source type: static class MissionTypes.
- Field: private static readonly string[] Types, initialized in literal source order.
- Public method: IEnumerable<string> GetTypes(), which returns the Types array directly. It does not sort, filter, copy, localize or validate the labels.

## Exact ordered catalogue (23 entries)

1. Sleep
2. Attack
3. Move
4. QMove
5. Retreat
6. Guard
7. Sticky
8. Enter
9. Capture
10. Harvest
11. Area Guard
12. Return
13. Stop
14. Ambush
15. Hunt
16. Unload
17. Sabotage
18. Construction
19. Selling
20. Repair
21. Rescue
22. Missile
23. Harmless

The Rust port exposes this complete literal as an immutable fixed-size static array. mission_types(GameVariant) and team_mission_types(GameVariant) return the correct ordered static slice. These values are editor labels, not engine opcode definitions or proof of scenario serialization parity.

Deterministic Rust tests assert catalogue lengths, order-sensitive endpoints and representative variant-only differences. They were added but were not executed in this session because no Rust toolchain/checkout is available.
