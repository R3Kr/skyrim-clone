use bevy::prelude::*;

use crate::{
    combat::PlayerCombatState,
    interaction::{FocusedInteraction, InteractionSet},
    inventory::{LootTransferUi, PlayerInventory},
    quest::{LinearQuestState, QuestSet},
};

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_playable_ui).add_systems(
            Update,
            (
                update_interaction_prompt.after(InteractionSet::FocusUpdate),
                update_inventory_panel.after(QuestSet::Progress),
                update_loot_transfer_panel,
            ),
        );
    }
}

#[derive(Component)]
struct InteractionPromptText;

#[derive(Component)]
struct InventoryPanelText;

#[derive(Component)]
struct LootTransferText;

fn spawn_playable_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("+"),
        TextFont {
            font_size: 28.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            ..default()
        },
    ));

    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 22.0,
            ..default()
        },
        TextColor(Color::srgb(0.94, 0.9, 0.78)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(92.0),
            ..default()
        },
        InteractionPromptText,
    ));

    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.93, 0.86)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(18.0),
            bottom: Val::Px(18.0),
            ..default()
        },
        InventoryPanelText,
    ));

    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.83, 0.56)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(56.0),
            ..default()
        },
        LootTransferText,
    ));
}

fn update_interaction_prompt(
    focused: Res<FocusedInteraction>,
    mut prompts: Query<&mut Text, With<InteractionPromptText>>,
) {
    let Ok(mut prompt_text) = prompts.single_mut() else {
        return;
    };

    let next = focused
        .prompt()
        .map(|prompt| format!("E - {prompt}"))
        .unwrap_or_default();
    **prompt_text = next;
}

fn update_inventory_panel(
    inventory: Res<PlayerInventory>,
    combat: Res<PlayerCombatState>,
    quest: Res<LinearQuestState>,
    mut panels: Query<&mut Text, With<InventoryPanelText>>,
) {
    let Ok(mut panel_text) = panels.single_mut() else {
        return;
    };

    let carried_items = if inventory.stacks.is_empty() {
        "no loose items".to_string()
    } else {
        inventory
            .stacks
            .iter()
            .map(|stack| format!("{} x{}", stack.display_name, stack.quantity))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let active_objective = quest.stage.active_objective().unwrap_or("Quest Complete");

    **panel_text = format!(
        "Objective: {}\nHealth {}/{}  Stamina {}/{}{}\nGold {}  Weight {:.1}\nWeapon: {}  Damage {}\nItems: {}",
        active_objective,
        combat.health,
        combat.max_health,
        combat.stamina,
        combat.max_stamina,
        if combat.blocking { "  Blocking" } else { "" },
        inventory.gold,
        inventory.total_weight(),
        inventory.equipped_weapon.display_name,
        inventory.equipped_weapon.damage,
        carried_items,
    );
}

fn update_loot_transfer_panel(
    loot_ui: Res<LootTransferUi>,
    combat: Res<PlayerCombatState>,
    mut panels: Query<&mut Text, With<LootTransferText>>,
) {
    let Ok(mut panel_text) = panels.single_mut() else {
        return;
    };

    **panel_text = [
        combat.last_feedback.clone(),
        loot_ui.last_transfer_summary.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n");
}
