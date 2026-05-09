use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    combat::Health,
    interaction::{Focusable, FocusedInteraction, InteractionSet},
    inventory::{ContainerInventory, ItemStack, LootableContainer},
    npc::{HostileBehavior, HostileBehaviorState, HostileNpc, HostileNpcAttackTimer},
    player::{FirstPersonController, Player},
};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let cells = load_first_slice_cells().expect("first slice cell content must be valid");

        app.insert_resource(ActiveCellId(EXTERIOR_CELL_ID.to_string()))
            .insert_resource(SliceCellContent(cells))
            .add_systems(Startup, spawn_active_cell)
            .add_systems(
                Update,
                activate_focused_entry_door.after(InteractionSet::FocusUpdate),
            );
    }
}

pub const EXTERIOR_CELL_ID: &str = "pinewatch_exterior";
pub const INTERIOR_CELL_ID: &str = "pinewatch_burrow";
pub const PLAYER_START_SPAWN_ID: &str = "exterior_player_start";

const FIRST_SLICE_CELLS_RON: &str = r#"
(
    cells: [
        (
            id: "pinewatch_exterior",
            name: "Pinewatch Exterior",
            kind: Exterior,
            bounds_min: (-12.0, 0.0, -12.0),
            bounds_max: (12.0, 4.0, 12.0),
            spawns: [
                (id: "exterior_player_start", position: (0.0, 1.0, 7.0), yaw_degrees: 180.0),
                (id: "exterior_return_spawn", position: (0.0, 1.0, -10.0), yaw_degrees: 0.0),
            ],
            traversal: [
                (id: "mossy_floor", role: Floor, center: (0.0, -0.1, 0.0), size: (24.0, 0.2, 24.0)),
                (id: "north_rock_wall", role: Boundary, center: (0.0, 1.0, -12.0), size: (24.0, 2.0, 0.5)),
                (id: "south_fallen_timber", role: Boundary, center: (0.0, 1.0, 12.0), size: (24.0, 2.0, 0.5)),
                (id: "west_ridge", role: Boundary, center: (-12.0, 1.0, 0.0), size: (0.5, 2.0, 24.0)),
                (id: "east_ridge", role: Boundary, center: (12.0, 1.0, 0.0), size: (0.5, 2.0, 24.0)),
                (id: "stone_step_low", role: StairStep, center: (-3.0, 0.15, 0.0), size: (2.4, 0.3, 1.4)),
                (id: "stone_step_high", role: StairStep, center: (-3.0, 0.45, -1.1), size: (2.4, 0.9, 1.0)),
            ],
            entry_doors: [
                (
                    id: "pinewatch_entry_door",
                    prompt: "Enter Pinewatch Burrow",
                    position: (0.0, 1.25, -11.45),
                    size: (1.2, 2.5, 0.2),
                    source_cell: "pinewatch_exterior",
                    destination_cell: "pinewatch_burrow",
                    destination_spawn: "interior_entry_spawn",
                ),
            ],
            lootable_containers: [],
            hostile_npcs: [],
        ),
        (
            id: "pinewatch_burrow",
            name: "Pinewatch Burrow",
            kind: Interior,
            bounds_min: (-5.0, 0.0, -8.0),
            bounds_max: (5.0, 3.5, 4.0),
            spawns: [
                (id: "interior_entry_spawn", position: (0.0, 1.0, 2.6), yaw_degrees: 180.0),
            ],
            traversal: [
                (id: "flagstone_floor", role: Floor, center: (0.0, -0.1, -2.0), size: (10.0, 0.2, 12.0)),
                (id: "burrow_north_wall", role: Boundary, center: (0.0, 1.4, -8.0), size: (10.0, 2.8, 0.5)),
                (id: "burrow_south_wall", role: Boundary, center: (0.0, 1.4, 4.0), size: (10.0, 2.8, 0.5)),
                (id: "burrow_west_wall", role: Boundary, center: (-5.0, 1.4, -2.0), size: (0.5, 2.8, 12.0)),
                (id: "burrow_east_wall", role: Boundary, center: (5.0, 1.4, -2.0), size: (0.5, 2.8, 12.0)),
                (id: "raised_threshold", role: StairStep, center: (0.0, 0.15, 2.0), size: (2.0, 0.3, 1.0)),
            ],
            entry_doors: [
                (
                    id: "burrow_exit_door",
                    prompt: "Exit to Pinewatch Exterior",
                    position: (0.0, 1.25, 3.65),
                    size: (1.2, 2.5, 0.2),
                    source_cell: "pinewatch_burrow",
                    destination_cell: "pinewatch_exterior",
                    destination_spawn: "exterior_return_spawn",
                ),
            ],
            lootable_containers: [
                (
                    id: "burrow_supplies_chest",
                    prompt: "Loot Burrow Supplies",
                    position: (2.7, 0.45, -4.8),
                    size: (1.2, 0.7, 0.8),
                    gold: 18,
                    stacks: [
                        (
                            item_id: "barrow_key",
                            display_name: "Barrow Key",
                            quantity: 1,
                            weight_each: 0.1,
                        ),
                        (
                            item_id: "health_potion",
                            display_name: "Health Potion",
                            quantity: 2,
                            weight_each: 0.5,
                        ),
                    ],
                ),
            ],
            hostile_npcs: [
                (
                    id: "pinewatch_burrow_bandit",
                    display_name: "Burrow Bandit",
                    loot_prompt: "Loot Burrow Bandit",
                    position: (0.0, 1.0, -4.6),
                    size: (0.75, 1.8, 0.55),
                    health: 24,
                    attack_damage: 10,
                    attack_range: 1.9,
                    attack_interval_secs: 1.2,
                    detection_range: 7.0,
                    leash_radius: 8.0,
                    chase_speed: 2.6,
                    min_sight_alignment: 0.2,
                    loot_gold: 6,
                    loot_stacks: [
                        (
                            item_id: "bandit_token",
                            display_name: "Bandit Token",
                            quantity: 1,
                            weight_each: 0.1,
                        ),
                    ],
                ),
            ],
        ),
    ],
)
"#;

#[derive(Resource, Debug, Clone)]
pub struct SliceCellContent(pub SliceCellSet);

#[derive(Resource, Debug, Clone)]
#[allow(dead_code)]
pub struct ActiveCellId(pub String);

#[derive(Component, Debug, Clone)]
#[allow(dead_code)]
pub struct CellEntity {
    pub cell_id: String,
}

#[derive(Component, Debug, Clone)]
#[allow(dead_code)]
pub struct TraversalCollision {
    pub role: TraversalRole,
}

#[derive(Component, Debug, Clone)]
pub struct EntryDoor {
    pub destination_cell: String,
    pub destination_spawn: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SliceCellSet {
    pub cells: Vec<CellDefinition>,
}

impl SliceCellSet {
    pub fn cell(&self, id: &str) -> Option<&CellDefinition> {
        self.cells.iter().find(|cell| cell.id == id)
    }

    #[cfg(test)]
    pub fn cell_mut(&mut self, id: &str) -> Option<&mut CellDefinition> {
        self.cells.iter_mut().find(|cell| cell.id == id)
    }

    pub fn validate_for_first_slice(&self) -> Result<(), CellValidationError> {
        let exterior = self
            .cell(EXTERIOR_CELL_ID)
            .ok_or(CellValidationError::MissingRequiredCell(EXTERIOR_CELL_ID))?;
        if exterior.kind != CellKind::Exterior {
            return Err(CellValidationError::NotExterior);
        }
        if exterior.spawn_point(PLAYER_START_SPAWN_ID).is_none() {
            return Err(CellValidationError::MissingPlayerSpawn);
        }

        let interior = self
            .cell(INTERIOR_CELL_ID)
            .ok_or(CellValidationError::MissingRequiredCell(INTERIOR_CELL_ID))?;
        if interior.kind != CellKind::Interior {
            return Err(CellValidationError::NotInterior);
        }

        for cell in &self.cells {
            cell.validate_common()?;
            for door in &cell.entry_doors {
                if door.source_cell != cell.id {
                    return Err(CellValidationError::EntryDoorWrongSource {
                        door_id: door.id.clone(),
                        source_cell: door.source_cell.clone(),
                        cell_id: cell.id.clone(),
                    });
                }

                let destination = self.cell(&door.destination_cell).ok_or_else(|| {
                    CellValidationError::EntryDoorMissingDestinationCell {
                        door_id: door.id.clone(),
                        cell_id: door.destination_cell.clone(),
                    }
                })?;
                if destination.spawn_point(&door.destination_spawn).is_none() {
                    return Err(CellValidationError::EntryDoorMissingDestinationSpawn {
                        door_id: door.id.clone(),
                        cell_id: destination.id.clone(),
                        spawn_id: door.destination_spawn.clone(),
                    });
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CellDefinition {
    pub id: String,
    #[allow(dead_code)]
    pub name: String,
    pub kind: CellKind,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub spawns: Vec<SpawnPointDefinition>,
    pub traversal: Vec<TraversalBoxDefinition>,
    pub entry_doors: Vec<EntryDoorDefinition>,
    pub lootable_containers: Vec<LootableContainerDefinition>,
    pub hostile_npcs: Vec<HostileNpcDefinition>,
}

impl CellDefinition {
    pub fn spawn_point(&self, id: &str) -> Option<&SpawnPointDefinition> {
        self.spawns.iter().find(|spawn| spawn.id == id)
    }

    pub fn validate_common(&self) -> Result<(), CellValidationError> {
        if self.traversal.is_empty() {
            return Err(CellValidationError::MissingTraversalCollision);
        }

        if !self
            .traversal
            .iter()
            .any(|shape| shape.role == TraversalRole::Floor)
        {
            return Err(CellValidationError::MissingFloor);
        }

        if !self
            .traversal
            .iter()
            .any(|shape| shape.role == TraversalRole::Boundary)
        {
            return Err(CellValidationError::MissingBoundary);
        }

        if !self.traversal.iter().any(|shape| {
            shape.role == TraversalRole::StairStep || shape.role == TraversalRole::Slope
        }) {
            return Err(CellValidationError::MissingTraversalObstacle);
        }

        let bounds_min = vec3_from_array(self.bounds_min);
        let bounds_max = vec3_from_array(self.bounds_max);
        if bounds_min.x >= bounds_max.x
            || bounds_min.y >= bounds_max.y
            || bounds_min.z >= bounds_max.z
        {
            return Err(CellValidationError::InvalidBounds);
        }

        for spawn in &self.spawns {
            if !point_inside_bounds(vec3_from_array(spawn.position), bounds_min, bounds_max) {
                return Err(CellValidationError::SpawnOutsideBounds(spawn.id.clone()));
            }
        }

        for container in &self.lootable_containers {
            if !point_inside_bounds(container.position_vec3(), bounds_min, bounds_max) {
                return Err(CellValidationError::LootableContainerOutsideBounds(
                    container.id.clone(),
                ));
            }
        }

        for npc in &self.hostile_npcs {
            if !point_inside_bounds(npc.position_vec3(), bounds_min, bounds_max) {
                return Err(CellValidationError::HostileNpcOutsideBounds(npc.id.clone()));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum CellKind {
    Exterior,
    Interior,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpawnPointDefinition {
    pub id: String,
    pub position: [f32; 3],
    pub yaw_degrees: f32,
}

impl SpawnPointDefinition {
    pub fn position_vec3(&self) -> Vec3 {
        vec3_from_array(self.position)
    }

    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw_degrees.to_radians())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TraversalBoxDefinition {
    pub id: String,
    pub role: TraversalRole,
    pub center: [f32; 3],
    pub size: [f32; 3],
}

impl TraversalBoxDefinition {
    pub fn center_vec3(&self) -> Vec3 {
        vec3_from_array(self.center)
    }

    pub fn size_vec3(&self) -> Vec3 {
        vec3_from_array(self.size)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntryDoorDefinition {
    pub id: String,
    pub prompt: String,
    pub position: [f32; 3],
    pub size: [f32; 3],
    pub source_cell: String,
    pub destination_cell: String,
    pub destination_spawn: String,
}

impl EntryDoorDefinition {
    pub fn position_vec3(&self) -> Vec3 {
        vec3_from_array(self.position)
    }

    pub fn size_vec3(&self) -> Vec3 {
        vec3_from_array(self.size)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LootableContainerDefinition {
    pub id: String,
    pub prompt: String,
    pub position: [f32; 3],
    pub size: [f32; 3],
    pub gold: u32,
    pub stacks: Vec<ItemStack>,
}

impl LootableContainerDefinition {
    pub fn position_vec3(&self) -> Vec3 {
        vec3_from_array(self.position)
    }

    pub fn size_vec3(&self) -> Vec3 {
        vec3_from_array(self.size)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct HostileNpcDefinition {
    pub id: String,
    pub display_name: String,
    pub loot_prompt: String,
    pub position: [f32; 3],
    pub size: [f32; 3],
    pub health: u32,
    pub attack_damage: u32,
    pub attack_range: f32,
    pub attack_interval_secs: f32,
    pub detection_range: f32,
    pub leash_radius: f32,
    pub chase_speed: f32,
    pub min_sight_alignment: f32,
    pub loot_gold: u32,
    pub loot_stacks: Vec<ItemStack>,
}

impl HostileNpcDefinition {
    pub fn position_vec3(&self) -> Vec3 {
        vec3_from_array(self.position)
    }

    pub fn size_vec3(&self) -> Vec3 {
        vec3_from_array(self.size)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TraversalRole {
    Floor,
    Boundary,
    StairStep,
    Slope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellValidationError {
    MissingRequiredCell(&'static str),
    NotExterior,
    NotInterior,
    MissingPlayerSpawn,
    MissingTraversalCollision,
    MissingFloor,
    MissingBoundary,
    MissingTraversalObstacle,
    InvalidBounds,
    SpawnOutsideBounds(String),
    EntryDoorWrongSource {
        door_id: String,
        source_cell: String,
        cell_id: String,
    },
    EntryDoorMissingDestinationCell {
        door_id: String,
        cell_id: String,
    },
    EntryDoorMissingDestinationSpawn {
        door_id: String,
        cell_id: String,
        spawn_id: String,
    },
    LootableContainerOutsideBounds(String),
    HostileNpcOutsideBounds(String),
}

pub fn load_first_slice_cells() -> Result<SliceCellSet, String> {
    let cells: SliceCellSet =
        ron::from_str(FIRST_SLICE_CELLS_RON).map_err(|err| err.to_string())?;
    cells
        .validate_for_first_slice()
        .map_err(|err| format!("{err:?}"))?;
    Ok(cells)
}

fn spawn_active_cell(
    mut commands: Commands,
    cells: Res<SliceCellContent>,
    active_cell: Res<ActiveCellId>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.55, 0.62, 0.72),
        brightness: 350.0,
        affects_lightmapped_meshes: true,
    });

    spawn_cell_lighting(&mut commands, &active_cell.0);
    let cell = cells
        .0
        .cell(&active_cell.0)
        .expect("active cell must be validated");
    spawn_cell_geometry(&mut commands, &mut meshes, &mut materials, cell);
}

fn spawn_cell_lighting(commands: &mut Commands, cell_id: &str) {
    let (illuminance, rotation) = if cell_id == INTERIOR_CELL_ID {
        (2_200.0, Quat::from_euler(EulerRot::XYZ, -1.2, 0.25, 0.0))
    } else {
        (9_000.0, Quat::from_euler(EulerRot::XYZ, -0.9, -0.65, 0.0))
    };

    commands.spawn((
        DirectionalLight {
            illuminance,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(rotation),
        CellEntity {
            cell_id: cell_id.to_string(),
        },
    ));
}

fn spawn_cell_geometry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    cell: &CellDefinition,
) {
    let floor_material = materials.add(Color::srgb(0.23, 0.34, 0.25));
    let stone_material = materials.add(Color::srgb(0.34, 0.34, 0.31));
    let timber_material = materials.add(Color::srgb(0.29, 0.19, 0.12));
    let door_material = materials.add(Color::srgb(0.18, 0.11, 0.07));
    let container_material = materials.add(Color::srgb(0.42, 0.27, 0.12));
    let hostile_npc_material = materials.add(Color::srgb(0.55, 0.1, 0.08));

    for shape in &cell.traversal {
        let size = shape.size_vec3();
        let material = match shape.role {
            TraversalRole::Floor => floor_material.clone(),
            TraversalRole::Boundary => stone_material.clone(),
            TraversalRole::StairStep | TraversalRole::Slope => timber_material.clone(),
        };

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(material),
            Transform::from_translation(shape.center_vec3()),
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            TraversalCollision { role: shape.role },
            CellEntity {
                cell_id: cell.id.clone(),
            },
            Name::new(shape.id.clone()),
        ));
    }

    for door in &cell.entry_doors {
        let size = door.size_vec3();
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(door_material.clone()),
            Transform::from_translation(door.position_vec3()),
            EntryDoor {
                destination_cell: door.destination_cell.clone(),
                destination_spawn: door.destination_spawn.clone(),
            },
            Focusable {
                prompt: door.prompt.clone(),
                max_distance: 3.0,
            },
            CellEntity {
                cell_id: cell.id.clone(),
            },
            Name::new(door.id.clone()),
        ));
    }

    for container in &cell.lootable_containers {
        let size = container.size_vec3();
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(container_material.clone()),
            Transform::from_translation(container.position_vec3()),
            LootableContainer {
                container_id: container.id.clone(),
            },
            ContainerInventory {
                gold: container.gold,
                stacks: container.stacks.clone(),
                opened: false,
            },
            Focusable {
                prompt: container.prompt.clone(),
                max_distance: 3.0,
            },
            CellEntity {
                cell_id: cell.id.clone(),
            },
            Name::new(container.id.clone()),
        ));
    }

    for npc in &cell.hostile_npcs {
        let size = npc.size_vec3();
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(hostile_npc_material.clone()),
            Transform::from_translation(npc.position_vec3())
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            HostileNpc {
                npc_id: npc.id.clone(),
                display_name: npc.display_name.clone(),
                loot_prompt: npc.loot_prompt.clone(),
                attack_damage: npc.attack_damage,
                attack_range: npc.attack_range,
                loot_gold: npc.loot_gold,
                loot_stacks: npc.loot_stacks.clone(),
            },
            HostileBehavior {
                state: HostileBehaviorState::Idle,
                spawn_position: npc.position_vec3(),
                detection_range: npc.detection_range,
                leash_radius: npc.leash_radius,
                chase_speed: npc.chase_speed,
                min_sight_alignment: npc.min_sight_alignment,
            },
            HostileNpcAttackTimer(Timer::from_seconds(
                npc.attack_interval_secs,
                TimerMode::Repeating,
            )),
            Health::new(npc.health),
            CellEntity {
                cell_id: cell.id.clone(),
            },
            Name::new(npc.id.clone()),
        ));
    }
}

fn activate_focused_entry_door(
    keyboard: Res<ButtonInput<KeyCode>>,
    focused: Res<FocusedInteraction>,
    doors: Query<&EntryDoor>,
    mut active_cell: ResMut<ActiveCellId>,
    cells: Res<SliceCellContent>,
    existing_cell_entities: Query<(Entity, &CellEntity)>,
    mut player: Query<(&mut Transform, &mut FirstPersonController), With<Player>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyE) {
        return;
    };
    let Some(target) = &focused.target else {
        return;
    };
    let Ok(door) = doors.get(target.entity) else {
        return;
    };
    let Some(destination_cell) = cells.0.cell(&door.destination_cell) else {
        return;
    };
    let Some(destination_spawn) = destination_cell.spawn_point(&door.destination_spawn) else {
        return;
    };

    for (entity, _) in &existing_cell_entities {
        commands.entity(entity).despawn();
    }

    let (mut player_transform, mut controller) = match player.single_mut() {
        Ok(player) => player,
        Err(_) => return,
    };
    place_player_at_spawn(
        &mut player_transform,
        &mut controller,
        destination_cell,
        destination_spawn,
    );

    active_cell.0 = destination_cell.id.clone();
    spawn_cell_lighting(&mut commands, &destination_cell.id);
    spawn_cell_geometry(&mut commands, &mut meshes, &mut materials, destination_cell);
}

fn place_player_at_spawn(
    transform: &mut Transform,
    controller: &mut FirstPersonController,
    cell: &CellDefinition,
    spawn: &SpawnPointDefinition,
) {
    controller.yaw = spawn.yaw_degrees.to_radians();
    controller.pitch = 0.0;
    controller.velocity = Vec3::ZERO;
    controller.grounded = true;
    controller.settings.min_bounds = Vec3::new(
        cell.bounds_min[0] + 0.8,
        cell.bounds_min[1] + 1.0,
        cell.bounds_min[2] + 0.8,
    );
    controller.settings.max_bounds = Vec3::new(
        cell.bounds_max[0] - 0.8,
        cell.bounds_max[1],
        cell.bounds_max[2] - 0.8,
    );
    let spawn_position = spawn.position_vec3();
    transform.translation = Vec3::new(
        spawn_position.x,
        controller.settings.min_bounds.y + controller.settings.eye_height - 1.0,
        spawn_position.z,
    );
    transform.rotation = spawn.rotation();
}

fn point_inside_bounds(point: Vec3, min: Vec3, max: Vec3) -> bool {
    point.x >= min.x
        && point.x <= max.x
        && point.y >= min.y
        && point.y <= max.y
        && point.z >= min.z
        && point.z <= max.z
}

fn vec3_from_array(value: [f32; 3]) -> Vec3 {
    Vec3::new(value[0], value[1], value[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_slice_cells_load_from_ron() {
        let cells = load_first_slice_cells().expect("cells should load");
        let exterior = cells.cell(EXTERIOR_CELL_ID).expect("exterior cell");
        let interior = cells.cell(INTERIOR_CELL_ID).expect("interior cell");

        assert_eq!(exterior.kind, CellKind::Exterior);
        assert_eq!(interior.kind, CellKind::Interior);
        assert_eq!(
            exterior
                .spawn_point(PLAYER_START_SPAWN_ID)
                .unwrap()
                .position,
            [0.0, 1.0, 7.0]
        );
    }

    #[test]
    fn first_slice_cells_have_required_traversal_collision() {
        let cells = load_first_slice_cells().expect("cells should load");

        for cell in &cells.cells {
            assert!(
                cell.traversal
                    .iter()
                    .any(|shape| shape.role == TraversalRole::Floor)
            );
            assert!(
                cell.traversal
                    .iter()
                    .filter(|shape| shape.role == TraversalRole::Boundary)
                    .count()
                    >= 4
            );
        }
    }

    #[test]
    fn interior_cell_contains_lootable_container_with_item_stacks() {
        let cells = load_first_slice_cells().expect("cells should load");
        let interior = cells.cell(INTERIOR_CELL_ID).expect("interior cell");

        assert_eq!(interior.lootable_containers.len(), 1);
        let container = &interior.lootable_containers[0];
        assert_eq!(container.prompt, "Loot Burrow Supplies");
        assert_eq!(container.gold, 18);
        assert!(container.stacks.iter().any(|stack| {
            stack.item_id == "barrow_key" && stack.quantity == 1 && stack.weight_each == 0.1
        }));
    }

    #[test]
    fn interior_cell_contains_one_hostile_npc_with_combat_stats() {
        let cells = load_first_slice_cells().expect("cells should load");
        let interior = cells.cell(INTERIOR_CELL_ID).expect("interior cell");

        assert_eq!(interior.hostile_npcs.len(), 1);
        let npc = &interior.hostile_npcs[0];
        assert_eq!(npc.display_name, "Burrow Bandit");
        assert_eq!(npc.health, 24);
        assert_eq!(npc.attack_damage, 10);
        assert!(npc.attack_range <= 2.0);
        assert!(npc.detection_range > npc.attack_range);
        assert!(npc.leash_radius > npc.detection_range);
        assert!(npc.chase_speed > 0.0);
        assert_eq!(npc.loot_prompt, "Loot Burrow Bandit");
    }

    #[test]
    fn validation_rejects_missing_player_spawn() {
        let mut cells = load_first_slice_cells().expect("cells should load");
        cells
            .cell_mut(EXTERIOR_CELL_ID)
            .expect("exterior cell")
            .spawns
            .clear();

        assert_eq!(
            cells.validate_for_first_slice(),
            Err(CellValidationError::MissingPlayerSpawn)
        );
    }

    #[test]
    fn validation_rejects_spawn_outside_bounds() {
        let mut cells = load_first_slice_cells().expect("cells should load");
        cells
            .cell_mut(EXTERIOR_CELL_ID)
            .expect("exterior cell")
            .spawns[0]
            .position = [32.0, 1.0, 7.0];

        assert_eq!(
            cells.validate_for_first_slice(),
            Err(CellValidationError::SpawnOutsideBounds(
                PLAYER_START_SPAWN_ID.to_string()
            ))
        );
    }

    #[test]
    fn entry_doors_validate_destination_cell_and_spawn_references() {
        let mut cells = load_first_slice_cells().expect("cells should load");
        cells
            .cell_mut(EXTERIOR_CELL_ID)
            .expect("exterior cell")
            .entry_doors[0]
            .destination_spawn = "missing_spawn".to_string();

        assert_eq!(
            cells.validate_for_first_slice(),
            Err(CellValidationError::EntryDoorMissingDestinationSpawn {
                door_id: "pinewatch_entry_door".to_string(),
                cell_id: INTERIOR_CELL_ID.to_string(),
                spawn_id: "missing_spawn".to_string(),
            })
        );
    }
}
