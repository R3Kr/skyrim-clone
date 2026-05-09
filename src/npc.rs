use bevy::prelude::*;

use crate::inventory::ItemStack;

pub struct NpcPlugin;

impl Plugin for NpcPlugin {
    fn build(&self, _app: &mut App) {}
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
