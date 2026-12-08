# NewMapDialog.cs — source audit

Pinned upstream commit: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae. Code-behind blob b433837270c2d1ba04d37b30b60083bbcd9d0904; designer 8c13b32a9be006cd82eaa789876538faf00b6ed9; ResX 1af7de150c99c12dd67a509fe57c10d63e4eeb04.

The dialog defaults to Tiberian Dawn and theater radio slot 1. TD labels are Desert/Temperate/Winter; RA labels are Temperate/Snow/Interior. Changing game type rewrites the three labels but preserves the selected radio slot. TheaterName returns the selected label in slot order or null if no radio is selected. The game radio buttons share CheckedChanged. The designer is a 356×324 fixed centered dialog with two game radios, three theater radios, and OK/Cancel DialogResults. ResX contains four actual headers and no data, metadata or assembly entries after comments are excluded.

MainForm caller blob 9ad747826f6641ef3075462ba259e7788d59559d proceeds only on OK, then disposes the old plugin, resets tile/texture managers, loads variant team-color XML, constructs the TD/RA plugin and calls New(TheaterName); Steam persona is optionally copied to map Author.

Rust selection semantics are implemented in crates/map-editor-model/src/new_map.rs as NewMapSelection and TheaterSlot. Four tests are authored but not executed because cargo/rustc/rustfmt are unavailable. The portable frontend and MainForm host lifecycle remain unported.
