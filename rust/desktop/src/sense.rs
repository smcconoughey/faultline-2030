//! What sensors see, drawn quietly over the battlefield: the cone a thermal
//! sight looks down, the turning beam of a radar and the shadows it leaves
//! behind, frozen where something was at the last sweep and fading until the
//! next. The rules are in the core's `theater.rs`.
use crate::assets3d::Models;
use crate::view3d::{Draw, Inst};
use crate::world::View;
use crate::theme;
use eframe::egui;
use faultline_core::theater::{jams, radar, FADE, SWEEP};
use faultline_core::{EntityId, Faction, Game};
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;

pub const CONES: usize = 24;
pub const BEAMS: usize = 6;
use crate::cull::CELLS;

/// For the shaders: how many of each, then two rows for every cone (where,
/// reach, strength; which way) and every beam (the same with its angle).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sensed {
    pub n: [f32; 4],
    pub cones: [[f32; 4]; CONES],
    pub ways: [[f32; 4]; CONES],
    pub beams: [[f32; 4]; BEAMS],
    pub turns: [[f32; 4]; BEAMS],
    /// Which of them reach where: the corner of a square over them all, cells to
    /// the metre, and a bit for each in every cell, beams after the cones.
    pub at: [f32; 4],
    pub cells: [[u32; 4]; CELLS * CELLS / 4],
}

impl Default for Sensed {
    fn default() -> Self {
        bytemuck::Zeroable::zeroed()
    }
}

impl Sensed {
    /// So a pixel goes through the few near it and not all.
    fn sort(&mut self) {
        let cones = (0..self.n[0] as usize).map(|i| (i, self.cones[i], Some(Vec2::new(self.ways[i][0], self.ways[i][1]))));
        let beams = (0..self.n[1] as usize).map(|i| (CONES + i, self.beams[i], None));
        let all: Vec<_> = cones.chain(beams).map(|(bit, a, way)| (bit, Vec2::new(a[0], a[1]), a[2] + 1.6, way)).collect();
        if all.is_empty() {
            return;
        }
        let low = all.iter().fold(Vec2::MAX, |m, a| m.min(a.1 - a.2));
        let far = all.iter().fold(Vec2::MIN, |m, a| m.max(a.1 + a.2));
        let size = ((far - low).max_element() / CELLS as f32).max(0.1);
        // From the middle of a cell to its corner, and a little over.
        let half = size * 0.71 + 0.05;
        for (bit, p, r, way) in all {
            for k in 0..CELLS * CELLS {
                let d = low + (Vec2::new((k % CELLS) as f32, (k / CELLS) as f32) + 0.5) * size - p;
                // The shader's cones end 31.8 degrees to either side.
                let beside = way.map_or(0.0, |w| d.perp_dot(w).abs() * 0.85 - d.dot(w) * 0.5268);
                if d.length() < r + half && beside < half {
                    self.cells[k / 4][k % 4] |= 1 << bit;
                }
            }
        }
        self.at = [low.x, low.y, 1.0 / size, 0.0];
    }
}

/// Cones ease from one look to the next: (direction, strength).
#[derive(Default)]
pub struct Sense {
    cones: HashMap<EntityId, (Vec2, f32)>,
    /// How dark or thick it is, 0 to 1.
    pub need: f32,
}

/// How much the dark and the weather take from the eyes, 0 to 1.
pub fn need(g: &Game) -> f32 {
    if !g.theater.on {
        return 0.0;
    }
    ((100 - g.theater.left(g.tick)[0]) as f32 / 38.0).clamp(0.0, 1.0)
}

impl Sense {
    pub fn frame(&mut self, m: &MatchView, views: &HashMap<EntityId, View>, dt: f32) -> Sensed {
        let g = m.g;
        self.need += (need(g) - self.need) * (dt * 2.0).min(1.0);
        let mut out = Sensed::default();
        if !g.theater.on || m.team == u8::MAX {
            return out;
        }
        let ours = |id: &EntityId| g.entities.get(id).filter(|e| g.players[e.owner].team == m.team);
        // Whoever is selected shows his; in the dark the rest do too, fainter.
        let mut want: Vec<(EntityId, f32, f32, Vec2)> = Vec::new();
        for id in g.theater.gaze.keys() {
            let Some(e) = ours(id) else { continue };
            // Those in a house have no body of their own to draw.
            let spot = views.get(id).filter(|_| e.inside.is_none()).map_or(Vec2::new(e.x as f32, e.z as f32) / 1000.0, |v| v.spot());
            let picked = m.sel.contains(id) || e.inside.is_some_and(|c| m.sel.contains(&c));
            let k = if picked { 0.55 + 0.45 * self.need } else if e.owner == m.me { 0.34 * self.need } else { 0.18 * self.need };
            let d = spot.distance(m.look);
            if k > 0.02 && d < m.far {
                want.push((*id, k, if picked { d * 0.2 } else { d }, spot));
            }
        }
        want.sort_by(|a, b| a.2.total_cmp(&b.2));
        want.truncate(CONES);
        self.cones.retain(|id, _| want.iter().any(|w| w.0 == *id));
        for (i, (id, k, _, at)) in want.iter().enumerate() {
            let gaze = &g.theater.gaze[id];
            let to = Vec2::new(gaze.look.0 as f32, gaze.look.1 as f32).normalize_or(Vec2::Y);
            let c = self.cones.entry(*id).or_insert((to, 0.0));
            c.0 = c.0.lerp(to, (dt * 5.0).min(1.0)).normalize_or(to);
            c.1 += (k - c.1) * (dt * 4.0).min(1.0);
            out.cones[i] = [at.x, at.y, gaze.reach as f32 / 1000.0, c.1];
            out.ways[i] = [c.0.x, c.0.y, 0.0, 0.0];
        }
        let mut b = 0;
        for id in m.sel {
            let Some(e) = ours(id).filter(|e| g.radiates(e)) else { continue };
            let (ground, air) = e.catalog_id.as_deref().map_or((0, 0), radar);
            if ground.max(air) == 0 || b == BEAMS {
                continue;
            }
            let at = Vec2::new(e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let at = views.get(id).map_or(at, |v| v.spot());
            // Each at its own moment, the way the rules sweep.
            let turn = (g.tick as f32 / SWEEP as f32 + *id as f32 * 8.0 / SWEEP as f32).fract();
            out.beams[b] = [at.x, at.y, ground.max(air) as f32 / 1000.0, 1.0];
            out.turns[b] = [turn * std::f32::consts::TAU, 0.0, 0.0, 0.0];
            b += 1;
        }
        out.n = [want.len() as f32, b as f32, self.need, 0.0];
        out.sort();
        out
    }
}

/// What the overlay needs of a match.
pub struct MatchView<'a> {
    pub g: &'a Game,
    pub team: u8,
    pub me: usize,
    pub sel: &'a [EntityId],
    pub look: Vec2,
    pub far: f32,
}

/// The shadows our radars left: each the shape of what was there, where it was.
pub fn echoes(g: &Game, team: u8, models: &Models, y: impl Fn(f32, f32) -> f32, out: &mut Vec<Draw>, push: impl Fn(&mut Vec<Draw>, &crate::assets3d::Model, Mat4, Inst)) {
    for c in g.theater.echoes.iter().filter(|c| c.team == team) {
        let Some(mi) = models.get(&format!("u:{}", c.what)) else { continue };
        let (x, z) = (c.x as f32 / 1000.0, c.z as f32 / 1000.0);
        // Seen with our own eyes meanwhile.
        if g.entities.get(&c.who).is_some_and(|e| g.sees(team, e)) {
            continue;
        }
        let left = 1.0 - g.tick.saturating_sub(c.tick) as f32 / FADE as f32;
        let up = faultline_core::data::GameCatalog::embedded().unit(&c.what).filter(|d| d["fly"].as_bool() == Some(true)).map_or(0.0, |d| crate::cat::n(d, "alt") as f32 * 0.8);
        let base = Mat4::from_translation(Vec3::new(x, y(x, z) + up + 0.05, z)) * Mat4::from_rotation_y((c.dir.0 as f32).atan2(c.dir.1 as f32));
        let mut inst = Inst::new(Mat4::IDENTITY);
        inst.dust[3] = 2.0 + left.clamp(0.0, 1.0).powf(0.7);
        push(out, &models.list[mi], base, inst);
    }
}

/// A body in a thermal sight glows a little: `parts` again, in heat.
pub fn heat(parts: &[Draw], k: f32, out: &mut Vec<Draw>) {
    out.extend(parts.iter().map(|d| {
        let mut inst = d.inst;
        (inst.tint, inst.dust[3]) = ([1.0; 4], k.clamp(0.01, 1.0));
        inst.tint[3] = 0.0;
        Draw { part: d.part, inst }
    }));
}

/// What our radars found out of everyone's sight, on the minimap: small dots
/// that fade until the next sweep.
pub fn blips(g: &Game, team: u8, p: &egui::Painter, to: impl Fn(i32, i32) -> egui::Pos2) {
    for c in g.theater.echoes.iter().filter(|c| c.team == team) {
        if g.entities.get(&c.who).is_some_and(|e| g.sees(team, e)) {
            continue;
        }
        let left = 1.0 - g.tick.saturating_sub(c.tick) as f32 / FADE as f32;
        p.circle_filled(to(c.x, c.z), 1.8, egui::Color32::from_rgba_unmultiplied(150, 236, 244, (190.0 * left.clamp(0.0, 1.0)) as u8));
    }
}

/// Where a radar shadow lies under the pointer.
pub fn echo_at(g: &Game, team: u8, x: i32, z: i32) -> Option<(i32, i32)> {
    let d = |c: &faultline_core::theater::Echo| (i64::from(c.x) - i64::from(x)).pow(2) + (i64::from(c.z) - i64::from(z)).pow(2);
    let c = g.theater.echoes.iter().filter(|c| c.team == team && d(c) < 3500i64.pow(2)).min_by_key(|c| d(c))?;
    Some((c.x, c.z))
}

/// The cones of the selected on the minimap, once it is dark: `to` puts a place on it.
pub fn wedges(g: &Game, team: u8, sel: &[EntityId], p: &egui::Painter, to: impl Fn(i32, i32) -> egui::Pos2) {
    let k = need(g);
    if k < 0.1 {
        return;
    }
    for id in sel.iter().take(CONES) {
        let Some(gaze) = g.theater.gaze.get(id) else { continue };
        let Some(e) = g.entities.get(id).filter(|e| g.players[e.owner].team == team) else { continue };
        let turn = (gaze.look.0 as f32).atan2(gaze.look.1 as f32);
        let edge = (-3..=3).map(|k| {
            let a = turn + k as f32 * 0.476 / 3.0;
            to(e.x + (a.sin() * gaze.reach as f32) as i32, e.z + (a.cos() * gaze.reach as f32) as i32)
        });
        let pts: Vec<egui::Pos2> = std::iter::once(to(e.x, e.z)).chain(edge).collect();
        p.add(egui::Shape::convex_polygon(pts, egui::Color32::from_rgba_unmultiplied(150, 236, 244, (44.0 * k) as u8), egui::Stroke::NONE));
    }
}

/// What a unit or building card says about its sensors.
pub fn says(nation: &str, id: &str) -> Vec<String> {
    use faultline_core::theater::{sneaks, thermal};
    let m = |v: i64| v / 1000;
    let mut out = Vec::new();
    if thermal(id) > 0 {
        out.push(format!("Thermal {}", m(thermal(id))));
    }
    match radar(id) {
        (0, 0) => {}
        (g, 0) => out.push(format!("Ground radar {}", m(g))),
        (0, a) => out.push(format!("Air radar {}", m(a))),
        (g, a) => out.push(format!("Radar {}, air {}", m(g), m(a))),
    }
    if jams(id) > 0 {
        out.push(format!("Jams radar {}", m(jams(id))));
    }
    if sneaks(id) > 0 {
        out.push(format!("Unseen in the dark beyond {}", m(sneaks(id))));
    }
    if faultline_core::sim::waters::afloat(id) {
        out.push("Swims through flooded ground".into());
    }
    if let Some(k) = Faction::from_key(nation).and_then(|f| faultline_core::sim::craft::kind_of(f, id)) {
        out.push(faultline_core::sim::craft::words(k).0.into());
    }
    out
}

/// The hour and the weather for the top bar: what it is, how long, what it means.
pub fn sky(g: &Game, me: usize) -> Option<(String, bool, String)> {
    let t = &g.theater;
    let at = |ticks: u64| theme::clock(ticks as f64 / f64::from(faultline_core::TICKS_PER_SECOND));
    let left = t.left(g.tick);
    let sees = format!("Sight now: eyes {} %, drones {} %, thermal {} %, radar {} %.", left[0], left[1], left[2], left[3]);
    let sneaks = |f: Faction| matches!(f, Faction::Ashfall | Faction::Korea);
    let own = g.players.get(me);
    let hint = if own.is_some_and(|p| sneaks(p.faction)) {
        " Your men go unseen in it until someone comes close or has a thermal sight. Far from guards your attacks are reported late."
    } else {
        " Some armies slip past plain eyes in it. Post a thermal sight or a tower at every edge of your base."
    };
    if let Some(f) = t.fronts.iter().find(|f| f.from <= g.tick && g.tick < f.until) {
        return Some((format!("{} {}", f.sky.name(), at(f.until - g.tick)), true, format!("{} {sees}{hint}", crate::storms::means(g, f.sky))));
    }
    if let Some(f) = t.fronts.iter().find(|f| f.from > g.tick && f.from - g.tick <= faultline_core::theater::NOTICE) {
        return Some((format!("{} in {}", f.sky.name(), at(f.from - g.tick)), true, format!("{} {sees}", crate::storms::means(g, f.sky))));
    }
    let h = t.hour(g.tick)?;
    let name = match (t.dark(g.tick), h < 12_000) {
        (0, _) => "Day",
        (100, _) => "Night",
        (_, true) => "Dawn",
        _ => "Dusk",
    };
    let dark = t.dark(g.tick) >= 50;
    let rule = match t.dusk_in(g.tick) {
        Some(k) if k < 30 * 60 * u64::from(faultline_core::TICKS_PER_SECOND) => format!("Dark in {}. Then eyes lose reach; thermal sights and radar don't.", at(k)),
        _ if dark => "Eyes lose reach in the dark; thermal sights and radar don't.".into(),
        _ => "Eyes see their full reach by day.".into(),
    };
    Some((format!("{name} {:02}:{:02}", h / 1000, h % 1000 * 60 / 1000), dark, format!("{rule} {sees}{}", if dark { hint } else { "" })))
}
