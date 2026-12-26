//! Hale's Eyes On: soldiers nobody has noticed point a laser at something, and
//! a missile comes for it.

use super::*;

impl Game {
    pub(super) fn edges_eyes(&mut self) {}

    pub(super) fn eyes_on(&mut self, _owner: usize, _ids: &[EntityId], _target: Option<EntityId>) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn eyes_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }
}
