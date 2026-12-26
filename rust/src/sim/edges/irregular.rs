//! Rahl's houses full of drones, Kahn's bombs, Mirza's car thieves and Kang's
//! tunnels.

use super::*;
use serde_json::Value;

const TPS: u64 = TICKS_PER_SECOND as u64;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    /// What Kahn has lit.
    #[serde(default)]
    pub lit: BTreeMap<EntityId, Fuse>,
    /// Units a bot has sent to use the ability: its army does without them.
    #[serde(default)]
    pub errand: BTreeSet<EntityId>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Fuse {
    /// Who lit it, whoever has it when it goes up.
    pub owner: usize,
    pub due: u64,
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

fn cost(e: &Entity) -> f64 {
    abilities::unit_def(e).map_or(0.0, |d| num(d, "cost"))
}

/// What goes up with a car or building of Kahn's: damage and radius.
fn charge(def: &Value, e: &Entity) -> Option<(i32, i32)> {
    let d = abilities::unit_def(e)?;
    let has = |k: &str| tactics::has(&d[k]);
    let key = if e.kind == EntityKind::Building {
        if e.construction.is_some() || civ::is_civ(e) || d["role"] == "derrick" || ["soft", "field", "obst"].into_iter().any(has) {
            return None;
        }
        "bld"
    } else {
        let car = d["tags"].as_array().is_some_and(|t| t.iter().any(|t| t == "veh"));
        if !car || has("fly") || naval::is_naval(e) || e.inside.is_some() {
            return None;
        }
        "veh"
    };
    Some((def[key][0].as_f64()? as i32, (def[key][1].as_f64()? * 1000.0) as i32))
}

impl Game {
    pub(super) fn edges_irregular(&mut self) {
        let tick = self.tick;
        let s = &mut self.edges.irregular;
        if !s.lit.is_empty() || !s.errand.is_empty() {
            s.lit.retain(|id, _| self.entities.contains_key(id));
            s.errand.retain(|id| self.entities.contains_key(id));
            for id in s.lit.iter().filter(|(_, f)| tick >= f.due).map(|(id, _)| id) {
                self.entities.get_mut(id).expect("kept").hp = 0;
            }
        }
    }

    /// Once a think of `owner`'s bot, whoever is its general.
    pub(in crate::sim) fn bot_irregular(&mut self, owner: usize, level: u8) {
        let Some(def) = self.edge(owner) else { return };
        if def["id"] == "bomb" {
            self.bot_bombs(owner, level, def);
        }
    }

    /// Whether a bot has other plans for this unit than its army.
    pub(in crate::sim) fn on_errand(&self, id: EntityId) -> bool {
        self.edges.irregular.errand.contains(&id)
    }

    /* ---------- Kahn: everything is a bomb ---------- */

    /// A car or building of Kahn's is gone and takes along what stands near.
    pub(in crate::sim) fn go_off(&mut self, e: &Entity) {
        let fuse = self.edges.irregular.lit.remove(&e.id);
        let owner = fuse.as_ref().map_or(e.owner, |f| f.owner);
        let Some(def) = self.edge_is(owner, "bomb").filter(|_| !self.players[owner].defeated) else { return };
        // A car bomb that reached its target has gone off already.
        if e.spec.damage_kind == DamageKind::Kamikaze && e.fired_at == Some(self.tick) {
            return;
        }
        let Some((mut dmg, r)) = charge(def, e) else { return };
        if fuse.is_some_and(|f| self.tick >= f.due) {
            dmg = (f64::from(dmg) * num(def, "order")) as i32;
        }
        let team = self.players[owner].team;
        // His own get a quarter of it.
        self.blast(e.x, e.z, r, dmg - dmg / 4, DamageKind::Bomb, team, 500);
        self.blast(e.x, e.z, r, dmg / 4, DamageKind::Bomb, u8::MAX, 500);
        self.events.push(GameEvent::Blast { at: (e.x, e.z), r, kind: DamageKind::Bomb });
        self.events.push(GameEvent::Bombed { id: e.id, at: (e.x, e.z), r, building: e.kind == EntityKind::Building });
    }

    /// Which of `ids` he can blow up now: no builder, no superweapon, and not
    /// the last headquarters.
    fn bombs(&self, owner: usize, ids: &[EntityId]) -> Vec<EntityId> {
        let Some(def) = self.edge_is(owner, "bomb") else { return Vec::new() };
        let lit = &self.edges.irregular.lit;
        let role = |e: &Entity| abilities::unit_def(e).and_then(|d| d["role"].as_str()).unwrap_or("");
        let spare = || {
            let mut all = self.entities.values();
            all.any(|e| e.owner == owner && role(e) == "hq" && e.construction.is_none() && e.hp > 0 && !ids.contains(&e.id) && !lit.contains_key(&e.id))
        };
        ids.iter()
            .copied()
            .filter(|id| !lit.contains_key(id))
            .filter(|id| {
                let Some(e) = self.entities.get(id).filter(|e| e.owner == owner && e.hp > 0) else { return false };
                charge(def, e).is_some() && !matches!(role(e), "builder" | "super") && (role(e) != "hq" || spare())
            })
            .collect()
    }

    pub(super) fn blow_up(&mut self, owner: usize, ids: &[EntityId]) -> Result<(), GameError> {
        let ids = self.bombs(owner, ids);
        let def = self.edge_is(owner, "bomb").filter(|_| !ids.is_empty()).ok_or(GameError::InvalidCommand)?;
        let ticks = (num(def, "fuse") * TPS as f64) as u32;
        for id in ids {
            let due = self.tick + u64::from(ticks);
            let e = self.entities.get_mut(&id).expect("listed");
            share(e).until = due;
            self.events.push(GameEvent::ChargeSet { by: id, target: id, at: (e.x, e.z), ticks });
            self.edges.irregular.lit.insert(id, Fuse { owner, due });
        }
        Ok(())
    }

    pub(super) fn bomb_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        let ready = self.bombs(owner, ids);
        let due = ids.iter().filter_map(|id| self.edges.irregular.lit.get(id)).map(|f| f.due).min();
        if ready.is_empty() && due.is_none() {
            return None;
        }
        let state = match due {
            Some(due) => format!("{} s", due.saturating_sub(self.tick).div_ceil(TPS)),
            None if ready.len() > 1 => ready.len().to_string(),
            None => String::new(),
        };
        let why = if ready.is_empty() { "The fuse is lit." } else { "" };
        Some(Button { ids: ready, state, on: due.is_some(), why, aim: false })
    }

    /// A bot's cars that are done for ram whoever is near, and buildings about
    /// to fall go up in the attackers' faces.
    fn bot_bombs(&mut self, owner: usize, level: u8, def: &'static Value) {
        let l = usize::from(level.min(3));
        let (low, worth) = ([15, 22, 32, 36][l], [500.0, 350.0, 200.0, 150.0][l]);
        let team = self.players[owner].team;
        let mine: Vec<(EntityId, i32, bool)> = self
            .entities
            .values()
            .filter(|e| e.owner == owner && e.hp > 0 && i64::from(e.hp) * 100 < i64::from(e.spec.hp) * low)
            .filter(|e| abilities::unit_def(e).is_some_and(|d| d["role"] != "hauler"))
            .filter_map(|e| Some((e.id, charge(def, e)?.1, e.kind == EntityKind::Unit)))
            .collect();
        for (id, r, car) in mine {
            if self.bombs(owner, &[id]).is_empty() {
                continue;
            }
            let e = &self.entities[&id];
            // It drives on for as long as the fuse burns.
            let reach = if car { r + (num(def, "fuse") * f64::from(e.spec.speed_milli) * 0.6) as i32 } else { r };
            let near = |a: &Entity, b: &Entity, r: i32| distance_sq(a.x, a.z, b.x, b.z) < i64::from(r).pow(2);
            let foes: Vec<&Entity> = self
                .entities
                .values()
                .filter(|t| t.hp > 0 && t.inside.is_none() && self.players[t.owner].team != team && !airborne(t) && near(e, t, reach + r) && self.sees(team, t))
                .collect();
            let prize = |at: &Entity| foes.iter().filter(|t| near(at, t, r)).map(|t| cost(t)).sum::<f64>();
            let best = if car {
                foes.iter().filter(|t| near(e, t, reach)).map(|t| (prize(t), t.id, t.x, t.z)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            } else {
                Some((prize(e), id, e.x, e.z))
            };
            let Some((_, _, x, z)) = best.filter(|b| b.0 >= worth) else { continue };
            if car {
                self.edges.irregular.errand.insert(id);
                self.command(owner, Command::Move { ids: vec![id], x, z }).ok();
            }
            self.command(owner, Command::Edge { ids: vec![id], at: None, target: None, on: true }).ok();
        }
    }

    pub(super) fn dig_out(&mut self, _owner: usize, _ids: &[EntityId]) -> Result<(), GameError> {
        Err(GameError::InvalidCommand)
    }

    pub(super) fn dig_button(&self, _owner: usize, _ids: &[EntityId]) -> Option<Button> {
        None
    }
}
