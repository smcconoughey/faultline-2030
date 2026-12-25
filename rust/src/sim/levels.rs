//! Ramps between the levels of a map, as the bots know them: where they build,
//! where they hold and where an attack gathers. Maps on one level have none.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::*;

type P = (f64, f64);

/// The way between two levels, from its top down, map units.
#[derive(Clone, Debug)]
pub(super) struct Ramp {
    pub(super) pts: Vec<P>,
    pub(super) half: f64,
}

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

    /// Whether something `r` wide at `p` leaves the ramps free.
    pub(super) fn off_ramps(&self, p: P, r: f64) -> bool {
        self.ramps().iter().all(|k| k.off(p) > k.half + r + 2.0)
    }

    /// The ramp up to `home` that whoever comes from `foe` takes.
    pub(super) fn bot_gate(&self, home: P, foe: P) -> Option<&'static Ramp> {
        self.ramps()
            .iter()
            .filter(|r| gap(r.top(), home) < 95.0 && self.same_level(r.top(), home))
            .min_by(|a, b| {
                let way = |r: &Ramp| gap(r.top(), home) + gap(r.foot(), foe);
                way(a).total_cmp(&way(b))
            })
    }

    /// Where on the way `legs` an army closes up below the last ramp it has to
    /// climb, and how far it is to there.
    pub(super) fn bot_foot(&self, legs: &[P]) -> Option<(f64, f64, f64)> {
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
        let mut climbs: Vec<(f64, f64, bool)> = self
            .ramps()
            .iter()
            .filter_map(|r| {
                let near = |q: P| way.iter().position(|p| gap(p.0, q) < r.half + 8.0);
                let (foot, top) = (near(r.foot())?, near(r.top())?);
                (foot < top).then_some((way[foot].1, way[top].1, self.same_level(r.top(), to)))
            })
            .collect();
        climbs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let last = climbs.iter().rposition(|c| c.2)?;
        // Terraces one close above the other are one climb.
        let foot = climbs[..last].iter().rev().fold(climbs[last].0, |foot, c| if foot - c.1 < BACK + 20.0 { c.0.min(foot) } else { foot });
        let at = way.iter().rev().find(|p| p.1 <= foot - BACK).or(way.first())?;
        Some((at.0 .0, at.0 .1, at.1))
    }
}
