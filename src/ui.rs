use bevy::prelude::*;

use crate::interaction::{FocusedInteraction, InteractionSet};

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_playable_ui).add_systems(
            Update,
            update_interaction_prompt.after(InteractionSet::FocusUpdate),
        );
    }
}

#[derive(Component)]
struct InteractionPromptText;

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
