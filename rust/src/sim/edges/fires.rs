//! Lin's Time on Target, Volkova's Scorched Earth, Ri's guns in the mountain
//! and Han's Shell Game.

use super::*;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {}

impl Game {
    pub(super) fn edges_fires(&mut self) {}

    pub(super) fn burrow(&mut self, _owner: usize, _ids: &[EntityId], _on: bool) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn dugin_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }
}
