# PRD: First Playable Slice

## Problem Statement

The project needs a concrete first milestone for the **Skyrim Recreation** that proves the core player-facing loop without attempting to build the whole game at once. The current repo has a compiling **Native Bevy App** shell, plugin module boundaries, domain glossary, and ADRs, but no playable **First Playable Slice** yet.

## Solution

Build the **First Playable Slice** as a native desktop Rust + Bevy experience where the player completes the **Slice Completion Path**: launch the app, start in one **Exterior Cell**, use the **First-Person Control Model** to move to an **Entry Door**, transition into one **Interior Cell**, defeat one **Hostile NPC** using **Melee Combat**, loot the required item from a **Lootable Container** or defeated NPC, complete one **Linear Quest**, and return to the **Exterior Cell**.

The slice should use **Hand-Authored Content**, **Placeholder Assets**, **Placeholder Animation**, **Minimal Audio Feedback**, and **Playable UI**. The goal is a coherent end-to-end RPG loop, not visual parity, full simulation, or complete Skyrim feature coverage.

## User Stories

1. As a player, I want to launch the Native Bevy App, so that I can enter the First Playable Slice.
2. As a player, I want to spawn in an Exterior Cell, so that the slice starts in an outdoor Skyrim-like space.
3. As a player, I want to look around with mouse-look, so that the First-Person Control Model feels responsive.
4. As a player, I want to move with keyboard controls, so that I can traverse the Exterior Cell and Interior Cell.
5. As a player, I want gravity and ground collision, so that movement feels grounded in the world.
6. As a player, I want to jump, so that basic traversal is available.
7. As a player, I want movement to respect walls, floors, stairs, and slopes, so that Cells feel solid.
8. As a player, I want a crosshair, so that I can aim Focused Interaction and Melee Combat.
9. As a player, I want to see an interaction prompt when looking at an interactable in range, so that I know what can be activated.
10. As a player, I want to activate an Entry Door, so that I can move between the Exterior Cell and Interior Cell.
11. As a player, I want the Entry Door transition to place me at the correct destination spawn, so that Cell transitions are understandable.
12. As a player, I want the Interior Cell to contain a dungeon-like playable area, so that the slice proves interior exploration.
13. As a player, I want the Exterior Cell to contain terrain, lighting, atmosphere, and boundaries, so that the outdoor space is readable.
14. As a player, I want Readable Skyrim-Like Composition, so that the slice evokes the target experience before final art exists.
15. As a player, I want to carry a Player Inventory, so that loot and equipment matter.
16. As a player, I want Item Stacks to have quantities, so that multiple copies of the same item can be represented clearly.
17. As a player, I want Item Stacks to have weight values, so that inventory data supports Skyrim-like constraints later.
18. As a player, I want to have gold in the Player Inventory, so that currency exists in the first data model.
19. As a player, I want an Equipped Weapon, so that I can participate in Melee Combat.
20. As a player, I want to open a Lootable Container, so that I can inspect available Item Stacks.
21. As a player, I want to transfer items from a Lootable Container to the Player Inventory, so that looting works.
22. As a player, I want to loot the defeated Hostile NPC, so that combat feeds the inventory loop.
23. As a player, I want a health display, so that I understand combat risk.
24. As a player, I want a stamina display, so that I understand attack and block costs.
25. As a player, I want to attack with a one-handed Equipped Weapon, so that Melee Combat has an offensive action.
26. As a player, I want weapon attacks to hit only within short reach, so that positioning matters.
27. As a player, I want hit feedback when I damage a Hostile NPC, so that combat state is legible.
28. As a player, I want to block, so that Melee Combat has a defensive action.
29. As a player, I want attacks and blocks to consume stamina, so that combat has a simple resource loop.
30. As a player, I want to take health damage from the Hostile NPC, so that the encounter has stakes.
31. As a player, I want the Hostile NPC to idle before detecting me, so that the dungeon encounter has a readable start state.
32. As a player, I want the Hostile NPC to become alerted when it detects me, so that detection is visible in behavior.
33. As a player, I want the Hostile NPC to chase me, so that it can close distance for Melee Combat.
34. As a player, I want the Hostile NPC to attack when in range, so that it is a functional threat.
35. As a player, I want the Hostile NPC to return to idle when I leave its area, so that the first behavior model has a leash boundary.
36. As a player, I want the Hostile NPC to die when its health reaches zero, so that the combat loop can conclude.
37. As a player, I want Placeholder Animation for weapon swings, blocking, NPC movement, attacks, hits, and death, so that actions are readable.
38. As a player, I want Minimal Audio Feedback for movement, attacks, hits, blocks, alerts, death, containers, objectives, ambience, and transitions, so that the slice feels responsive.
39. As a player, I want one active Quest Objective, so that I always know what the Linear Quest currently expects.
40. As a player, I want the Linear Quest to advance through fixed Quest Stages, so that the Slice Completion Path has clear progression.
41. As a player, I want the quest to recognize entering the dungeon, so that exploration can advance quest state.
42. As a player, I want the quest to recognize defeating the Hostile NPC, so that combat can advance quest state.
43. As a player, I want the quest to recognize looting or activating the required objective, so that interaction can complete the dungeon goal.
44. As a player, I want the quest to complete when I return to the Exterior Cell, so that the Slice Completion Path has a clear finish.
45. As a developer, I want Cells defined as Hand-Authored Content, so that the first spaces can be changed without building an editor.
46. As a developer, I want Cell content loaded from RON-backed data, so that authored content maps cleanly to Rust types.
47. As a developer, I want item, loot, NPC, and quest definitions represented as stable data, so that gameplay systems do not hard-code all content.
48. As a developer, I want the Kinematic Character Controller isolated from quest and inventory concerns, so that movement can be tested and tuned independently.
49. As a developer, I want Focused Interaction to use a simple query interface, so that Entry Doors, Lootable Containers, and Quest Objectives can share activation behavior.
50. As a developer, I want the Player Inventory rules to be independent of UI rendering, so that inventory behavior can be unit tested.
51. As a developer, I want Linear Quest progression to be independent of UI rendering, so that Quest Stage transitions can be tested.
52. As a developer, I want Hostile Behavior represented as a small state model, so that Idle, Alerted, Chasing, Attacking, and return-to-idle behavior can be tested.
53. As a developer, I want Melee Combat resolution separated from input handling, so that damage, stamina, reach, blocking, and death can be tested.
54. As a developer, I want Playable UI to reflect game state without owning the game state, so that UI can change without rewriting the domain logic.
55. As a developer, I want a manual Slice Completion Path checklist, so that the whole playable loop can be validated before automated 3D E2E tests exist.

## Implementation Decisions

- Build on the existing single-crate **Native Bevy App** scaffold.
- Respect ADR-0001: use Bevy 0.18.x and avian3d 0.6.x, designing traversal, collision, raycasts, and hit detection around Avian's ECS-native model.
- Respect ADR-0002: keep one Rust package and use Bevy plugin modules rather than introducing a Cargo workspace.
- Respect ADR-0003: use RON plus Serde for **Hand-Authored Content**.
- Respect ADR-0004: use Y-up, meter-like world units.
- Build or extend the player module around the **First-Person Control Model** and **Kinematic Character Controller**.
- Build or extend the world module around **Cell**, **Exterior Cell**, **Interior Cell**, **Entry Door**, Cell loading/unloading, spawn points, and authored collision.
- Build or extend the interaction module around **Focused Interaction** with a stable query/activation interface shared by Entry Doors, Lootable Containers, and Quest Objectives.
- Build or extend the inventory module around **Player Inventory**, **Item Stack**, gold, **Equipped Weapon**, loot transfer, and lootable defeated NPC state.
- Build or extend the combat module around **Melee Combat**, health, stamina, attack reach, blocking, hit feedback, and death.
- Build or extend the NPC module around **Hostile NPC** and **Hostile Behavior**.
- Build or extend the quest module around one **Linear Quest**, fixed **Quest Stages**, and one active **Quest Objective**.
- Build or extend the UI module around **Playable UI**: crosshair, interaction prompt, health, stamina, active objective, loot transfer, and basic inventory/equipment.
- Build or extend the audio module around **Minimal Audio Feedback**. The current scaffold excludes Bevy audio features because the host lacks ALSA development libraries; audio integration may require enabling Bevy audio features once the environment supports them or using a compatible alternative.
- Build or extend the dev module for deterministic startup, debug spawning, and the manual **Slice Completion Path** playtest route.
- Prefer deep modules with small stable interfaces for authored content loading, inventory rules, quest progression, combat resolution, hostile behavior, and focused interaction.
- Keep rendering aimed at **Readable Skyrim-Like Composition**, not visual parity.
- Use **Placeholder Assets** and **Placeholder Animation** for the first slice.
- Do not implement save/load; the First Playable Slice starts from deterministic authored content each run.
- Do not implement a custom editor; content remains hand-authored.

## Testing Decisions

- Good tests should assert externally visible behavior and state transitions, not internal Bevy scheduling details or private helper calls.
- Use ordinary Rust unit tests for pure domain logic.
- Use Bevy ECS tests where systems need component/resource interaction to be meaningful.
- Test the inventory module for Item Stack quantity changes, gold changes, equipment selection, weight calculation, container transfer, and defeated NPC loot transfer.
- Test the quest module for Linear Quest stage progression, active Quest Objective selection, completion conditions, and ignored out-of-order events.
- Test the combat module for stamina costs, health damage, blocking effects, reach checks where separable, death state, and defeated NPC loot eligibility.
- Test the NPC module for Hostile Behavior transitions: Idle to Alerted, Alerted to Chasing, Chasing to Attacking, and return to idle outside the leash area.
- Test the interaction module for Focused Interaction target selection, range filtering, activation dispatch, and no-target behavior.
- Test the world/content module for RON deserialization, stable IDs, Cell definitions, Entry Door destination validation, spawn point validation, and required slice content presence.
- Test player movement with focused ECS tests where practical: grounded state, gravity application, jump initiation, collision response hooks, and camera orientation state.
- Keep full 3D gameplay E2E as a manual playtest checklist for now because controls, content, and rendering will change quickly.
- The manual acceptance test is the Slice Completion Path: start in the Exterior Cell, enter the Interior Cell, defeat the Hostile NPC, loot the required item, complete the Linear Quest, and return to the Exterior Cell with UI state reflecting progress.
- Current prior art is limited to `cargo check` on the scaffold; no existing test suite is present yet.

## Out of Scope

- Whole province or seamless open-world streaming.
- Third-person player control.
- Bows, magic, dual wielding, kill cams, stealth attacks, armor calculations, resistances, and perk modifiers.
- Radiant AI, NPC schedules, dialogue, factions, crime, and stealth suspicion.
- Physics pickup, body dragging, item ownership rules, lockpicking, harvesting, crafting stations, and dialogue activation.
- Merchant trading, stealing, crafting materials, enchantments, books, item durability, favorites, and full Skyrim-style menus.
- Branching quests, radiant quests, quest journal history, map markers, and multiple active quests.
- Extracted Skyrim assets or imported game data for the first slice.
- Networking, web build, multiplayer, mod support, or editor-first workflows.
- Save/load.
- Ragdolls, thrown objects, physics puzzles, movable clutter, swimming, riding, and full Havok-like behavior.
- Visual parity, photorealism, weather, day/night cycle, water, complex shaders, facial animation, dense clutter, and final art direction.
- Full compass, map, journal, skill menu, favorites menu, crafting menus, dialogue UI, books, loading screens, and settings menus.
- Music system, dynamic combat music, voice acting, dialogue audio, reverb zones, acoustic occlusion, and large sound libraries.
- Automated full 3D gameplay E2E tests.

## Further Notes

- The **Skyrim Recreation** is a private literal target for the user, but the first slice uses original placeholder content and does not require extracted assets.
- The first implementation roadmap is: app shell, first-person movement and traversal collision, Cell loading and Entry Door transition, Focused Interaction, inventory and Lootable Containers, Melee Combat, Hostile Behavior, Linear Quest and objective UI, placeholder visuals/animation/audio, and final polish against the Slice Completion Path.
- The current app compiles after narrowing Bevy features to avoid the missing ALSA development dependency. Audio should be revisited when the implementation reaches Minimal Audio Feedback.
