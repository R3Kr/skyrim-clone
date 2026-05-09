use avian3d::prelude::{Collider, LinearVelocity, RigidBody};
use bevy::{
    input::mouse::MouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::world::{EXTERIOR_CELL_ID, PLAYER_START_SPAWN_ID, SliceCellContent};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_player, capture_cursor))
            .add_systems(
                Update,
                (
                    apply_mouse_look,
                    apply_keyboard_movement,
                    integrate_kinematic_controller,
                ),
            );
    }
}

#[derive(Component)]
pub struct PlayerSpawn;

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone)]
pub struct FirstPersonController {
    pub yaw: f32,
    pub pitch: f32,
    pub velocity: Vec3,
    pub grounded: bool,
    pub settings: ControllerSettings,
}

impl Default for FirstPersonController {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            velocity: Vec3::ZERO,
            grounded: false,
            settings: ControllerSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ControllerSettings {
    pub walk_speed: f32,
    pub jump_speed: f32,
    pub gravity: f32,
    pub terminal_velocity: f32,
    pub mouse_sensitivity: f32,
    pub eye_height: f32,
    pub min_bounds: Vec3,
    pub max_bounds: Vec3,
}

impl Default for ControllerSettings {
    fn default() -> Self {
        Self {
            walk_speed: 4.5,
            jump_speed: 5.4,
            gravity: 18.0,
            terminal_velocity: -35.0,
            mouse_sensitivity: 0.002,
            eye_height: 1.65,
            min_bounds: Vec3::new(-11.2, 1.0, -11.2),
            max_bounds: Vec3::new(11.2, 4.0, 11.2),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MovementInput {
    pub forward: f32,
    pub right: f32,
    pub jump: bool,
}

pub fn movement_velocity(input: MovementInput, yaw: f32, walk_speed: f32) -> Vec3 {
    let local = Vec3::new(input.right, 0.0, -input.forward).normalize_or_zero();
    if local == Vec3::ZERO {
        return Vec3::ZERO;
    }

    Quat::from_rotation_y(yaw) * local * walk_speed
}

pub fn apply_gravity_and_jump(
    vertical_velocity: f32,
    grounded: bool,
    jump_requested: bool,
    settings: ControllerSettings,
    delta_seconds: f32,
) -> f32 {
    if grounded && jump_requested {
        settings.jump_speed
    } else {
        (vertical_velocity - settings.gravity * delta_seconds).max(settings.terminal_velocity)
    }
}

pub fn clamp_to_traversal_bounds(position: Vec3, settings: ControllerSettings) -> Vec3 {
    Vec3::new(
        position
            .x
            .clamp(settings.min_bounds.x, settings.max_bounds.x),
        position
            .y
            .clamp(settings.min_bounds.y, settings.max_bounds.y),
        position
            .z
            .clamp(settings.min_bounds.z, settings.max_bounds.z),
    )
}

fn spawn_player(mut commands: Commands, cells: Res<SliceCellContent>) {
    let exterior_cell = cells
        .0
        .cell(EXTERIOR_CELL_ID)
        .expect("validated slice content must include the exterior cell");
    let spawn = exterior_cell
        .spawn_point(PLAYER_START_SPAWN_ID)
        .expect("validated exterior cell must include the player spawn");
    let settings = ControllerSettings {
        min_bounds: Vec3::new(
            exterior_cell.bounds_min[0] + 0.8,
            exterior_cell.bounds_min[1] + 1.0,
            exterior_cell.bounds_min[2] + 0.8,
        ),
        max_bounds: Vec3::new(
            exterior_cell.bounds_max[0] - 0.8,
            exterior_cell.bounds_max[1],
            exterior_cell.bounds_max[2] - 0.8,
        ),
        ..default()
    };
    let spawn_position = spawn.position_vec3();
    let player_position = Vec3::new(
        spawn_position.x,
        settings.min_bounds.y + settings.eye_height - 1.0,
        spawn_position.z,
    );

    commands.spawn((
        Player,
        PlayerSpawn,
        FirstPersonController {
            yaw: spawn.yaw_degrees.to_radians(),
            grounded: true,
            settings,
            ..default()
        },
        Camera3d::default(),
        Transform::from_translation(player_position).with_rotation(spawn.rotation()),
        GlobalTransform::default(),
        RigidBody::Kinematic,
        Collider::cuboid(0.7, 1.8, 0.7),
        LinearVelocity::ZERO,
    ));
}

fn capture_cursor(mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    let Ok(mut cursor_options) = cursors.single_mut() else {
        return;
    };

    cursor_options.grab_mode = CursorGrabMode::Locked;
    cursor_options.visible = false;
}

fn apply_mouse_look(
    mut mouse_motion: MessageReader<MouseMotion>,
    mut players: Query<(&mut FirstPersonController, &mut Transform), With<Player>>,
) {
    let look_delta = mouse_motion
        .read()
        .fold(Vec2::ZERO, |total, event| total + event.delta);

    if look_delta == Vec2::ZERO {
        return;
    }

    for (mut controller, mut transform) in &mut players {
        controller.yaw -= look_delta.x * controller.settings.mouse_sensitivity;
        controller.pitch = (controller.pitch
            - look_delta.y * controller.settings.mouse_sensitivity)
            .clamp(-1.45, 1.45);
        transform.rotation =
            Quat::from_rotation_y(controller.yaw) * Quat::from_rotation_x(controller.pitch);
    }
}

fn apply_keyboard_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<(&mut FirstPersonController, &mut LinearVelocity), With<Player>>,
) {
    let input = MovementInput {
        forward: axis(
            keyboard.pressed(KeyCode::KeyW),
            keyboard.pressed(KeyCode::KeyS),
        ),
        right: axis(
            keyboard.pressed(KeyCode::KeyD),
            keyboard.pressed(KeyCode::KeyA),
        ),
        jump: keyboard.just_pressed(KeyCode::Space),
    };

    for (mut controller, mut linear_velocity) in &mut players {
        let horizontal = movement_velocity(input, controller.yaw, controller.settings.walk_speed);
        controller.velocity.x = horizontal.x;
        controller.velocity.z = horizontal.z;
        controller.velocity.y = apply_gravity_and_jump(
            controller.velocity.y,
            controller.grounded,
            input.jump,
            controller.settings,
            1.0 / 60.0,
        );

        linear_velocity.0 = controller.velocity;
    }
}

fn integrate_kinematic_controller(
    time: Res<Time>,
    mut players: Query<
        (
            &mut FirstPersonController,
            &mut Transform,
            &mut LinearVelocity,
        ),
        With<Player>,
    >,
) {
    let delta_seconds = time.delta_secs();

    for (mut controller, mut transform, mut linear_velocity) in &mut players {
        let next_position = transform.translation + controller.velocity * delta_seconds;
        let clamped = clamp_to_traversal_bounds(next_position, controller.settings);

        controller.grounded = clamped.y <= controller.settings.min_bounds.y;
        if controller.grounded && controller.velocity.y < 0.0 {
            controller.velocity.y = 0.0;
        }

        transform.translation = clamped;
        linear_velocity.0 = controller.velocity;
    }
}

fn axis(positive: bool, negative: bool) -> f32 {
    match (positive, negative) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_velocity_uses_yaw_and_normalizes_diagonal_input() {
        let velocity = movement_velocity(
            MovementInput {
                forward: 1.0,
                right: 1.0,
                jump: false,
            },
            0.0,
            4.5,
        );

        assert!((velocity.length() - 4.5).abs() < 0.001);
        assert!(velocity.x > 0.0);
        assert!(velocity.z < 0.0);
    }

    #[test]
    fn jump_sets_vertical_velocity_only_when_grounded() {
        let settings = ControllerSettings::default();

        assert_eq!(
            apply_gravity_and_jump(0.0, true, true, settings, 0.016),
            settings.jump_speed
        );
        assert!(apply_gravity_and_jump(0.0, false, true, settings, 0.016) < 0.0);
    }

    #[test]
    fn gravity_is_capped_at_terminal_velocity() {
        let settings = ControllerSettings::default();

        assert_eq!(
            apply_gravity_and_jump(-34.9, false, false, settings, 1.0),
            settings.terminal_velocity
        );
    }

    #[test]
    fn traversal_bounds_keep_player_inside_exterior_cell() {
        let settings = ControllerSettings::default();
        let clamped = clamp_to_traversal_bounds(Vec3::new(40.0, -10.0, -40.0), settings);

        assert_eq!(
            clamped,
            Vec3::new(
                settings.max_bounds.x,
                settings.min_bounds.y,
                settings.min_bounds.z
            )
        );
    }
}
