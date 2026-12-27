//! What each nation makes of star metal and chips: the rules behind their own
//! upgrades and machines (`mat` in data.js).
use super::*;
use abilities::unit_def;

const TPS: u64 = TICKS_PER_SECOND as u64;
/// Robots that count as one pack, and how many at most.
const PACK: i64 = 12_000;
const PACK_MOST: usize = 5;
/// How far apart the drones of one order pick their targets.
const SPREAD: i64 = 16_000;
/// How far a star-metal charge reaches, and what it does to the one it hits.
pub(super) const DART_REACH: f64 = 9.0;
pub(super) const DART: i32 = 620;
pub(super) const DARTS: &str = "u_a_darts";

/// A railgun fills its capacitors before every shot; whoever slips out of
/// reach meanwhile gets away.
pub(super) fn charging(e: &mut Entity, target: EntityId, tick: u64) -> bool {
    let Some(secs) = unit_def(e).and_then(|d| d["w"]["charge"].as_f64()) else { return false };
    let (at, until) = e.tac.charge;
    if at != target || tick > until + 2 {
        e.tac.charge = (target, tick + (secs * TPS as f64) as u64);
        return true;
    }
    tick < until
}

/// A tank in Epsom armour lives through its first killing hit, in a cloud of
/// smoke. Repaired in full, it can do so again.
pub(crate) fn spared(e: &mut Entity, amount: i32) -> i32 {
    if !e.perks.spare || e.tac.spared || amount < e.hp || e.hp <= 0 {
        return amount;
    }
    e.tac.spared = true;
    e.hp - (e.spec.hp / 6).clamp(1, e.hp)
}

/// Thousandths of damage a robot does with its pack around it.
pub(super) fn pack(e: &Entity) -> i64 {
    1000 + 80 * i64::from(e.tac.pack)
}

impl Game {
    pub(super) fn update_national(&mut self) {
        let tick = self.tick;
        for e in self.entities.values_mut().filter(|e| e.perks.spare && e.tac.spared) {
            if e.hit_at == tick {
                e.tac.smoke_until = e.tac.smoke_until.max(tick + 5 * TPS);
            }
            e.tac.spared = e.hp < e.spec.hp;
        }
        if tick % 15 != 0 {
            return;
        }
        let robots: Vec<(EntityId, usize, i32, i32)> = self.entities.values().filter(|e| e.perks.pack && e.inside.is_none()).map(|e| (e.id, e.owner, e.x, e.z)).collect();
        for &(id, owner, x, z) in &robots {
            let n = robots.iter().filter(|r| r.0 != id && r.1 == owner && distance_sq(r.2, r.3, x, z) <= PACK * PACK).count();
            if let Some(e) = self.entities.get_mut(&id) {
                e.tac.pack = n.min(PACK_MOST) as u8;
            }
        }
    }

    /// Drones with a seeker of their own, sent at one target: each takes
    /// another one near it, the dearest first. Nothing for the rest.
    pub(super) fn own_targets(&self, owner: usize, ids: &[EntityId], target: EntityId) -> Vec<(EntityId, EntityId)> {
        let hunts = |id: &&EntityId| self.entities.get(id).is_some_and(|e| e.owner == owner && e.perks.hunt);
        let drones: Vec<EntityId> = ids.iter().filter(hunts).copied().collect();
        let Some(t) = self.entities.get(&target).filter(|_| drones.len() > 1) else { return Vec::new() };
        let team = self.players[owner].team;
        let mut near: Vec<(i64, EntityId)> = self
            .entities
            .values()
            .filter(|e| {
                e.id != target
                    && e.hp > 0
                    && e.inside.is_none()
                    && self.players[e.owner].team != team
                    && e.spec.class != UnitClass::Infantry
                    && (e.kind == EntityKind::Unit || t.kind == EntityKind::Building && e.spec.damage > 0)
                    && distance_sq(e.x, e.z, t.x, t.z) <= SPREAD * SPREAD
                    && self.sees(team, e)
                    && self.entities[&drones[0]].spec.can_hit(e)
            })
            .map(|e| (-(unit_def(e).and_then(|d| d["cost"].as_f64()).unwrap_or(0.0) as i64), e.id))
            .collect();
        near.sort_unstable();
        near.insert(0, (0, target));
        drones.iter().enumerate().map(|(i, d)| (*d, near[i % near.len()].1)).collect()
    }
}
