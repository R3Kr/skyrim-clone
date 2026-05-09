use bevy::prelude::*;

use crate::player::Player;

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FocusedInteraction>()
            .configure_sets(Update, InteractionSet::FocusUpdate)
            .add_systems(
                Update,
                update_focused_interaction.in_set(InteractionSet::FocusUpdate),
            );
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteractionSet {
    FocusUpdate,
}

#[derive(Component, Debug, Clone)]
pub struct Focusable {
    pub prompt: String,
    pub max_distance: f32,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct FocusedInteraction {
    pub target: Option<FocusedTarget>,
}

impl FocusedInteraction {
    pub fn prompt(&self) -> Option<&str> {
        self.target.as_ref().map(|target| target.prompt.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FocusedTarget {
    pub entity: Entity,
    pub prompt: String,
    pub distance: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct FocusCandidate {
    pub entity: Entity,
    pub position: Vec3,
    pub max_distance: f32,
}

impl FocusCandidate {
    pub fn new(entity: Entity, position: Vec3, max_distance: f32) -> Self {
        Self {
            entity,
            position,
            max_distance,
        }
    }
}

pub fn select_focused_target(
    origin: Vec3,
    forward: Dir3,
    candidates: impl Iterator<Item = FocusCandidate>,
    min_alignment: f32,
) -> Option<FocusCandidate> {
    candidates
        .filter_map(|candidate| {
            let to_target = candidate.position - origin;
            let distance = to_target.length();
            if distance > candidate.max_distance || distance <= f32::EPSILON {
                return None;
            }

            let alignment = forward.dot(to_target / distance);
            (alignment >= min_alignment).then_some((candidate, distance))
        })
        .min_by(|(_, left_distance), (_, right_distance)| left_distance.total_cmp(right_distance))
        .map(|(candidate, _)| candidate)
}

fn update_focused_interaction(
    players: Query<&GlobalTransform, With<Player>>,
    focusables: Query<(Entity, &GlobalTransform, &Focusable)>,
    mut focused: ResMut<FocusedInteraction>,
) {
    let Ok(player_transform) = players.single() else {
        focused.target = None;
        return;
    };

    let origin = player_transform.translation();
    let forward = player_transform.forward();
    let selected = select_focused_target(
        origin,
        forward,
        focusables.iter().map(|(entity, transform, focusable)| {
            FocusCandidate::new(entity, transform.translation(), focusable.max_distance)
        }),
        0.965,
    );

    focused.target = selected.and_then(|candidate| {
        let (_, _, focusable) = focusables.get(candidate.entity).ok()?;
        Some(FocusedTarget {
            entity: candidate.entity,
            prompt: focusable.prompt.clone(),
            distance: origin.distance(candidate.position),
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_interaction_selects_nearest_target_in_range_and_view() {
        let far_entity = Entity::from_raw_u32(1).unwrap();
        let near_entity = Entity::from_raw_u32(2).unwrap();
        let targets = vec![
            FocusCandidate::new(far_entity, Vec3::new(0.0, 1.5, -3.0), 4.0),
            FocusCandidate::new(near_entity, Vec3::new(0.0, 1.5, -2.0), 4.0),
        ];

        let selected = select_focused_target(
            Vec3::new(0.0, 1.5, 0.0),
            Dir3::NEG_Z,
            targets.iter().copied(),
            0.96,
        );

        assert_eq!(selected.map(|target| target.entity), Some(near_entity));
    }

    #[test]
    fn focused_interaction_ignores_out_of_range_and_off_axis_targets() {
        let targets = vec![
            FocusCandidate::new(
                Entity::from_raw_u32(1).unwrap(),
                Vec3::new(0.0, 1.5, -5.0),
                2.0,
            ),
            FocusCandidate::new(
                Entity::from_raw_u32(2).unwrap(),
                Vec3::new(3.0, 1.5, -1.0),
                4.0,
            ),
        ];

        let selected = select_focused_target(
            Vec3::new(0.0, 1.5, 0.0),
            Dir3::NEG_Z,
            targets.iter().copied(),
            0.96,
        );

        assert!(selected.is_none());
    }
}
