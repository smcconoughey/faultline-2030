//! The crew's miniguns in the side windows of a helicopter (`crew` in the unit
//! data): one on either side, at soldiers and light vehicles close by, whatever
//! else the helicopter is doing. With `cover` they only fire while men go up or
//! down, or when somebody has just hit the helicopter.
use super::*;

/// A gun looks round this often and fires when it finds somebody.
const EVERY: u64 = 9;

impl Game {
    pub(super) fn fire_crew(
        &mut self,
        spot: &tactics::Spot,
        choices: &[Option<String>],
        damage: &mut BTreeMap<EntityId, i32>,
        hit_by: &mut BTreeMap<EntityId, (usize, EntityId)>,
    ) {
        let tick = self.tick;
        let mut shots = Vec::new();
        for e in self.entities.values() {
            if (tick + u64::from(e.id)) % EVERY != 0 || e.hp <= 0 || e.emp_ticks > 0 || !airborne(e) || self.holds_fire(e) {
                continue;
            }
            let Some(gun) = abilities::unit_def(e).map(|d| &d["crew"]).filter(|w| w.is_object()) else { continue };
            let hit = e.hit_at > 0 && tick < e.hit_at + 4 * u64::from(TICKS_PER_SECOND);
            if tactics::has(&gun["cover"]) && !hit && e.tac.hover_until <= tick {
                continue;
            }
            // Not over the heads of men who don't want to be noticed.
            if self.occupants(e).iter().filter_map(|id| self.entities.get(id)).any(|u| self.lies_low(u)) {
                continue;
            }
            for target in self.crew_targets(e, gun["range"].as_f64().unwrap_or(0.0)).into_iter().flatten() {
                let t = &self.entities[&target];
                let k = [
                    i64::from(damage_multiplier_milli(DamageKind::Bullet, t.spec.class)),
                    abilities::damage_multiplier(e, t, DamageKind::Bullet, tick).0,
                    field::rank_damage(e),
                    doctrine::hit_mods(choices, e, t, DamageKind::Bullet, tick).milli,
                    spot.hit(e, t, DamageKind::Bullet).0,
                ];
                let milli = k.iter().fold(gun["dmg"].as_i64().unwrap_or(0) * 1000, |d, k| d * k / 1000);
                *damage.entry(target).or_default() += ((milli + 500) / 1000) as i32;
                hit_by.insert(target, (e.owner, e.id));
                shots.push(GameEvent::Fired {
                    by: e.id,
                    target,
                    kind: DamageKind::Bullet,
                    splash_milli: 0,
                    from: (e.x, e.z),
                    to: (t.x, t.z),
                    flight: 0,
                    round: 0,
                });
            }
        }
        self.events.extend(shots);
    }

    /// Whom the gunner on the left and the one on the right fire at: the nearest.
    fn crew_targets(&self, e: &Entity, range: f64) -> [Option<EntityId>; 2] {
        let (team, r) = (self.players[e.owner].team, (range * 1000.0) as i64);
        let spared = if self.bots.contains_key(&e.owner) { Some(self.last_builders()) } else { None };
        let (fx, fz) = (i64::from(e.tac.face.0), i64::from(e.tac.face.1));
        let mut best = [(r * r + 1, None); 2];
        for t in self.entities.values() {
            let d = distance_sq(e.x, e.z, t.x, t.z);
            let side = usize::from(i64::from(t.z - e.z) * fx - i64::from(t.x - e.x) * fz >= 0);
            if d < best[side].0
                && t.kind == EntityKind::Unit
                && t.hp > 0
                && t.inside.is_none()
                && !airborne(t)
                && matches!(t.spec.class, UnitClass::Infantry | UnitClass::LightVehicle)
                && self.players[t.owner].team != team
                && spared.as_ref().is_none_or(|s| !s.contains(&t.id) && !(self.tick < self.players[t.owner].trucks_safe && threat::truck(t)))
                && naval::may_hit(e, t)
                && self.sees(team, t)
                && !self.disguised(team, e.x, e.z, t)
                && elevation::clear_shot(self.terrain.as_ref(), e, t)
            {
                best[side] = (d, Some(t.id));
            }
        }
        best.map(|b| b.1)
    }
}
