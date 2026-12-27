//! The second resource of a map: star metal in Starfall Basin, chips on Iron
//! Circuit. Everybody whose side holds a source gets the same from it, and
//! machines and upgrades found nowhere else cost it on top of the money.

use super::*;
use serde_json::Value;

/// What one source brings each player of its side a minute, and the most
/// anybody can keep.
pub const RATE: i32 = 10;
pub const STORE: i32 = 80;
/// What one of it sells for. All a source digs up in a minute is worth less
/// than half of what a derrick pays.
pub const PRICE: i32 = 30;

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
    pub fn material(self) -> Option<Material> {
        match self {
            Self::Mine => Some(Material::Metal),
            Self::Fab => Some(Material::Chips),
            _ => None,
        }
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

    /// Sources `owner`'s side holds.
    pub fn sources(&self, owner: usize) -> i32 {
        let team = self.players[owner].team;
        self.objectives.iter().filter(|o| o.kind.material().is_some() && o.owner.is_some_and(|p| self.players[p].team == team)).count() as i32
    }

    /// Once a second.
    pub(super) fn dig_material(&mut self) {
        if self.material().is_none() {
            return;
        }
        for i in 0..self.players.len() {
            let n = self.sources(i) * RATE;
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
