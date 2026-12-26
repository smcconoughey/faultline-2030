//! Queued orders (Shift + right click, the standard RTS waypoint queue).
//!
//! `Command::Queue` wraps an ordinary unit order. Each unit in it gets its
//! own copy of the order, already spread over the group's formation, put
//! behind whatever it is doing now; an idle unit starts on it at once. When
//! a unit's current order ends (it arrives, its target dies, the site is
//! built, the point is taken) the next waypoint starts. Any order given
//! without Shift replaces the whole queue.

use super::*;

/// Waypoints a unit can hold behind its current order.
pub const ORDER_QUEUE: usize = 16;

/// One queued order for one unit: positions are this unit's own formation
/// slot, not the group's centre.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum Waypoint {
    Move {
        x: i32,
        z: i32,
    },
    AttackMove {
        x: i32,
        z: i32,
    },
    /// Aimed formation slot, turning to (fx, fz) on arrival.
    Aim {
        x: i32,
        z: i32,
        fx: i32,
        fz: i32,
        attack: bool,
    },
    Attack {
        target: EntityId,
    },
    Guard {
        x: i32,
        z: i32,
        radius: i32,
    },
    Capture {
        objective: u32,
    },
    Enter {
        target: EntityId,
    },
    Work {
        building: EntityId,
    },
    Haul {
        pile: Option<u32>,
    },
}

impl Waypoint {
    /// The order as a command for unit `id` alone.
    fn command(&self, id: EntityId) -> Command {
        let ids = vec![id];
        match *self {
            Waypoint::Move { x, z } => Command::Move { ids, x, z },
            Waypoint::AttackMove { x, z } => Command::AttackMove { ids, x, z },
            Waypoint::Aim {
                x,
                z,
                fx,
                fz,
                attack,
            } => Command::Aim {
                ids,
                x,
                z,
                fx,
                fz,
                width: 0,
                attack,
            },
            Waypoint::Attack { target } => Command::Attack { ids, target },
            Waypoint::Guard { x, z, radius } => Command::Guard { ids, x, z, radius },
            Waypoint::Capture { objective } => Command::Capture { ids, objective },
            Waypoint::Enter { target } => Command::Enter { ids, target },
            Waypoint::Work { building } => Command::Work {
                builders: ids,
                building,
            },
            Waypoint::Haul { pile } => Command::Haul { ids, pile },
        }
    }

    /// Where the waypoint is on the map (for drawing the queue), if it has
    /// a place: a point, or the entity or objective it is about.
    pub fn at(&self, g: &Game) -> Option<(i32, i32)> {
        match *self {
            Waypoint::Move { x, z }
            | Waypoint::AttackMove { x, z }
            | Waypoint::Aim { x, z, .. }
            | Waypoint::Guard { x, z, .. } => Some((x, z)),
            Waypoint::Attack { target }
            | Waypoint::Enter { target }
            | Waypoint::Work { building: target } => g.entities.get(&target).map(|e| (e.x, e.z)),
            Waypoint::Capture { objective } => {
                g.objectives.get(objective as usize).map(|o| (o.x, o.z))
            }
            Waypoint::Haul { .. } => None,
        }
    }

    /// Attack-move, aimed attack-move or a strike (drawn in orange).
    pub fn hostile(&self) -> bool {
        matches!(
            self,
            Waypoint::AttackMove { .. }
                | Waypoint::Attack { .. }
                | Waypoint::Aim { attack: true, .. }
        )
    }
}

impl Command {
    /// The units a plain (unqueued) order from this command takes over:
    /// their queued waypoints are dropped.
    pub(super) fn replaces_queue_of(&self) -> &[EntityId] {
        match self {
            Command::Move { ids, .. }
            | Command::Attack { ids, .. }
            | Command::AttackMove { ids, .. }
            | Command::Stop { ids }
            | Command::Guard { ids, .. }
            | Command::Capture { ids, .. }
            | Command::Haul { ids, .. }
            | Command::Enter { ids, .. }
            | Command::UnloadAt { ids, .. }
            | Command::Sweep { ids, .. }
            | Command::Convert { ids, .. }
            | Command::Sabotage { ids, .. }
            | Command::Mission { ids, .. }
            | Command::FireAt { ids, .. }
            | Command::Patrol { ids, .. }
            | Command::Aim { ids, .. } => ids,
            Command::Construct { builders, .. } | Command::Work { builders, .. } => builders,
            _ => &[],
        }
    }
}

impl Game {
    /// `Command::Queue`: put `cmd` behind each unit's current order.
    pub(super) fn queue_order(&mut self, owner: usize, cmd: Command) -> Result<(), GameError> {
        let ids: Vec<EntityId> = match &cmd {
            Command::Move { ids, x, z } | Command::AttackMove { ids, x, z } => {
                if !self.in_bounds(*x, *z) {
                    return Err(GameError::InvalidCommand);
                }
                ids.clone()
            }
            Command::Guard { ids, x, z, radius } => {
                if !self.in_bounds(*x, *z) || *radius < 0 || *radius > self.half_extent_milli {
                    return Err(GameError::InvalidCommand);
                }
                ids.clone()
            }
            Command::Aim {
                ids,
                x,
                z,
                fx,
                fz,
                width,
                ..
            } => {
                if !self.in_bounds(*x, *z)
                    || !(-1000..=1000).contains(fx)
                    || !(-1000..=1000).contains(fz)
                    || (*fx == 0 && *fz == 0)
                    || !(0..=120_000).contains(width)
                {
                    return Err(GameError::InvalidCommand);
                }
                ids.clone()
            }
            Command::Attack { ids, target } | Command::Enter { ids, target } => {
                if !self.entities.contains_key(target) {
                    return Err(GameError::EntityNotFound);
                }
                ids.clone()
            }
            Command::Work { builders, building } => {
                if !self.entities.contains_key(building) {
                    return Err(GameError::EntityNotFound);
                }
                builders.clone()
            }
            Command::Capture { ids, objective } => {
                if self.objectives.get(*objective as usize).is_none() {
                    return Err(GameError::InvalidObjective);
                }
                ids.clone()
            }
            Command::Haul { ids, .. } => ids.clone(),
            _ => return Err(GameError::InvalidCommand),
        };
        if ids.is_empty() || ids.len() > MAX_ORDER_IDS {
            return Err(GameError::InvalidCommand);
        }
        for id in &ids {
            match self.entities.get(id) {
                None => return Err(GameError::EntityNotFound),
                Some(e) if e.owner != owner => return Err(GameError::Unauthorized),
                Some(e) if e.kind != EntityKind::Unit => return Err(GameError::InvalidCommand),
                Some(_) => {}
            }
        }
        // Spread point orders over the group's formation, as an unqueued
        // order would.
        let free: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|id| self.entities.get(id).is_some_and(|e| e.inside.is_none()))
            .collect();
        let slots: BTreeMap<EntityId, (i32, i32)> = match &cmd {
            Command::Move { x, z, .. }
            | Command::AttackMove { x, z, .. }
            | Command::Guard { x, z, .. }
                if free.len() > 1 =>
            {
                self.formation(&free, *x, *z)
            }
            Command::Aim {
                x,
                z,
                fx,
                fz,
                width,
                ..
            } => self
                .aim_slots(&free, *x, *z, *fx, *fz, *width)
                .into_iter()
                .collect(),
            _ => BTreeMap::new(),
        };
        for id in ids {
            let slot = |x: i32, z: i32| slots.get(&id).copied().unwrap_or((x, z));
            let wp = match cmd {
                Command::Move { x, z, .. } => {
                    let (x, z) = slot(x, z);
                    Waypoint::Move { x, z }
                }
                Command::AttackMove { x, z, .. } => {
                    let (x, z) = slot(x, z);
                    Waypoint::AttackMove { x, z }
                }
                Command::Guard { x, z, radius, .. } => {
                    let (x, z) = slot(x, z);
                    Waypoint::Guard { x, z, radius }
                }
                Command::Aim {
                    x,
                    z,
                    fx,
                    fz,
                    attack,
                    ..
                } => {
                    let (x, z) = slot(x, z);
                    Waypoint::Aim {
                        x,
                        z,
                        fx,
                        fz,
                        attack,
                    }
                }
                Command::Attack { target, .. } => Waypoint::Attack { target },
                Command::Enter { target, .. } => Waypoint::Enter { target },
                Command::Work { building, .. } => Waypoint::Work { building },
                Command::Capture { objective, .. } => Waypoint::Capture { objective },
                Command::Haul { pile, .. } => Waypoint::Haul { pile },
                _ => unreachable!("checked above"),
            };
            let Some(e) = self.entities.get_mut(&id) else {
                continue;
            };
            if e.tac.orders.len() >= ORDER_QUEUE {
                continue;
            }
            e.tac.orders.push(wp);
        }
        // Idle units start on it now.
        self.advance_orders();
        Ok(())
    }

    /// Units whose order has ended start on their next waypoint. A waypoint
    /// that can no longer be carried out (target gone, ally now, ...) is
    /// skipped.
    pub(super) fn advance_orders(&mut self) {
        let ready: Vec<EntityId> = self
            .entities
            .values()
            .filter(|e| {
                !e.tac.orders.is_empty()
                    && e.inside.is_none()
                    && e.order == Order::Idle
                    && e.resume.is_none()
                    && e.tac.queue.is_empty()
                    && !autoload::busy(e)
                    && !limp::away(e)
            })
            .map(|e| e.id)
            .collect();
        for id in ready {
            loop {
                let Some(e) = self.entities.get_mut(&id) else {
                    break;
                };
                if e.tac.orders.is_empty() {
                    break;
                }
                let owner = e.owner;
                let next = e.tac.orders.remove(0);
                let rest = std::mem::take(&mut e.tac.orders);
                let ok = self.command_inner(owner, next.command(id)).is_ok();
                if let Some(e) = self.entities.get_mut(&id) {
                    e.tac.orders = rest;
                    if ok && e.order != Order::Idle {
                        break;
                    }
                }
            }
        }
    }
}
