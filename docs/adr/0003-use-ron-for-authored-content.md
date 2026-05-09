# Use RON for Authored Content

Hand-Authored Content for the First Playable Slice will use RON files deserialized with Serde for cells, spawn points, loot tables, NPC definitions, item definitions, and quest stages. RON is selected because it maps naturally to Rust structs and enums while staying readable enough for early manual editing.

## Considered Options

- **RON**: Selected for Rust-friendly structured data and readable hand-authored files.
- **JSON/TOML**: Rejected for first-slice game content because they are less comfortable for enum-heavy nested game data.
- **Binary/editor-owned scene data**: Rejected until an editor or asset pipeline exists.

## Consequences

Game data should be modeled as serializable Rust types with stable IDs or asset paths. If an editor is introduced later, it can either emit the same RON schema or motivate a new ADR for a different content format.
