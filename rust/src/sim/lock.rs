//! Units locked where they stand (`Command::Lock`): they shoot at what comes
//! into range and never leave the spot by themselves. An order given to them
//! directly still counts; they hold wherever it leaves them. The client keeps
//! them out of everything that selects many units at once.

use super::*;

/// On its spot and staying there.
pub(super) fn fixed(e: &Entity) -> bool {
    e.tac.lock && e.order == Order::Idle
}

/// Support units and jets go on with what they do; locking them only keeps
/// them out of the way.
fn works(e: &Entity) -> bool {
    aircraft::is_fixed_wing(e) || abilities::unit_def(e).is_some_and(|d| d["role"].as_str().is_some_and(|r| !r.is_empty()) || json_truthy(&d["auton"]))
}

impl Game {
    pub(super) fn order_lock(&mut self, owner: usize, ids: &[EntityId], on: bool) -> Result<(), GameError> {
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        for id in ids {
            let e = self.entities.get(id).ok_or(GameError::EntityNotFound)?;
            if e.owner != owner {
                return Err(GameError::Unauthorized);
            }
            if e.kind != EntityKind::Unit || e.tac.raid {
                return Err(GameError::InvalidCommand);
            }
        }
        if on {
            for id in ids {
                self.let_go(*id);
            }
            let busy = |e: &Entity| e.inside.is_none() && !works(e) && (e.order != Order::Idle || e.resume.is_some() || !e.tac.queue.is_empty());
            let ids: Vec<EntityId> = ids.iter().copied().filter(|id| busy(&self.entities[id])).collect();
            if !ids.is_empty() {
                self.take_order(owner, Command::Stop { ids })?;
            }
        }
        for id in ids {
            let e = self.entities.get_mut(id).expect("checked");
            e.tac.lock = on;
            if on {
                e.tac.patrol = 0;
                e.tac.limp = None;
            }
        }
        Ok(())
    }
}
