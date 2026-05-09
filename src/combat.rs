use bevy::prelude::*;

use crate::{
    interaction::Focusable,
    inventory::{ContainerInventory, LootableContainer, PlayerInventory},
    npc::{HostileBehavior, HostileBehaviorState, HostileNpc, HostileNpcAttackTimer},
    player::Player,
};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerCombatState>()
            .init_resource::<MeleeCombatRules>()
            .add_systems(
                Update,
                (
                    update_player_blocking,
                    player_attack_hostile_npc,
                    hostile_npc_attack_player,
                    expose_defeated_hostile_npc_loot,
                ),
            );
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

impl Health {
    pub fn new(max: u32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Defeated;

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PlayerCombatState {
    pub health: u32,
    pub max_health: u32,
    pub stamina: u32,
    pub max_stamina: u32,
    pub blocking: bool,
    pub last_feedback: Option<String>,
}

impl Default for PlayerCombatState {
    fn default() -> Self {
        Self {
            health: 100,
            max_health: 100,
            stamina: 100,
            max_stamina: 100,
            blocking: false,
            last_feedback: None,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct MeleeCombatRules {
    pub player_reach: f32,
    pub player_attack_stamina_cost: u32,
    pub block_stamina_cost: u32,
    pub blocked_damage_multiplier: f32,
}

impl Default for MeleeCombatRules {
    fn default() -> Self {
        Self {
            player_reach: 2.2,
            player_attack_stamina_cost: 18,
            block_stamina_cost: 12,
            blocked_damage_multiplier: 0.25,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackOutcome {
    pub damage_dealt: u32,
    pub target_health: u32,
    pub defeated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockResolution {
    pub health_damage: u32,
    pub stamina_after: u32,
    pub blocked: bool,
}

pub fn resolve_player_attack(
    distance: f32,
    reach: f32,
    damage: u32,
    target_health: u32,
) -> Option<AttackOutcome> {
    if distance > reach || target_health == 0 {
        return None;
    }

    let next_health = target_health.saturating_sub(damage);
    Some(AttackOutcome {
        damage_dealt: target_health - next_health,
        target_health: next_health,
        defeated: next_health == 0,
    })
}

pub fn spend_stamina(current: u32, cost: u32) -> Option<u32> {
    current.checked_sub(cost)
}

pub fn resolve_blocked_damage(
    incoming_damage: u32,
    blocking: bool,
    stamina: u32,
    stamina_cost: u32,
    blocked_damage_multiplier: f32,
) -> BlockResolution {
    if !blocking || stamina < stamina_cost {
        return BlockResolution {
            health_damage: incoming_damage,
            stamina_after: stamina,
            blocked: false,
        };
    }

    BlockResolution {
        health_damage: ((incoming_damage as f32) * blocked_damage_multiplier).ceil() as u32,
        stamina_after: stamina - stamina_cost,
        blocked: true,
    }
}

fn update_player_blocking(
    mouse: Res<ButtonInput<MouseButton>>,
    mut player_combat: ResMut<PlayerCombatState>,
) {
    player_combat.blocking = mouse.pressed(MouseButton::Right) && player_combat.stamina > 0;
}

fn player_attack_hostile_npc(
    mouse: Res<ButtonInput<MouseButton>>,
    rules: Res<MeleeCombatRules>,
    inventory: Res<PlayerInventory>,
    mut player_combat: ResMut<PlayerCombatState>,
    player: Query<&GlobalTransform, With<Player>>,
    mut npcs: Query<(Entity, &GlobalTransform, &mut Health, &HostileNpc), Without<Defeated>>,
    mut commands: Commands,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let Some(stamina_after) =
        spend_stamina(player_combat.stamina, rules.player_attack_stamina_cost)
    else {
        player_combat.last_feedback = Some("Too exhausted to attack".to_string());
        return;
    };
    player_combat.stamina = stamina_after;

    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation();

    let Some((distance, (entity, _, mut health, npc))) = npcs
        .iter_mut()
        .map(|target| {
            let distance = player_position.distance(target.1.translation());
            (distance, target)
        })
        .filter(|(distance, _)| *distance <= rules.player_reach)
        .min_by(|(left, _), (right, _)| left.total_cmp(right))
    else {
        player_combat.last_feedback = Some("Attack missed".to_string());
        return;
    };

    let Some(outcome) = resolve_player_attack(
        distance,
        rules.player_reach,
        inventory.equipped_weapon.damage,
        health.current,
    ) else {
        return;
    };

    health.current = outcome.target_health;
    if outcome.defeated {
        commands.entity(entity).insert(Defeated);
        player_combat.last_feedback = Some(format!("Defeated {}", npc.display_name));
    } else {
        player_combat.last_feedback = Some(format!(
            "Hit {} for {}",
            npc.display_name, outcome.damage_dealt
        ));
    }
}

fn hostile_npc_attack_player(
    time: Res<Time>,
    rules: Res<MeleeCombatRules>,
    mut player_combat: ResMut<PlayerCombatState>,
    player: Query<&GlobalTransform, With<Player>>,
    mut npcs: Query<
        (
            &GlobalTransform,
            &HostileNpc,
            &HostileBehavior,
            &mut HostileNpcAttackTimer,
        ),
        Without<Defeated>,
    >,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation();

    for (npc_transform, npc, behavior, mut attack_timer) in &mut npcs {
        if behavior.state != HostileBehaviorState::Attacking {
            continue;
        }

        attack_timer.0.tick(time.delta());
        if !attack_timer.0.just_finished()
            || player_position.distance(npc_transform.translation()) > npc.attack_range
        {
            continue;
        }

        let resolution = resolve_blocked_damage(
            npc.attack_damage,
            player_combat.blocking,
            player_combat.stamina,
            rules.block_stamina_cost,
            rules.blocked_damage_multiplier,
        );
        player_combat.stamina = resolution.stamina_after;
        player_combat.health = player_combat
            .health
            .saturating_sub(resolution.health_damage);
        player_combat.last_feedback = if resolution.blocked {
            Some(format!("Blocked {}'s attack", npc.display_name))
        } else {
            Some(format!("{} hit you", npc.display_name))
        };
    }
}

fn expose_defeated_hostile_npc_loot(
    defeated_npcs: Query<(Entity, &HostileNpc), (With<Defeated>, Without<LootableContainer>)>,
    mut commands: Commands,
) {
    for (entity, npc) in &defeated_npcs {
        commands.entity(entity).insert((
            LootableContainer {
                container_id: format!("{}_remains", npc.npc_id),
            },
            ContainerInventory {
                gold: npc.loot_gold,
                stacks: npc.loot_stacks.clone(),
                opened: false,
            },
            Focusable {
                prompt: npc.loot_prompt.clone(),
                max_distance: 3.0,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_attack_only_hits_within_short_reach() {
        assert_eq!(resolve_player_attack(2.3, 2.2, 8, 24), None);

        assert_eq!(
            resolve_player_attack(2.2, 2.2, 8, 24),
            Some(AttackOutcome {
                damage_dealt: 8,
                target_health: 16,
                defeated: false,
            })
        );
    }

    #[test]
    fn player_attack_defeats_hostile_npc_at_zero_health() {
        assert_eq!(
            resolve_player_attack(1.4, 2.2, 8, 6),
            Some(AttackOutcome {
                damage_dealt: 6,
                target_health: 0,
                defeated: true,
            })
        );
    }

    #[test]
    fn stamina_costs_gate_player_attacks() {
        assert_eq!(spend_stamina(18, 18), Some(0));
        assert_eq!(spend_stamina(17, 18), None);
    }

    #[test]
    fn blocking_reduces_damage_and_spends_stamina() {
        assert_eq!(
            resolve_blocked_damage(12, true, 20, 12, 0.25),
            BlockResolution {
                health_damage: 3,
                stamina_after: 8,
                blocked: true,
            }
        );
    }

    #[test]
    fn blocking_without_stamina_takes_full_damage() {
        assert_eq!(
            resolve_blocked_damage(12, true, 8, 12, 0.25),
            BlockResolution {
                health_damage: 12,
                stamina_after: 8,
                blocked: false,
            }
        );
    }
}
