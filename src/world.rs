use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;
use serde::Deserialize;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let exterior_cell =
            load_first_exterior_cell().expect("first exterior cell content must be valid");

        app.insert_resource(ActiveCellId(exterior_cell.id.clone()))
            .insert_resource(ExteriorCellContent(exterior_cell))
            .add_systems(Startup, spawn_exterior_cell);
    }
}

pub const PLAYER_START_SPAWN_ID: &str = "exterior_player_start";

const FIRST_EXTERIOR_CELL_RON: &str = r#"
(
    id: "pinewatch_exterior",
    name: "Pinewatch Exterior",
    kind: Exterior,
    bounds_min: (-12.0, 0.0, -12.0),
    bounds_max: (12.0, 4.0, 12.0),
    spawns: [
        (id: "exterior_player_start", position: (0.0, 1.0, 7.0), yaw_degrees: 180.0),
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
)
"#;

#[derive(Resource, Debug, Clone)]
pub struct ExteriorCellContent(pub CellDefinition);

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
}

impl CellDefinition {
    pub fn spawn_point(&self, id: &str) -> Option<&SpawnPointDefinition> {
        self.spawns.iter().find(|spawn| spawn.id == id)
    }

    pub fn validate_for_first_exterior(&self) -> Result<(), CellValidationError> {
        if self.kind != CellKind::Exterior {
            return Err(CellValidationError::NotExterior);
        }

        if self.spawn_point(PLAYER_START_SPAWN_ID).is_none() {
            return Err(CellValidationError::MissingPlayerSpawn);
        }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TraversalRole {
    Floor,
    Boundary,
    StairStep,
    Slope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellValidationError {
    NotExterior,
    MissingPlayerSpawn,
    MissingTraversalCollision,
    MissingFloor,
    MissingBoundary,
    MissingTraversalObstacle,
    InvalidBounds,
    SpawnOutsideBounds(String),
}

pub fn load_first_exterior_cell() -> Result<CellDefinition, String> {
    let cell: CellDefinition =
        ron::from_str(FIRST_EXTERIOR_CELL_RON).map_err(|err| err.to_string())?;
    cell.validate_for_first_exterior()
        .map_err(|err| format!("{err:?}"))?;
    Ok(cell)
}

fn spawn_exterior_cell(
    mut commands: Commands,
    exterior_cell: Res<ExteriorCellContent>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.55, 0.62, 0.72),
        brightness: 350.0,
        affects_lightmapped_meshes: true,
    });

    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.65, 0.0)),
    ));

    let floor_material = materials.add(Color::srgb(0.23, 0.34, 0.25));
    let stone_material = materials.add(Color::srgb(0.34, 0.34, 0.31));
    let timber_material = materials.add(Color::srgb(0.29, 0.19, 0.12));

    for shape in &exterior_cell.0.traversal {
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
                cell_id: exterior_cell.0.id.clone(),
            },
            Name::new(shape.id.clone()),
        ));
    }

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.2, 2.8, 0.25))),
        MeshMaterial3d(materials.add(Color::srgb(0.18, 0.11, 0.07))),
        Transform::from_xyz(0.0, 1.4, -11.7),
        CellEntity {
            cell_id: exterior_cell.0.id.clone(),
        },
        Name::new("future_entry_door_placeholder"),
    ));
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
    fn first_exterior_cell_loads_from_ron() {
        let cell = load_first_exterior_cell().expect("cell should load");

        assert_eq!(cell.kind, CellKind::Exterior);
        assert_eq!(
            cell.spawn_point(PLAYER_START_SPAWN_ID).unwrap().position,
            [0.0, 1.0, 7.0]
        );
    }

    #[test]
    fn first_exterior_cell_has_required_traversal_collision() {
        let cell = load_first_exterior_cell().expect("cell should load");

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
        assert!(
            cell.traversal
                .iter()
                .any(|shape| shape.role == TraversalRole::StairStep)
        );
    }

    #[test]
    fn validation_rejects_missing_player_spawn() {
        let mut cell = load_first_exterior_cell().expect("cell should load");
        cell.spawns.clear();

        assert_eq!(
            cell.validate_for_first_exterior(),
            Err(CellValidationError::MissingPlayerSpawn)
        );
    }

    #[test]
    fn validation_rejects_spawn_outside_bounds() {
        let mut cell = load_first_exterior_cell().expect("cell should load");
        cell.spawns[0].position = [32.0, 1.0, 7.0];

        assert_eq!(
            cell.validate_for_first_exterior(),
            Err(CellValidationError::SpawnOutsideBounds(
                PLAYER_START_SPAWN_ID.to_string()
            ))
        );
    }
}
