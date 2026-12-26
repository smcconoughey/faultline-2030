//! Rahl's houses full of drones, Kahn's bombs, Mirza's car thieves and Kang's
//! tunnels.

use super::*;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {}

impl Game {
    pub(super) fn edges_irregular(&mut self) {}

    pub(super) fn blow_up(&mut self, _owner: usize, _ids: &[EntityId]) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn bomb_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }

    pub(super) fn dig_out(&mut self, _owner: usize, _ids: &[EntityId]) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn dig_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }
}
