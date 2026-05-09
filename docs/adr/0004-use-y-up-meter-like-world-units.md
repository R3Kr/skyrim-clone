# Use Y-Up Meter-Like World Units

The First Playable Slice will use Bevy's normal 3D convention: Y-up, with one world unit treated as roughly one meter for authored content. This gives consistent expectations for player height, gravity, door dimensions, weapon reach, NPC scale, camera height, and traversal collision.

## Consequences

Cells, colliders, movement speeds, interaction ranges, and combat reach should be authored against meter-like dimensions. The convention is practical rather than a promise of physically accurate simulation.
