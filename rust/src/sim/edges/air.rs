//! Voss's Tanker, Chen's Wing Swarm, Sandhu's Cab Rank and Bekov, whose
//! whole army jumps.

use super::*;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {}

impl Game {
    pub(super) fn edges_air(&mut self) {}

    pub(super) fn cab_rank(&mut self, _owner: usize, _ids: &[EntityId], _on: bool) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn cab_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }
}
