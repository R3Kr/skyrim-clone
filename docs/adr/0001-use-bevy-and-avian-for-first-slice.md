# Use Bevy and Avian for the First Slice

The First Playable Slice will be built as a native Rust app on Bevy 0.18.x with avian3d 0.6.x for physics. Avian is chosen over Rapier for the first slice because its ECS-native design fits Bevy's data model directly, while still covering the needed kinematic movement, traversal collision, spatial queries, and debug rendering.

## Considered Options

- **Avian**: ECS-native physics for Bevy, selected for tighter integration with Bevy systems and components.
- **Rapier**: More mature standalone physics engine with a Bevy integration, rejected for the first slice because it maintains a separate physics world that is synchronized with Bevy.

## Consequences

Physics behavior, character movement, collision queries, and interaction raycasts should be designed around Avian's component and system model. Replacing Avian later would require revisiting traversal, combat hit detection, focused interaction, and cell collision authoring.
