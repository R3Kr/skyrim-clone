# Start with a Single Bevy Crate

The First Playable Slice will start as one Rust package with Bevy plugin modules for player control, world cells, interaction, inventory, combat, NPC behavior, questing, UI, audio, and dev tooling. A Cargo workspace or multiple internal crates is deferred until compile times, reuse pressure, or ownership boundaries make the extra structure worthwhile.

## Consequences

Initial code can move quickly across module boundaries without workspace coordination. If the project later splits into crates, the Bevy plugin boundaries should provide the natural extraction points.
