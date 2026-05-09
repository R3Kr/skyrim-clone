use bevy::prelude::*;
use serde::Deserialize;

use crate::interaction::{FocusedInteraction, InteractionSet};

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInventory>()
            .init_resource::<LootTransferUi>()
            .add_systems(
                Update,
                activate_focused_loot_container.after(InteractionSet::FocusUpdate),
            );
    }
}

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PlayerInventory {
    pub gold: u32,
    pub stacks: Vec<ItemStack>,
    pub equipped_weapon: EquippedWeapon,
}

impl Default for PlayerInventory {
    fn default() -> Self {
        Self {
            gold: 12,
            stacks: Vec::new(),
            equipped_weapon: EquippedWeapon {
                item_id: "iron_sword".to_string(),
                display_name: "Iron Sword".to_string(),
                damage: 8,
                weight: 9.0,
            },
        }
    }
}

impl PlayerInventory {
    pub fn total_weight(&self) -> f32 {
        self.equipped_weapon.weight
            + self
                .stacks
                .iter()
                .map(|stack| stack.total_weight())
                .sum::<f32>()
    }

    pub fn add_stack(&mut self, stack: ItemStack) {
        if stack.quantity == 0 {
            return;
        }

        if let Some(existing) = self
            .stacks
            .iter_mut()
            .find(|existing| existing.item_id == stack.item_id)
        {
            existing.quantity += stack.quantity;
            return;
        }

        self.stacks.push(stack);
    }
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct LootableContainer {
    pub container_id: String,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct ContainerInventory {
    pub gold: u32,
    pub stacks: Vec<ItemStack>,
    pub opened: bool,
}

impl ContainerInventory {
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.gold == 0 && self.stacks.iter().all(|stack| stack.quantity == 0)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemStack {
    pub item_id: String,
    pub display_name: String,
    pub quantity: u32,
    pub weight_each: f32,
}

impl ItemStack {
    pub fn total_weight(&self) -> f32 {
        self.quantity as f32 * self.weight_each
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EquippedWeapon {
    pub item_id: String,
    pub display_name: String,
    pub damage: u32,
    pub weight: f32,
}

#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct LootTransferUi {
    pub open_container: Option<Entity>,
    pub last_transfer_summary: Option<String>,
}

pub fn transfer_all_from_container(
    player: &mut PlayerInventory,
    container: &mut ContainerInventory,
) -> TransferSummary {
    let transferred_gold = container.gold;
    player.gold += transferred_gold;
    container.gold = 0;

    let mut transferred_stacks = Vec::new();
    for stack in &mut container.stacks {
        if stack.quantity == 0 {
            continue;
        }

        let transferred = stack.clone();
        stack.quantity = 0;
        player.add_stack(transferred.clone());
        transferred_stacks.push(transferred);
    }

    container.opened = true;

    TransferSummary {
        gold: transferred_gold,
        stacks: transferred_stacks,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransferSummary {
    pub gold: u32,
    pub stacks: Vec<ItemStack>,
}

impl TransferSummary {
    pub fn is_empty(&self) -> bool {
        self.gold == 0 && self.stacks.is_empty()
    }

    pub fn display_text(&self) -> String {
        if self.is_empty() {
            return "Container empty".to_string();
        }

        let mut parts = Vec::new();
        if self.gold > 0 {
            parts.push(format!("{} gold", self.gold));
        }
        parts.extend(
            self.stacks
                .iter()
                .map(|stack| format!("{} x{}", stack.display_name, stack.quantity)),
        );

        format!("Looted {}", parts.join(", "))
    }
}

fn activate_focused_loot_container(
    keyboard: Res<ButtonInput<KeyCode>>,
    focused: Res<FocusedInteraction>,
    mut containers: Query<&mut ContainerInventory, With<LootableContainer>>,
    mut player_inventory: ResMut<PlayerInventory>,
    mut loot_ui: ResMut<LootTransferUi>,
) {
    if !keyboard.just_pressed(KeyCode::KeyE) {
        return;
    };
    let Some(target) = &focused.target else {
        return;
    };
    let Ok(mut container) = containers.get_mut(target.entity) else {
        return;
    };

    let summary = transfer_all_from_container(&mut player_inventory, &mut container);
    loot_ui.open_container = Some(target.entity);
    loot_ui.last_transfer_summary = Some(summary.display_text());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item_stack(id: &str, name: &str, quantity: u32, weight_each: f32) -> ItemStack {
        ItemStack {
            item_id: id.to_string(),
            display_name: name.to_string(),
            quantity,
            weight_each,
        }
    }

    #[test]
    fn player_inventory_starts_with_gold_and_equipped_weapon() {
        let inventory = PlayerInventory::default();

        assert_eq!(inventory.gold, 12);
        assert_eq!(inventory.equipped_weapon.display_name, "Iron Sword");
        assert_eq!(inventory.equipped_weapon.damage, 8);
        assert_eq!(inventory.total_weight(), 9.0);
    }

    #[test]
    fn transfer_preserves_stack_quantity_gold_and_weight() {
        let mut player = PlayerInventory::default();
        let mut container = ContainerInventory {
            gold: 18,
            stacks: vec![
                item_stack("barrow_key", "Barrow Key", 1, 0.1),
                item_stack("health_potion", "Health Potion", 2, 0.5),
            ],
            opened: false,
        };

        let summary = transfer_all_from_container(&mut player, &mut container);

        assert_eq!(summary.gold, 18);
        assert_eq!(player.gold, 30);
        assert_eq!(player.stacks.len(), 2);
        assert_eq!(player.stacks[0].quantity, 1);
        assert_eq!(player.stacks[1].quantity, 2);
        assert!((player.total_weight() - 10.1).abs() < 0.001);
        assert!(container.is_empty());
        assert!(container.opened);
    }

    #[test]
    fn transfer_merges_matching_item_stacks() {
        let mut player = PlayerInventory {
            stacks: vec![item_stack("health_potion", "Health Potion", 1, 0.5)],
            ..default()
        };
        let mut container = ContainerInventory {
            gold: 0,
            stacks: vec![item_stack("health_potion", "Health Potion", 3, 0.5)],
            opened: false,
        };

        transfer_all_from_container(&mut player, &mut container);

        assert_eq!(player.stacks.len(), 1);
        assert_eq!(player.stacks[0].quantity, 4);
    }

    #[test]
    fn transfer_summary_reports_empty_container() {
        let summary = TransferSummary {
            gold: 0,
            stacks: Vec::new(),
        };

        assert_eq!(summary.display_text(), "Container empty");
    }
}
