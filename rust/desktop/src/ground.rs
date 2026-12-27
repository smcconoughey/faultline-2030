//! The battlefield's ground as the match changes it: building pads graded
//! flat, trees knocked down by blasts or pushed over and dragged off by
//! dozers, rock broken up. The sim owns the heights and blocker codes
//! (`TerrainMap`); this mirrors them into the terrain mesh and the static
//! scenery buffer, and animates trees as they come down.
use crate::view3d::Inst;
use faultline_core::terrain::{Fall, FELLED, FOREST};
use glam::{Mat4, Quat, Vec3};
use std::collections::BTreeMap;

/// The sim's ground at one revision.
pub struct Ground {
    pub rev: u32,
    pub tick: u64,
    pub heights: Vec<f32>,
    pub blockers: Vec<u8>,
    pub fallen: BTreeMap<u32, Fall>,
}

impl Ground {
    pub fn of(t: &faultline_core::terrain::TerrainMap, tick: u64) -> Self {
        Self {
            rev: t.revision,
            tick,
            heights: t.heights().to_vec(),
            blockers: t.blockers().to_vec(),
            fallen: t.fallen.clone(),
        }
    }
}

/// What a scenery instance is, for keeping it on the ground as it changes.
#[derive(Clone, Copy)]
pub enum Meta {
    /// Part of tree `n` of the map.
    Tree(u32),
    /// A boulder on a cell: broken up with it.
    Rock(u32),
    /// Rides the ground up and down (ground cover, clutter, civilian
    /// buildings).
    Shift,
    /// Stays put (bridge piers and ramps).
    Fixed,
    /// A bridge span bay over deck cell `n`: falls with the bridge.
    Bay(u32),
}

/// A tree as placed: where it stands and how it is scaled and turned.
#[derive(Clone)]
pub struct Tree {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub s: f32,
    pub sy: f32,
    pub rot: f32,
    pub cell: u32,
    /// Instances of its parts in the packed scenery buffer.
    pub insts: Vec<u32>,
}

/// How a tree is standing.
#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Standing,
    /// Lying where it fell, `dir` the way it went down.
    Down {
        dir: (f32, f32),
    },
    /// Dragged away.
    Gone,
}

/// Seconds a blasted tree takes to hit the ground.
const FALL: f32 = 1.3;
/// Seconds a dozed tree takes to go over and be dragged under.
const DOZE: f32 = 1.8;
/// How far over a fallen tree lies (it rests on its branches).
const LIE: f32 = 1.45;

fn dir_of(f: &Fall) -> (f32, f32) {
    let (x, z) = (f.dx as f32, f.dz as f32);
    let l = (x * x + z * z).sqrt();
    if l < 1e-3 {
        (1.0, 0.0)
    } else {
        (x / l, z / l)
    }
}

/// A cell's tree pose in a ground state.
pub fn pose(g: &Ground, cell: u32) -> Pose {
    match (g.blockers.get(cell as usize), g.fallen.get(&cell)) {
        (_, Some(f)) if f.gone => Pose::Gone,
        (Some(&FELLED), Some(f)) => Pose::Down { dir: dir_of(f) },
        (Some(&FOREST), _) | (None, _) => Pose::Standing,
        // Cleared some other way (shouldn't happen): gone.
        _ => Pose::Gone,
    }
}

/// The matrix of tree `t` tipped `angle` radians over toward `dir`, sunk
/// `sink` metres and scaled by `k`.
pub fn tree_matrix(t: &Tree, angle: f32, dir: (f32, f32), sink: f32, k: f32) -> Mat4 {
    let base = Mat4::from_scale_rotation_translation(
        Vec3::new(t.s * k, t.s * t.sy * k, t.s * k),
        Quat::from_rotation_y(t.rot),
        Vec3::ZERO,
    );
    let tip = if angle.abs() > 1e-4 {
        // Turn the trunk's up toward dir: about up x dir.
        let axis = Vec3::new(dir.1, 0.0, -dir.0).normalize_or_zero();
        if axis == Vec3::ZERO {
            Quat::IDENTITY
        } else {
            Quat::from_axis_angle(axis, angle)
        }
    } else {
        Quat::IDENTITY
    };
    Mat4::from_translation(Vec3::new(t.x, t.y - 0.1 - sink, t.z)) * Mat4::from_quat(tip) * base
}

/// A tree's matrix `age` seconds into going from `from` to `to` (a huge
/// age is the end state).
pub fn animate(t: &Tree, from: Pose, to: Pose, age: f32) -> Mat4 {
    let ease_in = |k: f32| k.clamp(0.0, 1.0).powi(2);
    match (from, to) {
        (_, Pose::Standing) => tree_matrix(t, 0.0, (1.0, 0.0), 0.0, 1.0),
        (Pose::Standing, Pose::Down { dir }) => {
            // Topples faster and faster, a small bounce as it lands.
            let k = age / FALL;
            let a = if k < 1.0 {
                ease_in(k) * LIE
            } else {
                LIE - ((k - 1.0) * 9.0).sin().abs() * 0.06 * (-(k - 1.0) * 5.0).exp()
            };
            tree_matrix(t, a, dir, 0.0, 1.0)
        }
        (Pose::Down { dir }, Pose::Down { .. }) => tree_matrix(t, LIE, dir, 0.0, 1.0),
        (Pose::Standing, Pose::Gone) => {
            // Pushed over by the blade, then dragged down and away.
            let dir = (t.rot.sin(), t.rot.cos());
            let k = age / DOZE;
            if k >= 1.0 {
                return Mat4::ZERO;
            }
            let a = ease_in(k * 2.0) * LIE;
            let sink = (k - 0.5).max(0.0) * 4.0;
            tree_matrix(t, a, dir, sink, 1.0 - (k - 0.5).max(0.0) * 1.4)
        }
        (Pose::Down { dir }, Pose::Gone) => {
            let k = age / (DOZE * 0.6);
            if k >= 1.0 {
                return Mat4::ZERO;
            }
            tree_matrix(t, LIE, dir, k * 2.0, 1.0 - k * 0.7)
        }
        (Pose::Gone, _) => Mat4::ZERO,
    }
}

/// Like [`animate`], with the tree's way down when it was dozed (the sim
/// knows which way the blade pushed).
pub fn animate_fall(t: &Tree, from: Pose, to: Pose, fall: Option<&Fall>, age: f32) -> Mat4 {
    if let (Pose::Standing, Pose::Gone, Some(f)) = (from, to, fall) {
        let dir = dir_of(f);
        let k = age / DOZE;
        if k >= 1.0 {
            return Mat4::ZERO;
        }
        let a = (k * 2.0).clamp(0.0, 1.0).powi(2) * LIE;
        let sink = (k - 0.5).max(0.0) * 4.0;
        return tree_matrix(t, a, dir, sink, 1.0 - (k - 0.5).max(0.0) * 1.4);
    }
    animate(t, from, to, age)
}

/// Bilinear height of a vertex grid (v x v, 2 m cells, centred).
pub fn sample(h: &[f32], v: usize, half: f32, x: f32, z: f32) -> f32 {
    let n = v - 1;
    let fx = ((x + half) / 2.0).clamp(0.0, n as f32 - 0.001);
    let fz = ((z + half) / 2.0).clamp(0.0, n as f32 - 0.001);
    let (ix, iz) = (fx as usize, fz as usize);
    let (u, w) = (fx - ix as f32, fz - iz as f32);
    let i = iz * v + ix;
    let a = h[i] + (h[i + 1] - h[i]) * u;
    let b = h[i + v] + (h[i + v + 1] - h[i + v]) * u;
    a + (b - a) * w
}

/// Tint a fallen tree's foliage a little toward dead brown.
pub fn wilt(inst: &mut Inst, k: f32) {
    let brown = [0.42, 0.33, 0.18, inst.dust[3]];
    for c in 0..3 {
        inst.dust[c] += (brown[c] - inst.dust[c]) * k;
    }
}

/// FL_GROUND developer hook (screenshots): `slope` puts a barracks on the
/// steepest ground near seat `me`'s base it fits on, `clear` sends a dozer
/// into the nearest wood, `bomb` drops a 6 m blast on the next one along.
/// Returns where to put the camera.
pub fn dev_hook(g: &mut faultline_core::Game, me: usize, what: &str) -> Option<(f32, f32)> {
    use faultline_core::{Command, DamageKind, GameEvent};
    let (sx, sz) = g.starts.get(me).copied()?;
    let t = g.terrain.as_ref()?.clone();
    let fk = g.players[me].faction.key().to_owned();
    let cat = faultline_core::data::GameCatalog::embedded();
    let d2 = |x: i32, z: i32| i64::from(x - sx).pow(2) + i64::from(z - sz).pow(2);
    // Woods with open ground to the west, nearest the base first.
    let mut woods: Vec<(i64, i32, i32)> = Vec::new();
    for cz in 0..t.n as i32 {
        for cx in 0..t.n as i32 {
            if t.blocker(cx as usize, cz as usize) == Some(FOREST)
                && (1..=4).all(|k| t.walkable_cell(cx - k, cz, false))
            {
                let (x, z) = t.cell_center(cx, cz);
                // Count trees round it: a stand, not a lone tree.
                let n = (-3..=3)
                    .flat_map(|a| (-3..=3).map(move |b| (a, b)))
                    .filter(|&(a, b)| {
                        t.blocker((cx + a) as usize, (cz + b) as usize) == Some(FOREST)
                    })
                    .count();
                if n >= 9 {
                    woods.push((d2(x, z), x, z));
                }
            }
        }
    }
    woods.sort();
    g.players[me].credits += 100_000;
    let mut cam = None;
    for w in what.split(',') {
        match w {
            "slope" | "slope-raw" => {
                let id = format!("{fk}_barracks");
                let def = cat.building(&id)?;
                let mut best: Option<(f32, i32, i32)> = None;
                for cz in 4..t.n as i32 - 4 {
                    for cx in 4..t.n as i32 - 4 {
                        let (x, z) = t.cell_center(cx, cz);
                        let (x, z) = (x / 2000 * 2000, z / 2000 * 2000);
                        if d2(x, z) > 160_000i64.pow(2)
                            || g.placement_facing(def, x, z, 0).is_none()
                        {
                            continue;
                        }
                        let (lo, hi) = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).fold(
                            (f32::MAX, f32::MIN),
                            |(lo, hi), (a, b)| {
                                let h = t.height_at(x + a * 2000, z + b * 2000) as f32;
                                (lo.min(h), hi.max(h))
                            },
                        );
                        if best.is_none_or(|(bf, ..)| hi - lo > bf) {
                            best = Some((hi - lo, x, z));
                        }
                    }
                }
                let (fall, x, z) = best?;
                eprintln!("FL_GROUND slope: barracks at {x},{z} on ground falling {fall:.2} m");
                let before = g.terrain.clone();
                g.command(me, Command::SpawnCatalogUnit { unit_id: id, x, z })
                    .ok();
                if w == "slope-raw" {
                    // As it used to be: the slope left as it was (before/after shots).
                    if let (Some(mut t), Some(now)) = (before, g.terrain.as_ref()) {
                        t.revision = now.revision.wrapping_add(1);
                        g.terrain = Some(t);
                    }
                }
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            "clear" => {
                let (_, x, z) = *woods.first()?;
                let builder = g.players[me].faction.key();
                let bid = cat
                    .faction(builder)
                    .and_then(|f| f["builder"].as_str())
                    .unwrap_or("c_dozer")
                    .to_owned();
                g.command(
                    me,
                    Command::SpawnCatalogUnit {
                        unit_id: bid,
                        x: x - 7000,
                        z,
                    },
                )
                .ok();
                let id = *g.entities.keys().max()?;
                g.command(
                    me,
                    Command::Clear {
                        ids: vec![id],
                        x: x + 2000,
                        z,
                    },
                )
                .ok();
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            // Two warships on their way through the Panama locks, one each way.
            "ships" => {
                let at = |a: f64, c: f64| (((a + c) / std::f64::consts::SQRT_2 * 1000.0) as i32, ((a - c) / std::f64::consts::SQRT_2 * 1000.0) as i32);
                for (id, from, to) in [("c_burke", (415.0, 0.0), (200.0, 20.0)), ("c_mkvi", (210.0, 0.0), (430.0, 10.0))] {
                    let ((x, z), (gx, gz)) = (at(from.0, from.1), at(to.0, to.1));
                    g.command(me, Command::SpawnCatalogUnit { unit_id: id.into(), x, z }).ok();
                    let ship = *g.entities.keys().max()?;
                    let r = g.command(me, Command::Move { ids: vec![ship], x: gx, z: gz });
                    eprintln!("FL_GROUND ships: {id} at {x},{z}: {r:?}");
                }
                let (x, z) = at(383.0, 0.0);
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            // Every second house of downtown Panama City a ruin.
            "raze" => {
                let (x, z) = (330_000, 150_000);
                for s in g.civ.iter_mut().filter(|s| s.site % 2 == 0) {
                    s.ruined |= s.vacant.as_ref().is_some_and(|e| (e.x - x).abs().max((e.z - z).abs()) < 90_000);
                }
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            // A barracks ordered right in the wood, or only the look of the place.
            "wild" | "ghost" => {
                let id = format!("{fk}_barracks");
                let def = cat.building(&id)?;
                let (x, z) = woods.iter().map(|w| (w.1 / 2000 * 2000, w.2 / 2000 * 2000)).find(|&(x, z)| g.placement_facing(def, x, z, 0).is_none() && g.placement_rough(def, x, z, 0).is_some())?;
                if w == "wild" {
                    let dozer = cat.faction(&fk).and_then(|f| f["builder"].as_str()).unwrap_or("c_dozer").to_owned();
                    g.command(me, Command::SpawnCatalogUnit { unit_id: dozer, x: x - 12000, z }).ok();
                    let builder = *g.entities.keys().max()?;
                    let r = g.command(me, Command::Construct { builders: vec![builder], building_id: id, x, z, rot: 0 });
                    eprintln!("FL_GROUND wild: barracks in the wood at {x},{z}: {r:?}");
                }
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            "bomb" => {
                let (_, x, z) = *woods.iter().find(|w| {
                    woods.first().is_none_or(|f| {
                        i64::from(w.1 - f.1).pow(2) + i64::from(w.2 - f.2).pow(2) > 30_000i64.pow(2)
                    })
                })?;
                let from = g.events.len();
                g.events.push(GameEvent::Blast {
                    at: (x + 3000, z),
                    r: 6000,
                    kind: DamageKind::Bomb,
                });
                g.fell_trees(from);
                cam = Some((x as f32 / 1000.0, z as f32 / 1000.0));
            }
            _ => {}
        }
    }
    cam
}
