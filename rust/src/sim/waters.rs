//! Weather that lies: rain fills hollows over the length of a front and
//! drains in the minutes after, lakes, rivers and the sea rise a little with
//! it, and a blizzard leaves snow. How high and how deep where, `basins.rs`
//! knows; how much of it there is now follows from the fronts alone.
use super::theater::{Sky, Theater};
use super::*;

const TPS: u64 = TICKS_PER_SECOND as u64;

/// What lies on the ground, each 0 to 1000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lying {
    /// How wet everything is.
    pub soak: i64,
    /// How far hollows have filled and open water has risen.
    pub full: i64,
    /// How deep snow lies.
    pub snow: i64,
}

/// Up from `a` to `b`, down again from `c` to `d`, 0 to 1000.
fn tide(tick: u64, [a, b, c, d]: [u64; 4]) -> i64 {
    let k = |from: u64, to: u64| ((tick.saturating_sub(from)).min(to - from) * 1000 / (to - from)) as i64;
    k(a, b).min(1000 - k(c, d))
}

impl Theater {
    /// What the fronts so far have left on the ground.
    pub fn lying(&self, tick: u64) -> Lying {
        let mut l = Lying::default();
        for f in self.fronts.iter().filter(|f| f.from <= tick) {
            let (from, until, s) = (f.from, f.until.max(f.from + 60 * TPS), TPS);
            match f.sky {
                Sky::Rain => {
                    l.soak = l.soak.max(tide(tick, [from, from + 45 * s, until, until + 240 * s]));
                    l.full = l.full.max(tide(tick, [from + 15 * s, until - (until - from) / 5, until, until + 180 * s]));
                }
                Sky::Blizzard => {
                    l.snow = l.snow.max(tide(tick, [from + 5 * s, until, until + 30 * s, until + 330 * s]));
                    // It melts.
                    l.soak = l.soak.max(tide(tick, [until + 20 * s, until + 90 * s, until + 300 * s, until + 420 * s]) * 6 / 10);
                }
                Sky::Fog => l.soak = l.soak.max(tide(tick, [from, from + 60 * s, until, until + 90 * s]) / 4),
                Sky::Sandstorm => {}
            }
        }
        l
    }
}
