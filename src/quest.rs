use bevy::prelude::*;

use crate::{
    combat::Defeated,
    inventory::PlayerInventory,
    npc::HostileNpc,
    world::{ActiveCellId, EXTERIOR_CELL_ID, INTERIOR_CELL_ID},
};

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LinearQuestState>()
            .configure_sets(Update, QuestSet::Progress)
            .add_systems(
                Update,
                (
                    advance_quest_from_active_cell,
                    advance_quest_from_defeated_hostile_npc,
                    advance_quest_from_required_item,
                )
                    .chain()
                    .in_set(QuestSet::Progress),
            );
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestSet {
    Progress,
}

pub const REQUIRED_HOSTILE_NPC_ID: &str = "pinewatch_burrow_bandit";
pub const REQUIRED_ITEM_ID: &str = "barrow_key";

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearQuestState {
    pub stage: QuestStage,
}

impl Default for LinearQuestState {
    fn default() -> Self {
        Self {
            stage: QuestStage::EnterInterior,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestStage {
    EnterInterior,
    DefeatHostileNpc,
    RecoverRequiredItem,
    ReturnToExterior,
    Completed,
}

impl QuestStage {
    pub fn active_objective(self) -> Option<&'static str> {
        match self {
            Self::EnterInterior => Some("Enter Pinewatch Burrow"),
            Self::DefeatHostileNpc => Some("Defeat the Burrow Bandit"),
            Self::RecoverRequiredItem => Some("Recover the Barrow Key"),
            Self::ReturnToExterior => Some("Return to Pinewatch Exterior"),
            Self::Completed => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestEvent<'a> {
    EnteredCell(&'a str),
    DefeatedHostileNpc(&'a str),
    LootedItem(&'a str),
}

pub fn advance_quest_stage(current: QuestStage, event: QuestEvent<'_>) -> QuestStage {
    match (current, event) {
        (QuestStage::EnterInterior, QuestEvent::EnteredCell(INTERIOR_CELL_ID)) => {
            QuestStage::DefeatHostileNpc
        }
        (QuestStage::DefeatHostileNpc, QuestEvent::DefeatedHostileNpc(REQUIRED_HOSTILE_NPC_ID)) => {
            QuestStage::RecoverRequiredItem
        }
        (QuestStage::RecoverRequiredItem, QuestEvent::LootedItem(REQUIRED_ITEM_ID)) => {
            QuestStage::ReturnToExterior
        }
        (QuestStage::ReturnToExterior, QuestEvent::EnteredCell(EXTERIOR_CELL_ID)) => {
            QuestStage::Completed
        }
        _ => current,
    }
}

fn advance_quest_from_active_cell(
    active_cell: Res<ActiveCellId>,
    mut quest: ResMut<LinearQuestState>,
) {
    quest.stage = advance_quest_stage(quest.stage, QuestEvent::EnteredCell(&active_cell.0));
}

fn advance_quest_from_defeated_hostile_npc(
    defeated_npcs: Query<&HostileNpc, With<Defeated>>,
    mut quest: ResMut<LinearQuestState>,
) {
    for npc in &defeated_npcs {
        quest.stage = advance_quest_stage(quest.stage, QuestEvent::DefeatedHostileNpc(&npc.npc_id));
    }
}

fn advance_quest_from_required_item(
    inventory: Res<PlayerInventory>,
    mut quest: ResMut<LinearQuestState>,
) {
    if inventory
        .stacks
        .iter()
        .any(|stack| stack.item_id == REQUIRED_ITEM_ID && stack.quantity > 0)
    {
        quest.stage = advance_quest_stage(quest.stage, QuestEvent::LootedItem(REQUIRED_ITEM_ID));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_quest_exposes_one_active_objective_for_each_incomplete_stage() {
        assert_eq!(
            QuestStage::EnterInterior.active_objective(),
            Some("Enter Pinewatch Burrow")
        );
        assert_eq!(
            QuestStage::DefeatHostileNpc.active_objective(),
            Some("Defeat the Burrow Bandit")
        );
        assert_eq!(
            QuestStage::RecoverRequiredItem.active_objective(),
            Some("Recover the Barrow Key")
        );
        assert_eq!(
            QuestStage::ReturnToExterior.active_objective(),
            Some("Return to Pinewatch Exterior")
        );
        assert_eq!(QuestStage::Completed.active_objective(), None);
    }

    #[test]
    fn linear_quest_advances_through_slice_completion_path_events() {
        let stage = advance_quest_stage(
            QuestStage::EnterInterior,
            QuestEvent::EnteredCell(INTERIOR_CELL_ID),
        );
        assert_eq!(stage, QuestStage::DefeatHostileNpc);

        let stage = advance_quest_stage(
            stage,
            QuestEvent::DefeatedHostileNpc(REQUIRED_HOSTILE_NPC_ID),
        );
        assert_eq!(stage, QuestStage::RecoverRequiredItem);

        let stage = advance_quest_stage(stage, QuestEvent::LootedItem(REQUIRED_ITEM_ID));
        assert_eq!(stage, QuestStage::ReturnToExterior);

        let stage = advance_quest_stage(stage, QuestEvent::EnteredCell(EXTERIOR_CELL_ID));
        assert_eq!(stage, QuestStage::Completed);
    }

    #[test]
    fn linear_quest_ignores_out_of_order_events() {
        assert_eq!(
            advance_quest_stage(
                QuestStage::EnterInterior,
                QuestEvent::DefeatedHostileNpc(REQUIRED_HOSTILE_NPC_ID)
            ),
            QuestStage::EnterInterior
        );
        assert_eq!(
            advance_quest_stage(
                QuestStage::DefeatHostileNpc,
                QuestEvent::LootedItem(REQUIRED_ITEM_ID)
            ),
            QuestStage::DefeatHostileNpc
        );
        assert_eq!(
            advance_quest_stage(
                QuestStage::RecoverRequiredItem,
                QuestEvent::EnteredCell(EXTERIOR_CELL_ID)
            ),
            QuestStage::RecoverRequiredItem
        );
    }

    #[test]
    fn linear_quest_ignores_unrelated_cells_npcs_and_items() {
        assert_eq!(
            advance_quest_stage(
                QuestStage::EnterInterior,
                QuestEvent::EnteredCell("other_cell")
            ),
            QuestStage::EnterInterior
        );
        assert_eq!(
            advance_quest_stage(
                QuestStage::DefeatHostileNpc,
                QuestEvent::DefeatedHostileNpc("other_npc")
            ),
            QuestStage::DefeatHostileNpc
        );
        assert_eq!(
            advance_quest_stage(
                QuestStage::RecoverRequiredItem,
                QuestEvent::LootedItem("other_item")
            ),
            QuestStage::RecoverRequiredItem
        );
    }
}
