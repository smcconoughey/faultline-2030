//! The second resource of a map: star metal in Starfall Basin, chips on Iron
//! Circuit. Everybody whose side holds a source gets the same from it, and
//! machines and upgrades found nowhere else cost it on top of the money.
//!
//! Soldiers capture a chip plant like any other site. Star metal lies where
//! the meteorites came down, no two sides the same way from it: a dozer sets
//! up a mine on the plot beside a crater, and whoever wants it from him has to
//! knock it down and build his own.

use super::*;
use serde_json::Value;

/// What a plain source brings each player of its side a minute (a great one
/// twice that), and the most anybody can keep.
pub const RATE: i32 = 10;
pub const STORE: i32 = 80;
/// What one of it sells for. All a source digs up in a minute is worth less
/// than half of what a derrick pays.
pub const PRICE: i32 = 30;

/// The building for a plot.
pub const MINE: &str = "mine";
/// Armed enemies this near to a plot stop the work on it, milli-units.
const FOUGHT_OVER: i64 = 18_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Metal,
    Chips,
}

impl Material {
    pub fn key(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Chips => "chips",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Metal => "Star metal",
            Self::Chips => "Chips",
        }
    }
    /// Inside a sentence.
    pub fn word(self) -> &'static str {
        match self {
            Self::Metal => "star metal",
            Self::Chips => "chips",
        }
    }
}

impl ObjectiveKind {
    /// Whether soldiers take it by raising their flag.
    pub fn flagged(self) -> bool {
        self != Self::Mine
    }
    pub fn material(self) -> Option<Material> {
        match self {
            Self::Mine => Some(Material::Metal),
            Self::Fab => Some(Material::Chips),
            _ => None,
        }
    }
}

impl Objective {
    /// What it brings each player of its holder's side a minute.
    pub fn yields(&self) -> i32 {
        if self.kind.material().is_some() { RATE * self.rich.max(1) } else { 0 }
    }
    /// Worth twice the others.
    pub fn great(&self) -> bool {
        self.rich > 1
    }
}

/// How much of the map's material `def` costs.
pub fn ore(def: &Value) -> i32 {
    def["ore"].as_i64().unwrap_or(0) as i32
}

impl Game {
    /// What this map has besides money.
    pub fn material(&self) -> Option<Material> {
        self.objectives.iter().find_map(|o| o.kind.material())
    }

    /// Whether `def` can be had on this map at all.
    pub(crate) fn found_here(&self, def: &Value) -> bool {
        def["mat"].as_str().is_none_or(|m| self.material().is_some_and(|k| k.key() == m))
    }

    fn held_sources(&self, owner: usize) -> impl Iterator<Item = &Objective> {
        let team = self.players[owner].team;
        self.objectives.iter().filter(move |o| o.kind.material().is_some() && o.owner.is_some_and(|p| self.players[p].team == team))
    }

    /// Sources `owner`'s side holds, and what they bring him a minute.
    pub fn sources(&self, owner: usize) -> i32 {
        self.held_sources(owner).count() as i32
    }
    pub fn material_income(&self, owner: usize) -> i32 {
        self.held_sources(owner).map(Objective::yields).sum()
    }

    /// The crash site whose plot is at (x, z).
    pub fn plot_at(&self, x: i32, z: i32) -> Option<&Objective> {
        self.objectives.iter().find(|o| o.kind == ObjectiveKind::Mine && distance_sq(o.x, o.z, x, z) < 7_000i64.pow(2))
    }

    /// No mine on it, nor one being built.
    pub fn plot_free(&self, o: &Objective) -> bool {
        o.kind == ObjectiveKind::Mine && o.gun.is_none_or(|id| !self.entities.contains_key(&id))
    }

    /// Enemies with guns stand on it, as far as `team` can see.
    pub fn plot_fought_over(&self, team: u8, o: &Objective) -> bool {
        self.entities.values().any(|e| {
            e.kind == EntityKind::Unit && e.spec.damage > 0 && e.hp > 0 && e.inside.is_none() && !airborne(e) && self.players[e.owner].team != team && !civ::is_civ(e) && distance_sq(e.x, e.z, o.x, o.z) < FOUGHT_OVER.pow(2) && self.sees(team, e)
        })
    }

    /// Whether `e` can take site `objective`: soldiers raise a flag, a dozer
    /// sets up a mine.
    pub(super) fn can_take(&self, e: &Entity, objective: u32) -> bool {
        if self.objectives.get(objective as usize).is_some_and(|o| o.kind == ObjectiveKind::Mine) {
            return clearing::is_builder(e);
        }
        e.spec.class == UnitClass::Infantry && e.tac.covert.agent.is_none()
    }

    /// Whether `owner` may send a dozer to plot `o` now.
    pub(super) fn may_mine(&self, owner: usize, o: &Objective) -> Result<(), GameError> {
        let def = crate::data::GameCatalog::embedded().building(MINE).ok_or(GameError::InvalidBuilding)?;
        if !self.plot_free(o) {
            // Helping to finish one's own is fine.
            let own = o.gun.and_then(|id| self.entities.get(&id)).is_some_and(|b| b.owner == owner && b.construction.is_some());
            return if own { Ok(()) } else { Err(GameError::InvalidCommand) };
        }
        if self.players[owner].credits < self.cost_for(owner, def) {
            return Err(GameError::InsufficientCredits);
        }
        Ok(())
    }

    /// An order to build a mine: the nearest of `builders` goes there. The plot
    /// belongs to whoever gets there first, so nothing stands and nothing is
    /// paid until he does.
    pub(super) fn send_to_plot(&mut self, owner: usize, builders: &[EntityId], x: i32, z: i32, behind: bool) -> Result<(), GameError> {
        let o = self.plot_at(x, z).ok_or(GameError::InvalidCommand)?;
        self.may_mine(owner, o)?;
        let (objective, at) = (o.id, (o.x, o.z));
        let busy = |e: &Entity| behind && e.order != Order::Idle;
        let id = builders
            .iter()
            .filter_map(|id| self.entities.get(id))
            .filter(|e| e.owner == owner && clearing::is_builder(e))
            .min_by_key(|e| (busy(e), distance_sq(e.x, e.z, at.0, at.1), e.id))
            .map(|e| (e.id, busy(e)));
        let Some((id, busy)) = id else { return Err(GameError::InvalidCommand) };
        let go = Command::Capture { ids: vec![id], objective };
        if busy { self.queue_order(owner, go) } else { self.command_inner(owner, go) }
    }

    /// A dozer has reached a free plot. It waits while enemies are about or the
    /// money is short.
    pub(super) fn break_ground(&mut self, dozer: EntityId, objective: u32) {
        let Some(owner) = self.entities.get(&dozer).map(|e| e.owner) else { return };
        let Some(o) = self.objectives.get(objective as usize) else { return };
        let (x, z) = (o.x, o.z);
        if !self.plot_free(o) || self.plot_fought_over(self.players[owner].team, o) {
            return;
        }
        match self.construct_here(owner, &[dozer], MINE, x, z, 0) {
            Ok(()) | Err(GameError::InsufficientCredits) => {}
            Err(_) => {
                if let Some(e) = self.entities.get_mut(&dozer) {
                    e.order = Order::Idle;
                }
            }
        }
    }

    /// Work on a mine stands still while enemies are at it.
    pub(super) fn held_up(&self, building: EntityId) -> bool {
        let Some(b) = self.entities.get(&building).filter(|b| b.construction.is_some() && b.catalog_id.as_deref() == Some(MINE)) else { return false };
        self.plot_at(b.x, b.z).is_some_and(|o| self.plot_fought_over(self.players[b.owner].team, o))
    }

    /// A plot belongs to whoever has a finished mine on it.
    pub(super) fn mine_holder(&mut self, i: usize) {
        let Some(id) = self.objectives[i].gun else { return };
        let now = self.entities.get(&id).filter(|b| b.hp > 0).map(|b| (b.owner, b.construction.is_none()));
        let o = &mut self.objectives[i];
        match now {
            None => {
                o.gun = None;
                o.change_hands(None);
            }
            Some((p, true)) if o.owner != Some(p) => {
                // Putting it up again brings no new experience.
                let new = o.capture_by.replace(p) != Some(p);
                let id = o.id;
                o.change_hands(Some(p));
                self.players[p].xp += if new { 300_000 } else { 0 };
                self.events.push(GameEvent::ObjectiveCaptured { id, owner: p });
            }
            Some(_) => {}
        }
    }

    /// Once a second.
    pub(super) fn dig_material(&mut self) {
        if self.material().is_none() {
            return;
        }
        for i in 0..self.players.len() {
            let n = self.material_income(i);
            let p = &mut self.players[i];
            if p.defeated {
                continue;
            }
            p.dug += n;
            p.stock += p.dug / 60;
            p.dug %= 60;
            // What the store has no room for is sold at once.
            let over = p.stock - STORE;
            if over > 0 {
                let _ = self.sell_material(i, over);
            }
        }
    }

    /// `Command::SellMaterial`: `n` of it, or as much as there is, for money.
    pub(super) fn sell_material(&mut self, owner: usize, n: i32) -> Result<(), GameError> {
        let n = n.min(self.players[owner].stock);
        if n <= 0 {
            return Err(GameError::InsufficientMaterial);
        }
        let amount = n * PRICE;
        let p = &mut self.players[owner];
        p.stock -= n;
        p.credits = p.credits.saturating_add(amount);
        let team = p.team;
        let site = self.objectives.iter().find(|o| o.kind.material().is_some() && o.owner.is_some_and(|q| self.players[q].team == team)).map(|o| (o.x, o.z));
        if let Some(at) = site.or_else(|| self.headquarters(owner).next().map(|h| (h.x, h.z))) {
            self.events.push(GameEvent::Cash { owner, at, amount });
        }
        Ok(())
    }

    pub(super) fn pay_material(&mut self, owner: usize, def: &Value) -> Result<(), GameError> {
        let p = &mut self.players[owner];
        if p.stock < ore(def) {
            return Err(GameError::InsufficientMaterial);
        }
        p.stock -= ore(def);
        Ok(())
    }

    /// Orders that come to nothing give back what they took.
    pub(super) fn return_material(&mut self, owner: usize, queue: &[ProductionItem]) {
        let units = crate::data::GameCatalog::embedded();
        let back: i32 = queue.iter().filter_map(|q| units.unit(&q.unit_id)).map(ore).sum();
        let p = &mut self.players[owner];
        p.stock = (p.stock + back).min(STORE.max(p.stock));
    }
}

/// Whom a railgun's slug goes through besides its target: enemies on the
/// ground within a metre and a half of its way, and a little beyond it.
pub(super) fn run_through(players: &[Player], by: &Entity, target: &Entity, all: &BTreeMap<EntityId, Entity>) -> Vec<EntityId> {
    const PAST: i64 = 9_000;
    let (dx, dz) = (i64::from(target.x - by.x), i64::from(target.z - by.z));
    let len = powers::hypot(dx, dz).max(1);
    let team = players[by.owner].team;
    all.values()
        .filter(|e| e.id != target.id && e.hp > 0 && e.inside.is_none() && !airborne(e) && players[e.owner].team != team && !civ::is_civ(e))
        .filter(|e| {
            let (x, z) = (i64::from(e.x - by.x), i64::from(e.z - by.z));
            let along = (x * dx + z * dz) / len;
            let off = (x * dz - z * dx).abs() / len;
            along > 0 && along < len + PAST && off < 1_500 + i64::from(powers::radius_of(e))
        })
        .map(|e| e.id)
        .collect()
}
