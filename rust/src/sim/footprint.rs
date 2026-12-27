//! Building footprints: squares `size` map units from centre to edge,
//! turned in 15 degree steps (`Entity::facing`, 0..24). Everything here is
//! integer maths in thousandths so every peer agrees on what is blocked.
//!
//! Facing `k` turns the model `k * 15` degrees about the vertical, the way
//! the renderer turns units: the model's +z side points along
//! `(sin a, cos a)` on the ground.
use super::{json_truthy, Entity, EntityKind, Game, UnitClass};

/// Facing steps in a full turn.
pub const FACINGS: u8 = 24;

/// cos(0, 15, .. 90 degrees) in thousandths.
const COS: [i64; 7] = [1000, 966, 866, 707, 500, 259, 0];

/// (sin, cos) of facing `f`, thousandths.
pub fn trig(f: u8) -> (i64, i64) {
    let k = usize::from(f % FACINGS);
    let (q, r) = (k / 6, k % 6);
    let (s, c) = (COS[6 - r], COS[r]);
    match q {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// Facing step nearest to the ground direction (dx, dz).
pub fn facing_toward(dx: i64, dz: i64) -> u8 {
    if dx == 0 && dz == 0 {
        return 0;
    }
    (0..FACINGS)
        .max_by_key(|&f| {
            let (s, c) = trig(f);
            (dx * s + dz * c, -i64::from(f))
        })
        .unwrap_or(0)
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub x: i32,
    pub z: i32,
    /// Half-width, across the front.
    pub half: i32,
    /// Half-depth, front to back.
    pub deep: i32,
    pub facing: u8,
}

impl Footprint {
    pub fn new(x: i32, z: i32, half: i32, facing: u8) -> Self {
        Self { x, z, half, deep: half, facing: facing % FACINGS }
    }

    /// The ground `def` takes up at (x, z).
    pub fn at(def: &serde_json::Value, x: i32, z: i32, facing: u8) -> Self {
        let (half, deep) = halves(def);
        Self { x, z, half, deep, facing: facing % FACINGS }
    }

    /// Square of axis-aligned footprints keep the original grid rules.
    pub fn square(&self) -> bool {
        self.facing % 6 == 0 && self.half == self.deep
    }

    /// (px, pz) in the building's own frame, thousandths of a unit.
    pub fn local(&self, px: i32, pz: i32) -> (i64, i64) {
        let (s, c) = trig(self.facing);
        let (dx, dz) = (i64::from(px) - i64::from(self.x), i64::from(pz) - i64::from(self.z));
        ((dx * c - dz * s) / 1000, (dx * s + dz * c) / 1000)
    }

    /// Back from the building's frame to the map.
    pub fn world(&self, lx: i64, lz: i64) -> (i32, i32) {
        let (s, c) = trig(self.facing);
        (
            (i64::from(self.x) + (lx * c + lz * s) / 1000) as i32,
            (i64::from(self.z) + (-lx * s + lz * c) / 1000) as i32,
        )
    }

    /// Whether (px, pz) lies inside the footprint grown by `pad`.
    pub fn contains(&self, px: i32, pz: i32, pad: i64) -> bool {
        let (lx, lz) = self.local(px, pz);
        lx.abs() < i64::from(self.half) + pad && lz.abs() < i64::from(self.deep) + pad
    }

    /// How far (px, pz) is outside the footprint, 0 inside; `contains` with
    /// a pad is `gap < pad`.
    pub fn gap(&self, px: i32, pz: i32) -> i64 {
        let (lx, lz) = self.local(px, pz);
        (lx.abs() - i64::from(self.half)).max(lz.abs() - i64::from(self.deep)).max(0)
    }

    /// Half-widths of the map-aligned box round the footprint, x and z.
    pub fn spans(&self) -> (i64, i64) {
        let (s, c) = trig(self.facing);
        let (w, d) = (i64::from(self.half), i64::from(self.deep));
        ((w * c.abs() + d * s.abs()) / 1000, (w * s.abs() + d * c.abs()) / 1000)
    }

    /// The longer of [`Self::spans`].
    pub fn extent(&self) -> i64 {
        let (x, z) = self.spans();
        x.max(z)
    }

    /// Two footprints share ground (touching edges is fine).
    pub fn overlaps(&self, o: &Footprint) -> bool {
        let (dx, dz) = (i64::from(o.x) - i64::from(self.x), i64::from(o.z) - i64::from(self.z));
        // Most are nowhere near.
        let far = 2 * (i64::from(self.half) + i64::from(self.deep) + i64::from(o.half) + i64::from(o.deep)) + 2000;
        if dx.abs().max(dz.abs()) > far {
            return false;
        }
        let axes = |f: u8| {
            let (s, c) = trig(f);
            [(c, -s), (s, c)]
        };
        let (a, b) = (axes(self.facing), axes(o.facing));
        let reach = |f: &Footprint, box_axes: &[(i64, i64); 2], (ux, uz): (i64, i64)| {
            box_axes
                .iter()
                .zip([f.half, f.deep])
                .map(|((ax, az), h)| (ax * ux + az * uz).abs() * i64::from(h))
                .sum::<i64>()
                / 1_000_000
        };
        for u in a.iter().chain(b.iter()) {
            let d = (dx * u.0 + dz * u.1).abs() / 1000;
            if d >= reach(self, &a, *u) + reach(o, &b, *u) {
                return false;
            }
        }
        true
    }

    /// Where a body of radius `r` at (px, pz) overlapping the footprint
    /// should go: out through each side, nearest first. Empty when clear.
    pub fn exits(&self, px: i32, pz: i32, r: i64) -> Vec<(i32, i32)> {
        let (lx, lz) = self.local(px, pz);
        if !self.contains(px, pz, r) {
            return Vec::new();
        }
        let (w, d) = (i64::from(self.half) + r + 60, i64::from(self.deep) + r + 60);
        let mut sides = [
            (w - lx, (w, lz)),
            (w + lx, (-w, lz)),
            (d - lz, (lx, d)),
            (d + lz, (lx, -d)),
        ];
        sides.sort_by_key(|s| s.0);
        sides.iter().map(|&(_, (x, z))| self.world(x, z)).collect()
    }
}

impl Footprint {
    /// A body at `at` is being pushed out to `out` while heading for `aim`.
    /// When it is driving into that wall (and `aim` is not this building),
    /// the step along the wall, `pace` long, toward the side `aim` is on,
    /// or the nearer corner when `aim` is straight through.
    pub fn slide(&self, at: (i32, i32), out: (i32, i32), aim: (i32, i32), r: i64, pace: i64) -> Option<(i32, i32)> {
        if self.contains(aim.0, aim.1, r) {
            return None;
        }
        let (lx, lz) = self.local(at.0, at.1);
        let (ox, oz) = self.local(out.0, out.1);
        let (tx, tz) = self.local(aim.0, aim.1);
        let along_z = (ox - lx).abs() >= (oz - lz).abs();
        let (push, want, there, here) = if along_z { (ox - lx, tx - lx, tz, lz) } else { (oz - lz, tz - lz, tx, lx) };
        if push * want >= 0 {
            return None;
        }
        // Past the end of this wall: go that way. Behind it: the nearer corner.
        let span = i64::from(if along_z { self.deep } else { self.half }) + r;
        let sign = if there.abs() >= span { there.signum() } else if here >= 0 { 1 } else { -1 };
        let (dx, dz) = if along_z { (0, sign * pace) } else { (sign * pace, 0) };
        let (s, c) = trig(self.facing);
        Some((((dx * c + dz * s) / 1000) as i32, ((-dx * s + dz * c) / 1000) as i32))
    }
}

/// Half-width of a building's footprint (0 for none) and whether units
/// walk over it (mines, wire, sandbags).
pub fn half_of(def: &serde_json::Value) -> i32 {
    (def["size"].as_f64().unwrap_or(0.0) * 1000.0).round() as i32
}

/// Half-width and half-depth; most buildings are square.
pub fn halves(def: &serde_json::Value) -> (i32, i32) {
    let half = half_of(def);
    (half, def["deep"].as_f64().map_or(half, |d| (d * 1000.0).round() as i32))
}

/// Whether (x, z) is within `pad` of the building's walls.
pub(crate) fn beside(b: &Entity, x: i32, z: i32, pad: i64) -> bool {
    let def = b.catalog_id.as_deref().and_then(|id| crate::data::GameCatalog::embedded().building(id));
    match def.filter(|d| d["deep"].is_number()) {
        Some(d) => Footprint::at(d, b.x, b.z, b.facing).gap(x, z) <= pad,
        None => {
            let r = def.and_then(|d| d["r"].as_f64()).unwrap_or(3.0);
            (i64::from(b.x) - i64::from(x)).abs().max((i64::from(b.z) - i64::from(z)).abs()) <= (r * 1000.0) as i64 + pad
        }
    }
}

/// The ground a building entity blocks, or `None` when it blocks none.
pub(crate) fn of(e: &Entity) -> Option<Footprint> {
    if e.kind != EntityKind::Building {
        return None;
    }
    let (half, deep) = size(e).filter(|s| s.2).map(|s| (s.0, s.1))?;
    Some(Footprint { x: e.x, z: e.z, half, deep, facing: e.facing % FACINGS })
}

/// The ground a building stands on, blocked or not.
pub(super) fn under(e: &Entity) -> Footprint {
    let (half, deep, _) = size(e).unwrap_or_default();
    Footprint { x: e.x, z: e.z, half, deep, facing: e.facing % FACINGS }
}

/// [`halves`] of a building and whether it is in the way.
fn size(e: &Entity) -> Option<(i32, i32, bool)> {
    crate::data::numbered(e.catalog_id.as_deref()?, true, &e.def_at).map(|n| sizes().0[n])
}

/// Sizes of all there is, read once, and the largest half-width and
/// half-depth together.
fn sizes() -> &'static (Vec<(i32, i32, bool)>, i32) {
    static SIZES: std::sync::OnceLock<(Vec<(i32, i32, bool)>, i32)> = std::sync::OnceLock::new();
    SIZES.get_or_init(|| {
        let of = |d: &serde_json::Value| {
            let (half, deep) = halves(d);
            // Inflatable decoys are driven around, not into.
            (half, deep, !json_truthy(&d["soft"]) && !json_truthy(&d["bait"]) && half > 0)
        };
        let all: Vec<_> = crate::data::defined().map(of).collect();
        let most = all.iter().map(|s| s.0 + s.1).max().unwrap_or(0);
        (all, most)
    })
}

/// The first building whose ground `foot` shares.
pub(super) fn overlapped<'a>(foot: &Footprint, mut entities: impl Iterator<Item = &'a Entity>) -> Option<&'a Entity> {
    // Most are nowhere near.
    let far = 2 * (foot.half + foot.deep + sizes().1).unsigned_abs() + 2000;
    entities.find(|e| e.kind == EntityKind::Building && e.x.abs_diff(foot.x) <= far && e.z.abs_diff(foot.z) <= far && foot.overlaps(&under(e)))
}

/// Ground units feel buildings; aircraft and ships do not.
fn grounded(e: &Entity) -> bool {
    e.kind == EntityKind::Unit
        && e.inside.is_none()
        && !e.parked
        && e.hp > 0
        && e.spec.class != UnitClass::Aircraft
        && !super::aircraft::airborne(e)
        && !super::naval::is_naval(e)
}

/// Side of the squares footprints are looked up by.
const B: i64 = 8000;

type Near = std::rc::Rc<crate::data::Quick<(i64, i64), Vec<usize>>>;

thread_local! {
    static LAST_NEAR: std::cell::RefCell<Option<(Vec<Footprint>, Near)>> = const { std::cell::RefCell::new(None) };
}

/// Footprints by the squares their boxes touch. Kept from tick to tick, as
/// long as nothing is built or falls.
fn near_grid(feet: &[Footprint]) -> Near {
    LAST_NEAR.with(|last| {
        let mut last = last.borrow_mut();
        if let Some((stood, grid)) = last.as_ref() {
            if stood == feet {
                return grid.clone();
            }
        }
        let mut grid: crate::data::Quick<(i64, i64), Vec<usize>> = Default::default();
        for (i, f) in feet.iter().enumerate() {
            let e = f.extent() + 3000;
            let (x0, x1) = ((i64::from(f.x) - e).div_euclid(B), (i64::from(f.x) + e).div_euclid(B));
            let (z0, z1) = ((i64::from(f.z) - e).div_euclid(B), (i64::from(f.z) + e).div_euclid(B));
            for bx in x0..=x1 {
                for bz in z0..=z1 {
                    grid.entry((bx, bz)).or_default().push(i);
                }
            }
        }
        let grid = Near::new(grid);
        *last = Some((feet.to_vec(), grid.clone()));
        grid
    })
}

impl Game {
    /// Every tick: no ground unit stands under a building or in the walls of
    /// a site. A unit whose body pokes into a footprint steps out through the
    /// nearest side that has open ground, and a move order that ends inside
    /// one ends at its edge instead, so nobody parks under a roof.
    pub(super) fn keep_off_buildings(&mut self) {
        let Some(t) = self.terrain.as_ref() else {
            return;
        };
        let mut feet: Vec<Footprint> = self.entities.values().filter_map(of).collect();
        let built = feet.len();
        feet.extend(&t.walls);
        if feet.is_empty() {
            return;
        }
        let grid = near_grid(&feet);
        // What Orlov's tanks drive at is no place to go round.
        let rolls = self.rollers();
        let walls: Vec<super::EntityId> = if rolls.contains(&true) { self.entities.values().filter(|e| of(e).is_some()).map(|e| e.id).collect() } else { Vec::new() };
        let rams = |e: &Entity, i: usize| {
            rolls[e.owner] && walls.get(i).map(|w| &self.entities[w]).is_some_and(|w| self.players[w.owner].team != self.players[e.owner].team && super::edges::armor::rams(e, w))
        };
        let near = |x: i32, z: i32| -> &[usize] {
            grid.get(&(i64::from(x).div_euclid(B), i64::from(z).div_euclid(B)))
                .map_or(&[], |v| v.as_slice())
        };
        let open = |x: i32, z: i32, foot: crate::terrain::Foot, r: i64, skip: usize| {
            let (cx, cz) = t.world_cell(x, z);
            t.walkable_cell(cx, cz, foot)
                && near(x, z)
                    .iter()
                    .all(|&j| j == skip || !feet[j].contains(x, z, r - 100))
        };
        let mut moves: Vec<(super::EntityId, Option<(i32, i32)>, Option<(i32, i32)>, Option<(i32, i32)>)> = Vec::new();
        for e in self.entities.values().filter(|e| grounded(e)) {
            let r = super::motion::radius(e) * 85 / 100;
            let foot = super::commandos::foot_of(e);
            let mut to = None;
            let goal = match e.order {
                super::Order::Move { x, z } | super::Order::AttackMove { x, z } => Some((x, z)),
                _ => None,
            };
            let mut slide = None;
            // The walls of a site overlap: the way out of one may lead into
            // the next.
            let way = near(e.x, e.z)
                .iter()
                .filter(|&&i| feet[i].contains(e.x, e.z, r))
                .find_map(|&i| Some((i, feet[i].exits(e.x, e.z, r).into_iter().find(|&(x, z)| open(x, z, foot, r, i))?)));
            if let Some((i, out)) = way {
                to = Some(out);
                // Driving at the wall: slide along it toward the corner on
                // the way, so being pushed straight back is not a standstill.
                let aim = e.path.get(e.path_index).copied().or(goal);
                if let Some(aim) = aim.filter(|_| !rams(e, i)) {
                    let pace = i64::from(e.spec.speed_milli) / i64::from(super::TICKS_PER_SECOND);
                    slide = feet[i]
                        .slide((e.x, e.z), out, aim, r, pace)
                        .filter(|&(dx, dz)| open(out.0 + dx, out.1 + dz, foot, r, i));
                }
            }
            // Orders that end under a roof end at its edge.
            let mut regoal = None;
            if let Some((gx, gz)) = goal {
                if let Some(&i) = near(gx, gz).iter().find(|&&i| feet[i].contains(gx, gz, r) && !rams(e, i)) {
                    let mut sides = feet[i].exits(gx, gz, r + 200);
                    if i >= built {
                        // Sent to a site: up to it, not round to its far side.
                        sides = near(gx, gz).iter().filter(|&&i| i >= built).flat_map(|&i| feet[i].exits(gx, gz, r + 200)).collect();
                        let far = |a: (i32, i32), b: (i32, i32)| super::isqrt(super::distance_sq(a.0, a.1, b.0, b.1) as u64);
                        sides.sort_by_key(|&s| far(s, (gx, gz)) * 3 + far(s, (e.x, e.z)));
                    }
                    regoal = sides.into_iter().find(|&(x, z)| open(x, z, foot, r, usize::MAX));
                }
            }
            if to.is_some() || regoal.is_some() {
                moves.push((e.id, to, regoal, slide));
            }
        }
        for (id, to, regoal, slide) in moves {
            let Some(e) = self.entities.get_mut(&id) else {
                continue;
            };
            if let Some((x, z)) = to {
                // A firm step, not a teleport: at most 0.6 m a tick.
                let (dx, dz) = (i64::from(x - e.x), i64::from(z - e.z));
                let l = super::isqrt((dx * dx + dz * dz) as u64).max(1) as i64;
                let k = l.min(600);
                e.x += (dx * k / l) as i32;
                e.z += (dz * k / l) as i32;
                if let Some((sx, sz)) = slide {
                    e.x += sx;
                    e.z += sz;
                }
            }
            if let Some((x, z)) = regoal {
                match &mut e.order {
                    super::Order::Move { x: gx, z: gz } | super::Order::AttackMove { x: gx, z: gz } => {
                        (*gx, *gz) = (x, z);
                    }
                    _ => {}
                }
                e.path.clear();
                e.path_index = 0;
                e.path_target = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trig_is_a_unit_circle() {
        for f in 0..FACINGS {
            let (s, c) = trig(f);
            let n = s * s + c * c;
            assert!((n - 1_000_000).abs() < 2_000, "{f}: {s} {c}");
        }
        assert_eq!(trig(6), (1000, 0));
        assert_eq!(trig(12), (0, -1000));
    }

    #[test]
    fn square_overlap_matches_box_rule() {
        let a = Footprint::new(0, 0, 4000, 0);
        assert!(a.overlaps(&Footprint::new(7999, 0, 4000, 6)));
        assert!(!a.overlaps(&Footprint::new(8000, 0, 4000, 0)));
        assert!(!a.overlaps(&Footprint::new(8000, 3000, 4000, 12)));
        // Turned 45 degrees the corner reaches 5.66 out.
        assert!(a.overlaps(&Footprint::new(9000, 0, 4000, 3)));
        assert!(!a.overlaps(&Footprint::new(9700, 0, 4000, 3)));
    }

    #[test]
    fn exits_leave_the_square() {
        let f = Footprint::new(1000, 2000, 4000, 2);
        for (x, z) in f.exits(1500, 2500, 1500) {
            assert!(!f.contains(x, z, 1500), "{x} {z}");
        }
        assert_eq!(facing_toward(0, 1), 0);
        assert_eq!(facing_toward(1, 0), 6);
        assert_eq!(facing_toward(-1, -1), 15);
    }
}
