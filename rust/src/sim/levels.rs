//! Ramps between the levels of a map, as the bots know them: where they build,
//! where they hold and where an attack gathers. Maps on one level have none.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::*;

pub(super) type P = (f64, f64);

/// A place at a cliff edge worth holding, map units.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub at: P,
    /// The way the cliff falls.
    pub out: P,
    /// On the rim of the own base, not out on the map.
    pub home: bool,
}

/// The way between two levels, from its top down, map units.
#[derive(Clone, Debug)]
pub(super) struct Ramp {
    pub(super) pts: Vec<P>,
    pub(super) half: f64,
}

/// An army closes up again on top when it still has this far to go from there.
const FAR_IN: f64 = 115.0;

fn gap(a: P, b: P) -> f64 {
    exact_hypot(a.0 - b.0, a.1 - b.1)
}

fn unit(a: P, b: P) -> P {
    let l = gap(a, b).max(1e-6);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

impl Ramp {
    pub(super) fn top(&self) -> P {
        self.pts[0]
    }

    pub(super) fn foot(&self) -> P {
        self.pts[self.pts.len() - 1]
    }

    /// The way it leads down, at the top.
    pub(super) fn down(&self) -> P {
        unit(self.pts[0], self.pts[1])
    }

    /// Metres from the middle of the lane, which runs on for a bit at both ends.
    fn off(&self, p: P) -> f64 {
        let n = self.pts.len();
        let (d, u) = (self.down(), unit(self.pts[n - 1], self.pts[n - 2]));
        let mut line = self.pts.clone();
        line[0] = (line[0].0 - d.0 * 14.0, line[0].1 - d.1 * 14.0);
        line[n - 1] = (line[n - 1].0 - u.0 * 12.0, line[n - 1].1 - u.1 * 12.0);
        line.windows(2)
            .map(|w| {
                let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let t = (((p.0 - w[0].0) * dx + (p.1 - w[0].1) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
                gap(p, (w[0].0 + dx * t, w[0].1 + dz * t))
            })
            .fold(f64::MAX, f64::min)
    }
}

fn known() -> &'static BTreeMap<String, Vec<Ramp>> {
    static KNOWN: OnceLock<BTreeMap<String, Vec<Ramp>>> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let maps = crate::data::GameCatalog::embedded().raw()["maps"].as_array();
        maps.into_iter().flatten().filter_map(|m| Some((m["id"].as_str()?.to_owned(), read(m)))).filter(|m| !m.1.is_empty()).collect()
    })
}

fn read(map: &serde_json::Value) -> Vec<Ramp> {
    let n = map["sym"].as_u64().unwrap_or(1).max(1) as usize;
    let mut out = Vec::new();
    let mut add = |list: &serde_json::Value, (sin, cos): (f64, f64)| {
        for r in list.as_array().into_iter().flatten() {
            let at = |v: &serde_json::Value| Some((v[0].as_f64()?, v[1].as_f64()?));
            let mut pts: Vec<P> = r["pts"].as_array().into_iter().flatten().filter_map(at).map(|(x, z)| (x * cos - z * sin, x * sin + z * cos)).collect();
            if pts.len() < 2 {
                continue;
            }
            if r["h"][0].as_f64() < r["h"][1].as_f64() {
                pts.reverse();
            }
            let wide = r["w"].as_f64().or_else(|| r["w"][0].as_f64()).unwrap_or(10.0);
            out.push(Ramp { pts, half: wide / 2.0 });
        }
    };
    for k in 0..n {
        add(&map["sector"]["ramps"], crate::data::turn(k, n));
    }
    add(&map["center"]["ramps"], (0.0, 1.0));
    out
}

impl Game {
    pub(super) fn ramps(&self) -> &'static [Ramp] {
        self.map.as_ref().and_then(|m| known().get(&m.id)).map_or(&[], Vec::as_slice)
    }

    fn level(&self, p: P) -> f64 {
        self.terrain_height_at((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32).unwrap_or(0.0)
    }

    /// Whether two places lie on one level, give or take a hill.
    pub(super) fn same_level(&self, a: P, b: P) -> bool {
        (self.level(a) - self.level(b)).abs() < 4.5
    }

    /// Whether `p` lies on the level this ramp leads up to.
    pub(super) fn atop(&self, r: &Ramp, p: P) -> bool {
        let (top, foot) = (self.level(r.top()), self.level(r.foot()));
        (self.level(p) - top).abs() < ((top - foot) * 0.6).min(4.5)
    }

    /// Whether something `r` wide at `p` leaves the ramps free.
    pub(super) fn off_ramps(&self, p: P, r: f64) -> bool {
        self.ramps().iter().all(|k| k.off(p) > k.half + r + 2.0)
    }

    /// The ramp up to `home` that whoever comes from `foe` takes.
    pub(super) fn bot_gate(&self, home: P, foe: P) -> Option<&'static Ramp> {
        self.ramps()
            .iter()
            .filter(|r| gap(r.top(), home) < 95.0 && self.atop(r, home))
            .min_by(|a, b| {
                let way = |r: &Ramp| gap(r.top(), home) + gap(r.foot(), foe);
                way(a).total_cmp(&way(b))
            })
    }

    /// Where on the way `legs` an army closes up below the last ramp it has to
    /// climb, how far it is to there, and the top it goes for. None when the
    /// climb is long over before it gets where it is going.
    pub(super) fn bot_foot(&self, legs: &[P]) -> Option<(P, f64, P)> {
        const BACK: f64 = 34.0;
        let to = *legs.last()?;
        let mut way: Vec<(P, f64)> = vec![(legs[0], 0.0)];
        for w in legs.windows(2) {
            let (n, len) = ((gap(w[0], w[1]) / 3.0).ceil().max(1.0), gap(w[0], w[1]));
            let done = way.last().map_or(0.0, |p| p.1);
            for i in 1..=n as usize {
                let k = i as f64 / n;
                way.push(((w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k), done + len * k));
            }
        }
        // (foot, top) of every ramp climbed on the way, in metres walked.
        let mut climbs: Vec<(f64, f64, &Ramp)> = self
            .ramps()
            .iter()
            .filter_map(|r| {
                let near = |q: P| way.iter().position(|p| gap(p.0, q) < r.half + 8.0);
                let (foot, top) = (near(r.foot())?, near(r.top())?);
                (foot < top).then_some((way[foot].1, way[top].1, r))
            })
            .collect();
        climbs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let last = climbs.iter().rposition(|c| self.atop(c.2, to))?;
        if way.last()?.1 - climbs[last].1 > FAR_IN {
            return None;
        }
        // Terraces one close above the other are one climb.
        let foot = climbs[..last].iter().rev().fold(climbs[last].0, |foot, c| if foot - c.1 < BACK + 20.0 { c.0.min(foot) } else { foot });
        let at = way.iter().rev().find(|p| p.1 <= foot - BACK).or(way.first())?;
        Some((at.0, at.1, climbs[last].2.top()))
    }

    /// Another way up to `to`, well away from the one at `top`: where to close
    /// up below it.
    pub(super) fn bot_other_way(&self, from: P, to: P, top: P) -> Option<P> {
        self.ramps()
            .iter()
            .filter(|r| self.atop(r, to) && gap(r.top(), to) < FAR_IN && gap(r.top(), top) > 40.0)
            .filter_map(|r| {
                let u = unit(r.pts[r.pts.len() - 2], r.foot());
                let spot = self.clear_spot(((r.foot().0 + u.0 * 30.0) * 1000.0) as i32, ((r.foot().1 + u.1 * 30.0) * 1000.0) as i32, false);
                let spot = (f64::from(spot.0) / 1000.0, f64::from(spot.1) / 1000.0);
                let legs = self.bot_way(from, spot);
                let there = gap(*legs.last()?, spot) < 12.0;
                there.then(|| (legs.windows(2).map(|w| gap(w[0], w[1])).sum::<f64>(), spot))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|r| r.1)
    }

    /// Cliff edges worth holding: over the ways, the oil and the supply below,
    /// closer to `home` than to `foe`. The best two at home and out on the map
    /// by turns.
    pub(super) fn bot_perches(&self, home: P, foe: P) -> Vec<Perch> {
        const DROP: f64 = 5.0;
        const REACH: f64 = 38.0;
        let Some(t) = self.terrain.as_ref().filter(|_| !self.ramps().is_empty()) else {
            return Vec::new();
        };
        let m = |x: i32, z: i32| (f64::from(x) / 1000.0, f64::from(z) / 1000.0);
        let cell = |p: P| t.world_cell((p.0 * 1000.0) as i32, (p.1 * 1000.0) as i32);
        let mut marks: Vec<(P, f64)> = Vec::new();
        for o in &self.objectives {
            marks.push((m(o.x, o.z), if o.kind == ObjectiveKind::Refinery { 3.0 } else { 1.5 }));
        }
        marks.extend(self.piles.iter().map(|p| (m(p.x, p.z), 1.0)));
        marks.extend(self.ramps().iter().map(|r| (r.foot(), 1.5)));
        for w in self.bot_way(foe, home).windows(2) {
            let n = (gap(w[0], w[1]) / 12.0).ceil().max(1.0) as usize;
            marks.extend((0..n).map(|i| {
                let k = i as f64 / n as f64;
                ((w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k), 0.6)
            }));
        }
        let marks: Vec<(P, f64, f64)> = marks.into_iter().map(|(p, w)| (p, w, self.level(p))).collect();

        let n = t.n as i32;
        let open = |x: i32, z: i32| t.walkable_cell(x, z, true);
        let high = |x: i32, z: i32| {
            let c = t.cell_center(x, z);
            t.height_at(c.0, c.1)
        };
        let mut found: Vec<(f64, P, P)> = Vec::new();
        for cz in (4..n - 4).step_by(2) {
            for cx in (4..n - 4).step_by(2) {
                if !open(cx, cz) {
                    continue;
                }
                let up = high(cx, cz);
                let (mut ox, mut oz) = (0, 0);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let edge = (1..=2).any(|k| t.blocker((cx + dx * k) as usize, (cz + dz * k) as usize) == Some(2));
                    if edge && (3..=7).any(|k| open(cx + dx * k, cz + dz * k) && high(cx + dx * k, cz + dz * k) < up - DROP) {
                        ox += dx;
                        oz += dz;
                    }
                }
                if (ox, oz) == (0, 0) {
                    continue;
                }
                let c = t.cell_center(cx, cz);
                let at = m(c.0, c.1);
                let worth: f64 = marks.iter().filter(|k| k.2 < up - DROP && gap(k.0, at) < REACH).map(|k| k.1).sum();
                if worth >= 1.5 && self.off_ramps(at, 1.0) {
                    found.push((worth, at, unit((0.0, 0.0), (f64::from(ox), f64::from(oz)))));
                }
            }
        }

        let grid = BuildingGrid::new(Some(t), &self.entities);
        let roads = |q: P| ways::to(t, &grid, cell(q), cell(q), false.into());
        let (mine, theirs) = (roads(home), roads(foe));
        let walk = |w: &Option<ways::Lead>, p: P| w.as_ref().and_then(|w| w.left(cell(p))).map(|k| k as f64 / 500.0);
        let mut ranked: Vec<(f64, Perch)> = found
            .into_iter()
            .filter_map(|(worth, at, out)| {
                let far = walk(&mine, at)?;
                let own = gap(at, home) < 80.0 && self.same_level(at, home);
                (own || far < 170.0 && walk(&theirs, at).is_none_or(|k| far < k)).then_some((worth * 12.0 - far / 4.0, Perch { at, out, home: own }))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.at.0.total_cmp(&b.1.at.0)).then(a.1.at.1.total_cmp(&b.1.at.1)));
        let mut best: [Vec<Perch>; 2] = Default::default();
        for (_, p) in ranked {
            let list = &mut best[usize::from(!p.home)];
            if list.len() < 2 && list.iter().all(|q| gap(q.at, p.at) > 26.0) {
                list.push(p);
            }
        }
        let turns: Vec<Perch> = (0..2).flat_map(|i| best.iter().filter_map(move |l| l.get(i).copied())).collect();
        turns
    }
}
