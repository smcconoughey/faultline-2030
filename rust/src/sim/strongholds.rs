//! The special sites of a map (Falkenjoch's high plateau), captured like a
//! derrick, and what each does for whoever holds it:
//!
//! - Mountain Airfield: a transport drops a squad on it every 90 seconds,
//!   with an armored vehicle on every third flight;
//! - Tank Works: a battle tank every two and a half minutes;
//! - Fortress Gun: a heavy gun that fights for its holder. It is a building
//!   of theirs (`fortgun`) and can be shot to pieces; the site then belongs
//!   to nobody until the next capture puts the gun back in action;
//! - Summit Radar: long sight, and spots hidden units;
//! - Alpine Hospital: heals its holder's side around it;
//! - Command Bunker: general's powers recharge half again as fast;
//! - Gold Reserve: money, paid like any site's income.
//!
//! Integer maths only, like the rest of the simulation.

use super::*;

const TPS: u32 = TICKS_PER_SECOND;
/// Ticks between flights to the airfield, and how far along the first one is
/// when the site is taken.
const FLIGHT_EVERY: u32 = 90 * TPS;
const FLIGHT_HEAD_START: u32 = 65 * TPS;
/// From the call to boots on the ground, seconds (the desktop times its
/// transport by it).
const FLIGHT_SECS: f64 = 3.4;
const TANK_EVERY: u32 = 150 * TPS;
const TANK_HEAD_START: u32 = 90 * TPS;
/// Reach of the hospital, milli-units, and what it heals a second
/// (thousandths of full health; vehicles get half).
const HEAL_R: i64 = 45_000;
const HEAL: i64 = 20;
/// Reach of the radar: sight, and spotting hidden units. As in the catalog.
pub(crate) const RADAR_SIGHT: f64 = 110_000.0;
pub(crate) const RADAR_DET: f64 = 60_000.0;
pub(crate) const FORT_GUN: &str = "fortgun";

/// What comes by air and off the line, by faction: rifles, anti-tank,
/// the vehicle of every third flight, the tank.
fn roster(f: Faction) -> [&'static str; 4] {
    match f {
        Faction::Meridian => ["m_conscript", "m_kornet", "m_btr", "m_t90"],
        Faction::Ashfall => ["a_militia", "a_rpg", "a_technical", "a_t55"],
        Faction::Uk => ["b_rifle", "b_nlaw", "b_warrior", "b_challenger"],
        Faction::Russia => ["r_motor", "r_shturm", "r_bmp3", "r_t72"],
        Faction::Korea => ["k_rifle", "k_rpg", "k_m2010", "k_chonma"],
        _ => ["c_ranger", "c_javelin", "c_bradley", "c_abrams"],
    }
}

impl Objective {
    /// Seconds until the site next delivers to its holder, if it delivers.
    pub fn delivery_in(&self) -> Option<u32> {
        let every = match self.kind {
            ObjectiveKind::Airhead => FLIGHT_EVERY,
            ObjectiveKind::Armsworks => TANK_EVERY,
            _ => return None,
        };
        self.owner.map(|_| every.saturating_sub(self.timer).div_ceil(TPS))
    }
}

impl Game {
    /// Somebody just took site `i`.
    pub(crate) fn stronghold_taken(&mut self, i: usize) {
        let o = &mut self.objectives[i];
        o.timer = match o.kind {
            ObjectiveKind::Airhead => FLIGHT_HEAD_START,
            ObjectiveKind::Armsworks => TANK_HEAD_START,
            _ => 0,
        };
        o.flights = 0;
    }

    /// `want` if the player's own force trains it, otherwise the first thing
    /// it trains in the same place. A general may have a roster of their own;
    /// one who only goes without some units still gets the nation's here.
    fn or_own(&self, owner: usize, place: &str, want: &str) -> Option<String> {
        let p = &self.players[owner];
        let list = crate::data::GameCatalog::embedded().whole_force(p.faction.key(), &p.general)?["trains"][place].as_array()?;
        list.iter().find(|u| *u == want).or(list.first())?.as_str().map(str::to_owned)
    }

    fn call_in(&mut self, owner: usize, units: Vec<String>, at: (i32, i32), by_air: bool) {
        if units.is_empty() {
            return;
        }
        let lead = units[0].clone();
        let drop = powers::Effect::Reinforce { owner, units, x: at.0, z: at.1, at: Some(at), attack_move: false };
        if by_air {
            self.later(FLIGHT_SECS, drop);
            self.events.push(GameEvent::Airlanding { owner, at });
        } else {
            self.later(0.0, drop);
            self.events.push(GameEvent::RolledOut { owner, unit_id: lead, at });
        }
    }

    /// Every tick: deliveries, fortress guns, and once a second the hospitals.
    pub(crate) fn update_strongholds(&mut self) {
        let second = self.tick % u64::from(TPS) == 17;
        for i in 0..self.objectives.len() {
            let (kind, owner, at) = (self.objectives[i].kind, self.objectives[i].owner, (self.objectives[i].x, self.objectives[i].z));
            match kind {
                ObjectiveKind::Airhead | ObjectiveKind::Armsworks => {
                    let Some(owner) = owner else { continue };
                    let air = kind == ObjectiveKind::Airhead;
                    let o = &mut self.objectives[i];
                    o.timer += 1;
                    if o.timer < if air { FLIGHT_EVERY } else { TANK_EVERY } {
                        continue;
                    }
                    o.timer = 0;
                    o.flights += 1;
                    let heavy = o.flights % 3 == 0;
                    let [rifle, rocket, ride, tank] = roster(self.players[owner].faction);
                    let mut units = Vec::new();
                    if air {
                        for (n, place, id) in [(4, "barracks", rifle), (2, "barracks", rocket), (usize::from(heavy), "factory", ride)] {
                            if let Some(u) = self.or_own(owner, place, id) {
                                units.extend(std::iter::repeat_n(u, n));
                            }
                        }
                    } else {
                        units.extend(self.or_own(owner, "factory", tank));
                    }
                    // The tank comes out of the hall's doors, on +z.
                    self.call_in(owner, units, if air { at } else { (at.0, at.1 + 9500) }, air);
                }
                ObjectiveKind::Battery => self.man_gun(i, owner, at),
                ObjectiveKind::Mine => self.mine_holder(i),
                ObjectiveKind::Hospital if second => {
                    let Some(team) = owner.map(|p| self.players[p].team) else { continue };
                    let teams: Vec<u8> = self.players.iter().map(|p| p.team).collect();
                    for u in self.entities.values_mut() {
                        if u.kind != EntityKind::Unit
                            || u.inside.is_some()
                            || u.hp <= 0
                            || u.hp >= u.spec.hp
                            || teams.get(u.owner) != Some(&team)
                            || distance_sq(u.x, u.z, at.0, at.1) > HEAL_R * HEAL_R
                            || aircraft::airborne(u)
                        {
                            continue;
                        }
                        let k = if u.spec.class == UnitClass::Infantry { HEAL } else { HEAL / 2 };
                        u.hp = (u.hp + (i64::from(u.spec.hp) * k / 1000).max(1) as i32).min(u.spec.hp);
                    }
                }
                _ => {}
            }
        }
    }

    /// Keep a battery's gun in step with who holds the site.
    fn man_gun(&mut self, i: usize, owner: Option<usize>, at: (i32, i32)) {
        let gun = self.objectives[i].gun;
        match (owner, gun) {
            (None, None) => {}
            (None, Some(id)) => {
                self.entities.remove(&id);
                self.objectives[i].gun = None;
            }
            (Some(p), Some(id)) => match self.entities.get_mut(&id) {
                Some(e) if e.owner != p => {
                    e.owner = p;
                    e.order = Order::Idle;
                    e.resume = None;
                }
                Some(_) => {}
                // Shot to pieces: the site is nobody's again.
                None => {
                    let o = &mut self.objectives[i];
                    (o.gun, o.owner, o.capture_ticks) = (None, None, 0);
                }
            },
            (Some(p), None) => {
                let Some(spec) = UnitSpec::from_building_catalog(FORT_GUN) else { return };
                self.objectives[i].gun = self.insert_entity(p, EntityKind::Building, at.0, at.1, spec, Some(FORT_GUN.to_owned()), None).ok();
            }
        }
    }

    /// Radars held: (player, x, z).
    pub(crate) fn radars(&self) -> impl Iterator<Item = (usize, i32, i32)> + '_ {
        self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Radar).filter_map(|o| Some((o.owner?, o.x, o.z)))
    }

    /// The battery a gun stands on.
    pub fn battery_of(&self, gun: EntityId) -> Option<&Objective> {
        self.objectives.iter().find(|o| o.gun == Some(gun))
    }
}
