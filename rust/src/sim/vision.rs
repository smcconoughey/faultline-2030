//! Fog of war: a port of the vision grid in `src/sim.js` (`G.vis`,
//! `updVision`, `stamp`, `G.sees`, `G.seenAt`).
//!
//! Each team keeps two bit grids over the map in 4-unit cells: what it can
//! see right now and what it has ever seen. Every unit, every finished
//! building and every building site with progress reveals a disc of its
//! catalog sight radius. Ground units on high ground see further
//! (`elevation::sight_over`: +5% per unit above the map's plain, up to +30%). Vision is refreshed every 8 ticks, like the JS game.
//!
//! Not ported yet: jamming (sight x0.6), stealth/infiltration/ghillie hiding,
//! timed reveals from powers and exposed players.
use super::*;
use serde::{Deserialize, Serialize};

/// Map units per vision cell.
pub const VISION_CELL: i32 = 4;
/// Ticks between vision refreshes.
pub const VISION_TICKS: u64 = 8;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamVision {
    /// Cells visible now, one bit per cell.
    pub now: Vec<u64>,
    /// Cells ever seen, one bit per cell.
    pub seen: Vec<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Vision {
    /// Cells per side; 0 when the game has no map.
    pub size: usize,
    pub half_extent_milli: i32,
    pub teams: BTreeMap<u8, TeamVision>,
    #[serde(skip)]
    pub(super) rims: hillguns::Rims,
}

fn bit(words: &[u64], i: usize) -> bool {
    words.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
}

impl Vision {
    pub fn new(half_extent_milli: i32, teams: impl IntoIterator<Item = u8>) -> Self {
        let size = (half_extent_milli * 2 / 1000 / VISION_CELL).max(1) as usize;
        let words = (size * size).div_ceil(64);
        Self {
            size,
            half_extent_milli,
            rims: hillguns::Rims::default(),
            teams: teams
                .into_iter()
                .map(|t| {
                    (
                        t,
                        TeamVision {
                            now: vec![0; words],
                            seen: vec![0; words],
                        },
                    )
                })
                .collect(),
        }
    }

    /// Vision cell of a point, clamped to the map like `vcell` in sim.js.
    pub fn cell(&self, x: i32, z: i32) -> usize {
        let c = |v: i32| {
            ((i64::from(v) + i64::from(self.half_extent_milli))
                .div_euclid(i64::from(VISION_CELL) * 1000))
            .clamp(0, self.size as i64 - 1) as usize
        };
        c(z) * self.size + c(x)
    }

    pub fn visible(&self, team: u8, x: i32, z: i32) -> bool {
        let i = self.cell(x, z);
        self.teams.get(&team).is_some_and(|v| bit(&v.now, i))
    }

    pub fn explored(&self, team: u8, x: i32, z: i32) -> bool {
        let i = self.cell(x, z);
        self.teams.get(&team).is_some_and(|v| bit(&v.seen, i))
    }

    /// Visibility of one cell by row and column, for drawing the fog.
    /// Returns (visible now, ever seen).
    pub fn cell_state(&self, team: u8, cx: usize, cz: usize) -> (bool, bool) {
        let i = cz * self.size + cx;
        self.teams
            .get(&team)
            .map_or((false, false), |v| (bit(&v.now, i), bit(&v.seen, i)))
    }

    /// Reveal a disc of radius `r_milli` around (x, z) for `team`.
    fn stamp(&mut self, team: u8, x: i32, z: i32, r_milli: f64) {
        let size = self.size as i64;
        let half = i64::from(self.half_extent_milli);
        let rc = ((r_milli / 1000.0 / f64::from(VISION_CELL)).round() as i64).max(1);
        let cx = (i64::from(x) + half).div_euclid(i64::from(VISION_CELL) * 1000);
        let cz = (i64::from(z) + half).div_euclid(i64::from(VISION_CELL) * 1000);
        let Some(v) = self.teams.get_mut(&team) else {
            return;
        };
        for dz in -rc..=rc {
            for dx in -rc..=rc {
                if dx * dx + dz * dz > rc * rc + rc {
                    continue;
                }
                let (ax, az) = (cx + dx, cz + dz);
                if ax < 0 || az < 0 || ax >= size || az >= size {
                    continue;
                }
                let k = (az * size + ax) as usize;
                v.now[k / 64] |= 1 << (k % 64);
                v.seen[k / 64] |= 1 << (k % 64);
            }
        }
    }
}

impl Game {
    /// Recompute what every team sees now. Called every [`VISION_TICKS`].
    pub(crate) fn update_vision(&mut self) {
        if self.vision.size == 0 {
            return;
        }
        for v in self.vision.teams.values_mut() {
            v.now.iter_mut().for_each(|w| *w = 0);
        }
        let catalog = crate::data::GameCatalog::embedded();
        let table = self.table_level();
        let mut stamps = Vec::new();
        for e in self.entities.values() {
            let active = e.kind == EntityKind::Unit
                || e.construction.as_ref().is_none_or(|c| c.ticks_done > 0);
            if !active || e.inside.is_some() {
                continue;
            }
            let def = e.catalog_id.as_deref().and_then(|id| {
                if e.kind == EntityKind::Building {
                    catalog.building(id)
                } else {
                    catalog.unit(id)
                }
            });
            let sight = def
                .and_then(|d| d["sight"].as_f64())
                .map_or(f64::from(e.spec.range_milli), |s| s * 1000.0)
                .max(f64::from(e.civ_sight));
            let height = if e.kind == EntityKind::Unit && e.spec.class != UnitClass::Aircraft {
                self.terrain_height_at(e.x, e.z)
            } else {
                None
            };
            let team = self.players[e.owner].team;
            let mut sight = height.map_or(sight, |h| sight * super::elevation::sight_over(h, table));
            if let Some(d) = def {
                sight *= self.sight_mult(e.owner, d);
            }
            if Game::scout_kit(e) {
                sight *= 1.35;
            }
            if e.jam_until > self.tick {
                sight *= 0.6;
            }
            if let Some(s) = self.covert_sight(e) {
                sight = sight.max(s);
            }
            stamps.push((team, e.x, e.z, sight));
        }
        for r in &self.reveals {
            stamps.push((r.team, r.x, r.z, f64::from(r.r)));
        }
        for (team, x, z, r) in stamps {
            self.vision.stamp(team, x, z, r);
        }
        self.watch_from_rims();
    }

    /// Whether `team` can see the entity now. With fog off only concealed
    /// units (stealth, snipers, infiltrators) can be unseen.
    pub fn sees(&self, team: u8, e: &Entity) -> bool {
        self.players.get(e.owner).is_some_and(|p| p.team == team)
            || (e.inside.is_none()
                && (!self.fog || self.vision.size == 0 || self.vision.visible(team, e.x, e.z)) && !self.hidden(team, e))
    }

    /// Whether `team` sees the point now. Always true with fog off.
    pub fn sees_point(&self, team: u8, x: i32, z: i32) -> bool {
        !self.fog || self.vision.size == 0 || self.vision.visible(team, x, z)
    }

    /// Whether `team` has ever seen the point. Always true with fog off.
    pub fn explored(&self, team: u8, x: i32, z: i32) -> bool {
        !self.fog || self.vision.size == 0 || self.vision.explored(team, x, z)
    }

    /// Turn fog of war on or off (it is on by default).
    pub fn set_fog(&mut self, on: bool) {
        self.fog = on;
    }
}
