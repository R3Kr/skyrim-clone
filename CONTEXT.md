# Skyrim Clone

This context describes the playable fantasy RPG being built in Rust with Bevy. The project targets a private, Skyrim-like experience rather than a public original IP release.

## Language

**Skyrim Recreation**:
A private literal target for recreating Skyrim's player-facing experience, world structure, and mechanics.
_Avoid_: Skyrim-inspired RPG, original fantasy RPG

**First Playable Slice**:
A small vertical slice containing one exterior cell, one dungeon interior, first-person movement, melee combat, one hostile NPC, lootable containers, a basic quest objective, and an exterior/interior transition.
_Avoid_: Whole province, full game, prototype sandbox

**First-Person Control Model**:
The initial player control scheme where the player experiences movement, looking, interaction, and combat through the character's eyes.
_Avoid_: Third-person-first, cinematic controller

**Cell**:
A bounded world space that can be loaded, populated, and referenced as a unit.
_Avoid_: Level, map, scene

**Exterior Cell**:
A Cell representing an outdoor playable area.
_Avoid_: Overworld map, terrain chunk

**Interior Cell**:
A Cell representing an indoor or dungeon playable area.
_Avoid_: Dungeon level, room scene

**Entry Door**:
A transition point that moves the player between Cells.
_Avoid_: Portal, loading trigger

**Melee Combat**:
Real-time close-range combat using weapon attacks, blocking, stamina, health damage, and hit feedback.
_Avoid_: Full combat system, magic combat, ranged combat

**Hostile NPC**:
A non-player character that detects, pursues, and attacks the player.
_Avoid_: Enemy actor, monster, AI pawn

**Hostile Behavior**:
The first-slice NPC behavior model: idle, alert, chase, attack, and return to idle when the player leaves its area.
_Avoid_: Radiant AI, schedule system, faction behavior

**Focused Interaction**:
The activation model where the player looks at an interactable within short range and presses one key to use it.
_Avoid_: Physics pickup, dialogue activation, lockpicking, ownership interaction

**Lootable Container**:
An interactable object that presents items the player can take.
_Avoid_: Chest implementation, inventory UI

**Quest Objective**:
A concrete goal the player can complete to advance a quest.
_Avoid_: Task, marker, achievement

**Player Inventory**:
The player's carried collection of item stacks, gold, and equipped weapon.
_Avoid_: Full inventory menu, merchant inventory

**Item Stack**:
One or more copies of the same item carried together with a quantity and weight.
_Avoid_: Item instance, pickup

**Equipped Weapon**:
The weapon currently used by the player for Melee Combat.
_Avoid_: Active item, selected tool

**Linear Quest**:
A quest that advances through a fixed sequence of stages without branching choices.
_Avoid_: Radiant quest, branching quest, questline

**Quest Stage**:
One step in a Linear Quest that determines the current active Quest Objective.
_Avoid_: Mission step, checkpoint

**Placeholder Asset**:
A temporary original asset used to prove gameplay before final art or imported content exists.
_Avoid_: Extracted Skyrim asset, final asset

**Native Bevy App**:
A single-player offline desktop game built in Rust with Bevy.
_Avoid_: Web build, networked game, editor-first tool

**Kinematic Character Controller**:
The player movement model that handles walking, looking, gravity, jumping, slopes, stairs, and collision without full rigid-body simulation.
_Avoid_: Full physics actor, ragdoll controller, vehicle controller

**Traversal Collision**:
Collision used to keep characters grounded, blocked by walls, and able to move through Cells reliably.
_Avoid_: Physics puzzles, movable clutter, ragdolls

**Readable Skyrim-Like Composition**:
A visual target focused on recognizable fantasy terrain, dungeon lighting, atmosphere, props, and silhouettes before high-fidelity polish.
_Avoid_: Visual parity, photorealism, final art direction

**Playable UI**:
The minimal interface needed to play and verify the First Playable Slice.
_Avoid_: Full menu suite, journal UI, map UI

**Hand-Authored Content**:
First-slice game content defined directly in code or simple data files rather than through a custom editor.
_Avoid_: Creation Kit clone, in-game editor, mod package

**Placeholder Animation**:
Temporary movement and combat animation used to make player and NPC actions readable.
_Avoid_: Animation polish, kill moves, facial animation

**Minimal Audio Feedback**:
The small set of sounds needed to make movement, combat, interaction, objectives, and ambience legible.
_Avoid_: Dynamic music system, voice acting, dialogue audio

**Slice Completion Path**:
The end-to-end playthrough that proves the First Playable Slice is complete.
_Avoid_: Feature checklist, tech demo

## Relationships

- A **Skyrim Recreation** is the product target for this repo.
- A **Skyrim Recreation** is delivered as a **Native Bevy App**.
- The **First Playable Slice** is the initial playable milestone for the **Skyrim Recreation**.
- The **First Playable Slice** uses the **First-Person Control Model**.
- The **First-Person Control Model** uses a **Kinematic Character Controller**.
- **Traversal Collision** supports movement through **Cells**.
- The **First Playable Slice** contains exactly one **Exterior Cell** and exactly one **Interior Cell**.
- An **Entry Door** connects two **Cells**.
- The **First Playable Slice** includes **Melee Combat** against exactly one **Hostile NPC**.
- A **Hostile NPC** uses **Hostile Behavior**.
- The **First Playable Slice** uses **Focused Interaction** for **Entry Doors**, **Lootable Containers**, and **Quest Objectives**.
- The **First Playable Slice** includes a **Player Inventory** with **Item Stacks**, gold, and one **Equipped Weapon**.
- A **Lootable Container** presents **Item Stacks** that can be moved into the **Player Inventory**.
- The **First Playable Slice** includes exactly one **Linear Quest**.
- A **Linear Quest** contains one or more **Quest Stages**.
- A **Quest Stage** exposes one active **Quest Objective**.
- The **First Playable Slice** uses **Placeholder Assets**.
- The **First Playable Slice** does not include networking, an editor, mod support, or save/load.
- The **First Playable Slice** targets **Readable Skyrim-Like Composition**.
- The **First Playable Slice** includes **Playable UI** for crosshair, Focused Interaction prompts, health, stamina, active Quest Objective, loot transfer, and basic inventory/equipment.
- The **First Playable Slice** uses **Hand-Authored Content**.
- The **First Playable Slice** uses **Placeholder Animation**.
- The **First Playable Slice** includes **Minimal Audio Feedback**.
- The **First Playable Slice** is done when the player completes the **Slice Completion Path**.
- The **Slice Completion Path** starts in the **Exterior Cell**, transitions through an **Entry Door** into the **Interior Cell**, defeats the **Hostile NPC**, loots the required item, completes the **Linear Quest**, and returns to the **Exterior Cell**.

## Example Dialogue

> **Dev:** "Are we making an original RPG that only feels like Skyrim?"
> **Domain expert:** "No - the target is a private Skyrim-like recreation."
>
> **Dev:** "Should the first milestone include the whole province?"
> **Domain expert:** "No - the first milestone is the First Playable Slice."
>
> **Dev:** "Do we need third-person before combat and quests work?"
> **Domain expert:** "No - the First Playable Slice uses the First-Person Control Model."
>
> **Dev:** "Is the first exterior a seamless piece of the full world?"
> **Domain expert:** "No - it is one bounded Exterior Cell connected to one Interior Cell by an Entry Door."
>
> **Dev:** "Does the first combat milestone need bows and magic?"
> **Domain expert:** "No - it proves Melee Combat against one Hostile NPC."
>
> **Dev:** "Does the first Hostile NPC need daily routines?"
> **Domain expert:** "No - it only needs Hostile Behavior."
>
> **Dev:** "Does activating objects include lockpicking and physics pickup?"
> **Domain expert:** "No - first-slice activation uses Focused Interaction."
>
> **Dev:** "Does the first inventory need merchants and crafting?"
> **Domain expert:** "No - it only needs Player Inventory, Item Stacks, gold, and an Equipped Weapon."
>
> **Dev:** "Does the first quest need branching choices and radiant generation?"
> **Domain expert:** "No - it is one Linear Quest with fixed Quest Stages."
>
> **Dev:** "Do we need extracted game assets before the first gameplay slice?"
> **Domain expert:** "No - the First Playable Slice uses Placeholder Assets."
>
> **Dev:** "Is the first target a networked or browser game?"
> **Domain expert:** "No - the project is a Native Bevy App."
>
> **Dev:** "Does first-slice physics include ragdolls and movable clutter?"
> **Domain expert:** "No - it only needs Traversal Collision and a Kinematic Character Controller."
>
> **Dev:** "Does the first slice need visual parity with Skyrim?"
> **Domain expert:** "No - it targets Readable Skyrim-Like Composition."
>
> **Dev:** "Does the first slice need Skyrim's full menu suite?"
> **Domain expert:** "No - it only needs Playable UI."
>
> **Dev:** "Do we need a Creation Kit-like editor before the first slice?"
> **Domain expert:** "No - the First Playable Slice uses Hand-Authored Content."
>
> **Dev:** "Does first-slice combat need kill moves and animation polish?"
> **Domain expert:** "No - it only needs Placeholder Animation."
>
> **Dev:** "Does first-slice audio need music, voice acting, and dialogue?"
> **Domain expert:** "No - it only needs Minimal Audio Feedback."
>
> **Dev:** "How do we know the First Playable Slice is done?"
> **Domain expert:** "The player can complete the Slice Completion Path from exterior spawn to dungeon objective and back."

## Flagged Ambiguities

- "Recreate Skyrim" was clarified to mean a **Skyrim Recreation**, not a merely Skyrim-inspired original game.
- "Skyrim-like first slice" does not include save/load; the **First Playable Slice** starts from deterministic authored content each run.
