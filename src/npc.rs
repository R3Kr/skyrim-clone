use bevy::prelude::*;

use crate::{
    combat::{Defeated, PlayerCombatState},
    inventory::ItemStack,
    player::Player,
};

pub struct NpcPlugin;

impl Plugin for NpcPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_hostile_behavior);
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct HostileNpc {
    pub npc_id: String,
    pub display_name: String,
    pub loot_prompt: String,
    pub attack_damage: u32,
    pub attack_range: f32,
    pub loot_gold: u32,
    pub loot_stacks: Vec<ItemStack>,
}

#[derive(Component, Debug, Clone)]
pub struct HostileNpcAttackTimer(pub Timer);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostileBehaviorState {
    Idle,
    Alerted,
    Chasing,
    Attacking,
}

impl HostileBehaviorState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Alerted => "Alerted",
            Self::Chasing => "Chasing",
            Self::Attacking => "Attacking",
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct HostileBehavior {
    pub state: HostileBehaviorState,
    pub spawn_position: Vec3,
    pub detection_range: f32,
    pub leash_radius: f32,
    pub chase_speed: f32,
    pub min_sight_alignment: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct HostileBehaviorContext {
    pub current_state: HostileBehaviorState,
    pub npc_position: Vec3,
    pub spawn_position: Vec3,
    pub npc_forward: Vec3,
    pub player_position: Vec3,
    pub detection_range: f32,
    pub attack_range: f32,
    pub leash_radius: f32,
    pub min_sight_alignment: f32,
}

pub fn next_hostile_behavior_state(context: HostileBehaviorContext) -> HostileBehaviorState {
    if context.player_position.distance(context.spawn_position) > context.leash_radius {
        return HostileBehaviorState::Idle;
    }

    let distance_to_player = context.npc_position.distance(context.player_position);
    match context.current_state {
        HostileBehaviorState::Idle => {
            if can_detect_player(
                context.npc_position,
                context.npc_forward,
                context.player_position,
                context.detection_range,
                context.min_sight_alignment,
            ) {
                HostileBehaviorState::Alerted
            } else {
                HostileBehaviorState::Idle
            }
        }
        HostileBehaviorState::Alerted => {
            if distance_to_player <= context.attack_range {
                HostileBehaviorState::Attacking
            } else {
                HostileBehaviorState::Chasing
            }
        }
        HostileBehaviorState::Chasing => {
            if distance_to_player <= context.attack_range {
                HostileBehaviorState::Attacking
            } else {
                HostileBehaviorState::Chasing
            }
        }
        HostileBehaviorState::Attacking => {
            if distance_to_player <= context.attack_range {
                HostileBehaviorState::Attacking
            } else {
                HostileBehaviorState::Chasing
            }
        }
    }
}

pub fn can_detect_player(
    npc_position: Vec3,
    npc_forward: Vec3,
    player_position: Vec3,
    detection_range: f32,
    min_sight_alignment: f32,
) -> bool {
    let to_player = player_position - npc_position;
    let distance = to_player.length();
    if distance > detection_range || distance <= f32::EPSILON {
        return false;
    }

    npc_forward.normalize_or_zero().dot(to_player / distance) >= min_sight_alignment
}

pub fn chase_position_toward_player(
    npc_position: Vec3,
    player_position: Vec3,
    chase_speed: f32,
    delta_seconds: f32,
    stop_distance: f32,
) -> Vec3 {
    let to_player = Vec3::new(
        player_position.x - npc_position.x,
        0.0,
        player_position.z - npc_position.z,
    );
    let distance = to_player.length();
    if distance <= stop_distance || distance <= f32::EPSILON {
        return npc_position;
    }

    let step = (chase_speed * delta_seconds).min(distance - stop_distance);
    npc_position + to_player.normalize() * step
}

fn update_hostile_behavior(
    time: Res<Time>,
    player: Query<&GlobalTransform, With<Player>>,
    mut npcs: Query<(&mut Transform, &mut HostileBehavior, &HostileNpc), Without<Defeated>>,
    mut combat: ResMut<PlayerCombatState>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation();

    for (mut transform, mut behavior, npc) in &mut npcs {
        let previous_state = behavior.state;
        let next_state = next_hostile_behavior_state(HostileBehaviorContext {
            current_state: behavior.state,
            npc_position: transform.translation,
            spawn_position: behavior.spawn_position,
            npc_forward: *transform.forward(),
            player_position,
            detection_range: behavior.detection_range,
            attack_range: npc.attack_range,
            leash_radius: behavior.leash_radius,
            min_sight_alignment: behavior.min_sight_alignment,
        });

        behavior.state = next_state;
        if next_state == HostileBehaviorState::Idle && previous_state != HostileBehaviorState::Idle
        {
            transform.translation = behavior.spawn_position;
        } else if next_state == HostileBehaviorState::Chasing {
            transform.translation = chase_position_toward_player(
                transform.translation,
                player_position,
                behavior.chase_speed,
                time.delta_secs(),
                npc.attack_range,
            );
            let look_target = Vec3::new(
                player_position.x,
                transform.translation.y,
                player_position.z,
            );
            transform.look_at(look_target, Vec3::Y);
        }

        if previous_state != next_state {
            combat.last_feedback = Some(format!(
                "{} {}",
                npc.display_name,
                next_state.label().to_lowercase()
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn behavior_context(
        state: HostileBehaviorState,
        player_position: Vec3,
    ) -> HostileBehaviorContext {
        HostileBehaviorContext {
            current_state: state,
            npc_position: Vec3::ZERO,
            spawn_position: Vec3::ZERO,
            npc_forward: Vec3::Z,
            player_position,
            detection_range: 6.0,
            attack_range: 1.8,
            leash_radius: 8.0,
            min_sight_alignment: 0.35,
        }
    }

    #[test]
    fn hostile_npc_stays_idle_before_detecting_player() {
        assert_eq!(
            next_hostile_behavior_state(behavior_context(
                HostileBehaviorState::Idle,
                Vec3::new(0.0, 0.0, -3.0)
            )),
            HostileBehaviorState::Idle
        );
    }

    #[test]
    fn distance_and_sight_detection_alerts_idle_hostile_npc() {
        assert_eq!(
            next_hostile_behavior_state(behavior_context(
                HostileBehaviorState::Idle,
                Vec3::new(0.0, 0.0, 5.0)
            )),
            HostileBehaviorState::Alerted
        );
    }

    #[test]
    fn alerted_hostile_npc_starts_chasing_when_player_is_outside_attack_range() {
        assert_eq!(
            next_hostile_behavior_state(behavior_context(
                HostileBehaviorState::Alerted,
                Vec3::new(0.0, 0.0, 4.0)
            )),
            HostileBehaviorState::Chasing
        );
    }

    #[test]
    fn chasing_hostile_npc_attacks_when_in_range() {
        assert_eq!(
            next_hostile_behavior_state(behavior_context(
                HostileBehaviorState::Chasing,
                Vec3::new(0.0, 0.0, 1.4)
            )),
            HostileBehaviorState::Attacking
        );
    }

    #[test]
    fn hostile_npc_returns_to_idle_when_player_leaves_leash_area() {
        let mut context = behavior_context(HostileBehaviorState::Chasing, Vec3::new(0.0, 0.0, 2.0));
        context.player_position = Vec3::new(0.0, 0.0, 9.0);

        assert_eq!(
            next_hostile_behavior_state(context),
            HostileBehaviorState::Idle
        );
    }

    #[test]
    fn chasing_moves_toward_player_without_entering_attack_range() {
        assert_eq!(
            chase_position_toward_player(Vec3::ZERO, Vec3::new(0.0, 0.0, 4.0), 2.0, 1.0, 1.5),
            Vec3::new(0.0, 0.0, 2.0)
        );

        assert_eq!(
            chase_position_toward_player(Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0), 2.0, 1.0, 1.5),
            Vec3::new(0.0, 0.0, 0.5)
        );
    }
}
