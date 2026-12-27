//! Coalition defensive tech from sim.js:
//! - firebase upgrades (`case 'up'`): a Firebase turns into a C-RAM, TOW or
//!   radar firebase, paid for and rebuilt in place;
//! - point defense (`updPD`): C-RAM firebases, Guardians and (with the C-RAM
//!   upgrade) Avengers shoot down artillery, rockets, mortar rounds and
//!   kamikaze drones aimed at things in their reach, with a magazine;
//! - counter-battery radar (`cbrHit`): long-range launchers firing inside a
//!   radar firebase's reach are shown for 15 s and idle datalinked
//!   artillery answers;
//! - the Leonidas microwave (`hpmThink`): a pulse down the busiest bearing
//!   burns out every kamikaze drone in a cone and shows the vehicle.

use super::*;

/// A point-defense site ready to fire: (id, team, x, z, reach).
pub(super) type PdSite = (EntityId, u8, i32, i32, i32);

fn def_of(e: &Entity) -> Option<&'static serde_json::Value> {
    let c = crate::data::GameCatalog::embedded();
    let id = e.catalog_id.as_deref()?;
    if e.kind == EntityKind::Building {
        c.building(id)
    } else {
        c.unit(id)
    }
}

fn has(v: &serde_json::Value) -> bool {
    !(v.is_null() || v.as_bool() == Some(false) || v.as_f64() == Some(0.0))
}

fn secs(v: &serde_json::Value, key: &str) -> u64 {
    (v[key].as_f64().unwrap_or(0.0) * f64::from(TICKS_PER_SECOND)).round() as u64
}

/// Weapons whose rounds fly long enough to be shot down.
pub(super) fn interceptable(kind: DamageKind) -> bool {
    matches!(
        kind,
        DamageKind::Arty | DamageKind::Rocket | DamageKind::Kamikaze
    )
}

impl Game {
    /// The point-defense definition an entity uses now, if any.
    pub(super) fn pd_of(&self, e: &Entity) -> Option<&'static serde_json::Value> {
        let d = def_of(e)?;
        if !abilities::fact(d, "pd or pdUp", |d| d["pd"].is_object() || d["pdUp"].is_object()) {
            return None;
        }
        let up = &d["pdUp"];
        if up["up"].as_str().is_some_and(|u| self.players[e.owner].upgrades.contains(u)) {
            return Some(up);
        }
        d["pd"].is_object().then(|| &d["pd"])
    }

    /// Point-defense sites that can fire this tick.
    pub(super) fn pd_sites(&self) -> Vec<PdSite> {
        let tick = self.tick;
        self.entities
            .values()
            .filter(|e| {
                e.pd_ready <= tick
                    && e.emp_ticks == 0
                    && e.inside.is_none()
                    && e.construction.is_none()
            })
            .filter(|e| {
                !(e.kind == EntityKind::Building
                    && self.players[e.owner].low_power
                    && def_of(e).is_some_and(|d| d["power"].as_f64().unwrap_or(0.0) < 0.0))
            })
            .filter_map(|e| {
                let pd = self.pd_of(e)?;
                Some((
                    e.id,
                    self.players[e.owner].team,
                    e.x,
                    e.z,
                    (pd["range"].as_f64().unwrap_or(0.0) * 1000.0) as i32,
                ))
            })
            .collect()
    }

    /// Point defense fired: reload, and the magazine.
    pub(super) fn pd_fired(&mut self, id: EntityId, at: (i32, i32)) {
        let tick = self.tick;
        let Some(e) = self.entities.get(&id) else {
            return;
        };
        let Some(pd) = self.pd_of(e) else { return };
        let mag = pd["mag"].as_u64().unwrap_or(0) as u8;
        let e = self.entities.get_mut(&id).expect("checked");
        e.pd_ready = tick + secs(pd, "reload").max(1);
        if mag > 0 {
            let left = if e.pd_mag == 0 { mag } else { e.pd_mag } - 1;
            e.pd_mag = left;
            if left == 0 {
                e.pd_mag = mag;
                e.pd_ready = tick + secs(pd, "rearm").max(1);
            }
        }
        self.events.push(GameEvent::PointDefense { by: id, at });
    }

    /// Counter-battery: long-range launchers that fired this tick inside an
    /// enemy radar firebase's reach.
    pub(super) fn counter_battery(&mut self, shooters: &[EntityId]) {
        if shooters.is_empty() {
            return;
        }
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let radars: Vec<(u8, i32, i32, i64)> = self
            .entities
            .values()
            .filter(|e| e.construction.is_none() && e.emp_ticks == 0)
            .filter_map(|e| {
                let r = def_of(e)?["cbr"].as_f64()?;
                if self.players[e.owner].low_power {
                    return None;
                }
                Some((self.players[e.owner].team, e.x, e.z, (r * 1000.0) as i64))
            })
            .collect();
        let relays = self.relays_hearing();
        if radars.is_empty() && relays.is_empty() {
            return;
        }
        for &sid in shooters {
            let Some(s) = self.entities.get(&sid) else {
                continue;
            };
            // Thrown by a magnet, a rocket leaves no flame for it to find.
            if def_of(s).is_some_and(|d| d["cold"] == 1) {
                continue;
            }
            // Shoot and scoot: gone before the radar has a fix.
            if s.cb_until > tick || s.tac.scoot_until > tick {
                continue;
            }
            let long = s.spec.range_milli >= 40_000 || s.spec.min_range_milli > 0;
            if !long {
                continue;
            }
            let (sx, sz, steam) = (s.x, s.z, self.players[s.owner].team);
            let mut teams: Vec<u8> = radars
                .iter()
                .filter(|(t, x, z, r)| *t != steam && distance_sq(*x, *z, sx, sz) < r * r)
                .map(|r| r.0)
                .collect();
            // A Comms Relay hears long-range fire anywhere it cannot see.
            for &tm in &relays {
                if tm != steam && !teams.contains(&tm) && !self.sees(tm, s) {
                    teams.push(tm);
                }
            }
            teams.sort_unstable();
            teams.dedup();
            if teams.is_empty() {
                continue;
            }
            if let Some(s) = self.entities.get_mut(&sid) {
                s.cb_until = tick + 5 * tps;
            }
            let fix = self.radar_fix(sid);
            for team in teams {
                let until = tick + fix * tps;
                self.reveals.push(Reveal {
                    team,
                    x: sx,
                    z: sz,
                    r: 8000,
                    until,
                });
                if let Some(s) = self.entities.get_mut(&sid) {
                    if let Some(slot) = s.detected.iter_mut().find(|(t, _)| *t == team) {
                        slot.1 = slot.1.max(until);
                    } else {
                        s.detected.push((team, until));
                    }
                    s.tac.paint(team, until);
                }
                self.events.push(GameEvent::CounterBattery {
                    team,
                    id: sid,
                    at: (sx, sz),
                });
                // Idle datalinked artillery in range answers.
                let answer: Vec<EntityId> = self
                    .entities
                    .values()
                    .filter(|u| {
                        (u.kind == EntityKind::Unit || hillguns::is_hill_gun(u) && u.construction.is_none())
                            && u.inside.is_none()
                            && self.players[u.owner].team == team
                            && matches!(u.order, Order::Idle | Order::Guard { .. })
                            && def_of(u).is_some_and(|d| {
                                has(&d["link"])
                                    && d["tags"]
                                        .as_array()
                                        .is_some_and(|t| t.iter().any(|v| v == "arty"))
                            })
                            && {
                                let d = distance_sq(u.x, u.z, sx, sz);
                                let reach = elevation::range_down_to(self.terrain.as_ref(), u, sx, sz, f64::from(u.spec.range_milli)) as i64;
                                d <= reach.pow(2)
                                    && d > self.entities.get(&sid).map_or(i64::from(u.spec.min_range_milli), |t| hillguns::too_close(self.terrain.as_ref(), u, t)).pow(2)
                            }
                    })
                    .map(|u| u.id)
                    .collect();
                for id in answer {
                    if let Some(u) = self.entities.get_mut(&id) {
                        u.resume = Some(u.order.clone());
                        u.order = Order::Attack { target: sid };
                    }
                }
            }
        }
    }

    /// Leonidas: a microwave pulse down the busiest bearing.
    pub(super) fn update_hpm(&mut self) {
        let tick = self.tick;
        let tps = u64::from(TICKS_PER_SECOND);
        let ready: Vec<(EntityId, &'static serde_json::Value)> = self
            .entities
            .values()
            .filter(|e| {
                (tick + u64::from(e.id)) % 6 == 0
                    && e.hpm_ready <= tick
                    && e.inside.is_none()
                    && e.emp_ticks == 0
                    && e.jam_until <= tick
            })
            .filter_map(|e| {
                let h = &def_of(e)?["hpm"];
                h.is_object().then_some((e.id, h))
            })
            .collect();
        for (id, h) in ready {
            let Some(e) = self.entities.get(&id) else {
                continue;
            };
            let team = self.players[e.owner].team;
            let (ex, ez) = (e.x, e.z);
            let range = (h["range"].as_f64().unwrap_or(24.0) * 1000.0) as i64;
            let ts: Vec<(EntityId, i64, i64)> = self
                .entities
                .values()
                .filter(|t| {
                    t.kind == EntityKind::Unit
                        && t.hp > 0
                        && self.players[t.owner].team != team
                        && distance_sq(ex, ez, t.x, t.z) < range * range
                        && def_of(t).is_some_and(|d| {
                            d["tags"]
                                .as_array()
                                .is_some_and(|a| a.iter().any(|v| v == "drone"))
                                && d["w"]["type"] == "kamikaze"
                        })
                        && self.sees(team, t)
                })
                .map(|t| (t.id, i64::from(t.x - ex), i64::from(t.z - ez)))
                .collect();
            if ts.is_empty() {
                continue;
            }
            // cos(cone / 2), thousandths: no trigonometry in the sim.
            let half = h["cone"].as_f64().unwrap_or(1.1) / 2.0;
            let cos_half = (1000.0 - half * half * 500.0 + (half * half) * (half * half) * 1000.0 / 24.0) as i64;
            let within = |a: (i64, i64), b: (i64, i64)| {
                let dot = i128::from(a.0) * i128::from(b.0) + i128::from(a.1) * i128::from(b.1);
                let la = isqrt((a.0 * a.0 + a.1 * a.1) as u64) as i128;
                let lb = isqrt((b.0 * b.0 + b.1 * b.1) as u64) as i128;
                dot * 1000 >= i128::from(cos_half) * la * lb
            };
            let mut best = (0usize, 0usize);
            for (i, t) in ts.iter().enumerate() {
                let n = ts.iter().filter(|q| within((t.1, t.2), (q.1, q.2))).count();
                if n > best.1 {
                    best = (i, n);
                }
            }
            let dir = (ts[best.0].1, ts[best.0].2);
            let burnt: Vec<EntityId> = ts
                .iter()
                .filter(|q| within(dir, (q.1, q.2)))
                .map(|q| q.0)
                .collect();
            for t in &burnt {
                if let Some(t) = self.entities.get_mut(t) {
                    t.hp = 0;
                }
            }
            let reveal = secs(h, "reveal");
            if let Some(e) = self.entities.get_mut(&id) {
                e.hpm_ready = tick + secs(h, "every").max(1);
                let teams: Vec<u8> = self
                    .players
                    .iter()
                    .map(|p| p.team)
                    .filter(|t| *t != team)
                    .collect();
                for t in teams {
                    if let Some(slot) = e.detected.iter_mut().find(|(x, _)| *x == t) {
                        slot.1 = slot.1.max(tick + reveal);
                    } else {
                        e.detected.push((t, tick + reveal));
                    }
                }
            }
            let teams: std::collections::BTreeSet<u8> = self
                .players
                .iter()
                .map(|p| p.team)
                .filter(|t| *t != team)
                .collect();
            for t in teams {
                self.reveals.push(Reveal {
                    team: t,
                    x: ex,
                    z: ez,
                    r: 6000,
                    until: tick + reveal,
                });
            }
            self.events.push(GameEvent::Microwave {
                by: id,
                at: (ex, ez),
                dir: (dir.0 as i32, dir.1 as i32),
                burnt: burnt.len() as u32,
            });
            let _ = tps;
        }
    }

    /// Turn a finished Firebase into one of its upgrades (`ups`).
    pub(super) fn upgrade_firebase(
        &mut self,
        owner: usize,
        building: EntityId,
        to: &str,
    ) -> Result<(), GameError> {
        let catalog = crate::data::GameCatalog::embedded();
        let b = self
            .entities
            .get(&building)
            .ok_or(GameError::EntityNotFound)?;
        if b.owner != owner {
            return Err(GameError::Unauthorized);
        }
        let ups = def_of(b).map(|d| &d["ups"]);
        if b.construction.is_some()
            || !ups
                .and_then(|u| u.as_array())
                .is_some_and(|u| u.iter().any(|v| v == to))
        {
            return Err(GameError::InvalidCommand);
        }
        let new_id = format!("{}_{to}", self.players[owner].faction.key());
        let def = catalog
            .building(&new_id)
            .ok_or(GameError::InvalidBuilding)?;
        let cost = def["cost"].as_f64().unwrap_or(0.0).round() as i32;
        if self.players[owner].credits < cost {
            return Err(GameError::InsufficientCredits);
        }
        if def["max"].as_u64().is_some_and(|max| self.owned_count(owner, &new_id) >= max) {
            return Err(GameError::InvalidBuilding);
        }
        let spec = UnitSpec::from_building_catalog(&new_id).ok_or(GameError::InvalidBuilding)?;
        let (x, z, facing, k_milli) = (
            b.x,
            b.z,
            b.facing,
            i64::from(b.hp) * 1000 / i64::from(b.spec.hp.max(1)),
        );
        self.players[owner].credits -= cost;
        self.entities.remove(&building);
        let id = self.insert_entity(
            owner,
            EntityKind::Building,
            x,
            z,
            spec,
            Some(new_id.clone()),
            None,
        )?;
        if let Some(e) = self.entities.get_mut(&id) {
            // Reactors and data centers grow module by module and keep running.
            let k = if def["role"] == "power" || def["role"] == "datacenter" { k_milli } else { (k_milli * 6 / 10).max(300) };
            e.hp = (i64::from(e.spec.hp) * k / 1000).max(1) as i32;
            e.facing = facing;
        }
        self.events.push(GameEvent::Upgraded {
            owner,
            old: building,
            new: id,
            catalog_id: new_id,
        });
        Ok(())
    }
}
