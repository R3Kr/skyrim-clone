use avian3d::prelude::PhysicsPlugins;
use bevy::prelude::*;

use crate::{
    audio::GameAudioPlugin, combat::CombatPlugin, dev::DevPlugin, interaction::InteractionPlugin,
    inventory::InventoryPlugin, npc::NpcPlugin, player::PlayerPlugin, quest::QuestPlugin,
    ui::GameUiPlugin, world::WorldPlugin,
};

pub struct SkyrimClonePlugin;

impl Plugin for SkyrimClonePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Skyrim Clone".to_string(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(PhysicsPlugins::default())
        .add_plugins((
            WorldPlugin,
            PlayerPlugin,
            InteractionPlugin,
            InventoryPlugin,
            CombatPlugin,
            NpcPlugin,
            QuestPlugin,
            GameUiPlugin,
            GameAudioPlugin,
            DevPlugin,
        ));
    }
}
