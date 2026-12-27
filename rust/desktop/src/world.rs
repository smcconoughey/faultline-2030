//! The battlefield: camera like render.js (34° lens, 0.98 rad pitch, zoom
//! 30-190, yaw on [ and ]), the terrain coloured from the original map
//! builder, units and buildings, selection rings, health bars, box select,
//! right-click orders and the placement ghost.

use crate::{cat, theme, view3d, Cam, Match, Mode, MsgKind, Overlay};
use eframe::egui::{self, pos2, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use faultline_core::{Command, EntityId, EntityKind, Game, ObjectiveKind, PlaceBlock};
use glam::{Mat4, Quat, Vec3};
use std::sync::Arc;
use std::time::Instant;

/// The pieces of a trench, worked out afresh every few seconds: roads are laid
/// and the wire goes round them.
struct Trench {
    stage: u8,
    slots: usize,
    at: f32,
    parts: Vec<(&'static str, Mat4)>,
}

#[derive(Default)]
pub struct WorldCache {
    /// Render data of the current map.
    pub map3d: Option<(String, Arc<crate::assets3d::World>)>,
    /// The bases seen so far, and their buildings' ids.
    plan: Arc<crate::bases::Plan>,
    sites_seen: std::collections::HashMap<EntityId, bool>,
    /// A replay has been wound back: the marks on the ground are of later on.
    pub wound_back: bool,
    /// The side watching, and whether it has anybody to strip wrecks.
    strips: Option<(u8, bool)>,
    digs: Arc<crate::digs::Digs>,
    /// Small works seen, whose churned ground outlasts them.
    works: std::collections::BTreeMap<EntityId, Option<crate::digs::Dig>>,
    /// How each trench in sight is laid out.
    trenches: std::collections::HashMap<u32, Trench>,
    dig_soil: [f32; 3],
    dig_cover: Option<crate::weather::Cover>,
    pub views: std::collections::HashMap<EntityId, View>,
    /// Civilians: smoothed position, heading and stride, by person id.
    people: std::collections::HashMap<u32, View>,
    fow: Vec<f32>,
    /// The sight `fow` fades to, whose it is, and whether it is there.
    fow_of: Option<(u8, faultline_core::sim::TeamVision)>,
    fow_aim: Vec<f32>,
    fow_still: bool,
    fow_out: Arc<Vec<u8>>,
    fow_ver: u64,
    /// Wear and soot on the ground, and the tracks vehicles press into it.
    trail: crate::weather::Trail,
    tracks: crate::tracks::Tracks,
    /// Birds in the air.
    life: crate::life::Life,
    /// A city that goes on living by night.
    city: crate::city::City,
    herds: crate::herds::Herds,
    hands: crate::hands::Hands,
    crew: crate::crew::Crew,
    folk: crate::folk::Folk,
    shops: crate::works::Works,
    /// Buildings and parked aircraft drawn last frame.
    houses: (Vec<crate::crew::House>, Vec<crate::crew::Craft>),
    /// Where loose ground cover piles up.
    drifts: crate::weather::Drifts,
    pub time: f32,
    pub fx: crate::fx::Fx,
    /// What stands between the camera and the ground units.
    veil: crate::veil::Veil,
    /// Soldiers who have been killed, falling or lying there.
    fallen: crate::gait::Bodies,
    /// Commander powers on their way in and going off.
    strikes: crate::strikes::Strikes,
    /// Vehicles being flown in to the reinforcement pads.
    landing: crate::landing::Landing,
    /// The heavy batteries' guns as they are drawn, by site.
    turrets: std::collections::HashMap<usize, crate::fx::battery::Turret>,
    /// Last shot seen, for the FL_FOLLOW developer camera.
    follow: Option<(f32, f32)>,
    /// Combat camera (L): keeps the selected units' fight in frame, or for
    /// a spectator (or with nothing selected) the biggest fight going.
    pub combat: bool,
    /// Shots seen lately, for finding the fight: ground point, time.
    pub shots: Vec<(f32, f32, f32)>,
    /// The fight the combat camera frames, and who is winning it.
    pub fight: Option<Fight>,
    /// Shots and deaths since the last frame, for effects.
    pub fx_events: Vec<faultline_core::GameEvent>,
    /// Soldiers seen on the helicopter they ride on.
    riders: crate::riders::Riders,
    crews: crate::crewguns::CrewGuns,
    /// "+$32" over whatever just earned us money: where, text, born at.
    floats: Vec<(Vec3, String, f32)>,
    /// Soldiers on their way down a helicopter's rope: who, from where and since when.
    ropes: Vec<(EntityId, Vec3, f32, EntityId)>,
    /// Charges stuck to something, until they go off.
    charges: Vec<Charge>,
    /// Box-select start (screen) while the left button is held.
    pub drag: Option<Pos2>,
    /// Middle-drag pan: where it started, the camera then, and whether it
    /// has moved past the slop yet.
    rdrag: Option<(Pos2, Cam, bool)>,
    /// Alt + middle-drag rotate: start x and yaw then.
    mdrag: Option<(f32, f32)>,
    /// Right button went down here (orders fire on release if it didn't pan).
    rdown: Option<Pos2>,
    /// Right-drag aim with units selected: the ground point the button went
    /// down on and, once dragged far enough, the way the formation faces.
    pub aim: Option<((f32, f32), Option<(f32, f32)>)>,
    /// Seconds the pointer has rested on a screen edge (scroll speeds up).
    edge_t: f32,
    pub hover: Option<EntityId>,
    /// The site last clicked, by its number in `Game::objectives`.
    pub site: Option<u32>,
    /// What each unit's class badge shows.
    signs: std::collections::HashMap<EntityId, crate::glyph::Sign>,
    /// The light of this hour, on maps where it moves.
    pub light: Option<crate::looks::Look>,
    /// Where ships and aircraft carry their lights, by model.
    nav: std::collections::HashMap<usize, crate::navlights::Nav>,
    /// Where base buildings are lit from after dark, by model.
    fittings: std::collections::HashMap<usize, Arc<crate::night::Fittings>>,
    /// Gates and engines of a canal's locks, for the map of that name.
    locks: Option<(String, crate::canal::Locks)>,
    /// Boats and buoys lying in a night map's bay.
    moorings: Vec<crate::moorings::Mooring>,
    rotors: Vec<(glam::Vec3, f32, f32)>,
    vents: Vec<glam::Vec3>,
    /// Smoke off the crash sites (scars.rs).
    smokes: Vec<(glam::Vec3, [f32; 3])>,
    /// How each building model goes up, those being taken down, those brought
    /// down, and what lies round the ruins of a town, by site.
    plans: std::collections::HashMap<usize, crate::scaffold::Plan>,
    /// The walls of those that have been shot at, to find what a shot meets.
    faces: std::collections::HashMap<usize, crate::fx::Faces>,
    going: Vec<crate::scaffold::Going>,
    /// Thermal cones and radar beams (sense.rs).
    pub sense: crate::sense::Sense,
    falls: Vec<crate::rubble::Fall>,
    strewn: std::collections::HashMap<u16, crate::rubble::Strewn>,
    /// The match's ground as last handed to the renderer.
    terrain3d: Option<Arc<crate::ground::Ground>>,
    last_click: Option<(Instant, String)>,
    /// Ground point under the mouse.
    pub ground: Option<(f32, f32)>,
    /// The bridge under it, and where the bars over damaged ones are.
    pub bridge: Option<usize>,
    pub bridge_tags: Vec<(usize, Rect)>,
    /// Bridges whose crew is known to be out of money.
    pub unpaid: Vec<u32>,
    /// Camera of the last frame, for the minimap view box.
    pub camera: Option<view3d::Camera>,
    pub rect: Option<Rect>,
    /// The menu camera's current shot.
    pub shot: crate::director::Shot,
    /// Placement: the turn (15 degree steps) the next building gets.
    pub place_rot: u8,
    /// A Firebase and the upgrade under the pointer on its panel.
    pub eyed_up: Option<(EntityId, String)>,
    /// Placement: a right-drag that started on the ghost pins it here and
    /// turns it; once let go it stays pinned until the pointer moves away
    /// (from where the button came up), so a left click puts it down there.
    pub place_pin: Option<PlacePin>,
    /// Placing: where and when the right button went down, until it is
    /// either held still long enough to turn the ghost or dragged to pan.
    place_press: Option<(Pos2, Instant)>,
}

/// A fight the combat camera is framing: where, how wide, and the strength
/// still standing on each side in it (cost weighted by health), strongest
/// first.
#[derive(Clone, Debug, Default)]
pub struct Fight {
    pub at: (f32, f32),
    pub r: f32,
    pub sides: Vec<(u8, Color32, f32)>,
}

#[derive(Clone, Copy, Debug)]
pub struct PlacePin {
    pub at: (f32, f32),
    /// Where the right button came up (None while it is still held).
    pub released: Option<Pos2>,
}

/// Minimap colours from `tools/export-rust-assets.mjs` (N*N RGB).
pub fn mini_colors(map_id: &str) -> Option<&'static [u8]> {
    macro_rules! maps {
        ($($id:literal),*) => {
            match map_id {
                $($id => Some(include_bytes!(concat!("../assets/maps/", $id, ".mini")).as_slice()),)*
                _ => None,
            }
        };
    }
    maps!(
        "dustdevil", "frostline", "breakwater", "serpent", "tripoint", "crossroads", "atoll", "whiteout",
        "slagworks", "starfall", "manifold", "sixwinds", "circuit", "twinfronts", "tidewater", "wake",
        "frozenisles", "falkenjoch", "sanfrancisco", "dustdevil2", "tripoint2", "crossroads2", "deathvalley", "panama"
    )
}

pub fn player_color(m: &Match, owner: usize) -> Color32 {
    let colors = cat::colors();
    m.seats
        .get(owner)
        .and_then(|s| colors.get(s.color))
        .map_or(Color32::GRAY, |c| c.1)
}

/// Which mark stands for a side: 0 yours, 1 your allies, then the other
/// teams in seat order (observers count teams from the first).
pub fn side_of(m: &Match, owner: usize) -> usize {
    let g = m.game();
    if owner == m.me && !m.spectate {
        return 0;
    }
    let team = |i: usize| g.players.get(i).map(|p| p.team);
    let mine = if m.spectate { None } else { team(m.me) };
    if mine.is_some() && team(owner) == mine {
        return 1;
    }
    let mut seen: Vec<Option<u8>> = Vec::new();
    for i in 0..g.players.len() {
        let t = team(i);
        if t != mine && !seen.contains(&t) {
            seen.push(t);
        }
    }
    seen.iter().position(|t| *t == team(owner)).unwrap_or(6) + if m.spectate { 0 } else { 2 }
}

fn to_f(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
}

/// Ground height in map units.
/// A building's turn in radians (`Entity::facing`, 15 degree steps; naval
/// yards are turned so the pier meets the water).
pub fn building_yaw(e: &faultline_core::Entity) -> f32 {
    facing_yaw(e.facing)
}

pub fn facing_yaw(f: u8) -> f32 {
    f32::from(f % faultline_core::sim::footprint::FACINGS) * std::f32::consts::PI / 12.0
}

thread_local! {
    /// The map being drawn: `ground` needs its bridge decks.
    static MAP: std::cell::RefCell<Option<Arc<crate::assets3d::World>>> = const { std::cell::RefCell::new(None) };
}

/// Height of the bridge deck (or its end ramp) over a point, if one is there.
fn deck(x: f32, z: f32) -> Option<f32> {
    MAP.with(|m| m.borrow().as_ref().and_then(|w| w.decks.iter().find_map(|d| d.at(x, z))))
}

/// Whether a point is over the gap of a fallen bridge.
fn gap(g: &Game, x: f32, z: f32) -> bool {
    g.terrain.as_ref().is_some_and(|t| {
        let (cx, cz) = t.world_cell((x * 1000.0) as i32, (z * 1000.0) as i32);
        t.blocker(cx as usize, cz as usize) == Some(faultline_core::terrain::BROKEN)
    })
}

/// Height of the ground, or of the water over it.
pub fn surface(g: &Game, x: i32, z: i32) -> f64 {
    let h = g.terrain_height_at(x, z).unwrap_or(0.0);
    let level = g.terrain.as_ref().map_or(0.0, |t| t.water_level(x, z));
    // Who swims rides up with it in a long rain, who wades does not.
    let up = if level == 0.0 { f64::from(crate::lying::risen()) * (level - h).clamp(0.0, 1.0) } else { 0.0 };
    h.max(level + up)
}

/// Height of the bridge at a point, or of the nearest.
pub fn deck_top(x: f32, z: f32) -> f32 {
    MAP.with(|m| m.borrow().as_ref().map_or(faultline_core::terrain::DECK_HEIGHT as f32, |w| w.deck_top(x, z)))
}

/// The waterline a ship floats at.
fn tide(x: f32, z: f32) -> f32 {
    MAP.with(|m| m.borrow().as_ref().map_or(0.0, |w| w.level(x, z) + if w.pools.is_empty() && !w.ice { crate::lying::risen() } else { 0.0 }))
}

/// Height under a point; over water this is the surface, not the seabed,
/// and on a bridge the deck (unless it has fallen).
pub fn ground(g: &Game, x: f32, z: f32) -> f32 {
    let h = surface(g, (x * 1000.0) as i32, (z * 1000.0) as i32) as f32;
    match deck(x, z) {
        // An island the bridge crosses can stand higher than the deck.
        Some(d) if !gap(g, x, z) => h.max(d).max(MAP.with(|m| m.borrow().as_ref().map_or(d, |w| w.height(x, z)))),
        _ => h,
    }
}

/// The surface below a point: `ground`, except that under a bridge deck it
/// is the water or shore beneath.
fn floor(g: &Game, p: Vec3) -> f32 {
    let top = ground(g, p.x, p.z);
    let under = MAP.with(|m| m.borrow().as_ref().map_or(top, |w| w.height(p.x, p.z).max(w.level(p.x, p.z))));
    if p.y < top - 0.6 && under < top - 0.6 {
        under
    } else {
        top
    }
}

/// Whether a point is on a bridge: its deck, a ramp, or a bridge cell.
fn on_bridge(g: &Game, x: f32, z: f32) -> bool {
    (deck(x, z).is_some() && !gap(g, x, z))
        || g.terrain.as_ref().is_some_and(|t| {
            let (cx, cz) = t.world_cell((x * 1000.0) as i32, (z * 1000.0) as i32);
            t.bridge_cell(cx, cz)
        })
}

fn is_ship(e: &faultline_core::Entity) -> bool {
    cat::def_of(e).is_some_and(|d| cat::s(d, "mk") == "ship")
}

/// What the cursor is over, in priority: units then buildings.
struct Mark {
    id: EntityId,
    owner: usize,
    kind: EntityKind,
    /// Screen centre and radius in pixels.
    at: Pos2,
    r: f32,
    /// Half the width of its health bar.
    bar: f32,
    top: f32,
    hp: f32,
    world: (f32, f32, f32),
    ring: f32,
    /// A building's plot: its turn, half-width and half-depth.
    plot: Option<[f32; 3]>,
    /// How far above the ground its ring lies: a house in a town has it round
    /// the roof, or it runs across the ones in front.
    lift: f32,
    building: bool,
}

/// What standing on a hill gives a ground unit over one on the plain: the
/// edge the HUD chip and the range ring show.
pub struct HighGround {
    /// Percent more damage, range and sight against a target on the plain
    /// (damage and range only for direct-fire weapons).
    pub dmg: i64,
    pub range: i64,
    pub sight: i64,
}

impl HighGround {
    pub fn chip_text(&self) -> String {
        let mut t = String::from("▲ HIGH GROUND");
        if self.dmg > 0 {
            t += &format!("  +{}% DMG", self.dmg);
        }
        if self.range > 0 {
            t += &format!("  +{}% RANGE", self.range);
        }
        if self.sight > 0 {
            t += &format!("  +{}% SIGHT", self.sight);
        }
        t
    }
}

/// Height of the usual plain on the maps (as `elevation::sight_mult` counts it).
const PLAIN: f64 = 3.0;

/// The high-ground edge of a ground unit standing at height `h`, if any, on a
/// map whose plain is lifted by `table`.
pub fn high_ground(e: &faultline_core::Entity, h: f64, table: f64) -> Option<HighGround> {
    use faultline_core::sim::elevation as el;
    let gun = faultline_core::sim::hillguns::is_hill_gun(e);
    if e.kind != EntityKind::Unit && !gun || faultline_core::airborne(e) || e.inside.is_some() {
        return None;
    }
    let dh = h.max(0.0) - PLAIN - table;
    if dh < 1.0 {
        return None;
    }
    let direct = e.spec.damage > 0 && el::direct_fire(e.spec.damage_kind) && e.spec.min_range_milli == 0;
    let reach = if e.spec.damage > 0 { el::reach_mult(&e.spec, f64::from(e.spec.range_milli), dh) } else { 1.0 };
    Some(HighGround {
        dmg: if direct { (el::damage_milli(e.spec.damage_kind, dh) - 1000) / 10 } else { 0 },
        range: ((reach - 1.0) * 100.0).round() as i64,
        sight: if gun { 0 } else { ((el::sight_over(h, table) - 1.0) * 100.0).round() as i64 },
    })
}

pub fn draw(ui: &mut egui::Ui, m: &mut Match, gpu: bool, _art: &mut crate::art::Art, demo: bool) {
    let rect = ui.ctx().content_rect();
    let resp = ui.interact(rect, ui.scope_id().with("world"), Sense::click_and_drag());
    m.world.rect = Some(rect);
    let dt = crate::strikes::dev::dt(ui.input(|i| i.stable_dt).min(0.1));
    let g = m.src.game();
    let half = g.half_extent_milli as f32 / 1000.0;
    if m.world.map3d.as_ref().is_none_or(|(id, _)| *id != m.map_id) {
        m.world.map3d = crate::assets3d::world(&m.map_id).map(|mut w| {
            w.starts = g.starts.iter().map(|&(x, z)| (x as f32 / 1000.0, z as f32 / 1000.0)).collect();
            // The free starts too, or the bare ground would tell which are taken.
            for s in g.map.iter().flat_map(|m| &m.starts).map(|s| (s.x as f32, s.z as f32)) {
                if w.starts.iter().all(|q| (q.0 - s.0).hypot(q.1 - s.1) > 12.0) {
                    w.starts.push(s);
                }
            }
            w.keepouts = g
                .objectives
                .iter()
                .map(|o| {
                    (
                        o.x as f32 / 1000.0,
                        o.z as f32 / 1000.0,
                        match o.kind {
                            ObjectiveKind::Refinery | ObjectiveKind::Port | ObjectiveKind::HeavyGun | ObjectiveKind::Pad | ObjectiveKind::Airhead => 11.5,
                            _ => 8.5,
                        },
                    )
                })
                .chain(g.piles.iter().map(|p| (p.x as f32 / 1000.0, p.z as f32 / 1000.0, 9.0)))
                .collect();
            (m.map_id.clone(), Arc::new(w))
        });
        m.world.views.clear();
        m.world.fallen.clear();
        m.world.falls.clear();
        m.world.strewn.clear();
        let mut plan = crate::bases::Plan::new(&m.map_id, m.world.map3d.as_ref().map(|m| &*m.1));
        if let Some((_, w)) = &m.world.map3d {
            // Oil sites: a slab each and a road in from the start. A pump in a
            // works stands on its cinder, tracks run past it already.
            let pit = crate::land::works(&m.map_id);
            for (k, o) in g.objectives.iter().enumerate() {
                let r = match o.kind {
                    // Round, and set straight into the soil. A mine brings its own.
                    ObjectiveKind::HeavyGun | ObjectiveKind::Mine => continue,
                    ObjectiveKind::Refinery | ObjectiveKind::Port | ObjectiveKind::Pad | ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Fab => 6.0,
                    ObjectiveKind::Derrick => 2.4,
                    _ => 4.0,
                };
                let site = crate::bases::Site {
                    x: o.x as f32 / 1000.0,
                    z: o.z as f32 / 1000.0,
                    yaw: plan.facing(o.x as f32 / 1000.0, o.z as f32 / 1000.0),
                    hx: r,
                    hz: r,
                    owner: crate::bases::OIL + k,
                    cover: if o.kind == ObjectiveKind::Pad { crate::bases::Cover::Earth } else { crate::bases::Cover::Slabs },
                    tan: false,
                    yard: o.kind != ObjectiveKind::Derrick || !pit.at(w, o.x as f32 / 1000.0, o.z as f32 / 1000.0),
                    back: false,
                    done: true,
                };
                plan.add(site, w, g.terrain.as_ref().map_or(&[][..], |t| t.blockers()));
            }
        }
        m.world.plan = Arc::new(plan);
        m.world.sites_seen.clear();
        m.world.works.clear();
        m.world.turrets.clear();
        // Earth banked up against the foot of a battery.
        for (k, o) in g.objectives.iter().enumerate().filter(|(_, o)| o.kind == ObjectiveKind::HeavyGun) {
            let id = k as u32 | 1 << 30;
            let what = crate::digs::What::Works { hx: 5.75, hz: 5.75, yaw: 0.0, reach: 3.4, heap: 0.42 };
            m.world.works.insert(id, Some(crate::digs::Dig { id, what, stage: 1, at: vec![(o.x as f32 / 1000.0, o.z as f32 / 1000.0)], front: (0.0, 1.0) }));
        }
        m.world.digs = Arc::default();
        let look = |w: &crate::assets3d::World| crate::looks::of(&m.map_id, w.info["biome"].as_str().unwrap_or("temperate"));
        m.world.moorings = m.world.map3d.as_ref().filter(|(_, w)| w.sea && look(w).night > 0.0).map(|(_, w)| crate::moorings::of(w)).unwrap_or_default();
        m.world.rotors = m.world.map3d.as_ref().map(|(id, w)| crate::marks::rotors(id, w)).unwrap_or_default();
        m.world.vents = m.world.map3d.as_ref().map(|(id, w)| crate::marks::vents(id, w)).unwrap_or_default();
        m.world.smokes = m.world.map3d.as_ref().map(|(id, w)| crate::scars::smokes(id, w)).unwrap_or_default();
        m.world.dig_soil = m.world.map3d.as_ref().map_or([0.1; 3], |(_, w)| crate::digs::soil(w, &look(w)));
        m.world.dig_cover = m.world.map3d.as_ref().map(|(_, w)| crate::weather::Cover::of(&look(w)));
        m.world.fow.clear();
    }
    MAP.with(|w| *w.borrow_mut() = m.world.map3d.as_ref().map(|w| w.1.clone()));
    if let Some((_, w)) = m.world.map3d.as_ref().filter(|(_, w)| !w.pools.is_empty()) {
        let ships: Vec<(f32, f32)> = g.entities.values().filter(|e| e.kind == EntityKind::Unit && is_ship(e)).map(|e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0)).collect();
        w.work_locks(&ships, if m.paused { 0.0 } else { dt });
    }

    /* ---------- camera ---------- */
    let low = crate::strikes::dev::portrait();
    let flying = m.intro.is_some();
    if demo {
        crate::director::film(g, &mut m.world, &mut m.cam, dt);
    } else if let Some(mut i) = m.intro.take() {
        i.plan(m, rect);
        i.fly(g, &mut m.cam, rect, dt, m.overlay != Overlay::None);
        m.intro = Some(i);
    } else if m.overlay == Overlay::None && m.ended.as_ref().is_none_or(|e| e.can_watch) {
        let c = &mut m.cam;
        let sp = c.dist * 1.25 * dt * crate::prefs::scroll();
        let (mut dx, mut dz) = (0.0, 0.0);
        let focus = ui.ctx().memory(|mem| mem.focused().is_none());
        let keys = crate::prefs::get().keys;
        use crate::keys::{held, Action};
        ui.input(|i| {
            if focus {
                if held(i, &keys, Action::PanLeft) {
                    dx -= 1.0;
                }
                if held(i, &keys, Action::PanRight) {
                    dx += 1.0;
                }
                if held(i, &keys, Action::PanUp) {
                    dz -= 1.0;
                }
                if held(i, &keys, Action::PanDown) {
                    dz += 1.0;
                }
                if held(i, &keys, Action::RotateLeft) {
                    c.yaw += dt * 1.4;
                }
                if held(i, &keys, Action::RotateRight) {
                    c.yaw -= dt * 1.4;
                }
            }
            // Screen-edge scrolling, 10 px band, while nothing is being dragged
            // and only while the pointer is actually in the window.
            if let (Some(p), true) = (i.pointer.latest_pos(), i.pointer.has_pointer()) {
                if m.world.drag.is_none() && m.world.rdrag.is_none() && m.world.place_pin.is_none_or(|p| p.released.is_some()) && i.viewport().focused.unwrap_or(true) && crate::prefs::edge_scroll() {
                    let e = 10.0;
                    if p.x <= rect.left() + e {
                        dx -= 1.0;
                    } else if p.x >= rect.right() - e - 1.0 {
                        dx += 1.0;
                    }
                    if p.y <= rect.top() + e {
                        dz -= 1.0;
                    } else if p.y >= rect.bottom() - e - 1.0 {
                        dz += 1.0;
                    }
                }
            }
        });
        if dx != 0.0 || dz != 0.0 {
            // Eases in, then speeds up the longer the edge is held.
            m.world.edge_t += dt;
            let k = (m.world.edge_t * 4.0).min(1.0) * (1.0 + (m.world.edge_t - 1.0).clamp(0.0, 1.5) * 0.6);
            let (cs, sn) = (c.yaw.cos(), c.yaw.sin());
            c.x += (dx * cs + dz * sn) * sp * k;
            c.z += (-dx * sn + dz * cs) * sp * k;
        } else {
            m.world.edge_t = 0.0;
        }
        let over_hud = !demo && ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| m.hud.panels.iter().any(|r| r.contains(p)));
        if resp.hovered() && !over_hud {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let before = c.dist;
                c.dist = (c.dist * (-scroll * 0.0016).exp()).clamp(30.0, 190.0);
                // Zoom toward the point under the cursor: it stays under it.
                if let Some((gx, gz)) = m.world.ground {
                    let k = 1.0 - c.dist / before;
                    c.x += (gx - c.x) * k;
                    c.z += (gz - c.z) * k;
                }
            }
        }
        c.dist = c.dist.clamp(if std::env::var("FL_ZOOM").is_ok() { 8.0 } else { 30.0 }, 190.0);
    }
    if m.world.combat && !demo && !flying {
        // Hands on the camera take it back.
        if m.world.edge_t > 0.0 || m.world.rdrag.is_some_and(|r| r.2) {
            m.world.combat = false;
            m.world.fight = None;
        } else {
            let team = g.players.get(m.me).map_or(u8::MAX, |p| p.team);
            combat_camera(g, &mut m.world, &mut m.cam, &m.sel, m.me, m.spectate, team, &m.seats, dt);
        }
    } else {
        m.world.fight = None;
    }
    if m.spectate && std::env::var("FL_FOLLOW").is_ok() {
        if let Some((fx_, fz)) = m.world.follow {
            m.cam.x += (fx_ - m.cam.x) * (dt * 1.5).min(1.0);
            m.cam.z += (fz + 12.0 - m.cam.z) * (dt * 1.5).min(1.0);
            m.cam.dist = 80.0;
        }
    }
    // FL_TRACK=<unit id>[:<n>]: keep the camera on the n-th unit of that
    // type, or the n-th aircraft with `air` (developer hook for flight
    // screenshots).
    if let Ok(v) = std::env::var("FL_TRACK") {
        let (id, n) = v.split_once(':').map_or((v.as_str(), 0), |(a, b)| (a, b.parse().unwrap_or(0)));
        let pick = |e: &&faultline_core::Entity| if id == "air" { e.spec.class == faultline_core::UnitClass::Aircraft } else { e.catalog_id.as_deref() == Some(id) };
        if let Some(e) = g.entities.values().filter(pick).nth(n) {
            let (x, z, h) = m.world.views.get(&e.id).map_or((e.x as f32 / 1000.0, e.z as f32 / 1000.0, 0.0), |v| (v.x, v.z, v.alt));
            // Aim at the aircraft, not the ground under it.
            m.cam.x = x - m.cam.yaw.sin() * h;
            m.cam.z = z - m.cam.yaw.cos() * h;
        }
    }
    if let Some([x, z, dist]) = crate::meter::tour(|| g.entities.values().filter(|e| e.kind == EntityKind::Unit).map(|e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0)).collect()) {
        (m.cam.x, m.cam.z, m.cam.dist) = (x, z, dist);
    }
    // Keep at most about half the playfield off the map (clampView).
    let pitch = low.map(|l| l.0).or(m.intro.as_ref().map(|i| i.pitch)).unwrap_or(if demo { m.world.shot.pitch } else { 0.98f32 });
    if !flying {
        let c = &mut m.cam;
        let lim = half * 1.0;
        c.x = c.x.clamp(-lim, lim);
        c.z = c.z.clamp(-lim, lim + c.dist * 0.25);
        let gy = level(g, c.x, c.z, c.dist, c.yaw, pitch);
        c.y += (gy - c.y) * (1.0 - (-dt * 3.5).exp());
        if let Some((_, lift, dist)) = low {
            c.dist = dist;
            c.y = ground(g, c.x, c.z) + lift;
        }
    }
    if !demo {
        crate::audio::set_listener(m.cam.x, m.cam.z, m.cam.dist.min(190.0), m.cam.yaw);
        crate::soundscape::tick(m);
    }
    // A portrait is taken with a longer lens.
    let lens = if low.is_some() { 24.0 } else { m.intro.as_ref().map_or(34.0, |i| i.lens) };
    let orbit = |at: Vec3| view3d::Camera::orbit(rect, at, m.cam.dist, m.cam.yaw, pitch, lens);
    let look_at = Vec3::new(m.cam.x, m.cam.y, m.cam.z);
    let steady = orbit(look_at);
    // Only the picture shakes; clicks go where they would without it.
    let camera = orbit(look_at + m.world.strikes.sway(m.cam.dist));
    m.world.camera = Some(steady);
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let over_hud = !demo && pointer.is_some_and(|p| m.hud.panels.iter().any(|r| r.contains(p)));
    let gh = |x: f32, z: f32| ground(g, x, z);
    m.world.ground = pointer.filter(|_| !over_hud).and_then(|p| steady.pick(p, gh));
    m.world.bridge = pointer.filter(|_| !over_hud && !demo).and_then(|p| crate::repairs::under(m, &steady, p, m.world.ground));
    m.world.bridge_tags.clear();
    if !matches!(m.mode, Some(Mode::Place { .. })) {
        m.world.place_pin = None;
    } else if let (Some(PlacePin { released: Some(r), .. }), Some(p)) = (m.world.place_pin, pointer) {
        if (p - r).length() > 30.0 {
            m.world.place_pin = None;
        }
    }

    /* ---------- scene ---------- */
    let team = if m.sees_all() { u8::MAX } else { m.team() };
    let fogged = g.fog && !m.sees_all();
    let sees = |e: &faultline_core::Entity| !fogged || g.sees(team, e);
    let px_per_u = rect.height() / (2.0 * (34f32.to_radians() / 2.0).tan());
    m.world.time += dt;
    let time = m.world.time;
    let models = crate::assets3d::models();
    let mats = Mats::new(m, m.world.map3d.as_ref().map(|w| &*w.1));
    let mut draws: Vec<view3d::Draw> = Vec::new();
    let mut ghosts: Vec<view3d::Draw> = Vec::new();
    // Ground units, drawn after the buildings so the ones hidden behind or
    // under a building show through it as a team-coloured silhouette.
    let mut units: Vec<view3d::Draw> = Vec::new();
    let mut marks: Vec<Mark> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // Building sites we know of, for the worn ground round them.
    let mut new_sites = Vec::new();
    let again = std::mem::take(&mut m.world.wound_back);
    if again {
        m.world.trail.clear();
        m.world.tracks.clear();
        m.world.fx.unburn();
    }
    for e in g.entities.values().filter(|e| e.kind == EntityKind::Building && e.inside.is_none()) {
        let done = e.construction.is_none();
        if rough(e) {
            continue;
        }
        let known = m.world.sites_seen.get(&e.id).is_some_and(|d| *d == done);
        if known && !again || e.catalog_id.as_deref().is_some_and(|c| c.starts_with("civ_")) {
            continue;
        }
        let Some(d) = cat::def_of(e).filter(|d| cat::n(d, "size") >= 1.0 && !d["soft"].as_bool().unwrap_or(false) && !d["bait"].as_bool().unwrap_or(false)) else { continue };
        let own = g.players.get(e.owner).is_some_and(|p| p.team == team);
        if own || ((!fogged || g.explored(team, e.x, e.z)) && !(!m.sees_all() && g.hidden(team, e))) {
            m.world.sites_seen.insert(e.id, done);
            use crate::bases::Cover;
            let (hx, hz) = cat::halves(d);
            let role = cat::s(d, "role");
            let site = crate::bases::Site {
                x: e.x as f32 / 1000.0,
                z: e.z as f32 / 1000.0,
                yaw: building_yaw(e),
                hx,
                hz,
                owner: e.owner,
                cover: match g.players.get(e.owner).map_or("", |p| p.faction.key()) {
                    "russia" => Cover::Slabs,
                    "ashfall" => Cover::Earth,
                    "korea" => Cover::Cinder,
                    "meridian" => Cover::Pale,
                    "uk" => Cover::Brick,
                    _ => Cover::Concrete,
                },
                tan: g.players.get(e.owner).is_some_and(|p| matches!(p.faction.key(), "coalition" | "ashfall")),
                yard: hx >= 3.0 && g.players.get(e.owner).is_some() && role != "derrick",
                back: role == "navalyard",
                done,
            };
            new_sites.push((site, known));
        }
    }
    if !new_sites.is_empty() {
        if let Some((_, w)) = &m.world.map3d {
            let plan = Arc::make_mut(&mut m.world.plan);
            let blockers = g.terrain.as_ref().map_or(&[][..], |t| t.blockers());
            for (s, known) in new_sites {
                m.world.trail.begin(&m.map_id);
                m.world.trail.lived_in(half, &s);
                // Its yard is there already.
                if !known {
                    plan.add(s, w, blockers);
                }
            }
        }
    }
    for e in g.entities.values().filter(|e| e.kind == EntityKind::Building && e.construction.is_none() && !m.world.works.contains_key(&e.id)).collect::<Vec<_>>() {
        let own = g.players.get(e.owner).is_some_and(|p| p.team == team);
        if own || ((!fogged || g.explored(team, e.x, e.z)) && !(!m.sees_all() && g.hidden(team, e))) {
            let dig = cat::def_of(e).and_then(|d| {
                let (reach, heap) = crate::digs::works(cat::s(d, "role"))?;
                let (hx, hz) = cat::halves(d);
                let what = crate::digs::What::Works { hx, hz, yaw: building_yaw(e), reach, heap };
                Some(crate::digs::Dig { id: e.id, what, stage: 1, at: vec![(e.x as f32 / 1000.0, e.z as f32 / 1000.0)], front: (0.0, 1.0) })
            });
            m.world.works.insert(e.id, dig);
        }
    }
    let in_sight = |x: i32, z: i32| !fogged || g.sees_point(team, x, z);
    let height_of = |id: EntityId, views: &std::collections::HashMap<EntityId, View>| -> (f32, bool, bool) {
        let e = g.entities.get(&id);
        let d = e.and_then(cat::def_of);
        let inf = d.is_some_and(|d| cat::s(d, "mk") == "inf");
        let top = e.and_then(|e| e.catalog_id.as_ref()).and_then(|c| models.get(&format!("{}:{c}", if e.is_some_and(|e| e.kind == EntityKind::Building) { "b" } else { "u" }))).map_or(1.2, |mi| models.list[mi].top);
        let alt = views.get(&id).map_or(0.0, |v| v.alt);
        ((top * 0.6).min(3.0) + alt, inf, alt > 1.0)
    };
    if std::env::var("FL_DEBUG_FX").is_ok() && !m.world.fx_events.is_empty() {
        eprintln!("fx events {}", m.world.fx_events.len());
    }
    // Where a thing stands: a ship floats at the waterline, even under a bridge.
    let stand = |id: EntityId, x: f32, z: f32| if g.entities.get(&id).is_some_and(is_ship) { tide(x, z) } else { ground(g, x, z) };
    let mut sold: Vec<EntityId> = Vec::new();
    // What went off just now, and how far it throws people.
    let blasts: Vec<(f32, f32, f32)> = m
        .world
        .fx_events
        .iter()
        .filter_map(|ev| match ev {
            faultline_core::GameEvent::RoundLanded { at, splash_milli, .. } | faultline_core::GameEvent::MineBlast { at, splash_milli, .. } if *splash_milli > 500 => Some((at.0, at.1, *splash_milli as i64)),
            faultline_core::GameEvent::Fired { to, splash_milli, flight: 0, .. } if *splash_milli > 500 => Some((to.0, to.1, *splash_milli as i64)),
            faultline_core::GameEvent::Blast { at, r, .. } => Some((at.0, at.1, *r as i64)),
            _ => None,
        })
        .map(|(x, z, r)| (x as f32 / 1000.0, z as f32 / 1000.0, r as f32 / 1000.0 + 1.5))
        .collect();
    let events = std::mem::take(&mut m.world.fx_events);
    if m.world.strikes.soil.is_none() {
        m.world.strikes.soil = m.world.map3d.as_ref().map(|(_, w)| {
            let c = |i: usize| w.info["layerMeans"][0][i].as_f64().unwrap_or(0.5) as f32;
            [c(0) * 0.75 + 0.13, c(1) * 0.75 + 0.115, c(2) * 0.75 + 0.09]
        });
    }
    if m.world.fx.world.as_ref().map(Arc::as_ptr) != m.world.map3d.as_ref().map(|w| Arc::as_ptr(&w.1)) {
        m.world.fx.world = m.world.map3d.as_ref().map(|w| w.1.clone());
        m.world.fx.soil = m.world.strikes.soil;
        m.world.fx.cover = m.world.map3d.as_ref().map(|(_, w)| {
            let look = crate::looks::of(&m.map_id, w.info["biome"].as_str().unwrap_or("temperate"));
            m.world.strikes.night = look.night;
            (crate::weather::Cover::of(&look), crate::weather::kick_colours(&look, w)[0])
        });
    }
    m.world.fx.watch(&camera);
    {
        let views = &m.world.views;
        let view = crate::strikes::View {
            g,
            now: (g.tick as f32 + m.acc * faultline_core::TICKS_PER_SECOND as f32) / faultline_core::TICKS_PER_SECOND as f32,
            dt,
            cam: (m.cam.x, m.cam.z, m.cam.dist),
            yaw: m.cam.yaw,
            team,
            sees: &|x, z| in_sight((x * 1000.0) as i32, (z * 1000.0) as i32),
            ground: &|x, z| ground(g, x, z),
            drawn: &|id| views.get(&id).map(|v| Vec3::new(v.x, v.over(ground(g, v.x, v.z)) + v.alt, v.z)),
            facing: &|id| views.get(&id).map(|v| v.rot),
        };
        m.world.strikes.frame(&mut m.world.fx, &view, &events);
        m.world.landing.frame(g, view.now, &events, &mut m.world.fx, view.ground, view.sees);
    }
    // Shots at buildings followed to the wall they meet, a few a frame.
    let mut traced = 0;
    for ev in events {
        match ev {
            faultline_core::GameEvent::Sold { id, catalog_id, at, .. } => {
                sold.push(id);
                let size = catalog_id.as_deref().and_then(|c| cat::cat().building(c)).map_or(3.0, |d| cat::n(d, "size")) as f32;
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.sold(Vec3::new(x, ground(g, x, z), z), size);
                if in_sight(at.0, at.1) {
                    m.world.leaves(id, time);
                }
            }
            faultline_core::GameEvent::Promoted { at, .. } | faultline_core::GameEvent::Revived { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.promote(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::PointDefense { by, at } if in_sight(at.0, at.1) => {
                // C-RAM tracers up to the round, and the round bursting in the air.
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                let burst = Vec3::new(x, ground(g, x, z) + 14.0, z);
                if let Some(e) = g.entities.get(&by) {
                    let (bx, bz) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    let feet = Vec3::new(bx, ground(g, bx, bz), bz);
                    let from = m.world.views.get(&by).and_then(|v| v.muzzle).unwrap_or(feet + Vec3::Y * 2.2);
                    // Guns that do it with hypervelocity rounds, and lasers.
                    let kind = match e.spec.damage_kind {
                        k @ (faultline_core::DamageKind::Laser | faultline_core::DamageKind::Cannon) if e.kind == EntityKind::Unit => k,
                        faultline_core::DamageKind::Arty => faultline_core::DamageKind::Cannon,
                        _ => faultline_core::DamageKind::Autocannon,
                    };
                    m.world.fx.fired(crate::fx::Volley { from, feet, to: burst, kind, splash: 0.0, inf: false, hit: crate::fx::Hit::Air, tracer: tracer(g, by), flight: 0.0, round: 0, dark: !in_sight(e.x, e.z), ship: None, scar: None });
                }
                m.world.fx.intercept(burst);
            }
            faultline_core::GameEvent::Microwave { at, dir, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.microwave(Vec3::new(x, ground(g, x, z) + 2.0, z), Vec3::new(dir.0 as f32, 0.0, dir.1 as f32), 24.0);
            }
            faultline_core::GameEvent::Intercepted { id, at } if in_sight(at.0, at.1) && !g.entities.get(&id).is_some_and(crate::raids::throws) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                let (h, _, _) = height_of(id, &m.world.views);
                m.world.fx.intercept(Vec3::new(x, ground(g, x, z) + h + 2.2, z));
            }
            faultline_core::GameEvent::MineBlast { at, splash_milli, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.mine(Vec3::new(x, ground(g, x, z), z), splash_milli as f32 / 1000.0);
            }
            faultline_core::GameEvent::Cleared { id, at } => {
                sold.push(id);
                if in_sight(at.0, at.1) {
                    let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                    m.world.fx.cleared(Vec3::new(x, ground(g, x, z), z));
                }
            }
            faultline_core::GameEvent::MineBlast { id, .. } => sold.push(id),
            faultline_core::GameEvent::GroundCleared { at, .. } => {
                if in_sight(at.0, at.1) {
                    let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                    m.world.fx.cleared(Vec3::new(x, ground(g, x, z), z));
                }
            }
            faultline_core::GameEvent::CargoDropped { owner, amount, at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.crate_open(Vec3::new(x, ground(g, x, z), z));
                if owner == m.me && !m.spectate {
                    m.world.floats.push((Vec3::new(x, ground(g, x, z) + 4.0, z), format!("+${amount}"), time));
                }
            }
            faultline_core::GameEvent::Cash { owner, amount, at } if owner == m.me && !m.spectate && amount > 0 => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.floats.push((Vec3::new(x, ground(g, x, z) + 3.0, z), format!("+${amount}"), time));
            }
            faultline_core::GameEvent::CrateOpened { x, z, .. } => {
                let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
                m.world.fx.crate_open(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::EntityDestroyed { id, .. } if sold.contains(&id) => {}
            // A power's round has no number of its own.
            faultline_core::GameEvent::RoundDown { round: 0, at } => m.world.strikes.downed(&mut m.world.fx, at, in_sight(at.0, at.1)),
            faultline_core::GameEvent::RoundDown { round, .. } => m.world.fx.round_down(round),
            faultline_core::GameEvent::RoundLanded { round, at, kind, splash_milli, .. } if in_sight(at.0, at.1) && !m.world.fx.has_round(round) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.landed(Vec3::new(x, ground(g, x, z), z), kind, splash_milli as f32 / 1000.0);
            }
            faultline_core::GameEvent::BridgeDown { bridge, at } if in_sight(at.0, at.1) || g.explored(team, at.0, at.1) => {
                // The span goes up in a string of blasts end to end.
                if let (Some(b), Some(t)) = (g.bridges.get(bridge as usize), g.terrain.as_ref()) {
                    let step = (b.cells.len() / 7).max(1);
                    for &c in b.cells.iter().step_by(step) {
                        let (x, z) = t.cell_center((c as usize % t.n) as i32, (c as usize / t.n) as i32);
                        let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
                        m.world.fx.blast(Vec3::new(x, deck_top(x, z), z), 5.0);
                    }
                }
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.blast(Vec3::new(x, deck_top(x, z), z), 9.0);
            }
            faultline_core::GameEvent::CivRuined { id, at, .. } if in_sight(at.0, at.1) => {
                if let Some(how) = m.world.falls(g, models, id, time) {
                    m.world.fx.razed(&how);
                }
            }
            faultline_core::GameEvent::BridgeRebuilt { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.cleared(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::Blast { at, r, .. } => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                let (p, r, seen) = (Vec3::new(x, ground(g, x, z), z), r as f32 / 1000.0, in_sight(at.0, at.1));
                if !m.world.strikes.landed(&mut m.world.fx, at, r, p, seen) && seen {
                    m.world.fx.blast(p, r);
                }
            }
            faultline_core::GameEvent::Uplinked { at, stolen, owner, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.stun(Vec3::new(x, ground(g, x, z) + 2.0, z));
                if owner == m.me && !m.spectate && stolen > 0 {
                    m.world.floats.push((Vec3::new(x, ground(g, x, z) + 4.0, z), format!("+${stolen}"), time));
                }
            }
            faultline_core::GameEvent::Smoke { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.smoke_screen(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::Spoofed { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.flare(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::Salvaged { owner, amount, at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.salvage(Vec3::new(x, ground(g, x, z), z));
                if owner == m.me && !m.spectate && amount > 0 {
                    m.world.floats.push((Vec3::new(x, ground(g, x, z) + 3.0, z), format!("+${amount}"), time));
                }
            }
            faultline_core::GameEvent::Healed { id } => {
                if let Some(e) = g.entities.get(&id).filter(|e| in_sight(e.x, e.z) && e.inside.is_none()) {
                    let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    m.world.fx.heal(Vec3::new(x, stand(id, x, z), z));
                }
            }
            faultline_core::GameEvent::Suppressed { id } => {
                if let Some(e) = g.entities.get(&id).filter(|e| in_sight(e.x, e.z)) {
                    let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    m.world.fx.stun(Vec3::new(x, stand(id, x, z), z));
                }
            }
            faultline_core::GameEvent::ChargeSet { by, target, at, ticks } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                if let Some(e) = g.entities.get(&by) {
                    let (ex, ez) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    let hand = Vec3::new(ex, ground(g, ex, ez) + 1.0, ez);
                    m.world.plant(g, models, target, hand, time + ticks as f32 / 30.0);
                }
                if by != target {
                    m.world.floats.push((Vec3::new(x, ground(g, x, z) + 4.0, z), "C4".to_owned(), time));
                }
            }
            faultline_core::GameEvent::Exited { id, carrier } => {
                if let Some(d) = m.world.views.get(&carrier).filter(|v| v.alt > 2.0).and_then(|v| v.doors) {
                    m.world.ropes.push((id, d[id as usize % 2], time, carrier));
                }
            }
            faultline_core::GameEvent::Defected { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.promote(Vec3::new(x, ground(g, x, z), z));
            }
            faultline_core::GameEvent::Boarded { at, .. } if in_sight(at.0, at.1) => {
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                m.world.fx.promote(Vec3::new(x, 0.6, z));
            }
            faultline_core::GameEvent::Boosted { id } => {
                if let Some(e) = g.entities.get(&id).filter(|e| in_sight(e.x, e.z)) {
                    let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
                    m.world.fx.promote(Vec3::new(x, stand(id, x, z), z));
                }
            }
            faultline_core::GameEvent::Fired { by, target, kind, splash_milli, from, to, flight, round } => {
                if !(in_sight(from.0, from.1) || in_sight(to.0, to.1)) {
                    continue;
                }
                let (sh, inf, _) = height_of(by, &m.world.views);
                let (th, t_inf, air) = height_of(target, &m.world.views);
                let f = Vec3::new(from.0 as f32 / 1000.0, 0.0, from.1 as f32 / 1000.0);
                let t = Vec3::new(to.0 as f32 / 1000.0, 0.0, to.1 as f32 / 1000.0);
                let f = Vec3::new(f.x, stand(by, f.x, f.z), f.z);
                let t = Vec3::new(t.x, stand(target, t.x, t.z), t.z);
                // FL_FOLLOW=sea follows only shots fired by ships.
                let sea_only = std::env::var("FL_FOLLOW").is_ok_and(|v| v == "sea");
                if !sea_only || g.entities.get(&by).and_then(cat::def_of).is_some_and(|d| cat::s(d, "mk") == "ship") {
                    m.world.follow = Some((t.x, t.z));
                }
                if m.world.shots.len() < 600 {
                    m.world.shots.push((f.x, f.z, time));
                    m.world.shots.push((t.x, t.z, time));
                }
                // Drawn off by a helicopter's flares, it goes past and bursts beside it.
                let lured = matches!(kind, faultline_core::DamageKind::Missile | faultline_core::DamageKind::Sam)
                    && g.entities.get(&target).is_some_and(|u| crate::raids::throws(u) && u.tac.flare_for == by && g.tick <= u.tac.flare_until);
                let crew = m.world.crews.fired(g, by, kind, f, t, time);
                if let Some(v) = m.world.views.get_mut(&by).filter(|_| crew.is_none()) {
                    v.aim = Some((target, time));
                    if matches!(kind, faultline_core::DamageKind::Cannon | faultline_core::DamageKind::Arty) {
                        v.recoil_at = time;
                    }
                    v.shots += 1;
                } else {
                    m.world.riders.fired(by, target, time);
                }
                // A stick of bombs or a line charge: `strikes` shows those.
                if g.entities.get(&by).and_then(cat::def_of).is_some_and(|d| d["w"]["line"].is_object()) {
                    continue;
                }
                // The target flinches when the shot gets there: a white
                // flash on the hull, a jolt away from the shot. Buildings stand still.
                if flight == 0 && !lured {
                    use faultline_core::DamageKind as D;
                    let gone = (t - f).length();
                    let delay = gone / if matches!(kind, D::Missile | D::Rocket | D::Sam) { 90.0 } else { 600.0 };
                    if let Some(v) = m.world.views.get_mut(&target) {
                        let d = Vec3::new(t.x - f.x, 0.0, t.z - f.z).normalize_or(Vec3::Z);
                        let k = match kind {
                            D::Cannon | D::Missile | D::Rocket | D::Thermo | D::Sam => 1.0,
                            D::Autocannon => 0.6,
                            _ => 0.35,
                        };
                        // A bigger hit isn't overwritten by a bullet right behind it.
                        if time + delay - v.hit_at > 0.25 || k >= v.hit_k {
                            v.hit_at = time + delay;
                            v.hit_dir = (d.x, d.z);
                            v.hit_k = k;
                        }
                    }
                }
                // A shot leaves the weapon where it was last drawn.
                let v = m.world.views.get(&by);
                // From the seat of someone riding outside, or at least from that door.
                let cabin = crew.or_else(|| m.world.riders.muzzle(by, time)).or_else(|| {
                    let u = g.entities.get(&by).filter(|u| u.tac.door > 0)?;
                    m.world.views.get(&u.inside?)?.doors.map(|d| d[usize::from(u.tac.door - 1)])
                });
                let mz = if cabin.is_some() { cabin } else if inf { v.filter(|v| v.gait.model != usize::MAX).map(|v| v.gait.muzzle).filter(|p| (*p - f).length() < 4.0) } else { v.and_then(|v| v.roof_gun.filter(|_| kind == faultline_core::DamageKind::Bullet).or(v.muzzle)) };
                let dark = !in_sight(from.0, from.1);
                let from = mz.map_or(f + Vec3::Y * if inf { 1.1 } else { sh }, |p| Vec3::new(p.x, p.y.max(f.y + 0.15), p.z));
                let hit = match g.entities.get(&target) {
                    Some(_) if air => crate::fx::Hit::Air,
                    Some(e) if e.kind == EntityKind::Building => crate::fx::Hit::Masonry,
                    // Rounds at soldiers mostly hit the ground around them.
                    Some(_) if t_inf => crate::fx::Hit::Ground,
                    Some(_) => crate::fx::Hit::Armour,
                    None => crate::fx::Hit::Ground,
                };
                // On the near face of it, not in the middle.
                let deep = g.entities.get(&target).and_then(cat::def_of).map_or(0.0, |d| if t_inf || air { 0.0 } else { cat::n(d, "size").max(cat::n(d, "r") * 0.8) }) as f32;
                let to = t + Vec3::Y * if hit == crate::fx::Hit::Ground { 0.1 } else { th.max(0.4) } - (t - f).normalize_or(Vec3::ZERO) * if hit == crate::fx::Hit::Ground { 0.0 } else { deep.min((t - f).length() * 0.7) };
                let to = if lured {
                    let way = (t - f).normalize_or(Vec3::X);
                    to + (Vec3::new(way.z, 0.0, -way.x) * if by % 2 == 0 { 9.0 } else { -9.0 }) - Vec3::Y * 2.5
                } else {
                    to
                };
                // A ship is hit somewhere along her side, wherever she has got to.
                let (to, ship) = match m.world.fx.strike(target, from).filter(|_| hit == crate::fx::Hit::Armour) {
                    Some((spot, at)) => (at, Some((target, spot))),
                    None if g.entities.get(&target).and_then(cat::def_of).is_some_and(|d| cat::s(d, "mk") == "ship") => (Vec3::new(to.x, tide(to.x, to.z) + 0.1, to.z), None),
                    None => (to, None),
                };
                let splash = splash_milli as f32 / 1000.0;
                // A building on the very wall or roof the shot meets.
                let met = if hit == crate::fx::Hit::Masonry && traced < 12 {
                    traced += 1;
                    m.world.meets(g, models, target, from, kind, splash)
                } else {
                    None
                };
                let (to, scar) = met.unwrap_or((to, None));
                let shot = crate::fx::Volley { from, feet: f, to, kind, splash, inf, hit, tracer: tracer(g, by), flight: flight as f32 / 30.0, round, dark, ship, scar };
                let arms = m.world.views.get(&by).filter(|_| g.entities.get(&by).and_then(cat::def_of).is_some_and(|d| cat::s(d, "mk") == "heli")).map(|v| ([v.guns, v.pods], v.shots));
                if crew.is_some() {
                    m.world.fx.stream(shot, 0.3, m.world.crews.speed(by));
                    continue;
                }
                if cabin.is_some() && kind == faultline_core::DamageKind::Bullet {
                    let on = g.entities.get(&by).and_then(|u| u.inside).map_or(Vec3::ZERO, |c| m.world.crews.speed(c));
                    m.world.fx.door(shot, on);
                    continue;
                }
                if g.entities.get(&by).and_then(cat::def_of).is_some_and(|d| cat::s(&d["w"], "proj") == "slug") {
                    m.world.fx.slug(shot);
                    // Dust along the line, wherever it passes low over the ground.
                    let (a, b) = (if dark { shot.to } else { shot.from }, shot.to + (shot.to - shot.from).normalize_or(Vec3::Z) * 9.0);
                    let n = ((b - a).length() / 3.4) as usize;
                    let low: Vec<Vec3> = (1..n.min(18)).map(|i| a.lerp(b, i as f32 / n as f32)).map(|p| Vec3::new(p.x, ground(g, p.x, p.z), p.z)).collect();
                    m.world.fx.furrow(&low, b - a, [0.56, 0.5, 0.41]);
                    continue;
                }
                m.world.fx.arms(shot, g.entities.get(&by).and_then(|e| e.catalog_id.as_deref()).unwrap_or(""), arms);
            }
            faultline_core::GameEvent::BatteryFired { site, barrel, from, to, flight, round, .. } => {
                let dark = !in_sight(from.0, from.1);
                let Some(o) = g.objectives.get(site as usize).filter(|_| !dark || in_sight(to.0, to.1)) else { continue };
                let at = |x: i32, z: i32| Vec3::new(x as f32 / 1000.0, ground(g, x as f32 / 1000.0, z as f32 / 1000.0), z as f32 / 1000.0);
                let (f, t) = (at(from.0, from.1), at(to.0, to.1));
                let base = Mat4::from_translation(at(o.x, o.z));
                let turret = m.world.turrets.get_mut(&(site as usize)).filter(|_| !dark);
                let from = turret.and_then(|b| b.fires(&models.list[models.get("b:heavygun")?], base, usize::from(barrel))).unwrap_or(f + Vec3::Y * 6.0);
                m.world.follow = Some((f.x, f.z));
                if m.world.shots.len() < 600 {
                    m.world.shots.extend([(f.x, f.z, time), (t.x, t.z, time)]);
                }
                if !dark {
                    m.world.fx.bangs.push(from);
                }
                let feet = Vec3::new(from.x, ground(g, from.x, from.z), from.z);
                let splash = faultline_core::battery::SPLASH as f32 / 1000.0;
                m.world.fx.fired(crate::fx::Volley { from, feet, to: t + Vec3::Y * 0.1, kind: faultline_core::DamageKind::Arty, splash, inf: false, hit: crate::fx::Hit::Ground, tracer: [1.0; 3], flight: flight as f32 / 30.0, round, dark, ship: None, scar: None });
            }
            faultline_core::GameEvent::EntityDestroyed { id, owner, building, catalog_id, by, at } => {
                if !in_sight(at.0, at.1) {
                    continue;
                }
                let down = if building { m.world.falls(g, models, id, time) } else { None };
                let d = catalog_id.as_deref().and_then(|c| if building { cat::cat().building(c) } else { cat::cat().unit(c) });
                let inf = d.is_some_and(|d| cat::s(d, "mk") == "inf");
                // Buildings have a size; vehicles go up in three: small, middling,
                // and those with a magazine or a fuel load aboard.
                let size = d.map_or(2.0, |d| match cat::s(d, "mk") {
                    _ if building => cat::n(d, "size") as f32,
                    "tank" | "spg" | "plane" | "ship" => 3.2,
                    _ if cat::n(d, "r") < 1.5 => 1.7,
                    "heli" => 2.4 + (cat::n(d, "r") as f32 - 2.4).max(0.0) * 0.95,
                    _ => 2.4,
                });
                let (x, z) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
                let v = m.world.views.get(&id);
                let rot = v.map_or(0.0, |v| v.rot);
                let alt = v.map_or(0.0, |v| v.alt);
                let ship = d.is_some_and(|d| cat::s(d, "mk") == "ship");
                let gy = if ship { tide(x, z) } else { v.map_or(ground(g, x, z), |v| v.over(ground(g, x, z))) };
                let model = catalog_id.as_deref().map(|c| format!("u:{c}")).filter(|k| !building && !inf && models.get(k).is_some());
                if let Some(v) = v.filter(|_| inf) {
                    // Which way it was hit: by a blast close by, else from
                    // where the killer stands.
                    let near = blasts.iter().filter(|b| (b.0 - x).hypot(b.1 - z) < b.2).min_by(|a, b| (a.0 - x).hypot(a.1 - z).total_cmp(&(b.0 - x).hypot(b.1 - z)));
                    let killer = by.and_then(|(_, k)| g.entities.get(&k));
                    let away = |fx: f32, fz: f32| Some((x - fx, z - fz)).filter(|d| d.0.hypot(d.1) > 0.05);
                    let blow = crate::gait::Blow {
                        dir: near.and_then(|b| away(b.0, b.1)).or(killer.and_then(|k| away(k.x as f32 / 1000.0, k.z as f32 / 1000.0))).or(Some(v.hit_dir).filter(|_| v.hit_at > 0.0)),
                        blast: near.is_some() || killer.is_some_and(|k| crate::gait::throws(k.spec.damage_kind)),
                        wait: (v.hit_at - time).clamp(0.0, 1.0),
                    };
                    let feet = Vec3::new(x, ground(g, x, z), z);
                    let look = d.and_then(|d| d["f"].as_str()).map(String::from);
                    if let Some(b) = crate::gait::Fallen::new(&v.gait, id, feet, v.rot, crate::prefs::unit_scale(), owner, look, blow, |x, z| ground(g, x, z)) {
                        m.world.fallen.add(b);
                    }
                }
                // A one-way drone or a car bomb is its own warhead: its hit has
                // been shown. A drone shot down first is a puff and some scraps.
                if d.is_some_and(|d| !building && cat::s(&d["w"], "type") == "kamikaze") {
                    let spent = v.is_some_and(|v| v.shots > 0);
                    if spent || d.is_some_and(|d| cat::s(d, "mk") == "drone") {
                        if !spent {
                            m.world.fx.scraps(Vec3::new(x, gy + alt, z), size);
                        }
                        continue;
                    }
                }
                if let Some(how) = down {
                    m.world.fx.razed(&how);
                } else if ship {
                    m.world.fx.founder(id, Vec3::new(x, gy, z), rot, model);
                } else if alt > 0.5 && !building {
                    let (vx, vz) = v.map_or((0.0, 0.0), |v| v.fl.vel);
                    m.world.fx.downed(Vec3::new(x, gy + alt, z), alt, Vec3::new(vx, 0.0, vz), size, rot, model);
                } else {
                    m.world.fx.died(Vec3::new(x, gy + alt, z), building, inf, size, rot, model);
                }
                if building {
                    m.world.strikes.felt(x, z, size * 1.6);
                }
            }
            _ => {}
        }
    }
    // Trench lines: the owner's always; the enemy's once seen (camouflaged
    // ones only while someone in them can be seen).
    let mut trench_cover: Vec<u32> = Vec::new();
    {
        let mut inst = mats.neutral();
        inst.tint = [1.0, 1.0, 1.0, 0.0];
        let mut earth = inst;
        earth.tint = [m.world.dig_soil[0] * 3.4, m.world.dig_soil[1] * 3.4, m.world.dig_soil[2] * 3.4, 0.0];
        // Wire is light against grass, dark against snow and sand.
        let snow = m.world.dig_cover == Some(crate::weather::Cover::Snow);
        let mut wire = inst;
        match m.world.dig_cover {
            Some(crate::weather::Cover::Snow) => wire.tint = [0.2, 0.21, 0.23, 0.0],
            Some(crate::weather::Cover::Sand) => wire.tint = [0.21, 0.18, 0.16, 0.0],
            _ => {}
        }
        // Not what has gone back into hiding, a mine above all.
        let hid = |id: &EntityId| g.entities.get(id).is_some_and(|e| g.players.get(e.owner).is_none_or(|p| p.team != team) && !m.sees_all() && g.hidden(team, e));
        let hard = |x: f32, z: f32| m.world.map3d.as_ref().is_some_and(|(_, w)| crate::dressing::paved(w, x, z)) || m.world.plan.covers(x, z);
        let mut digs: Vec<crate::digs::Dig> = m.world.works.iter().filter(|(id, _)| !hid(id)).filter_map(|(_, d)| d.clone()).collect();
        for t in &g.trenches {
            let stage = t.stage() as u8;
            let (cx, cz) = t.centre();
            let mine = g.players.get(t.owner).is_some_and(|p| p.team == team);
            let crew_seen = t.manned.iter().flatten().filter_map(|id| g.entities.get(id)).any(|e| sees(e));
            let shown = mine
                || !fogged
                || (g.sees_point(team, cx, cz) && (stage < 5 || crew_seen))
                || (stage < 5 && g.explored(team, cx, cz));
            if !shown {
                continue;
            }
            trench_cover.push(t.id);
            let slots: Vec<(f32, f32)> = t.slots.iter().map(|s| (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0)).collect();
            let front = (t.front.0 as f32 / 1000.0, t.front.1 as f32 / 1000.0);
            let long = slots.iter().map(|s| (s.0 - cx as f32 / 1000.0).hypot(s.1 - cz as f32 / 1000.0)).fold(0.0, f32::max);
            let mid = Vec3::new(cx as f32 / 1000.0, ground(g, cx as f32 / 1000.0, cz as f32 / 1000.0), cz as f32 / 1000.0);
            let drawn = camera.sees(mid, long + 12.0);
            if drawn && m.world.trenches.get(&t.id).is_none_or(|c| c.stage != stage || c.slots != slots.len() || time < c.at || time > c.at + 2.0 + (t.id % 16) as f32 * 0.1) {
                let belt: Vec<(f32, f32)> = t.wire_belt().iter().map(|s| (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0)).collect();
                let parts = crate::trenches::layout(stage, &slots, front, &belt, |x, z| ground(g, x, z), &hard);
                m.world.trenches.insert(t.id, Trench { stage, slots: slots.len(), at: time, parts });
            }
            for &(id, at) in m.world.trenches.get(&t.id).filter(|_| drawn).into_iter().flat_map(|c| &c.parts) {
                if snow && id == crate::trenches::CLODS {
                    continue;
                }
                if let Some(mi) = models.get(id) {
                    let look = match id {
                        crate::trenches::WIRE | crate::trenches::WIRE_END => wire,
                        _ if crate::trenches::earthen(id) => earth,
                        _ => inst,
                    };
                    push_model(&mut draws, &models.list[mi], at, look, |_| None);
                }
            }
            if stage > 0 && slots.len() > 1 {
                // Clear of the numbers buildings go by.
                digs.push(crate::digs::Dig { id: t.id | 1 << 31, what: crate::digs::What::Trench, stage, at: slots, front });
            }
        }
        if m.world.trenches.len() > g.trenches.len() {
            m.world.trenches.retain(|id, _| g.trenches.iter().any(|t| t.id == *id));
        }
        digs.extend(m.world.strikes.edges.digs());
        if let Some(now) = m.world.digs.now(digs) {
            m.world.digs = Arc::new(now);
        }
    }
    // What stands about in the bases, from close enough to make it out.
    if m.cam.dist < 150.0 {
        let near = m.cam.dist * 1.1 + 30.0;
        for (id, at) in m.world.plan.kit(m.cam.x, m.cam.z, near) {
            let Some(mi) = models.get(id) else { continue };
            let p = at.w_axis;
            let (y, r) = (ground(g, p.x, p.z), models.list[mi].radius * 0.72);
            m.world.fx.contact(Vec3::new(p.x, y, p.z), at.x_axis.z.atan2(at.x_axis.x), [r, -r, r], 0.0, 0.36);
            push_model(&mut draws, &models.list[mi], Mat4::from_translation(Vec3::Y * y) * at, view3d::civ_inst(), |_| None);
        }
    }
    // Civilians, where the player can see them.
    {
        let mut inst = mats.neutral();
        inst.tint = [1.0, 1.0, 1.0, 0.0];
        let scale = crate::prefs::unit_scale();
        let mut alive = std::collections::HashSet::new();
        for p in &g.people {
            if !in_sight(p.x, p.z) {
                continue;
            }
            alive.insert(p.id);
            let (x, z) = (p.x as f32 / 1000.0, p.z as f32 / 1000.0);
            let v = m.world.people.entry(p.id).or_insert(View::new(x, z, (p.id as f32 * 2.1) % std::f32::consts::TAU, 0.0));
            let (dx, dz) = (x - v.x, z - v.z);
            if dx * dx + dz * dz > 1e-6 {
                v.rot = turn(v.rot, dx.atan2(dz), (dt * 8.0).min(1.0));
                v.moving = 1.0;
            } else {
                v.moving = (v.moving - dt * 4.0).max(0.0);
            }
            (v.x, v.z) = (x, z);
            let Some(mi) = models.get(&crate::people::model_id(p.look)) else { continue };
            let (x, z) = v.gait.glide(x, z, time);
            let base = crate::people::place(x, ground(g, x, z), z, v.rot, scale);
            let pose = crate::gait::rig(mi).map(|r| v.gait.pose(r, &crate::gait::Doing::stroll(p.id, v.rot, scale), time, dt));
            inst.m[0][3] = 0.35 + 0.65 * v.moving;
            push_model(&mut draws, &models.list[mi], base, inst, |n| pose.as_ref().and_then(|p| p.part(n)));
        }
        m.world.people.retain(|id, _| alive.contains(id));
    }
    // Raiders on their way up the Chinook's ramp.
    {
        let (views, now) = (&m.world.views, (g.tick as f32 + m.acc * faultline_core::TICKS_PER_SECOND as f32) / faultline_core::TICKS_PER_SECOND as f32);
        let scale = crate::prefs::unit_scale();
        let ramp = |id| views.get(&id).and_then(|v| Some(((v.doors?[0] + v.doors?[1]) * 0.5, glam::Vec2::new(v.x, v.z))));
        let model = |id| g.entities.get(&id).and_then(|e| e.catalog_id.as_deref()).and_then(|c| models.get(&format!("u:{c}")));
        for r in m.world.strikes.raid.running(now, time, dt, scale, ramp, |x, z| ground(g, x, z), model) {
            let from = g.players.get(r.owner).map(|p| p.faction.key());
            push_model(&mut draws, &models.list[r.model], r.base, mats.inst(r.owner, from, false), |n| r.pose.part(n));
        }
    }
    // What lies loose on this map's ground, and its colours when kicked up.
    let map_look = m.world.map3d.as_ref().map(|(_, w)| (crate::looks::of(&m.map_id, w.info["biome"].as_str().unwrap_or("temperate")), w.clone()));
    let moves = map_look.is_some() && (crate::daylight::hour(m).is_some() || crate::storms::stirs(m));
    let light = map_look.as_ref().map(|(l, w)| crate::daylight::of(m, l, w.info["biome"].as_str().unwrap_or("temperate")));
    let night = light.map_or(0.0, |l| l.night);
    let lamps = crate::daylight::dark(m);
    m.world.light = light.filter(|_| moves);
    let full = light.map_or(0.0, |l| l.flood[0]);
    crate::lying::rise(full);
    let snowed = light.is_some_and(|l| l.air[2] > 0.0);
    let basins = g.terrain.as_ref().filter(|_| full > 0.0).map(faultline_core::basins::Basins::of);
    // Lamps come on one after another, each by its number.
    let on = |id: u32| crate::daylight::on(lamps, id);
    let dark = lamps > 0.0;
    m.world.fx.night = night;
    m.world.strikes.night = night;
    if m.world.strips.is_none_or(|s| s.0 != team) {
        let salvors = |f: &str| cat::cat().raw()["units"].as_object().is_some_and(|all| all.values().any(|d| cat::s(d, "f") == f && !d["salv"].is_null()));
        m.world.strips = Some((team, g.players.iter().any(|p| p.team == team && salvors(p.faction.key()))));
    }
    m.world.fx.salvage = m.world.strips.is_some_and(|s| s.1);
    crate::moorings::lights(&m.world.moorings, &mut m.world.fx, time);
    let mut scene = crate::near::Scene::default();
    if let Some((_, w)) = &m.world.map3d {
        let stands = |site: usize| !g.civ.iter().any(|c| c.site as usize == site && c.ruined);
        m.world.city.begin(&m.map_id, w);
        m.world.city.lighthouse(w, &mut m.world.fx, &mut scene, time, camera.eye(), stands);
    }
    let cover = map_look.as_ref().map_or(crate::weather::Cover::Bare, |(l, _)| crate::weather::Cover::of(l));
    let cover_cols = map_look.as_ref().map_or([[0.5; 3]; 3], |(l, w)| crate::weather::kick_colours(l, w));
    // Snow flies off the wheels, wet ground gives spray and no dust.
    let spray = light.and_then(|l| match l.air {
        [_, _, s, _] if s > 0.25 => Some((crate::weather::Cover::Snow, [[0.74, 0.78, 0.84]; 3], 0.8)),
        [w, ..] if w > 0.3 => Some((crate::weather::Cover::Snow, [[0.4, 0.42, 0.44]; 3], 0.45)),
        _ => None,
    });
    if let Some((l, w)) = &map_look {
        // Only what this viewer sees or knows of moves or stops anybody.
        let at = |e: &faultline_core::Entity| glam::Vec2::new(e.x as f32 / 1000.0, e.z as f32 / 1000.0);
        let army: Vec<(glam::Vec2, f32)> = g
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.inside.is_none() && !faultline_core::airborne(e) && !is_ship(e) && sees(e))
            .map(|e| (at(e), cat::def_of(e).map_or(1.0, |d| cat::n(d, "r") as f32) * crate::prefs::unit_scale()))
            .chain(g.people.iter().filter(|p| in_sight(p.x, p.z)).map(|p| (glam::Vec2::new(p.x as f32 / 1000.0, p.z as f32 / 1000.0), 0.4)))
            .collect();
        let bangs = std::mem::take(&mut m.world.fx.bangs);
        let shown = |p: Vec3, r: f32| camera.sees(p, r);
        let sky = crate::life::Sky { w, dt: if m.paused { 0.0 } else { dt }, bangs: &bangs, army: &army, dark, shown: &shown, few: crate::prefs::get().low() };
        for (model, inst) in m.world.life.birds(&m.map_id, l.weather == crate::looks::Weather::Ash, &sky) {
            if let Some(mi) = models.get(model) {
                draws.push(view3d::Draw { part: models.list[mi].first, inst });
            }
        }
        if let Some(mi) = models.get("mark:rotor") {
            for &(at, yaw, turn) in &m.world.rotors {
                let base = Mat4::from_rotation_translation(glam::Quat::from_rotation_y(yaw) * glam::Quat::from_rotation_z(turn + time * 1.1), at);
                push_model(&mut draws, &models.list[mi], base, view3d::civ_inst(), |_| None);
            }
        }
        // Steam, thinner up close so that it never hangs before the eye.
        let near = ((m.cam.dist - 55.0) / 40.0).clamp(0.0, 1.0);
        for (k, &at) in m.world.vents.iter().enumerate().filter(|_| near > 0.0) {
            m.world.fx.chimney(at, 6.0, 9.0, 0.9, 0.26 * near, (k as f32 * 0.37).fract());
        }
        for (k, &(at, [wide, high, thick])) in m.world.smokes.iter().enumerate() {
            m.world.fx.chimney(at, wide, high, 0.3, thick * (0.45 + 0.55 * near), (k as f32 * 0.29).fract());
        }
        if let Some((id, w)) = m.world.map3d.as_ref().filter(|(_, w)| !w.pools.is_empty()) {
            if m.world.locks.as_ref().is_none_or(|l| l.0 != *id) {
                m.world.locks = Some((id.clone(), crate::canal::Locks::new(w)));
            }
            let ships: Vec<(f32, f32)> = g.entities.values().filter(|e| e.kind == EntityKind::Unit && is_ship(e)).map(|e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0)).collect();
            let moving = m.world.locks.as_mut().map(|l| l.1.work(w, &ships, if m.paused { 0.0 } else { dt })).unwrap_or_default();
            for (name, base) in moving {
                let Some(mi) = models.get(name) else { continue };
                let inst = view3d::Inst { tint: [1.0, 1.0, 1.0, 2.0], ..view3d::civ_inst() };
                push_model(&mut draws, &models.list[mi], base, inst, |_| None);
            }
        }
        m.world.herds.begin(&m.map_id, w);
        m.world.hands.begin(&m.map_id);
        m.world.crew.begin(&m.map_id);
        m.world.folk.begin(&m.map_id, w);
        let (houses, craft) = std::mem::take(&mut m.world.houses);
        if !crate::prefs::get().low() {
            scene.dark = m.world.city.dark.clone();
            let ships: Vec<(glam::Vec2, f32)> = g.entities.values().filter(|e| e.kind == EntityKind::Unit && is_ship(e) && sees(e)).map(|e| (at(e), cat::def_of(e).map_or(2.0, |d| cat::n(d, "r") as f32))).collect();
            let built: Vec<glam::Vec2> = g
                .entities
                .values()
                .filter(|e| e.kind == EntityKind::Building && e.owner < g.players.len() && !e.catalog_id.as_deref().is_some_and(|c| c.starts_with("civ_")))
                .filter(|e| m.sees_all() || g.players[e.owner].team == team || (!fogged || g.explored(team, e.x, e.z)) && !g.hidden(team, e))
                .map(at)
                .collect();
            let dug: Vec<glam::Vec2> = m.world.digs.list.iter().filter(|d| d.what == crate::digs::What::Trench).flat_map(|d| d.at.iter().map(|p| glam::Vec2::from(*p))).collect();
            let mut shots = m.world.shots.clone();
            shots.extend(bangs.iter().map(|b| (b.x, b.z, time)));
            let view = crate::city::Scene { w, dt: if m.paused { 0.0 } else { dt }, time, lit: if dark { 1.0 } else { 0.0 }, shots: &shots, army: &army, ships: &ships, built: &built, dug: &dug, ground: &|x, z| ground(g, x, z), wet: &|x, z| g.under_water((x * 1000.0) as i32, (z * 1000.0) as i32), view: (glam::Vec2::new(m.cam.x, m.cam.z), m.cam.dist * 1.25 + 14.0), sees: &|x, z| in_sight((x * 1000.0) as i32, (z * 1000.0) as i32) };
            m.world.city.drive(&view);
            m.world.herds.graze(&view, &shown);
            let nation = |owner: usize| g.players.get(owner).and_then(|p| flag_no(p.faction.key())).unwrap_or(0);
            m.world.hands.work(&view, &m.world.plan, &houses, &nation);
            let near = m.cam.dist < 130.0;
            if near {
                m.world.crew.work(&view, &m.world.plan, &houses, &craft);
            }
            let mut roll = Vec::new();
            let mut alive = m.world.city.pieces(&view, &mut m.world.fx, &mut scene, &mut roll);
            draws.extend(m.world.herds.pieces(&view, &mut m.world.fx, models).into_iter().map(|(part, inst)| view3d::Draw { part, inst }));
            for (p, fwd, r, hard) in m.world.herds.runners() {
                m.world.fx.kick(Vec3::new(p.x, (view.ground)(p.x, p.y), p.y), Vec3::new(fwd.x, 0.0, fwd.y), r, hard, cover, &cover_cols, view.dt);
            }
            let coat = |owner: usize| {
                let i = mats.inst(owner, g.players.get(owner).map(|p| p.faction.key()), false);
                [i.pa, i.pb, i.pc]
            };
            m.world.hands.pieces(&view, &mut m.world.fx, &mut scene, &coat, &mut roll);
            let mut people = Vec::new();
            let eye = (glam::Vec2::new(m.cam.x, m.cam.z), if near { m.cam.dist * 1.1 + 20.0 } else { 0.0 });
            if near {
                let down: Vec<usize> = g.civ.iter().filter(|c| c.ruined).map(|c| c.site as usize).collect();
                m.world.folk.work(&view, eye, &down, &|x, z| m.world.plan.covers(x, z));
            }
            m.world.folk.pieces(&view, &mut m.world.fx, &mut scene, eye, &mut alive);
            if near {
                people.extend(m.world.folk.figures(&view, models, eye, crate::prefs::unit_scale(), &mut alive));
                m.world.crew.pieces(&view, &mut m.world.fx, &mut scene, &coat, &mut alive, &mut roll);
                people.extend(m.world.hands.figures(&view, models, eye, crate::prefs::unit_scale(), &mut m.world.fx, &mut scene, &mut alive));
                people.extend(m.world.crew.figures(&view, models, eye, crate::prefs::unit_scale(), &mut m.world.fx, &mut scene, &mut alive));
            }
            let mut cloth = mats.neutral();
            cloth.tint = [1.0, 1.0, 1.0, 0.0];
            for r in &roll {
                let Some(mi) = models.get(r.make.id) else { continue };
                let mut inst = view3d::Inst { tint: [1.0, 1.0, 1.0, 2.69], pa: r.coat[0], pb: r.coat[1], pc: r.coat[2], ..view3d::Inst::new(Mat4::IDENTITY) };
                inst.m[0][3] = r.moving;
                push_model(&mut draws, &models.list[mi], r.base, inst, |n| r.make.part(n, &r.drive));
                // Whoever drives it, from close enough to make him out.
                let (Some(rider), true) = (r.rider, near) else { continue };
                if let Some((mi, base, pose)) = r.seated(models, rider, r.make.id.starts_with("kit:").then(|| nation(r.owner)), time) {
                    cloth.m[0][3] = 0.35;
                    push_model(&mut draws, &models.list[mi], base, cloth, |n| pose.part(n));
                }
            }
            for p in alive {
                let Some(mi) = models.get(p.model) else { continue };
                let mut inst = view3d::Inst { tint: [p.tint[0], p.tint[1], p.tint[2], 2.69], ..view3d::Inst::new(Mat4::IDENTITY) };
                inst.m[0][3] = p.moving;
                push_model(&mut draws, &models.list[mi], p.base, inst, |_| None);
            }
            for f in people {
                cloth.m[0][3] = 0.35 + 0.65 * f.go;
                push_model(&mut draws, &models.list[f.model], f.base, cloth, |n| f.pose.as_ref().and_then(|p| p.part(n)));
            }
        }
    }
    let map_paved = map_look.as_ref().map(|(_, w)| {
        let w = w.clone();
        move |x: f32, z: f32| crate::dressing::paved(&w, x, z)
    });
    m.world.trail.begin(&m.map_id);
    if let Some((id, w)) = &m.world.map3d {
        m.world.veil.begin(id, w);
    }
    let t_push = Instant::now();
    let mut steps: std::collections::HashMap<EntityId, (f32, f32)> = std::collections::HashMap::new();
    for air in [false, true] {
        let (ids, hulls): (Vec<EntityId>, Vec<crate::spread::Hull>) = g
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Unit && e.inside.is_none() && faultline_core::airborne(e) == air && sees(e))
            .filter_map(|e| {
                let d = cat::def_of(e).filter(|d| cat::s(d, "mk") != "inf")?;
                let k = crate::prefs::unit_scale();
                let mut r = cat::n(d, "r") as f32 * k * if air { 1.25 } else { 0.95 };
                // Rotors and wings reach well past the hull.
                if let (true, Some(i)) = (air, e.catalog_id.as_deref().and_then(|c| models.get(&format!("u:{c}")))) {
                    r = r.max(models.list[i].radius * k * 0.7);
                }
                let mut h = crate::spread::Hull { x: e.x as f32 / 1000.0, z: e.z as f32 / 1000.0, r, half: 0.0, ux: 0.0, uz: 1.0 };
                // On the ground, the outline of the hull the way it stands.
                if let (false, Some(f), Some(v)) = (air, e.catalog_id.as_deref().and_then(|c| models.get(&format!("u:{c}"))).map(|i| models.list[i].foot), m.world.views.get(&e.id)) {
                    if f[0] > 0.3 {
                        (h.uz, h.ux) = (v.rot.cos(), v.rot.sin());
                        h.r = f[0] * k * 1.06;
                        h.half = ((f[2] - f[1]) * 0.5 * k - h.r * 0.7).max(0.0);
                    }
                }
                Some((e.id, h))
            })
            .unzip();
        steps.extend(ids.into_iter().zip(crate::spread::apart(&hulls)));
    }
    // Who works on which site, and the lights over the sites after dark.
    let crews: std::collections::HashMap<EntityId, (f32, f32)> = g
        .entities
        .values()
        .filter_map(|e| match e.order {
            faultline_core::Order::Build { target } if e.kind == EntityKind::Unit => Some((target, (e.x as f32 / 1000.0, e.z as f32 / 1000.0))),
            _ => None,
        })
        .collect();
    m.world.ropes.retain(|r| time - r.2 < SLIDE);
    for e in g.entities.values().filter(|e| e.inside.is_none()) {
        let building = e.kind == EntityKind::Building;
        let own_team = g.players.get(e.owner).is_some_and(|p| p.team == team);
        // Dormant agents and soldiers in disguise look like any civilian to
        // the enemy: drawn as one, with no ring, health bar or pick.
        let posing = !m.sees_all() && !own_team && g.poses_as_civilian(team, e);
        let civ_look = if e.tac.covert.agent.is_some() {
            Some(e.tac.covert.look)
        } else if e.tac.covert.disguised && (own_team || posing || m.sees_all()) {
            Some((e.id % u32::from(crate::people::LOOKS)) as u8)
        } else {
            None
        };
        if posing {
            let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let v = m.world.views.entry(e.id).or_insert(View::new(x, z, (e.id as f32 * 2.4) % std::f32::consts::TAU, 0.0));
            let (dx, dz) = (x - v.x, z - v.z);
            if dx * dx + dz * dz > 1e-6 {
                v.rot = turn(v.rot, dx.atan2(dz), (dt * 8.0).min(1.0));
                v.moving = 1.0;
            } else {
                v.moving = (v.moving - dt * 4.0).max(0.0);
            }
            (v.x, v.z) = (x, z);
            seen.insert(e.id);
            if let Some(mi) = models.get(&crate::people::model_id(civ_look.unwrap_or(0))) {
                let mut inst = mats.neutral();
                inst.tint = [1.0, 1.0, 1.0, 0.0];
                let scale = crate::prefs::unit_scale();
                let (x, z) = v.gait.glide(x, z, time);
                let base = crate::people::place(x, ground(g, x, z), z, v.rot, scale);
                let pose = crate::gait::rig(mi).map(|r| v.gait.pose(r, &crate::gait::Doing::stroll(e.id, v.rot, scale), time, dt));
                inst.m[0][3] = 0.35 + 0.65 * v.moving;
                push_model(&mut draws, &models.list[mi], base, inst, |n| pose.as_ref().and_then(|p| p.part(n)));
            }
            continue;
        }
        let visible = if building { own_team || ((!fogged || g.explored(team, e.x, e.z)) && !(!m.sees_all() && g.hidden(team, e))) } else { sees(e) };
        if !visible {
            continue;
        }
        seen.insert(e.id);
        if e.catalog_id.as_deref().is_some_and(|c| c.starts_with("civ_")) {
            continue; // drawn with the map's civilian buildings below
        }
        let x = e.x as f32 / 1000.0;
        let z = e.z as f32 / 1000.0;
        let gy = ground(g, x, z);
        let def = cat::def_of(e);
        let cid = e.catalog_id.clone().unwrap_or_default();
        let model_id = match civ_look {
            Some(k) => crate::people::model_id(k),
            None if building => format!("b:{cid}"),
            None => format!("u:{cid}"),
        };
        let mk = def.map_or("", |d| cat::s(d, "mk"));
        let flies = matches!(mk, "heli" | "jet" | "plane" | "drone" | "blimp");
        let airborne = flies && !e.parked;
        let flying = if def.is_some_and(|d| d.get("role").is_some()) { 0.68 } else { 0.8 };
        // Fixed-wing (jets, transports, winged drones) fly on their wings;
        // helicopters, quadcopters and airships can hover.
        let winged = matches!(mk, "jet" | "plane") || (mk == "drone" && def.is_some_and(|d| d["fw"].as_bool() == Some(true)));
        let kamikaze = def.is_some_and(|d| d["w"]["type"] == "kamikaze");
        // Airships ride higher than helicopters: the spy balloon far above
        // the guns. Others stack by type: quadcopters low, jets high.
        let fly_alt = if mk == "blimp" {
            def.map_or(14.0, |d| cat::n(d, "alt") as f32 * 0.85)
        } else {
            // Stepped a little by unit so neighbours circling the same
            // spot pass above and below each other.
            5.0 + def.map_or(13.0, |d| cat::n(d, "alt")) as f32 * 0.3 + (e.id % 4) as f32 * 0.6
        };
        // View state: heading from movement, smoothed like the browser's lerps.
        let v = m.world.views.entry(e.id).or_insert_with(|| View::new(x, z, crate::landing::set_down(g, e.id).unwrap_or((e.id as f32 * 2.4) % std::f32::consts::TAU), if airborne { fly_alt } else { 0.0 }));
        let (dx, dz) = (x - v.x, z - v.z);
        let moved = (dx * dx + dz * dz).sqrt();
        // Face the way it travels; a shove from a neighbour doesn't turn an idle unit.
        let steering = !matches!(e.order, faultline_core::Order::Idle | faultline_core::Order::Guard { .. }) || moved > 0.05;
        let was = v.rot;
        let walks = mk == "inf" && models.get(&model_id).is_some_and(|mi| crate::gait::rig(mi).is_some());
        let foot_was = v.gait.shown();
        if !walks && !building {
            let mut to = steps.get(&e.id).copied().unwrap_or_default();
            if !flies && to != (0.0, 0.0) {
                // Never off the side of a bridge or up a cliff: forward or back only, or not at all.
                let off = |t: (f32, f32)| (ground(g, x + t.0, z + t.1) - gy).abs() > 0.6;
                if off(to) {
                    let (uz, ux) = (v.rot.cos(), v.rot.sin());
                    let k = to.0 * ux + to.1 * uz;
                    to = (ux * k, uz * k);
                    if off(to) {
                        to = (0.0, 0.0);
                    }
                }
            }
            let k = (dt * if flies { 1.2 } else { 2.5 }).min(1.0);
            v.step = (v.step.0 + (to.0 - v.step.0) * k, v.step.1 + (to.1 - v.step.1) * k);
        }
        let heft = crate::hover::heft(def.map_or(2.0, |d| cat::n(d, "r")) as f32);
        let (x, z) = if flies {
            let (x, z) = v.fl.track(x, z, dx, dz, moved, time, airborne);
            let (x, z) = if mk == "heli" && airborne {
                let goal = match e.order {
                    faultline_core::Order::Move { x, z } | faultline_core::Order::AttackMove { x, z } => Some(glam::Vec2::new(x as f32, z as f32) / 1000.0),
                    _ => None,
                };
                v.hover.follow(glam::Vec2::new(x, z), v.fl.vel.into(), goal, heft, dt).into()
            } else {
                v.hover.land();
                (x, z)
            };
            (x + v.step.0, z + v.step.1)
        } else if walks {
            v.gait.glide(x, z, time)
        } else {
            (x + v.step.0, z + v.step.1)
        };
        let gy = if flies || v.step == (0.0, 0.0) { gy } else { ground(g, x, z) };
        // Turret toward the attack target, or whatever it last shot at.
        let recent = v.aim.filter(|a| time - a.1 < 2.5).map(|a| a.0);
        let aim_at = match &e.order {
            faultline_core::Order::Attack { target } => Some(*target),
            _ => None,
        }
        .or(recent)
        .and_then(|t| g.entities.get(&t));
        let aim = match (&e.order, e.tac.clear_at) {
            // Force attack or a bridge strike: onto the spot being shelled.
            (faultline_core::Order::FireAt { x: ax, z: az }, _) => Some(((ax - e.x) as f32).atan2((az - e.z) as f32)),
            (faultline_core::Order::Bridge { repair: false, .. }, Some((ax, az))) => Some(((ax - e.x) as f32).atan2((az - e.z) as f32)),
            _ => aim_at.map(|t| ((t.x - e.x) as f32).atan2((t.z - e.z) as f32)),
        };
        if airborne && winged {
            // Nose along the flight path the sim keeps: a plane always
            // points where it is going.
            let want = if e.wing != (0, 0) { (e.wing.0 as f32).atan2(e.wing.1 as f32) } else if moved > 0.004 { dx.atan2(dz) } else { v.rot };
            v.rot = turn(v.rot, want, (dt * 14.0).min(1.0));
            v.moving = 1.0;
        } else if airborne {
            // Rotorcraft and airships yaw at their own rate: into the
            // direction of travel, or onto what they are shooting at while
            // they hover. Airships swing round slowly.
            let rate = def.map_or(2.0, |d| cat::n(d, "turn")).clamp(0.3, 4.0) as f32 * if mk == "blimp" { 0.5 } else if mk == "heli" { 1.1 - 0.5 * heft } else { 0.8 };
            let (vx, vz) = v.fl.vel;
            let speed = (vx * vx + vz * vz).sqrt();
            // One that circles its target keeps its nose on it.
            let circling = matches!(e.order, faultline_core::Order::Attack { .. }) && def.is_some_and(|d| cat::n(d, "strafe") > 0.0);
            let want = if circling && aim.is_some() {
                aim
            } else if speed > 1.5 && moved > 0.0005 || speed > 3.0 {
                Some(vx.atan2(vz))
            } else if mk != "blimp" {
                aim.or_else(|| (e.tac.hold_face != (0, 0)).then(|| (e.tac.hold_face.0 as f32).atan2(e.tac.hold_face.1 as f32)))
            } else {
                None
            };
            if let Some(want) = want {
                v.rot = turn_at(v.rot, want, rate * dt);
            }
            v.moving = if speed > 0.5 { 1.0 } else { (v.moving - dt * 4.0).max(0.0) };
        } else if moved > 0.004 && !building && steering {
            let want = dx.atan2(dz);
            v.rot = turn(v.rot, want, (dt * 8.0).min(1.0));
            v.moving = 1.0;
        } else if let (faultline_core::Order::Clear { .. } | faultline_core::Order::Build { .. }, Some(at), None) = (&e.order, e.tac.clear_at, e.tac.clear_go) {
            // A dozer at work: blade to the tree or rock, dust flying.
            let (ax, az) = (at.0 as f32 / 1000.0, at.1 as f32 / 1000.0);
            let want = (ax - x).atan2(az - z);
            v.rot = turn(v.rot, want, (dt * 4.0).min(1.0));
            v.moving = (v.moving - dt * 4.0).max(0.0);
            let blade = Vec3::new(x + (ax - x) * 0.55, 0.0, z + (az - z) * 0.55);
            if visible {
                m.world.fx.dozing(Vec3::new(blade.x, ground(g, blade.x, blade.z), blade.z), dt);
            }
        } else if !building && e.tac.hold_face != (0, 0) && matches!(e.order, faultline_core::Order::Idle) && !(walks && aim.is_some()) {
            // Aimed formation: turn to face the way it was aimed.
            let want = (e.tac.hold_face.0 as f32).atan2(e.tac.hold_face.1 as f32);
            v.rot = turn(v.rot, want, (dt * 4.0).min(1.0));
            v.moving = (v.moving - dt * 4.0).max(0.0);
        } else {
            v.moving = (v.moving - dt * 4.0).max(0.0);
        }
        // Altitude: climb out and settle on the pad smoothly; a kamikaze
        // drone dives onto its target over its last 25 m.
        let mut alt_goal = if airborne { fly_alt } else { 0.0 };
        let mut climb = 2.5;
        if airborne && kamikaze {
            if let Some(t) = aim_at {
                let d = (((t.x - e.x) as f32).powi(2) + ((t.z - e.z) as f32).powi(2)).sqrt() / 1000.0;
                let th = if faultline_core::airborne(t) { fly_alt } else { 0.8 };
                let k = ((d - 2.0) / 23.0).clamp(0.0, 1.0);
                alt_goal = th + (fly_alt - th) * k * k.sqrt();
                climb = 6.0;
            }
        }
        if let Some(h) = crate::raids::waiting(g, e).or_else(|| m.world.strikes.edges.level(e.id)) {
            alt_goal = h;
        }
        let alt0 = v.alt;
        v.alt += (alt_goal - v.alt) * (dt * climb).min(1.0);
        let (bank, pitch) = v.fl.attitude(mk, winged, airborne, turn(0.0, v.rot - was, 1.0), v.rot, v.alt - alt0, dt, def.map_or(10.0, |d| cat::n(d, "speed")) as f32);
        v.bank += (bank - v.bank) * (dt * 3.5).min(1.0);
        let pitch = if mk == "heli" && airborne && dt > 0.0 {
            let (bank, pitch) = v.hover.lean(v.rot, (v.alt - alt0) / dt, def.map_or(10.0, |d| cat::n(d, "speed")) as f32, heft, e.id as f32 * 1.7, time, dt);
            v.bank = bank;
            pitch
        } else {
            pitch
        };
        // To or from a landing pad it has a flight path of its own.
        let lift = if airborne { m.world.landing.fly(g, models, e, flying * crate::prefs::unit_scale(), |x, z| ground(g, x, z)) } else { None };
        let (x, z, pitch) = lift.as_ref().map_or((x, z, pitch), |p| {
            (v.rot, v.alt, v.bank) = (p.yaw, p.alt, p.roll);
            (p.x, p.z, p.pitch)
        });
        let bank = v.bank;
        let (from_x, from_z) = foot_was.filter(|_| walks).unwrap_or((v.x, v.z));
        v.x = e.x as f32 / 1000.0;
        v.z = e.z as f32 / 1000.0;
        let want_t = aim.map_or(if building { v.turret } else { 0.0 }, |a| if building { a } else { a - v.rot });
        v.turret = turn(v.turret, want_t, (dt * 5.0).min(1.0));
        let air_pitch = pitch;
        let under = ground(g, x, z);
        let gy = if let Some(p) = &lift {
            *v.fl.floor.insert(p.floor)
        } else if flies {
            // It climbs before it comes to a cliff, and keeps its wings clear of one beside it.
            let vel = v.fl.vel;
            let ahead = |t: f32| ground(g, x + vel.0 * t, z + vel.1 * t);
            let gr = if airborne && alt_goal >= fly_alt {
                let beside = [(4.5, 0.0), (-4.5, 0.0), (0.0, 4.5), (0.0, -4.5)].map(|(a, b)| ground(g, x + a, z + b));
                beside.into_iter().chain([0.3, 0.6, 0.9, 1.2, 1.5].map(ahead)).fold(under, f32::max)
            } else {
                under
            };
            if v.alt > 0.5 { v.fl.ground(gr, under, dt) } else { *v.fl.floor.insert(under) }
        } else if walks {
            ground(g, x, z)
        } else {
            gy
        };
        if let Some(r) = models.get(&model_id).filter(|_| walks).and_then(crate::gait::rig) {
            v.rot = v.gait.face(v.rot, aim, r.crew(), dt);
        }
        if flies {
            v.spin.run(airborne, dt);
        }
        let spin = v.spin;
        let (rot, turret, alt, moving) = (v.rot, v.turret, v.alt, v.moving);
        // Hit reaction and gun recoil.
        let since = time - v.hit_at;
        let (flash, jolt) = if (0.0..0.35).contains(&since) { (v.hit_k * (1.0 - since / 0.12).max(0.0), v.hit_k * (1.0 - since / 0.35)) } else { (0.0, 0.0) };
        let rs = time - v.recoil_at;
        let recoil = if (0.0..0.4).contains(&rs) { (1.0 - rs / 0.4).powi(2) } else { 0.0 };
        let shove = if mk == "inf" { 0.22 } else { 0.14 } * jolt;
        let back = rot + if building { 0.0 } else { turret };
        let (jx, jz) = (v.hit_dir.0 * shove - back.sin() * recoil * 0.3, v.hit_dir.1 * shove - back.cos() * recoil * 0.3);
        let Some(mi) = models.get(&model_id) else { continue };
        let model = &models.list[mi];
        let scale = match mk {
            "heli" => flying,
            "jet" => 0.85,
            // Soldiers grow a little as the camera pulls back, or they are lost among the grass.
            "inf" => 1.0 + 0.34 * ((m.cam.dist - 58.0) / 82.0).clamp(0.0, 1.0),
            // Vehicles less, and later. Ships fit their berths as they are.
            "ship" | "blimp" => 1.0,
            _ if building => 1.0,
            _ => 1.0 + 0.2 * ((m.cam.dist - 95.0) / 80.0).clamp(0.0, 1.0),
        } * if building { 1.0 } else { crate::prefs::unit_scale() };
        let bob = if lift.is_some() { 0.0 } else if mk == "blimp" { (time * 0.45 + e.id as f32).sin() * 0.35 } else if alt > 1.0 && !winged { (time * 1.3 + e.id as f32).sin() * 0.15 } else { 0.0 };
        let ship = mk == "ship";
        let y = if ship {
            // Ships ride the swell at the waterline; submarines run awash.
            let sub = def.is_some_and(|d| !d["sub"].is_null() && d["sub"].as_bool() != Some(false));
            let swell = (time * 1.1 + e.id as f32 * 0.7).sin() * 0.07;
            tide(x, z) + if sub { -0.35 } else { 0.0 } + swell
        } else {
            // Dug-in soldiers stand down in their trench, once they are in it.
            let deep = crate::digs::size(e.dig.stage() as u8).1 * 0.82;
            let sunk = match e.dig.trench.filter(|_| deep > 0.0).and_then(|id| g.trenches.iter().find(|t| t.id == id)) {
                Some(t) if t.slots.len() > 1 => {
                    let slots: Vec<(f32, f32)> = t.slots.iter().map(|s| (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0)).collect();
                    let off = crate::digs::out_of(&slots, (t.front.0 as f32 / 1000.0, t.front.1 as f32 / 1000.0), t.stage() as u8, (x, z));
                    deep * (1.0 - ((off - 0.45) / 0.6).clamp(0.0, 1.0))
                }
                _ => 0.0,
            };
            v.sunk += (sunk - v.sunk) * (dt * 5.0).min(1.0);
            gy + alt + bob + if mk == "jet" && alt > 1.0 { 0.55 } else { 0.0 } - v.sunk
        };
        // Down the rope: hand over hand from the door, then onto the feet.
        let (x, y, z) = match m.world.ropes.iter().find(|r| r.0 == e.id) {
            Some(&(_, top, t0, _)) => {
                let k = ((time - t0) / SLIDE).clamp(0.0, 1.0);
                let near = (k * 4.0 - 3.0).max(0.0);
                (top.x + (x - top.x) * near, top.y - 0.6 + (y - top.y + 0.6) * k, top.z + (z - top.z) * near)
            }
            None => (x, y, z),
        };
        // Ground units tilt with the slope; ships pitch and roll with the waves.
        let (pitch, roll) = if ship {
            let p = (time * 0.9 + e.id as f32 * 1.3).sin() * 0.025 + moving * 0.03;
            (-p, (time * 1.3 + e.id as f32 * 0.4).sin() * 0.04)
        } else if !building && !flies && mk != "inf" {
            let r = def.map_or(1.4, |d| cat::n(d, "r")).max(0.8) as f32;
            let (s, c) = (rot.sin(), rot.cos());
            // The edge of a bridge deck is a drop, not a slope: a vehicle
            // on it follows the deck, one beside it the ground.
            let on = on_bridge(g, x, z);
            let h = |px: f32, pz: f32| if on_bridge(g, px, pz) == on { ground(g, px, pz) } else { gy };
            let hx = h(x + r, z) - h(x - r, z);
            let hz = h(x, z + r) - h(x, z - r);
            (-(hx * s + hz * c).atan2(2.0 * r), (hx * c - hz * s).atan2(2.0 * r))
        } else {
            (air_pitch, bank)
        };
        let (jx, jz) = if building || airborne { (0.0, 0.0) } else { (jx, jz) };
        let base = Mat4::from_translation(Vec3::new(x + jx, y, z + jz))
            * Mat4::from_euler(glam::EulerRot::YXZ, if building { building_yaw(e) } else { rot }, pitch, roll + if building { 0.0 } else { jolt * 0.05 * v_sign(e.id) })
            * Mat4::from_scale(Vec3::splat(scale));
        let from = def.and_then(|d| d["f"].as_str());
        let mut inst = mats.inst(e.owner, from, building);
        if building && e.construction.is_none() {
            inst.pb[3] += worn(e.hp as f32 / e.spec.hp.max(1) as f32);
        }
        // Captured: it flies the flag of whoever holds it now.
        let now = g.players.get(e.owner).map_or("", |p| p.faction.key());
        let mine = building && cid == faultline_core::sim::materials::MINE;
        if let (true, Some(n)) = (mine || from.is_some_and(|f| f != now), flag_of(now, ship)) {
            inst.team[3] += 2000.0 * (n + 1) as f32;
        }
        let xray = !building && !airborne && !ship && e.dig.stage() == faultline_core::DigStage::None;
        // A raid cut its power, or its owner had the lights put out.
        let unlit = building && (m.world.strikes.raid.unlit(e) || g.craft.unlit.contains(&e.owner));
        if unlit && inst.team[3] == 1e4 {
            inst.team[3] = view3d::IDLE;
        }
        // What the map comes with is lit already. By day too: its lamps show in the shade.
        if building && !unlit && e.construction.is_none() && !matches!(cid.as_str(), "port" | "refinery" | "derrick" | "landmark" | "depot" | "heavygun" | "landpad" | "fortgun") {
            let half = def.filter(|d| cat::n(d, "size") >= 1.0 && !d["soft"].as_bool().unwrap_or(false) && !d["bait"].as_bool().unwrap_or(false)).map(cat::halves);
            let fit = m.world.fittings.entry(mi).or_insert_with(|| Arc::new(crate::night::Fittings::of(models, mi, half)));
            if let Some(p) = fit.door.filter(|_| on(e.id as u32)) {
                m.world.fx.dot(base.transform_point3(p), [1.0, 0.8, 0.52], 0.45);
            }
            scene.camps.push(crate::near::Camp { id: u64::from(e.id), at: base, fit: fit.clone() });
        }
        // What it is at, for its own people and to look at.
        let mut open = 0.0;
        if let (true, true, Some(d)) = (building, e.construction.is_none(), def) {
            use crate::crew::{House, Role};
            let role = match cat::s(d, "role") {
                "hq" => Role::Hq,
                "barracks" => Role::Barracks,
                "factory" => Role::Factory,
                "airfield" => Role::Airfield,
                "hillgun" => Role::Gun,
                _ => Role::Other,
            };
            let near = (x - m.cam.x).hypot(z - m.cam.z) < m.cam.dist * 1.5 + 30.0;
            if let (Some(built), true) = (from.and_then(flag_no), near && (!fogged || g.sees(team, e))) {
                let f = |v: &serde_json::Value, k: usize| v[k].as_f64().unwrap_or(0.0) as f32;
                let (door, staff) = (&model.meta["works"]["door"], &model.meta["hoist"]);
                let (w, l) = cat::halves(d);
                let house = House {
                    id: e.id as u32, owner: e.owner, built, nation: flag_no(now).unwrap_or(built), role, at: glam::Vec2::new(x, z), yaw: building_yaw(e), half: glam::Vec2::new(w, l),
                    busy: !e.production.is_empty() && !unlit && e.emp_ticks == 0, hurt: e.hp as f32 / e.spec.hp.max(1) as f32,
                    aim: building_yaw(e) + turret, fired: time - v.recoil_at,
                    door: door.is_array().then(|| std::array::from_fn(|k| f(door, k))), hoist: staff.is_array().then(|| std::array::from_fn(|k| f(staff, k))),
                };
                if matches!(role, Role::Barracks | Role::Factory | Role::Airfield) {
                    open = m.world.shops.tend(house.id, house.busy, if m.paused { 0.0 } else { dt });
                    crate::works::Works::glow(&house, &model.meta["works"]["vents"], &base, open, dark, time, &mut m.world.fx, &mut scene);
                }
                m.world.houses.0.push(house);
            }
        } else if let (false, true, Some(d)) = (building, e.parked, def) {
            if !fogged || g.sees(team, e) {
                m.world.houses.1.push(crate::crew::Craft { id: e.id as u32, at: glam::Vec2::new(x, z), yaw: rot, half: cat::n(d, "r") as f32 * scale, top: model.top * scale });
            }
        }
        let flag = if building { m.world.crew.flag(e.id as u32) } else { 0.0 };
        if building && model.part("radar").is_some() {
            // Dead without power, slow when there is too little.
            let want = if unlit || e.emp_ticks > 0 { 0.0 } else if own_team && g.players.get(e.owner).is_some_and(|p| p.low_power) { 0.3 } else { 1.0 };
            v.sweep.1 += (want - v.sweep.1) * (dt * 0.8).min(1.0);
            v.sweep.0 = (v.sweep.0 + if m.paused { 0.0 } else { dt * 1.4 * v.sweep.1 }) % std::f32::consts::TAU;
        }
        let sweep = v.sweep.0;
        if building && e.construction.is_none() {
            let roof = m.world.veil.roof(models, mi) * scale;
            m.world.veil.wall(Vec3::new(x, y, z), building_yaw(e), def.map_or((2.0, 2.0), cat::halves), roof);
        }
        // How far any of it moved since the last frame, in ground units.
        let now = [x + jx, y, z + jz, rot, turret];
        let went = (now[0] - v.drawn[0]).hypot(now[2] - v.drawn[2]) + (now[1] - v.drawn[1]).abs() + 1.5 * ((now[3] - v.drawn[3]).abs() + (now[4] - v.drawn[4]).abs());
        v.drawn = now;
        if building {
            // One number for all its parts, however they turn.
            inst.tint[3] = 3.001 + 0.018 * crate::rubble::own(Vec3::new(x, y, z));
            // All of a gun position is as low as the dust lies: spare the gun
            // and its crew, that and the soil a wall takes on.
            if cid.ends_with("_hillgun") {
                inst.pb[3] -= 0.3;
                inst.dust[3] = 0.15;
            }
            if scale == 1.0 {
                inst.pc[3] = slab_of(model);
            }
        }
        inst.m[0][3] = (went * 40.0).min(1.0).max(if mk == "inf" { 0.35 } else if airborne || time - v.recoil_at < 0.5 { 0.5 } else { 0.0 });
        if !building && snowed {
            // Snow stays on whoever stands still, in a minute and a half.
            let (to, secs) = if airborne || moving > 0.2 || v.spin.k > 0.2 { (1.0, 5.0) } else { (if mk == "inf" { 0.6 } else { 0.0 }, 90.0) };
            v.cleared += (to - v.cleared).clamp(-dt / secs, dt / secs);
            inst.m[0][3] += 2.0 * (v.cleared * 15.0).round();
        }
        if !building {
            // No two look alike: its own number, dirt and patched plate.
            inst.tint[3] = (e.id as u32 % 62) as f32 / 62.0 * 0.4;
            // One of ours that the enemy cannot see turns half see-through,
            // over half a second: below zero its number, then how far.
            let to = if low.is_none() && own_team && unseen(g, e) && !crate::edges::dug(e) { 1.0 } else { 0.0 };
            v.unseen += (to - v.unseen).clamp(-dt * 2.0, dt * 2.0);
            // Not a soldier, there is too little of him: he has the eye over him.
            if v.unseen > 0.01 && mk != "inf" {
                // Of a submarine the water hides enough.
                let thin = if mk == "ship" { 0.25 } else { 1.0 };
                inst.tint[3] = -1.0 - (e.id as u32 % 62) as f32 - v.unseen.min(1.0) * thin * 0.9;
            }
            // Team-coloured outline, and the hit flash (see fs_model).
            // Two less for one in the air: no outline of its own behind things.
            inst.dust[3] = if airborne { -3.0 } else { -1.0 } - flash.min(1.0);
            // A few pixels of cloth are lost in the dark where a hull is not.
            if night > 0.0 && mk == "inf" {
                let k = 1.0 + 0.6 * night;
                inst.tint = [k, k, k, inst.tint[3]];
            }
        }
        // Going up: its frame round it, a crew at the edge, a light over it.
        let work = e.construction.as_ref().map(|c| c.ticks_done as f32 / c.ticks_required.max(1) as f32);
        if rough(e) {
            // Its outline over the trees, until the ground is clear.
            let mut plan = view3d::Inst::new(Mat4::IDENTITY);
            let c = to_f(theme::sig(CLEAR_FIRST));
            plan.tint = [c[0], c[1], c[2], 0.0];
            push_model(&mut ghosts, model, base, plan, |_| None);
            crate::scaffold::begun(&mut inst, y, -1.0, 0.0);
        } else if let Some(k) = work {
            let plan = m.world.plans.entry(mi).or_insert_with(|| crate::scaffold::Plan::of(models, mi));
            crate::scaffold::begun(&mut inst, y, plan.reached(k), k);
            plan.draw(models, &base, view3d::Inst { team: inst.team, ..mats.neutral() }, k, &mut units);
            if !fogged || g.sees(team, e) {
                if on(e.id as u32) {
                    scene.glows.extend(plan.flood(&base, k, e.id, &mut m.world.fx));
                }
                if let Some(&(bx, bz)) = crews.get(&e.id).filter(|b| (b.0 - x).hypot(b.1 - z) < model.radius + 6.0) {
                    let by = Vec3::new(bx, y, bz);
                    plan.weld(&base, by, k, time, e.id as u32, &mut m.world.fx.now);
                    let foot = by.lerp(Vec3::new(x, y, z), 0.25);
                    m.world.fx.dozing(Vec3::new(foot.x, ground(g, foot.x, foot.z), foot.z), dt * 0.6);
                }
            }
        }
        if building {
            v.stood = Some((mi, base, inst));
        }
        if xray {
            let hull = model.foot.map(|f| f * scale);
            let size = (hull[0].max(0.35), ((hull[2] - hull[1]) * 0.5).max(0.35), model.top * scale);
            let at = Vec3::new(x + jx, y, z + jz);
            let hid = if low.is_none() && camera.sees(at, 8.0) { m.world.veil.hidden(m.world.terrain3d.as_deref(), camera.eye(), at, rot, size) } else { 0.0 };
            v.shade.ease(hid, dt);
            // A warm body gets its line in the open too.
            // Red once it is dark: by day everybody sees him anyway.
            let hot = if low.is_none() { v.heat.min(0.95) * m.world.sense.need } else { 0.0 };
            inst.team[3] += if hot > v.shade.k.max(0.05) { 1000.0 + hot * 1000.0 } else { v.shade.k * 1000.0 };
        }
        let pose = crate::gait::rig(mi).filter(|_| walks).map(|r| {
            use faultline_core::Order;
            let what = crate::gait::Doing {
                id: e.id,
                rot,
                aim,
                fired: v.aim.map_or(1e3, |a| time - a.1),
                hit: if since < 0.0 { 1e3 } else { since },
                pinned: e.tac.pin_until > g.tick,
                dug: e.dig.stage() > faultline_core::DigStage::None,
                sniper: def.is_some_and(|d| !d["ghillie"].is_null()),
                // The water's cells reach a little past the shore you see.
                swim: e.tac.swimming && m.world.map3d.as_ref().is_none_or(|(_, w)| w.above(x, z) < 0.12),
                busy: matches!(e.order, Order::Build { .. } | Order::Clear { .. } | Order::Bridge { repair: true, .. }) || g.edges.irregular.digs.iter().any(|d| d.men.contains(&e.id)),
                scale,
            };
            let roping = m.world.ropes.iter().any(|r| r.0 == e.id);
            let p = if roping { crate::gait::slide(r, e.id, time) } else { v.gait.pose(r, &what, time, dt) };
            (v.gait.model, v.gait.muzzle) = (mi, base.transform_point3(p.muzzle));
            p
        });
        // The barrel comes up to fire and runs back in its cradle.
        let m3 = |k: &str| model.meta[k].as_f64().unwrap_or(0.0) as f32;
        let want = if aim.is_some() { m3("elev") } else { m3("elev") * 0.5 };
        v.elev += (want - v.elev) * (dt * 4.0).min(1.0);
        let elev = v.elev;
        let slide = if (0.0..0.5).contains(&rs) { (1.0 - rs / 0.5).powi(2) } else { 0.0 } * m3("recoil");
        v.muzzle = muzzle_of(model, base, turret, elev, v.shots);
        // A railgun filling up for its shot.
        if let Some(until) = Some(e.tac.charge.1).filter(|t| *t >= g.tick && !building && (!fogged || g.sees(team, e))) {
            let all = def.map_or(1.2, |d| cat::n(&d["w"], "charge")).max(0.1) as f32;
            let k = 1.0 - (until - g.tick) as f32 / 30.0 / all;
            if v.charge != until {
                v.charge = until;
                crate::audio::play_at(crate::audio::Sfx::RailCharge, x, z);
            }
            if let Some(q) = v.muzzle {
                let (s, c) = (rot + turret).sin_cos();
                let along = Vec3::new(s * elev.cos(), elev.sin(), c * elev.cos());
                m.world.fx.charge(q, along, 5.4 * scale, k.clamp(0.0, 1.0), e.id);
            }
        }
        let tube = model.part("tube").is_some();
        // Of two guns side by side, only the one that fired runs back.
        let idle = model.part("tube2").map(|_| if v.shots % 2 == 0 { "tube" } else { "tube2" });
        if def.is_some_and(|d| cat::n(d, "doors") > 0.0 || cat::n(d, "ropes") > 0.0) {
            let d = &model.meta["doors"];
            let d = if d.is_array() { [point(&d[0]), point(&d[1])] } else { [Vec3::new(0.95, 0.1, 0.0), Vec3::new(-0.95, 0.1, 0.0)] };
            v.doors = Some(d.map(|p| base.transform_point3(p)));
        }
        if mk == "heli" {
            let two = |p: Vec3| [p, Vec3::new(-p.x, p.y, p.z)].map(|p| base.transform_point3(p));
            v.guns = model.meta["muzzle2"].is_array().then(|| two(point(&model.meta["muzzle"])));
            v.pods = model.meta["muzzleB"].is_array().then(|| two(point(&model.meta["muzzleB"])));
        }
        v.roof_gun = model.meta["roof_gun"].is_array().then(|| base.transform_point3(point(&model.meta["roof_gun"])));
        if airborne && (!fogged || g.sees(team, e)) {
            if mk == "heli" {
                // Dust only close to the ground or while it holds still over a drop, and
                // little of it round men, who have to be seen.
                let low = if e.tac.hover_until > g.tick { 1.0 } else { (1.5 - 1.9 * alt / fly_alt.max(1.0)).clamp(0.0, 1.0) };
                if low > 0.0 && lift.is_none() {
                    let near = |u: &faultline_core::Entity| u.inside.is_none() && u.spec.class == faultline_core::UnitClass::Infantry && (u.x as f32 / 1000.0 - x).hypot(u.z as f32 / 1000.0 - z) < 8.0;
                    let k = low * if g.entities.values().any(near) { 0.6 } else { 1.0 };
                    m.world.fx.downwash(Vec3::new(x, under, z), model.radius * scale * 0.75, k, dt);
                }
                if lift.is_some() {
                    m.world.landing.wash(&mut m.world.fx, g, e.id, Vec3::new(x, under, z), alt + gy - under, model.radius * scale * 0.6);
                }
            }
            let back = base.transform_vector3(-Vec3::Z).normalize_or(-Vec3::Z);
            let push = (0.45 + v.fl.accel.max(0.0) * 0.06 + v.bank.abs() * 0.4).min(1.0);
            for q in model.meta["exhaust"].as_array().into_iter().flatten() {
                let q = base.transform_point3(point(q));
                if mk == "heli" { m.world.fx.turbine(q, back) } else { m.world.fx.exhaust(q, back, push, dt) }
            }
            if mk == "jet" && v.bank.abs() > 0.4 {
                for k in [-1.0, 1.0] {
                    let tip = base.transform_point3(Vec3::new(k * model.radius * 0.62, model.top * 0.4, -model.radius * 0.3));
                    m.world.fx.wingtip(3 << 40 | u64::from(e.id) << 1 | u64::from(k > 0.0), tip, (v.bank.abs() - 0.4) * 2.5);
                }
            }
        }
        if !ship && (!building || work.is_none()) && (building || !on_bridge(g, x, z)) {
            let foot = if mk == "inf" { [0.3, -0.3, 0.3] } else { model.foot };
            // Darker from high up: it keeps everybody clear of the ground.
            let high = ((m.cam.dist - 125.0) / 45.0).clamp(0.0, 1.0);
            let k = if building { 0.2 } else if mk == "inf" { 0.3 + 0.3 * high } else { 0.5 + 0.2 * high };
            m.world.fx.contact(Vec3::new(x + jx, if flies { under } else { gy }, z + jz), if building { building_yaw(e) } else { rot }, foot.map(|f| f * scale), if building { 0.0 } else if flies { alt + gy - under } else { alt }, k);
        }
        if !model.meta["boom"].is_null() {
            for (id, at) in m.world.strikes.edges.refuel(e.id, model, base, time, dt) {
                let Some(mi) = models.get(id) else { continue };
                push_model(&mut units, &models.list[mi], at, view3d::Inst { tint: [1.0, 1.0, 1.0, 5.0], ..mats.neutral() }, |_| None);
            }
        }
        let walk = if moving > 0.0 { (time * 11.0 + e.id as f32).sin() * 0.6 * moving } else { 0.0 };
        let bay = m.world.strikes.bay(e.id);
        let pads = &m.world.strikes.pads;
        let lifts = &m.world.strikes.lifts;
        let edges = &m.world.strikes.edges;
        // A Little Bird carries men on its benches or guns, never both.
        let manned = model.part("bench").is_some() && !g.occupants(e).is_empty();
        let crew = if mk == "heli" { m.world.crews.turn(e.id, model, base, time, dt) } else { None };
        // Four-legged robots trot: opposite corners together, the shin folding on the way forward.
        let trot = |half: f32| (time * 12.0 + e.id as f32 + half * std::f32::consts::PI).sin_cos();
        // Aircraft are drawn after the outlines, or they would show the men
        // and vehicles below them through their wings.
        let first = if xray || airborne { units.len() } else { draws.len() };
        push_model(if xray || airborne { &mut units } else { &mut draws }, model, base, inst, |name| match name {
            _ if pose.is_some() => pose.as_ref().and_then(|p| p.part(name)),
            "turret" | "turret2" => Some(Mat4::from_rotation_y(turret)),
            // A tube of its own runs back inside the cradle.
            "barrel" | "barrel2" if tube => Some(Mat4::from_rotation_x(-elev)),
            _ if idle == Some(name) => None,
            "tube" | "tube2" => Some(Mat4::from_translation(Vec3::Z * -slide)),
            "barrel" => Some(Mat4::from_translation(Vec3::Z * -slide) * Mat4::from_rotation_x(-elev)),
            "radar" => Some(Mat4::from_rotation_y(if building { sweep } else { time * 2.2 })),
            "lit" | "gate" | "foldL" | "foldR" | "slideL" | "slideR" if building => crate::works::Works::part(name, open),
            "hoist" => (flag > 0.0).then(|| Mat4::from_translation(Vec3::Y * -flag)),
            "doorL" | "doorR" if bay > 0.0 => crate::flights::part(name, bay, time),
            "ship" | "booster" | "armL" | "armR" if building => pads.part(e.id, name),
            "missile" if building => lifts.part(e.id),
            "boom" | "boomtube" => edges.part(e.id, name, model.meta["boom"]["tilt"].as_f64().unwrap_or(0.0) as f32),
            "legL" => Some(Mat4::from_rotation_x(walk)),
            "legR" => Some(Mat4::from_rotation_x(-walk)),
            "legFL" | "legBR" => Some(Mat4::from_rotation_x(trot(0.0).0 * 0.42 * moving)),
            "legFR" | "legBL" => Some(Mat4::from_rotation_x(trot(1.0).0 * 0.42 * moving)),
            "shinFL" | "shinBR" => Some(Mat4::from_rotation_x(trot(0.0).1.min(0.0) * 0.7 * moving)),
            "shinFR" | "shinBL" => Some(Mat4::from_rotation_x(trot(1.0).1.min(0.0) * 0.7 * moving)),
            "cargo" => (e.cargo <= 0).then(|| Mat4::from_scale(Vec3::ZERO)),
            "gunL" | "gunR" => crew.map(|c| c[usize::from(name == "gunR")]),
            "guns" => manned.then_some(Mat4::from_scale(Vec3::ZERO)),
            "bench" => (!manned).then_some(Mat4::from_scale(Vec3::ZERO)),
            "quad" => {
                let up = faultline_core::quad_up(e, g.tick);
                let k = up * up * (3.0 - 2.0 * up);
                let bob = Vec3::new((time * 0.7 + e.id as f32).sin() * 0.5, 5.0 + (time * 1.1).sin() * 0.25, 2.0);
                (k > 0.0).then(|| Mat4::from_translation(bob * k))
            }
            // The headframe wheel faces +z, and stands still without power.
            "wheel" if mine => (work.is_none() && !unlit).then(|| Mat4::from_rotation_z(time * 1.1)),
            "flag" if mine => Some(Mat4::from_rotation_y(-building_yaw(e))),
            // Plates an upgrade bolts on.
            "kit" | "kitT" => {
                // Epsom modules on the turret are gone once they have taken their hit.
                let on = if e.perks.spare { !(e.tac.spared && name == "kitT") } else { g.players.get(e.owner).is_some_and(|p| p.upgrades.contains("u_k_slabs")) };
                (!on).then(|| Mat4::from_scale(Vec3::ZERO))
            }
            _ => crate::rotor::turn(name, spin.turned),
        });
        let warm = !building && fogged && g.players[e.owner].team != team && g.theater.warm(team, e.id) && g.sees(team, e);
        v.heat += (f32::from(u8::from(warm)) - v.heat) * (dt * if warm { 6.0 } else { 1.5 }).min(1.0);
        if v.heat * m.world.sense.need > 0.03 && (!fogged || g.sees(team, e)) {
            let list = if xray || airborne { &units } else { &draws };
            crate::sense::heat(&list[first..], v.heat * m.world.sense.need, &mut ghosts);
        }
        if spin.k > 0.0 {
            let list = if xray || airborne { &mut units } else { &mut draws };
            let from = list.len() - model.parts.len();
            crate::rotor::blur(models, &mut list[from..], spin, false, &mut m.world.fx.now);
        }
        // Men climb aboard over the ramp when it comes back for them.
        let boarding = g.raids.iter().any(|r| r.chinook == Some(e.id) && r.stage == faultline_core::sim::raid::Stage::Boarding);
        if !boarding {
            // The rope and the men on it go along while it settles.
            if let Some(d) = v.doors.filter(|_| e.tac.hover_until > g.tick) {
                m.world.ropes.iter_mut().filter(|r| r.3 == e.id).for_each(|r| r.1 = d[r.0 as usize % 2]);
            }
            // It stays down until the last man on it is off.
            let hang = |top: &Vec3| e.tac.hover_until > g.tick || m.world.ropes.iter().any(|r| (r.1 - *top).length() < 1.5);
            for top in v.doors.into_iter().flatten().filter(hang) {
                let foot = Vec3::new(top.x, ground(g, top.x, top.z), top.z);
                let Some(mi) = models.get("env:rope") else { continue };
                let at = Mat4::from_translation(foot) * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2) * Mat4::from_scale(Vec3::new(0.06, 0.06, top.y - foot.y));
                push_model(&mut units, &models.list[mi], at, mats.neutral(), |_| None);
            }
        }
        if airborne && (!fogged || g.sees(team, e)) {
            let spot = |id: EntityId| {
                let t = g.entities.get(&id)?;
                let (x, z) = (t.x as f32 / 1000.0, t.z as f32 / 1000.0);
                Some(Vec3::new(x, ground(g, x, z) + if faultline_core::airborne(t) { 9.0 } else { 0.8 }, z))
            };
            for s in m.world.riders.aboard(g, models, e, model, base, moving, time, dt, spot) {
                let own = view3d::Inst { tint: inst.tint, dust: inst.dust, ..mats.inst(e.owner, from, false) };
                push_model(&mut units, &models.list[s.model], s.base, own, |n| s.pose.part(n));
            }
        }
        if lift.is_some() {
            for b in m.world.landing.sling(g, e.id, e.owner, base, camera.eye(), |x, z| ground(g, x, z)) {
                let Some(mi) = models.get(&b.model) else { continue };
                let own = if b.owner == e.owner { view3d::Inst { tint: inst.tint, dust: inst.dust, ..mats.inst(e.owner, from, false) } } else { mats.neutral() };
                push_model(&mut units, &models.list[mi], b.base, own, |_| None);
            }
        }
        if let (Some(y), Some(at)) = (lifts.stood(e.id), model.parts.iter().position(|p| p.name == "missile")) {
            // The next one is stood up.
            let at = draws.len() - model.parts.len() + at;
            draws[at].inst.team[3] = y;
        }
        if let (Some(k), Some(at)) = (pads.stacked(e.id), model.parts.iter().position(|p| p.name == "ship")) {
            // A new ship goes up on the booster, bottom to top.
            let at = draws.len() - model.parts.len() + at;
            draws[at].inst.team[3] = k * 6.6 - 0.2;
        }
        if on(e.id as u32) && !building && !ship && !flies && !airborne && mk != "inf" && (!fogged || g.sees(team, e)) {
            let foot = if model.foot[2] > 0.0 { model.foot } else { [model.radius * 0.5, -model.radius * 0.8, model.radius * 0.8] };
            scene.vehicle(e.id, Vec3::new(x + jx, gy, z + jz), Vec3::new(rot.sin(), 0.0, rot.cos()), foot.map(|f| f * scale), model.top * scale, moving);
        }
        // Submarines and one-way drones run dark.
        if on(e.id as u32) && (ship || airborne) && e.construction.is_none() && (!fogged || g.sees(team, e)) && !e.tac.raid && !def.is_some_and(|d| cat::s(&d["w"], "type") == "kamikaze" || d["sub"].as_f64().is_some_and(|v| v > 0.0) || d["sub"].as_bool() == Some(true)) {
            let r = def.map_or(1.0, |d| cat::n(d, "r"));
            let nav = m.world.nav.entry(mi).or_insert_with(|| crate::navlights::Nav::of(models, mi, ship, ship && r > 2.6));
            if ship {
                nav.ship(&mut m.world.fx, &base);
                scene.ship(e.id, Vec3::new(x, tide(x, z), z), Vec3::new(rot.sin(), 0.0, rot.cos()), model.radius * scale);
            } else {
                nav.aircraft(&mut m.world.fx, &base, mk == "drone" && r < 1.2, e.id as u32, time);
            }
        }
        if !building && !ship && !flies && !airborne && mk != "inf" && (!fogged || g.sees(team, e)) && !on_bridge(g, x, z) {
            m.world.tracks.roll(models, mi, e.id as u32, (x, z, rot), scale, time);
        }
        if !building && !ship && !flies && moving > 0.08 && (!fogged || g.sees(team, e)) {
            // Where many go the ground wears bare, and the stuff itself is
            // thrown up behind.
            let r = def.map_or(1.4, |d| cat::n(d, "r")).max(0.5) as f32;
            let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
            // Every step of the way since the last frame, however long that was.
            let gone = ((x - from_x).powi(2) + (z - from_z).powi(2)).sqrt().min(6.0);
            let steps = if gone < 6.0 { (gone / 0.35).ceil().max(1.0) as u32 } else { 1 };
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                let (cx, cz) = (from_x + (x - from_x) * t, from_z + (z - from_z) * t);
                let (wide, k) = if mk == "inf" { (0.45, 0.2) } else { (r * 0.7, 1.0) };
                m.world.trail.press(half, cx, cz, wide, k, gone / steps as f32);
            }
            let paved = map_paved.as_ref().is_some_and(|f| f(x, z));
            if mk == "inf" && gy < tide(x, z) + 0.2 && m.world.map3d.as_ref().is_some_and(|(_, w)| w.above(x, z) < 0.12) {
                m.world.fx.wade(Vec3::new(x, gy, z), dt);
                if e.tac.swimming {
                    m.world.fx.wake(Vec3::new(x, gy, z), fwd, 0.45, moving, dt);
                }
            }
            // Through standing water.
            let deep = basins.as_ref().and_then(|b| crate::lying::level(b, x, z, full)).filter(|l| *l > gy + 0.07);
            if let Some(l) = deep {
                if mk == "inf" {
                    m.world.fx.wade(Vec3::new(x, l, z), dt);
                } else {
                    m.world.fx.wake(Vec3::new(x, l, z), fwd, r * 0.9, moving, dt);
                }
            }
            if (!paved || spray.is_some()) && deep.is_none() && gy > tide(x, z) + 0.3 {
                let (cover, cols, k) = spray.unwrap_or((cover, cover_cols, 1.0));
                m.world.fx.kick(Vec3::new(x, gy, z), fwd, if mk == "inf" { r * 0.5 } else { r }, moving.min(1.0) * k, cover, &cols, dt);
            }
        }
        if ship && (!fogged || g.sees(team, e)) {
            let len = def.map_or(2.0, |d| cat::n(d, "r")).max(1.0) as f32 * 1.6;
            let fwd = Vec3::new(rot.sin(), 0.0, rot.cos());
            m.world.fx.wake(Vec3::new(x, tide(x, z), z), fwd, len, moving, dt);
            m.world.fx.ship(e.id, base * Mat4::from_scale(Vec3::splat(1.0 / scale)), e.hp as f32 / e.spec.hp.max(1) as f32, dt, || crate::fx::Form::of(models, mi, scale));
            // Landing craft put their bows on the beach.
            if def.is_some_and(|d| cat::n(d, "carry") > 0.0) {
                let bow = Vec3::new(x, tide(x, z), z) + fwd * (model.foot[2] * scale + 0.3);
                if m.world.map3d.as_ref().is_some_and(|(_, w)| w.above(bow.x, bow.z) > -0.3) {
                    m.world.fx.beach(e.id, bow, fwd, model.foot[0] * scale, dt);
                }
            }
        }
        let top = model.top * scale;
        let hpk = e.hp as f32 / e.spec.hp.max(1) as f32;
        if building {
            m.world.fx.stands(e.id, hpk);
        }
        if e.construction.is_none() && mk != "inf" && hpk < 0.5 && (!fogged || g.sees(team, e)) {
            let p = Vec3::new(x, y + top * 0.55, z);
            if building {
                m.world.fx.hurt(e.id, p, hpk, dt);
            } else {
                m.world.fx.limp(e.id, p, hpk, def.map_or(1.4, |d| cat::n(d, "r")) as f32, airborne, dt);
                // In flames, as `limp` has it, and lighting the road it drives on.
                if dark && !ship && !airborne && hpk < 0.25 {
                    scene.fire(u64::from(e.id) << 2 | 2, Vec3::new(x, y, z), 0.6, 0.8 * night, time);
                }
            }
        }
        if building && e.construction.is_none() && e.emp_ticks == 0 && hpk >= 0.5 && (x - m.cam.x).hypot(z - m.cam.z) < m.cam.dist * 1.5 && (!fogged || g.sees(team, e)) {
            for (k, q) in model.meta["smoke"].as_array().into_iter().flatten().enumerate() {
                let seed = (e.id as f32 * 0.37 + k as f32 * 0.29).fract();
                let p = base.transform_point3(point(q));
                if !cid.starts_with("civ_") {
                    // A works at rest only keeps its boiler warm.
                    let k = if !model.meta["works"].is_null() {
                        0.3 + 0.8 * open
                    } else if def.is_some_and(|d| cat::s(d, "role") == "power") {
                        // As hard as its own side leans on it; of the others only whether it runs.
                        let load = g.players.get(e.owner).filter(|_| own_team).map_or(0.7, |p| p.power_use as f32 / p.power.max(1) as f32);
                        if unlit { 0.0 } else { 0.3 + 0.8 * load.clamp(0.0, 1.0) }
                    } else {
                        1.0
                    };
                    m.world.fx.chimney(p, (1.0 + 0.3 * seed) * (0.6 + 0.4 * k), (4.0 + 1.6 * seed) * (0.5 + 0.5 * k), 0.48, 0.3 * k, seed);
                } else if seed < 0.45 {
                    // Somebody at home.
                    m.world.fx.chimney(p, 0.55 + 0.5 * seed, 3.0 + 2.0 * seed, 0.72, 0.24, seed);
                }
            }
        }
        let ring = if building { def.map_or(2.0, |d| { let (w, l) = cat::halves(d); w.max(l) }) * 2.0 * 0.62 } else { (def.map_or(1.4, |d| cat::n(d, "r")) as f32 * 1.25 + 0.3) * crate::prefs::unit_scale() };
        let mid = Vec3::new(x, y + top * 0.45, z);
        if let Some(at) = camera.project(mid) {
            let dist = (camera.eye() - mid).length().max(1.0);
            let rad = if building { model.radius.max(ring) } else { model.radius * scale };
            let r = rad.max(1.0) * px_per_u / dist * if building { 0.8 } else { 1.0 };
            let top_px = (top * 0.55 + 0.4) * px_per_u / dist;
            // Half the width of the hull itself; what flies has none on the ground.
            let half = if airborne || mk == "inf" { ring * 0.45 } else { model.foot[0].max(0.5) * scale };
            let hull = half * px_per_u / dist;
            marks.push(Mark {
                id: e.id,
                owner: e.owner,
                kind: e.kind,
                at,
                r,
                bar: if building { (r * 0.85).clamp(11.0, 55.0) } else { hull.clamp(6.0, 26.0) },
                top: top_px.max(if building { r * 0.5 } else { hull }),
                hp: (e.hp as f32 / e.spec.hp.max(1) as f32).clamp(0.0, 1.0),
                world: (x, y, z),
                ring,
                plot: def.filter(|_| building).map(|d| { let (w, l) = cat::halves(d); [building_yaw(e), w, l] }),
                lift: 0.0,
                building,
            });
        }
    }
    // Buildings sold, for the moment they take to go.
    m.world.going.retain(|b| match b.at(models, time) {
        Some(inst) => {
            push_model(&mut draws, &models.list[b.model], b.base, inst, |_| None);
            true
        }
        None => false,
    });
    // Those brought down, and their rubble until something is built there.
    if !m.world.falls.is_empty() {
        // Only what this side knows of clears it: what is hidden stays so.
        let shown = |e: &&faultline_core::Entity| g.players.get(e.owner).is_some_and(|p| p.team == team) || (!fogged || g.explored(team, e.x, e.z)) && (m.sees_all() || !g.hidden(team, e));
        let built: Vec<_> = g
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Building)
            .filter(shown)
            .map(|e| (e.x as f32 / 1000.0, e.z as f32 / 1000.0, building_yaw(e).sin_cos(), e.catalog_id.as_deref().and_then(|c| cat::cat().building(c)).map_or((2.0, 2.0), cat::halves)))
            .collect();
        let over = |p: Vec3| {
            built.iter().any(|&(x, z, (s, c), (hx, hz))| {
                let (dx, dz) = (p.x - x, p.z - z);
                (dx * c - dz * s).abs() < hx + 1.0 && (dx * s + dz * c).abs() < hz + 1.0
            })
        };
        m.world.falls.retain_mut(|f| f.keep(time, over));
        for f in &m.world.falls {
            f.draw(models, time, &mut draws);
        }
    }
    // Civilian buildings: the map's own models, a ruin once destroyed; held
    // ones show their holder's ring and health.
    if let Some((_, w3)) = m.world.map3d.clone() {
        for slot in &g.civ {
            let Some(site) = w3.civ.get(slot.site as usize) else { continue };
            let model_id = if slot.ruined { crate::assets3d::ruin_of(&site.model, &w3) } else { site.model.clone() };
            let Some(mi) = models.get(&model_id) else { continue };
            let model = &models.list[mi];
            let mut look = view3d::civ_inst();
            if let Some(e) = g.entities.get(&slot.id).or(slot.vacant.as_deref()).filter(|_| !slot.ruined) {
                look.pb[3] += worn(e.hp as f32 / e.spec.hp.max(1) as f32);
            }
            // A ruin stands in the dust of what came down.
            let up = if slot.ruined { m.world.falls.iter().find(|f| f.site == Some(slot.site)).map_or(1.0, |f| f.risen(time)) } else { 1.0 };
            if up > 0.0 {
                // Ruins come in one size: more of it stands on a wide plot.
                let wide = if slot.ruined { ((site.w * site.d).sqrt() / 7.5).clamp(1.0, 1.45) } else { 1.0 };
                push_model(&mut draws, model, town_base(site) * Mat4::from_scale(Vec3::new(wide, 1.0, wide)), look, |_| None);
            }
            let roof = m.world.veil.roof(models, mi);
            m.world.veil.wall(Vec3::new(site.x, site.y, site.z), -site.rot, (site.w * 0.5, site.d * 0.5), roof);
            if slot.ruined {
                let tall = models.get(&site.model).map_or(5.0, |k| m.world.veil.roof(models, k));
                let round = m.world.strewn.entry(slot.site).or_insert_with(|| crate::rubble::Strewn::of(models, site, tall, |x, z| ground(g, x, z)));
                let mut look = view3d::civ_inst();
                look.dust[..3].copy_from_slice(&mats.dust);
                round.draw(models, &look, up, &mut draws);
                continue;
            }
            let held = g.entities.get(&slot.id);
            let Some(e) = held.or(slot.vacant.as_deref()) else { continue };
            let hpk = e.hp as f32 / e.spec.hp.max(1) as f32;
            let top = model.top;
            m.world.fx.stands(slot.id, hpk);
            if held.is_some() && hpk < 0.5 && (!fogged || g.sees(team, e)) {
                m.world.fx.hurt(slot.id, Vec3::new(site.x, site.y + top * 0.55, site.z), hpk, dt);
            }
            let mid = Vec3::new(site.x, site.y + top * 0.45, site.z);
            if let Some(at) = camera.project(mid) {
                let dist = (camera.eye() - mid).length().max(1.0);
                let ring = site.w.max(site.d) * 0.5 * 1.25;
                let r = ring.max(1.0) * px_per_u / dist * 0.8;
                marks.push(Mark {
                    id: slot.id,
                    owner: held.map_or(usize::MAX, |e| e.owner),
                    kind: EntityKind::Building,
                    at,
                    r,
                    bar: (r * 0.85).clamp(11.0, 55.0),
                    top: ((top * 0.55 + 0.4) * px_per_u / dist).max(r * 0.5),
                    hp: hpk.clamp(0.0, 1.0),
                    world: (site.x, site.y, site.z),
                    ring,
                    plot: Some([-site.rot, site.w * 0.5, site.d * 0.5]),
                    lift: roof,
                    building: true,
                });
            }
        }
    }
    m.world.views.retain(|id, _| seen.contains(id));
    m.world.riders.forget(time);
    // A mine is a building like any other.
    for (k, o) in g.objectives.iter().enumerate().filter(|(_, o)| o.kind != ObjectiveKind::Mine) {
        // The map shows every site; whose it is takes a look.
        let known = !fogged || g.explored(team, o.x, o.z);
        let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
        let id = &format!("b:{}", o.kind.id());
        if let Some(mi) = models.get(id) {
            let holder = o.owner.filter(|_| known);
            let mut inst = match holder {
                Some(p) => mats.inst(p, None, true),
                None => mats.neutral(),
            };
            // Whoever holds it flies the flag; nobody's stands dark.
            match holder.and_then(|p| flag_of(g.players.get(p)?.faction.key(), false)) {
                Some(n) => inst.team[3] += 2000.0 * (n + 1) as f32,
                None if holder.is_none() => inst.team[3] = view3d::IDLE,
                None => {}
            }
            let turn = f32::from(g.site_facing(o)) * std::f32::consts::PI / 12.0;
            let base = Mat4::from_translation(Vec3::new(x, ground(g, x, z), z)) * Mat4::from_rotation_y(turn);
            if holder.is_some() {
                let half = cat::cat().building(o.kind.id()).map(cat::halves);
                let fit = m.world.fittings.entry(mi).or_insert_with(|| Arc::new(crate::night::Fittings::of(models, mi, half)));
                scene.camps.push(crate::near::Camp { id: 1 << 62 | k as u64, at: base, fit: fit.clone() });
            }
            if let Some(gun) = &o.guns {
                let model = &models.list[mi];
                let look = in_sight(o.x, o.z);
                let state = g.battery_state(k as u32).filter(|_| known).unwrap_or(faultline_core::BatteryState::Neutral);
                let t = m.world.turrets.entry(k).or_insert_with(|| crate::fx::battery::Turret::new(gun));
                t.step(Some(gun).filter(|_| look), state, (x, z), dt);
                if look {
                    t.breathe(&mut m.world.fx, model, base, dt);
                }
                if t.moves() {
                    inst.m[0][3] = 0.5;
                }
                push_model(&mut draws, model, base, inst, |name| match name {
                    "flag" | "mark" | "lamps" if holder.is_none() => Some(Mat4::from_scale(Vec3::ZERO)),
                    _ => t.pose(name),
                });
                continue;
            }
            let lights = (o.kind == ObjectiveKind::Pad).then(|| {
                inst.pc[3] = slab_of(&models.list[mi]);
                m.world.landing.lights(g, o.id, holder.is_some(), in_sight(o.x, o.z))
            });
            let (held, earns) = (holder.is_some(), holder.is_some() && crate::sites::pay(o.kind) > 0);
            push_model(&mut draws, &models.list[mi], base, inst, |name| match name {
                _ if lights.is_some() => lights.as_ref().and_then(|l| l.part(name)),
                "flag" | "side" | "sidebeam" if !held => Some(Mat4::from_scale(Vec3::ZERO)),
                // A port turns to the water, its flag still blows across the view.
                "flag" => Some(Mat4::from_rotation_y(-turn)),
                "crew" if !earns => Some(Mat4::from_scale(Vec3::ZERO)),
                // Drawn as fire, below.
                "flame" => Some(Mat4::from_scale(Vec3::ZERO)),
                "beam" if earns => Some(Mat4::from_rotation_x((time * 1.6 + o.x as f32).sin() * 0.32)),
                "spin" if held => Some(Mat4::from_rotation_y(time * 0.8 + o.x as f32)),
                _ => None,
            });
            if earns && o.kind == ObjectiveKind::Refinery && in_sight(o.x, o.z) {
                m.world.fx.torch(base.transform_point3(Vec3::new(4.99, 9.95, 0.2)), (k as f32 * 0.37).fract());
            }
        }
        // A fortress gun nobody has manned yet; once held it is a building.
        if let Some(mi) = models.get("b:fortgun").filter(|_| o.kind == ObjectiveKind::Battery && (o.gun.is_none() || !known)) {
            let mut inst = mats.neutral();
            inst.team[3] = view3d::IDLE;
            push_model(&mut draws, &models.list[mi], Mat4::from_translation(Vec3::new(x, ground(g, x, z), z)) * Mat4::from_rotation_y((o.x as f32 * 0.37).sin() * 3.0), inst, |_| None);
        }
    }
    if let Some(mi) = models.get("pile") {
        for (i, p) in g.piles.iter().enumerate() {
            if p.amount <= 0 || (fogged && !g.explored(team, p.x, p.z)) {
                continue;
            }
            let (x, z) = (p.x as f32 / 1000.0, p.z as f32 / 1000.0);
            let base = Mat4::from_translation(Vec3::new(x, ground(g, x, z) + 0.02, z)) * Mat4::from_rotation_y((i as f32 * 1.7) % std::f32::consts::TAU);
            // No two dumps came from the same depot, and they shrink as they are hauled off.
            let mut inst = mats.neutral();
            let k = i % 4;
            inst.tint[..3].copy_from_slice(&[[1.0, 1.0, 1.0], [1.24, 1.08, 0.84], [0.86, 0.95, 1.08], [1.1, 0.98, 0.86]][k]);
            let left = p.amount as f32 / 16000.0;
            push_model(&mut draws, &models.list[mi], base * Mat4::from_scale(Vec3::splat([1.0, 0.92, 1.06, 0.96][k])), inst, |name| {
                let gone = match name { "s3" => 0.75, "s2" => 0.5, "s1" => 0.25, _ => -1.0 };
                (left <= gone).then(|| Mat4::from_scale(Vec3::ZERO))
            });
        }
    }
    // Supply crates: parachute while falling, a light beam once down.
    if let Some(mi) = models.get("crate") {
        let tick = g.tick as f32 / 30.0;
        for c in &g.drops.crates {
            let (x, z) = (c.x as f32 / 1000.0, c.z as f32 / 1000.0);
            let fall = (c.land as f32 / 30.0 - tick).max(0.0);
            let base = Mat4::from_translation(Vec3::new(x, ground(g, x, z) + fall * 7.5, z))
                * Mat4::from_rotation_y((c.id as f32 * 1.7) % std::f32::consts::TAU + fall * 0.25);
            let mut inst = mats.neutral();
            inst.tint = [1.0, 1.0, 1.0, 0.0];
            push_model(&mut draws, &models.list[mi], base, inst, |name| (name == "chute" && fall <= 0.0).then(|| Mat4::from_scale(Vec3::ZERO)));
            if fall <= 0.0 {
                m.world.fx.crate_beam(Vec3::new(x, ground(g, x, z), z), dt, time);
            }
        }
    }
    // Rally flag of the one selected building, or of the pad that was clicked.
    if let Some(mi) = models.get("rally") {
        let rally = match m.sel.as_slice() {
            [id] => g.entities.get(id).filter(|e| e.owner == m.me && e.kind == EntityKind::Building).and_then(|e| e.rally),
            _ => crate::pads::chosen(m).and_then(|id| g.pads.get(&id)?.rally),
        };
        if let Some((rx, rz)) = rally {
            let (x, z) = (rx as f32 / 1000.0, rz as f32 / 1000.0);
            let mut inst = mats.neutral();
            inst.tint = [1.0, 1.0, 1.0, 0.0];
            push_model(&mut draws, &models.list[mi], Mat4::from_translation(Vec3::new(x, ground(g, x, z), z)), inst, |name| {
                (name == "flag").then(|| Mat4::from_rotation_y((time * 3.0).sin() * 0.3))
            });
        }
    }
    // Placement ghost: pinned while being turned, else under the pointer.
    let mut ghost: Option<(u32, Vec<Pos2>)> = None;
    let mut hint: Option<String> = None;
    // The free plots, only while a mine is to be placed.
    let mut plots: Vec<Vec<Pos2>> = Vec::new();
    if let Some(Mode::Place { def, .. }) = &m.mode {
        let at = place_at(m);
        if let Some((hw, hd)) = cat::cat().building(def).filter(|d| has_plot(d)).map(cat::halves) {
            for o in g.objectives.iter().filter(|o| g.plot_free(o) && at != Some((o.x as f32 / 1000.0, o.z as f32 / 1000.0))) {
                let (x, z, (sn, cs)) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0, facing_yaw(o.facing).sin_cos());
                let foot = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (a * hw, b * hd)).map(|(a, b)| (x + a * cs + b * sn, z - a * sn + b * cs));
                plots.push(foot.iter().filter_map(|(x, z)| camera.project(Vec3::new(*x, ground(g, *x, *z) + 0.25, *z))).collect());
            }
        }
        if let (Some(d), Some((sx, sz))) = (cat::cat().building(def), at) {
            let (hw, hd) = cat::halves(d);
            let (mx, mz) = ((sx * 1000.0) as i32, (sz * 1000.0) as i32);
            let flat = g.placement_facing(d, mx, mz, m.world.place_rot);
            let wild = if flat.is_none() { g.placement_rough(d, mx, mz, m.world.place_rot) } else { None };
            let facing = flat.or(wild.map(|w| w.0));
            let seen = m.sees_all() || !g.fog || g.sees_point(team, mx, mz);
            let paid = m.me_player().credits >= g.cost_for(m.me, d);
            let ok = facing.is_some() && seen && paid && !g.hq_too_near(m.me, d, mx, mz);
            hint = if ok {
                let floods = g.floods(d, mx, mz, facing.unwrap_or(0)).then(|| "This ground floods in the rain.".to_owned());
                floods.or(wild.map(|w| format!("Clears the ground first: +{} s", w.1.div_ceil(faultline_core::TICKS_PER_SECOND))))
            } else if let Some(b) = g.placement_blocker(m.me, d, mx, mz, m.world.place_rot) {
                Some(block_text(g, team, b))
            } else if !seen {
                Some("Only on ground your forces can see.".to_owned())
            } else {
                Some("Not enough cash.".to_owned())
            };
            // Yards show the side their pier would take; off the coast, the
            // asked-for turn.
            let yaw = facing_yaw(facing.unwrap_or(m.world.place_rot));
            let y = ground(g, sx, sz);
            let tone = if !ok { 0xff5544 } else if wild.is_some() { CLEAR_FIRST } else { 0x66ff99 };
            if let Some(mi) = models.get(&format!("b:{def}")) {
                let mut inst = view3d::Inst::new(Mat4::IDENTITY);
                let c = to_f(theme::sig(tone));
                inst.tint = [c[0], c[1], c[2], 0.0];
                push_model(&mut ghosts, &models.list[mi], Mat4::from_translation(Vec3::new(sx, y + 0.05, sz)) * Mat4::from_rotation_y(yaw), inst, |_| None);
            }
            let (sn, cs) = yaw.sin_cos();
            let foot: Vec<Pos2> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .filter_map(|(a, b)| {
                    // Model x axis is (cos, -sin), z axis (sin, cos).
                    let (lx, lz) = (a * hw, b * hd);
                    camera.project(Vec3::new(sx + lx * cs + lz * sn, y + 0.25, sz - lx * sn + lz * cs))
                })
                .collect();
            ghost = Some((tone, foot));
        }
    }
    {
        // The dead, until they sink away.
        let WorldCache { fallen, fx, .. } = &mut m.world;
        fallen.update(dt, |p, hard| fx.thud(Vec3::new(p.x, ground(g, p.x, p.z), p.z), hard));
        for b in fallen.iter() {
            let at = b.place();
            if !in_sight((at.x * 1000.0) as i32, (at.z * 1000.0) as i32) {
                continue;
            }
            if let Some((base, pose)) = b.frame(|x, z| ground(g, x, z)) {
                push_model(&mut draws, &models.list[b.model], base, mats.inst(b.owner, b.faction.as_deref(), false), |n| pose.part(n));
            }
        }
    }
    m.world.charges.retain(|c| time < c.off && g.entities.contains_key(&c.on));
    for c in &m.world.charges {
        let Some((p, n)) = c.lies(&m.world.views) else { continue };
        // It blinks faster and faster.
        let left = c.off - time;
        let lit = (1.6 * left - 8.0 * (-1.2 * left).exp()).rem_euclid(1.0) < 0.4;
        if lit {
            let q = p + n * 0.3;
            m.world.fx.now.push(crate::fx::Sprite { pos: [q.x, q.y, q.z, 0.55], col: [1.3, 0.12, 0.05, 0.0], axis: [0.0, 0.0, 0.0, 1.0], side: [0.0, 0.2, 0.0, 0.0] });
        }
        let Some(mi) = models.get("pw:c4") else { continue };
        let base = Mat4::from_translation(p) * Mat4::from_rotation_y(n.x.atan2(n.z));
        push_model(&mut draws, &models.list[mi], base, mats.neutral(), |name| (name == "lamp" && !lit).then_some(Mat4::from_scale(Vec3::ZERO)));
    }
    // Rounds, aircraft and canopies of the powers under way.
    for b in &m.world.strikes.bodies {
        let Some(mi) = models.get(&b.model) else { continue };
        let owner = g.players.get(b.owner);
        let mut inst = match owner {
            Some(p) => mats.inst(b.owner, Some(p.faction.key()), false),
            None => mats.neutral(),
        };
        if owner.is_none() || b.model == "chute" || b.model == "crate" {
            inst.tint = [1.0; 4];
        }
        if b.model == "u:c_raptor" {
            // Plain greys, no side's colour on its wings.
            inst.team = [0.17, 0.2, 0.225, inst.team[3]];
        }
        // Clear of the fog of war, and no road dust up there.
        inst.tint[3] = 5.0;
        inst.pb[3] = 0.0;
        if crate::edges::grounded(&b.model) {
            let earth = crate::edges::earthen(&b.model);
            let s = if earth { m.world.dig_soil.map(|c| c * 3.4) } else { [1.0; 3] };
            inst.tint = [s[0], s[1], s[2], if earth { crate::edges::EARTH } else { 0.0 }];
        }
        // Drawn with the units, after the x-ray: men under a wing don't shine through it.
        let from = units.len();
        push_model(&mut units, &models.list[mi], b.base, inst, |name| crate::flights::part(name, b.pose, time));
        crate::rotor::blur(models, &mut units[from..], crate::rotor::Spin { k: 1.0, turned: time % std::f32::consts::TAU }, true, &mut m.world.fx.now);
    }
    crate::meter::since(crate::meter::Stage::Push, t_push);
    let t_fx = Instant::now();
    crate::fx::dev::stage(&mut m.world.fx, dt, |x, z| ground(g, x, z));
    m.world.fx.update(dt, |p| floor(g, p));
    {
        // Burnt-out hulls where vehicles died, and the scrap salvagers strip.
        // A hull lying on scrap stands for it, and goes when that is stripped.
        let near = |w: &crate::fx::Wreck, sx: i32, sz: i32| (sx as f32 / 1000.0 - w.p.x).powi(2) + (sz as f32 / 1000.0 - w.p.z).powi(2) < 6.0;
        for w in m.world.fx.wrecks_mut() {
            let on = g.wrecks.iter().any(|s| near(w, s.x, s.z));
            w.spent |= w.scrap && !on;
            // The next delivery needs the pad.
            w.spent |= !on && w.age > 24.0 && g.objectives.iter().any(|o| o.kind == ObjectiveKind::Pad && (o.x as f32 / 1000.0 - w.p.x).hypot(o.z as f32 / 1000.0 - w.p.z) < 11.0);
            w.scrap = on;
        }
        let scrap = models.get("scrap");
        // One that died out of sight is found as a cold hull, the newest first.
        for w in g.wrecks.iter().rev() {
            if !in_sight(w.x, w.z) || m.world.fx.wrecks().iter().any(|h| near(h, w.x, w.z)) {
                continue;
            }
            if !m.world.fx.room() {
                break;
            }
            let (x, z) = (w.x as f32 / 1000.0, w.z as f32 / 1000.0);
            let left = w.until.saturating_sub(g.tick) as f32 / faultline_core::TICKS_PER_SECOND as f32;
            let hull = dead_hull(g, w.id, w.amount).filter(|k| models.get(k).is_some());
            m.world.fx.cold_wreck(w.id, Vec3::new(x, ground(g, x, z), z), (120.0 - left).max(30.0), hull);
        }
        let mut discs = Vec::new();
        let scale = crate::prefs::unit_scale();
        for w in m.world.fx.wrecks().iter().filter(|w| w.sunk < 1.0) {
            let (mi, sc) = match w.model.as_deref().and_then(|k| models.get(k)) {
                Some(mi) => (mi, scale),
                None => match scrap {
                    Some(mi) => (mi, 1.0),
                    None => continue,
                },
            };
            // No paint and no team colour left; the shader lays char, rust and
            // soot over the hull, more rust as it cools.
            let mut inst = view3d::Inst::new(Mat4::IDENTITY);
            inst.m[0][3] = w.moving();
            let cool = (w.age / 60.0).min(1.0);
            let a = lin(0x6b675f);
            inst.pa = [a[0], a[1], a[2], 0.55];
            inst.pb = [a[0], a[1], a[2], 0.2];
            inst.pc = [a[0], a[1], a[2], 0.0];
            inst.team = [a[0], a[1], a[2], 1e4];
            inst.dust = [0.33, 0.27, 0.2, 1.0 + 0.4 * cool];
            // Settled a little into the ground it burnt on.
            let low = 0.06 + 0.2 * (w.age / 8.0).min(1.0) + w.sunk * (models.list[mi].top * sc + 0.3);
            let (dive, roll) = w.tumble();
            let lies = w.afloat().unwrap_or_else(|| Mat4::from_translation(w.p + Vec3::Y * (w.fall - low)) * Mat4::from_euler(glam::EulerRot::YXZ, w.rot, 0.04 + dive, w.skew * 0.06 + roll));
            let base = lies * Mat4::from_scale(Vec3::splat(sc));
            let falls = w.fall > 0.1;
            let out = if falls { &mut units } else { &mut draws };
            let from = out.len();
            push_model(out, &models.list[mi], base, inst, |n| match n {
                "turret" => Some(w.turret()),
                "cargo" | "bench" => Some(Mat4::from_scale(Vec3::ZERO)),
                _ if falls => crate::rotor::turn(n, w.age),
                _ => None,
            });
            if falls {
                // Its rotors still turn on the way down, slower and slower.
                let spin = crate::rotor::Spin { k: (1.0 - w.age * 0.12).max(0.6), turned: w.age % std::f32::consts::TAU };
                crate::rotor::blur(models, &mut out[from..], spin, false, &mut discs);
            } else {
                crate::rotor::shatter(models, out, from, w.seed(), w.age, w.sunk, w.afloat().is_none().then_some(|x, z| ground(g, x, z)));
            }
        }
        m.world.fx.now.append(&mut discs);
    }
    if dark {
        // The bulbs of the bases' masts and gates; what they light is in night.rs.
        for (id, at) in m.world.plan.kit(m.cam.x, m.cam.z, 170.0) {
            if !on(at.w_axis.x.to_bits() ^ at.w_axis.z.to_bits().rotate_left(16)) {
                continue;
            }
            let (p, k) = if id == "env:mast" { (Vec3::new(0.0, 7.6, 0.4), 1.0) } else if id.starts_with("env:gate") { (Vec3::new(2.5, 2.0, 0.0), 0.7) } else { continue };
            let mut p = at.transform_point3(p);
            if !in_sight((p.x * 1000.0) as i32, (p.z * 1000.0) as i32) {
                continue;
            }
            p.y += ground(g, p.x, p.z);
            m.world.fx.dot(p, [1.0 * k, 0.84 * k, 0.58 * k], 0.7);
            m.world.fx.dot(p, [0.12 * k, 0.1 * k, 0.065 * k], 3.4);
        }
        // And of the lamps along the streets, on maps that see them by day too.
        for (i, l) in crate::daylight::POSTS.lock().unwrap_or_else(|e| e.into_inner()).iter().enumerate() {
            if moves && on(i as u32) && (l[0] - m.cam.x).hypot(l[2] - m.cam.z) < 170.0 {
                let p = Vec3::new(l[0], l[1] + 0.25, l[2]);
                m.world.fx.dot(p, [1.0, 0.82, 0.54], 0.62);
                m.world.fx.dot(p, [0.11, 0.09, 0.055], 3.2);
            }
        }
    }
    // Flares in the sky.
    for l in g.craft.lights.iter().filter(|l| l.from <= g.tick) {
        let (x, z, t) = (l.x as f32 / 1000.0, l.z as f32 / 1000.0, (g.tick - l.from) as f32 / (l.until - l.from).max(1) as f32);
        let at = Vec3::new(x, ground(g, x, z) + 26.0 - 10.0 * t, z);
        m.world.fx.dot(at, [3.0, 2.7, 2.1], 1.6);
        m.world.fx.dot(at, [0.3, 0.25, 0.16], 7.0);
    }
    // The laser on a called target, for its own side and whoever sees where it comes from.
    for (of, to, by) in &g.craft.called {
        let (Some(e), Some(o)) = (g.entities.get(by), g.entities.get(to)) else { continue };
        if fogged && (*of != team && !g.sees(team, e) || !in_sight(o.x, o.z)) {
            continue;
        }
        let end = |id: EntityId| m.world.views.get(&id).map(|v| Vec3::new(v.x, ground(g, v.x, v.z) + height_of(id, &m.world.views).0, v.z));
        let (Some(a), Some(b)) = (end(*by), end(*to)) else { continue };
        let k = 0.25 + 0.75 * m.world.sense.need;
        m.world.fx.ray(a, b, 0.07, [0.25 * k, 0.8 * k, 0.55 * k]);
        m.world.fx.dot(b, [0.4 * k, 1.3 * k, 0.9 * k], 0.5);
    }
    let mut sprites = m.world.fx.sprites(|x, z| in_sight((x * 1000.0) as i32, (z * 1000.0) as i32));
    // Over a trench a burnt patch would span the slot like a sheet.
    let digs = m.world.digs.clone();
    // The tiles of one patch lie next to each other and share its middle.
    let mut last = ((f32::NAN, f32::NAN), false);
    sprites.retain(|s| {
        if !s.burnt_ground() {
            return true;
        }
        let p = (s.pos[0], s.pos[2]);
        if p != last.0 {
            last = (p, digs.trench_at(p, 2.4));
        }
        !last.1
    });
    if let Some((_, w)) = &m.world.map3d {
        let look = light.unwrap_or_else(|| crate::looks::of(&m.map_id, w.info["biome"].as_str().unwrap_or("temperate")));
        // Over the marks on the ground, under smoke and fire.
        let at = sprites.iter().position(|s| !s.grounded()).unwrap_or(sprites.len());
        sprites.splice(at..at, crate::weather::sprites(&look, w, &camera, time, rect.height(), crate::prefs::get().low()));
    }
    crate::fx::dev::cost(&sprites, &camera);
    crate::meter::since(crate::meter::Stage::Fx, t_fx);
    // The flight shows the whole ground, but nobody on it.
    let clear = m.intro.as_ref().filter(|_| fogged).map_or(0.0, |i| i.clear());
    if clear >= 1.0 {
        m.world.fow.clear();
    }
    let mut fow = fow_grid(g, &mut m.world, team, fogged && clear < 1.0, dt);
    if clear > 0.0 && clear < 1.0 {
        fow.0 = FOW_VER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        fow.1 = Arc::new(fow.1.iter().map(|v| v + (f32::from(255 - v) * clear) as u8).collect());
    }
    // Only what this side saw burn, and not on a roof or on the water.
    for (p, size) in m.world.fx.cooled(|p| in_sight((p.x * 1000.0) as i32, (p.z * 1000.0) as i32) && (p.y - ground(g, p.x, p.z)).abs() < 1.5 && p.y > 0.2) {
        m.world.trail.burn(half, p.x, p.z, size * 0.5);
    }
    let trail = m.world.trail.frame(dt);
    let tracks = m.world.tracks.frame(&camera, time);
    // Cover piles against the buildings this side knows of.
    let drift = match &map_look {
        Some((look, w)) => {
            let known = |e: &&faultline_core::Entity| e.kind == EntityKind::Building && e.construction.is_none() && (!fogged || g.explored(team, e.x, e.z));
            let stamp = g.entities.values().filter(known).fold(0u64, |a, e| a.wrapping_mul(31).wrapping_add(u64::from(e.id) + 1));
            m.world.drifts.frame(&m.map_id, w, look, stamp, || {
                g.entities
                    .values()
                    .filter(known)
                    .map(|e| {
                        let (hx, hz) = e.catalog_id.as_deref().and_then(|c| cat::cat().building(c)).map_or((2.0, 2.0), cat::halves);
                        crate::weather::Block { x: e.x as f32 / 1000.0, z: e.z as f32 / 1000.0, hx, hz, rot: building_yaw(e) }
                    })
                    .collect()
            })
        }
        None => (0, Arc::new(Vec::new()), crate::weather::Drifts::SIZE as u32),
    };
    let mut lights = m.world.fx.lights(|x, z| in_sight((x * 1000.0) as i32, (z * 1000.0) as i32), time);
    crate::storms::lit(g, night, |x, z| ground(g, x, z), &in_sight, &mut lights);
    if night > 0.0 {
        m.world.fx.fires(|x, z| in_sight((x * 1000.0) as i32, (z * 1000.0) as i32), &mut scene);
    }
    let sensed = {
        let view = crate::sense::MatchView { g, team, me: m.me, sel: &m.sel, look: glam::Vec2::new(m.cam.x, m.cam.z), far: m.cam.dist * 1.6 + 60.0 };
        m.world.sense.frame(&view, &m.world.views, dt)
    };
    if fogged {
        crate::sense::echoes(g, team, models, |x, z| ground(g, x, z), &mut ghosts, |out, model, base, inst| push_model(out, model, base, inst, |_| None));
    }
    let painter = ui.painter_at(rect);
    if let (true, Some((_, w))) = (gpu && !crate::strikes::dev::blind(), &m.world.map3d) {
        painter.add(egui::Shape::Callback(eframe::egui_wgpu::Callback::new_paint_callback(
            rect,
            view3d::Frame {
                camera,
                world: w.clone(),
                map_id: m.map_id.clone(),
                fow,
                trail,
                tracks,
                drift,
                draws,
                units,
                ghosts,
                sprites,
                lights,
                flash: m.world.strikes.exposure(),
                dark: m.world.strikes.raid.dark(),
                sensed,
                time,
                shadows: true,
                ground: Some(m.world.ground_of(g)),
                plan: m.world.plan.clone(),
                digs: m.world.digs.clone(),
                basins: g.terrain.as_ref().filter(|_| moves).map(faultline_core::basins::Basins::of),
                night: scene,
                trod: m.world.herds.trod(),
                look: light.unwrap_or_else(|| crate::looks::Look::biome("temperate")),
                moves,
            },
        )));
    } else {
        painter.rect_filled(rect, 0.0, theme::hex(0x1a1f24));
    }
    if demo {
        painter.rect_filled(rect, 0.0, Color32::from_black_alpha((m.world.shot.dark() * 255.0) as u8));
        return;
    }
    // A portrait is of the scene alone.
    if flying || low.is_some() {
        return;
    }

    /* ---------- overlays: rings, pings, ghost, bars ---------- */
    let me = m.me;
    let my_team = m.team();
    let sel = m.sel.clone();
    let hover = m.world.hover;
    let ring = |painter: &egui::Painter, (x, y, z): (f32, f32, f32), r: f32, color: Color32, w: f32| {
        let pts: Vec<Pos2> = (0..=28)
            .filter_map(|i| {
                let a = i as f32 / 28.0 * std::f32::consts::TAU;
                camera.project(Vec3::new(x + a.cos() * r, y + 0.25, z + a.sin() * r))
            })
            .collect();
        if pts.len() > 2 {
            painter.add(Shape::line(pts, Stroke::new(w, color)));
        }
    };
    // Money floats up and fades over a second and a half.
    m.world.floats.retain(|f| time - f.2 < 1.6);
    for (at, text, born) in &m.world.floats {
        let k = (time - born) / 1.6;
        if let Some(p) = camera.project(*at + Vec3::Y * k * 2.5) {
            let a = (1.0 - k * k).clamp(0.0, 1.0);
            let font = egui::FontId::proportional(15.0);
            painter.text(p + egui::vec2(1.0, 1.0), egui::Align2::CENTER_CENTER, text, font.clone(), theme::alpha(theme::hex(0x000000), a * 0.7));
            painter.text(p, egui::Align2::CENTER_CENTER, text, font, theme::alpha(theme::hex(0xffe066), a));
        }
    }
    // Combat camera: a tag saying it is on, and the strength bar of the
    // fight it frames (each side's share of what is still standing there,
    // in its colour), so anyone watching can tell who is winning.
    if m.world.combat {
        let top = rect.top() + 64.0;
        let mid = rect.center().x;
        let font = egui::FontId::proportional(12.0);
        let label = "COMBAT CAMERA  ·  L";
        painter.text(pos2(mid + 1.0, top + 1.0), Align2::CENTER_TOP, label, font.clone(), theme::alpha(Color32::BLACK, 0.7));
        painter.text(pos2(mid, top), Align2::CENTER_TOP, label, font, theme::GOLD);
        if let Some(f) = &m.world.fight {
            let total: f32 = f.sides.iter().map(|s| s.2).sum::<f32>().max(1.0);
            let (w, h) = (300.0, 12.0);
            let bar = Rect::from_min_size(pos2(mid - w / 2.0, top + 18.0), egui::vec2(w, h));
            painter.rect_filled(bar.expand(2.0), 3.0, theme::alpha(Color32::BLACK, 0.65));
            let mut x = bar.left();
            for (_, c, v) in &f.sides {
                let ww = w * v / total;
                painter.rect_filled(Rect::from_min_size(pos2(x, bar.top()), egui::vec2(ww, h)), 0.0, *c);
                x += ww;
            }
            let lead = f.sides[0].2 / total;
            let ours = !m.spectate && f.sides[0].0 == m.team();
            let txt = if lead < 0.56 {
                "Even fight".to_string()
            } else if m.spectate {
                format!("{:.0}% of the strength here", lead * 100.0)
            } else if ours {
                format!("Winning here: {:.0}% of the strength", lead * 100.0)
            } else {
                format!("Losing here: enemy holds {:.0}%", lead * 100.0)
            };
            let font = egui::FontId::proportional(12.0);
            let at = pos2(mid, bar.bottom() + 4.0);
            painter.text(at + egui::vec2(1.0, 1.0), Align2::CENTER_TOP, &txt, font.clone(), theme::alpha(Color32::BLACK, 0.7));
            painter.text(at, Align2::CENTER_TOP, &txt, font, if m.spectate || lead < 0.56 { theme::TX } else if ours { theme::ok() } else { theme::bad() });
            // The framed fight's edge on the ground.
            let (fx, fz) = f.at;
            let rr = f.r + 6.0;
            let pts: Vec<Pos2> = (0..40)
                .filter_map(|i| {
                    let a = i as f32 / 40.0 * std::f32::consts::TAU;
                    camera.project(Vec3::new(fx + a.cos() * rr, ground(g, fx + a.cos() * rr, fz + a.sin() * rr) + 0.3, fz + a.sin() * rr))
                })
                .collect();
            if pts.len() == 40 {
                for (i, p) in pts.iter().enumerate() {
                    if i % 2 == 0 {
                        painter.line_segment([*p, pts[(i + 1) % 40]], Stroke::new(1.5, theme::alpha(theme::GOLD, 0.45)));
                    }
                }
            }
        }
    }
    // Selection and hover rings: one weight for every side, so an enemy
    // ring reads as boldly as a friendly one. A dark halo cuts the ring out
    // of any ground, a saturated core carries the side's colour, a light
    // inner rim catches the eye (no fill: rings draw over the models).
    // Hostile rings add four outward ticks, so they read by shape too.
    // A big group gets lighter rings, and health bars only where one is hurt.
    let crowd = sel.len() > 6;
    // A scratch is not worth a bar over the battle; pointing at it shows it.
    let hurt = |mk: &Mark| mk.hp < 0.9;
    let unit_ring = |painter: &egui::Painter, (x, y, z): (f32, f32, f32), r: f32, px: f32, c: Color32, picked: bool, hostile: bool, plot: Option<[f32; 3]>| {
        const N: usize = 72;
        let at = |a: f32, rr: f32| {
            let (dx, dz) = match plot {
                // Round the walls, corners eased.
                Some([yaw, hw, hd]) => {
                    let k = (a.cos().abs().powi(9) + a.sin().abs().powi(9)).powf(-1.0 / 9.0) * rr / r;
                    let (lx, lz) = (a.cos() * k * (hw + 0.8), a.sin() * k * (hd + 0.8));
                    let (s, c) = yaw.sin_cos();
                    (lx * c + lz * s, lz * c - lx * s)
                }
                None => (a.cos() * rr, a.sin() * rr),
            };
            camera.project(Vec3::new(x + dx, y + 0.25, z + dz))
        };
        let pts: Vec<Pos2> = (0..N).filter_map(|i| at(i as f32 / N as f32 * std::f32::consts::TAU, r)).collect();
        if pts.len() < N {
            return;
        }
        // Stroke grows a little with the ring's size on screen.
        let core = (2.6 + px * 0.03).clamp(2.8, 4.6) * if !picked { 0.65 } else if crowd { 0.5 } else { 1.0 };
        let light = !picked || crowd;
        let (rim, dark) = if light { (2.4, theme::hexa(0x00000080)) } else { (4.0, theme::hexa(0x000000b0)) };
        let closed = |w: f32, col: Color32, p: Vec<Pos2>| {
            painter.add(Shape::Path(egui::epaint::PathShape::closed_line(p, Stroke::new(w, col))));
        };
        closed(core + rim, dark, pts.clone());
        if hostile {
            for k in 0..4 {
                let a = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
                if let (Some(a0), Some(a1)) = (at(a, r), at(a, r * 1.16 + 0.25)) {
                    painter.line_segment([a0, a1], Stroke::new(core + rim, dark));
                    painter.line_segment([a0, a1], Stroke::new(core, c));
                }
            }
        }
        closed(core, theme::alpha(c, if light { 0.8 } else { 1.0 }), pts);
        if light {
            return;
        }
        // Inner light rim, a touch inside the core.
        let lit = Color32::from_rgb(
            (c.r() as u16 + (255 - c.r() as u16) * 3 / 5) as u8,
            (c.g() as u16 + (255 - c.g() as u16) * 3 / 5) as u8,
            (c.b() as u16 + (255 - c.b() as u16) * 3 / 5) as u8,
        );
        let k = (1.0 - core * 0.35 / px.max(8.0)).max(0.8);
        let inner: Vec<Pos2> = (0..N).filter_map(|i| at(i as f32 / N as f32 * std::f32::consts::TAU, r * k)).collect();
        if inner.len() == N {
            closed((core * 0.3).max(1.0), theme::alpha(lit, 0.9), inner);
        }
    };
    for mk in &marks {
        let picked = sel.contains(&mk.id);
        if picked || hover == Some(mk.id) {
            let own = mk.owner == me && !m.spectate;
            let tm = g.players.get(mk.owner).map_or(255, |p| p.team);
            let neutral = g.players.get(mk.owner).is_none();
            let hostile = !own && !neutral && tm != my_team;
            let c = if own {
                theme::sig(0x3dff7a)
            } else if neutral {
                theme::hex(0xffd23a)
            } else if !hostile {
                theme::sig(0x4db8ff)
            } else {
                theme::sig(0xff3b2f)
            };
            // An empty house is only of use to somebody selected.
            if picked || !neutral || mk.lift == 0.0 || !sel.is_empty() {
                let (x, y, z) = mk.world;
                unit_ring(&painter, (x, y + mk.lift, z), mk.ring, mk.r, c, picked, hostile && !m.spectate, mk.plot);
            }
        }
    }
    // Trench cover, drawn on the ground: a band along each line in its
    // side's colour and what it takes off incoming fire. Infantry inside
    // take that much less damage, so a trench reads as a place to hold.
    // Shown while it matters: the pointer is on it, or only soldiers, who
    // could use it, are selected.
    let foot_picked = !m.spectate && !sel.is_empty() && sel.iter().filter_map(|id| g.entities.get(id)).all(|e| cat::def_of(e).is_some_and(|d| cat::s(d, "mk") == "inf"));
    let pointed = m.world.ground;
    for t in g.trenches.iter().filter(|t| trench_cover.contains(&t.id)) {
        let stage = t.stage();
        if stage == faultline_core::sim::DigStage::None || t.slots.len() < 2 {
            continue;
        }
        let on_it = pointed.is_some_and(|(px, pz)| t.slots.iter().any(|s| (s.0 as f32 / 1000.0 - px).hypot(s.1 as f32 / 1000.0 - pz) < 4.0));
        if !on_it && !foot_picked {
            continue;
        }
        let tm = g.players.get(t.owner).map_or(255, |p| p.team);
        let friendly = tm == my_team && !m.spectate;
        let c = if m.spectate {
            player_color(m, t.owner)
        } else if friendly {
            theme::sig(0x66ff99)
        } else {
            theme::sig(0xff5a40)
        };
        // The firing positions zigzag; the band follows the line between
        // them (midpoints of neighbours, ends on the end positions).
        let slots: Vec<(f32, f32)> = t.slots.iter().map(|s| (s.0 as f32 / 1000.0, s.1 as f32 / 1000.0)).collect();
        let mut pts: Vec<(f32, f32)> = vec![slots[0]];
        pts.extend(slots.windows(2).map(|w| ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0)));
        pts.push(slots[slots.len() - 1]);
        let half = 2.2;
        let lift = |x: f32, z: f32| Vec3::new(x, ground(g, x, z) + 0.18, z);
        let n = pts.len();
        let mut left: Vec<Pos2> = Vec::new();
        let mut right: Vec<Pos2> = Vec::new();
        for i in 0..n {
            let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]);
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let l = (dx * dx + dz * dz).sqrt().max(1e-3);
            let (nx, nz) = (-dz / l * half, dx / l * half);
            let p = pts[i];
            if let (Some(l), Some(r)) = (camera.project(lift(p.0 + nx, p.1 + nz)), camera.project(lift(p.0 - nx, p.1 - nz))) {
                left.push(l);
                right.push(r);
            }
        }
        if left.len() != n {
            continue;
        }
        // A faint wash in a soft thin line, corners eased: the soldiers in it
        // and the works themselves stay in view.
        for i in 0..n - 1 {
            painter.add(Shape::convex_polygon(vec![left[i], left[i + 1], right[i + 1], right[i]], theme::alpha(c, 0.05), Stroke::NONE));
        }
        let mut rim: Vec<Pos2> = left.iter().chain(right.iter().rev()).copied().collect();
        for _ in 0..3 {
            rim = (0..rim.len()).flat_map(|i| {
                let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
                [a.lerp(b, 0.25), a.lerp(b, 0.75)]
            }).collect();
        }
        for (w, k) in [(5.0, 0.1), (1.3, 0.5)] {
            painter.add(Shape::Path(egui::epaint::PathShape::closed_line(rim.clone(), Stroke::new(w, theme::alpha(c, k)))));
        }
        let cut = (1000 - faultline_core::sim::Dig { secs: t.secs, ..Default::default() }.taken()) / 10;
        // The label hangs below the line, clear of the soldiers in it.
        let low = left.iter().chain(&right).copied().fold(pos2(0.0, f32::MIN), |a, p| if p.y > a.y { p } else { a });
        if on_it {
            let at = pos2((left.iter().chain(&right).map(|p| p.x).sum::<f32>()) / (2 * n) as f32, low.y);
            let manned = t.manned.iter().flatten().count();
            let what = match stage {
                faultline_core::sim::DigStage::Trench => "TRENCH",
                faultline_core::sim::DigStage::Wattle => "TRENCH + WALLS",
                faultline_core::sim::DigStage::Sandbags => "SANDBAGGED",
                faultline_core::sim::DigStage::Wire => "WIRED IN",
                _ => "CAMOUFLAGED",
            };
            let label = format!("{what} · COVER −{cut}% · {manned}/{}", t.slots.len());
            let tt = theme::txt(&label, theme::font(theme::W::Bold, 10.0), Color32::WHITE).spaced(0.08);
            let sz = tt.size(ui.ctx());
            let r = Rect::from_center_size(at + Vec2::new(0.0, 16.0), sz + Vec2::new(12.0, 5.0));
            painter.rect_filled(r, 3.0, theme::hexa(0x05080bc8));
            painter.rect_stroke(r, 3.0, Stroke::new(1.0, theme::alpha(c, 0.8)), egui::StrokeKind::Inside);
            tt.paint(&painter, r.center(), Align2::CENTER_CENTER);
        }
    }
    // Weapon reach of the selected units (and a hovered enemy), drawn over
    // the ground: a unit on a hill reaches further downhill, so the ring
    // bulges toward lower ground and turns gold where it does. A few together
    // show the one outline of what they can reach; a crowd none, only the one
    // under the pointer; none while aiming.
    let aiming = !matches!(m.mode, None | Some(Mode::AttackMove | Mode::FireAt | Mode::Place { .. }));
    if !aiming {
        struct Reach {
            at: (f32, f32),
            own: bool,
            base: f32,
            /// Radius, screen point, and whether height adds to it, by angle.
            rim: Vec<(f32, Pos2, bool)>,
        }
        const N: usize = 72;
        let turn = |i: usize| i as f32 / N as f32 * std::f32::consts::TAU;
        let mut all: Vec<Reach> = Vec::new();
        let mut best: Option<(f32, Pos2)> = None;
        for id in sel.iter().copied().filter(|_| !crowd).chain(hover.filter(|h| crowd || !sel.contains(h))) {
            let Some(e) = g.entities.get(&id) else { continue };
            if all.len() >= 40
                || e.kind != EntityKind::Unit
                || e.spec.damage == 0
                || e.spec.range_milli <= 0
                || faultline_core::airborne(e)
                || e.inside.is_some()
                || !marks.iter().any(|mk| mk.id == id)
            {
                continue;
            }
            use faultline_core::sim::elevation as el;
            let h0 = surface(g, e.x, e.z);
            let (ux, uz) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let base = e.spec.range_milli as f32 / 1000.0;
            let mut rim = Vec::with_capacity(N);
            for i in 0..N {
                let (s, c) = turn(i).sin_cos();
                let dh = h0 - surface(g, milli(ux + c * base), milli(uz + s * base));
                let k = el::reach_mult(&e.spec, f64::from(e.spec.range_milli), dh) as f32;
                let r = base * k;
                let (x, z) = (ux + c * r, uz + s * r);
                let Some(p) = camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z)) else { break };
                rim.push((r, p, k > 1.02));
                if k > 1.02 && best.is_none_or(|b| k > b.0) {
                    best = Some((k, p));
                }
            }
            if rim.len() == N {
                all.push(Reach { at: (ux, uz), own: e.owner == me && !m.spectate, base, rim });
            }
        }
        // A stretch of one ring inside another adds nothing to the outline.
        // `f` runs from 0 to 1 between point `i` and the next.
        let inside = |k: usize, i: usize, f: f32| {
            let a = &all[k];
            let (s, c) = ((i as f32 + f) / N as f32 * std::f32::consts::TAU).sin_cos();
            let r = a.rim[i].0 + (a.rim[(i + 1) % N].0 - a.rim[i].0) * f;
            let (x, z) = (a.at.0 + c * r, a.at.1 + s * r);
            all.iter().enumerate().any(|(j, b)| {
                let (dx, dz) = (x - b.at.0, z - b.at.1);
                let t = dz.atan2(dx).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * N as f32;
                let (r0, r1) = (b.rim[t as usize % N].0, b.rim[(t as usize + 1) % N].0);
                j != k && b.own == a.own && dx.hypot(dz) < r0 + (r1 - r0) * t.fract() - 0.05
            })
        };
        for (k, a) in all.iter().enumerate() {
            let plain = if a.own { theme::hexa(0xffffffa0) } else { theme::hexa(0xff8070a0) };
            let shown: Vec<bool> = (0..N).map(|i| !inside(k, i, 0.0)).collect();
            let mut line: Vec<(Pos2, Pos2, bool)> = Vec::with_capacity(N);
            for i in 0..N {
                let j = (i + 1) % N;
                let (p, q, up) = (a.rim[i].1, a.rim[j].1, a.rim[i].2 || a.rim[j].2);
                if shown[i] && shown[j] {
                    line.push((p, q, up));
                } else if shown[i] != shown[j] {
                    // Up to where the two rings cross.
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..5 {
                        let f = (lo + hi) / 2.0;
                        if inside(k, i, f) == shown[i] {
                            hi = f;
                        } else {
                            lo = f;
                        }
                    }
                    let cut = p + (q - p) * lo;
                    line.push(if shown[i] { (p, cut, up) } else { (cut, q, up) });
                }
            }
            for (p, q, _) in &line {
                painter.line_segment([*p, *q], Stroke::new(3.0, theme::hexa(0x00000070)));
            }
            for (p, q, up) in line {
                painter.line_segment([p, q], if up { Stroke::new(2.2, theme::GOLD) } else { Stroke::new(1.4, plain) });
            }
        }
        if let (Some((k, p)), true) = (best, all.len() == 1 || best.is_some_and(|b| b.0 >= 1.05)) {
            if let [a] = &all[..] {
                // The reach it would have on flat ground, dashed, to compare.
                let flat: Vec<Pos2> = (0..N)
                    .filter_map(|i| {
                        let (s, c) = turn(i).sin_cos();
                        let (x, z) = (a.at.0 + c * a.base, a.at.1 + s * a.base);
                        camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z))
                    })
                    .collect();
                if flat.len() == N {
                    for i in (0..N).step_by(2) {
                        painter.line_segment([flat[i], flat[(i + 1) % N]], Stroke::new(1.2, theme::hexa(0xffffff70)));
                    }
                }
            }
            let t = format!("▲ +{:.0}% RANGE", (k - 1.0) * 100.0);
            theme::paint_shadowed(&painter, &theme::txt(&t, theme::font(theme::W::Bold, 10.0), theme::GOLD).spaced(0.08), p + Vec2::new(0.0, -8.0), Align2::CENTER_BOTTOM);
        }
    }
    // The same for a gun dug in on high ground, with the ground it can't hit:
    // where one stands, where one is being placed, and what an upgrade gives.
    {
        use faultline_core::sim::UnitSpec;
        let mut guns: Vec<(UnitSpec, (f32, f32), bool)> = Vec::new();
        if let (Some(Mode::Place { def, .. }), Some(at)) = (&m.mode, place_at(m)) {
            guns.extend(UnitSpec::from_building_catalog(def).map(|s| (s, at, true)));
        } else if !aiming && !crowd {
            let on = |e: &faultline_core::Entity| (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let eyed = m.world.eyed_up.take().and_then(|(id, up)| Some((UnitSpec::from_building_catalog(&up)?, on(g.entities.get(&id)?), true)));
            let shown = sel.iter().copied().chain(hover.filter(|h| !sel.contains(h))).filter_map(|id| g.entities.get(&id)).filter(|e| marks.iter().any(|mk| mk.id == e.id));
            guns.extend(shown.filter(|e| faultline_core::sim::hillguns::is_hill_gun(e)).take(6).map(|e| (e.spec.clone(), on(e), e.owner == me && !m.spectate)));
            guns.extend(eyed);
        }
        for (spec, at, own) in guns {
            crate::hillring::draw(&painter, g, &spec, at, own, |p| camera.project(p), |x, z| ground(g, x, z));
        }
    }
    // How far another headquarters has to stay from the ones that stand.
    if let Some(Mode::Place { def, .. }) = &m.mode {
        if let Some(r) = cat::cat().building(def).and_then(|d| d["apart"].as_f64()) {
            for hq in g.headquarters(me) {
                let line: Vec<Option<Pos2>> = (0..120)
                    .map(|i| {
                        let (s, c) = (i as f32 / 120.0 * std::f32::consts::TAU).sin_cos();
                        let (x, z) = (hq.x as f32 / 1000.0 + c * r as f32, hq.z as f32 / 1000.0 + s * r as f32);
                        camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z))
                    })
                    .collect();
                for dash in line.chunks(2) {
                    if let [Some(a), Some(b)] = dash {
                        painter.line_segment([*a, *b], Stroke::new(1.6, theme::alpha(theme::sig(0xff5544), 0.7)));
                    }
                }
            }
        }
    }
    let mut tagged: Vec<EntityId> = Vec::new();
    // Targets your side has marked: a small orange diamond over each, and
    // the damage bonus every weapon gets against them on the hovered one.
    if !m.spectate {
        let c = theme::hex(0xff8a1f);
        let bonus = (faultline_core::sim::MARKED_TAKEN - 1000) / 10;
        let mut groups: Vec<Pos2> = Vec::new();
        for mk in &marks {
            let Some(e) = g.entities.get(&mk.id) else { continue };
            let tm = g.players.get(e.owner).map_or(255, |p| p.team);
            if tm == my_team || g.players.get(e.owner).is_none() || !e.tac.painted_by(my_team, g.tick) || e.tac.gps_until > g.tick {
                continue;
            }
            let kind = cat::def_of(e);
            // From high up the class badge carries it, one for the lot.
            if m.cam.dist > 156.0 && crate::prefs::get().badges && !mk.building && kind.is_some_and(|d| d["w"].is_object()) {
                tagged.push(mk.id);
                continue;
            }
            let near = hover == Some(mk.id) || sel.contains(&mk.id);
            // At the end of its health bar, or alone over it.
            let bar = near || hurt(mk);
            // One for all that stand together, and none close up.
            if !near {
                if m.cam.dist < 60.0 || groups.iter().any(|p| p.distance(mk.at) < 120.0) {
                    continue;
                }
                groups.push(mk.at);
            }
            let k = if kind.is_some_and(|d| cat::s(d, "mk") == "inf") { 0.7 } else { 0.85 };
            let aside = mk.bar + if theme::shapes() { 22.0 } else { 8.0 };
            let o = mk.at + Vec2::new(if bar { aside } else { 0.0 }, -mk.top.max(14.0) - 6.0);
            let dia = |k: f32| vec![o + Vec2::new(0.0, -k), o + Vec2::new(k, 0.0), o + Vec2::new(0.0, k), o + Vec2::new(-k, 0.0)];
            painter.add(Shape::convex_polygon(dia(6.0 * k), theme::hexa(0x000000b0), Stroke::NONE));
            painter.add(Shape::convex_polygon(dia(4.2 * k), c, Stroke::NONE));
            if near {
                let t = format!("◆ MARKED · +{bonus}% DAMAGE TAKEN");
                theme::paint_shadowed(&painter, &theme::txt(&t, theme::font(theme::W::Bold, 10.0), c).spaced(0.08), mk.at - Vec2::new(0.0, mk.top.max(14.0) + 22.0), Align2::CENTER_BOTTOM);
            }
        }
    }
    // Where the selected units are headed: a faint line to each goal, and
    // one for all of a big group that go the same way.
    if !m.spectate {
        let dashed = |painter: &egui::Painter, a: Pos2, b: Pos2, c: Color32| {
            if (b - a).length() < 12.0 {
                return;
            }
            for (p, q) in dashes(a, b, painter.clip_rect()) {
                painter.line_segment([p, q], Stroke::new(1.5, c));
            }
            painter.circle_filled(b, 3.0, c);
        };
        let mut ways: Vec<(Vec3, Vec3, f32, Color32)> = Vec::new();
        for mk in marks.iter().filter(|mk| sel.contains(&mk.id) && mk.owner == me && !mk.building) {
            let Some(e) = g.entities.get(&mk.id) else { continue };
            let (goal, c) = match &e.order {
                faultline_core::Order::Move { x, z } => ((*x, *z), theme::sig(0x66ff99)),
                faultline_core::Order::AttackMove { x, z } => ((*x, *z), theme::sig(0xff9944)),
                faultline_core::Order::FireAt { x, z } => ((*x, *z), theme::sig(0xff5544)),
                faultline_core::Order::Attack { target } => match g.entities.get(target) {
                    Some(t) => ((t.x, t.z), theme::sig(0xff5544)),
                    None => continue,
                },
                _ => continue,
            };
            let (gx, gz) = (goal.0 as f32 / 1000.0, goal.1 as f32 / 1000.0);
            let gy = if is_ship(e) { 0.0 } else { ground(g, gx, gz) };
            let (a, b) = (Vec3::new(mk.world.0, mk.world.1 + 0.3, mk.world.2), Vec3::new(gx, gy + 0.3, gz));
            match ways.iter_mut().find(|w| crowd && w.3 == c && w.0.distance(a * w.2) < 30.0 * w.2 && w.1.distance(b * w.2) < 25.0 * w.2) {
                Some(w) => *w = (w.0 + a, w.1 + b, w.2 + 1.0, c),
                None => ways.push((a, b, 1.0, c)),
            }
        }
        for (a, b, n, c) in ways {
            if let (Some(a), Some(b)) = (camera.project(a / n), camera.project(b / n)) {
                dashed(&painter, a, b, theme::alpha(c, 0.45));
            }
        }
        // Builders: the queued sites, in order, numbered.
        for mk in marks.iter().filter(|mk| sel.contains(&mk.id) && mk.owner == me && !mk.building) {
            let Some(e) = g.entities.get(&mk.id) else { continue };
            if e.tac.queue.is_empty() {
                continue;
            }
            let first = match &e.order {
                faultline_core::Order::Build { target } => g.entities.get(target).map(|t| (t.x, t.z)),
                _ => None,
            };
            let at = |(x, z): (i32, i32)| {
                let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
                camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z))
            };
            let mut prev = first.and_then(at);
            for (k, t) in e.tac.queue.iter().enumerate() {
                let Some(p) = g.entities.get(t).and_then(|t| at((t.x, t.z))) else { continue };
                if let Some(a) = prev {
                    dashed(&painter, a, p, theme::alpha(theme::hex(0x6fc3ff), 0.6));
                }
                theme::paint_shadowed(&painter, &theme::txt(&format!("{}", k + 2), theme::font(theme::W::Bold, 14.0), theme::hex(0x6fc3ff)), p + Vec2::new(0.0, -12.0), Align2::CENTER_CENTER);
                prev = Some(p);
            }
        }
        // Queued orders (Shift + right click): a dashed path from the
        // current goal through each waypoint; the first unit's are numbered.
        let mut numbered = false;
        for mk in marks.iter().filter(|mk| sel.contains(&mk.id) && mk.owner == me && !mk.building) {
            let Some(e) = g.entities.get(&mk.id) else { continue };
            if e.tac.orders.is_empty() {
                continue;
            }
            let at = |(x, z): (i32, i32)| {
                let (x, z) = (x as f32 / 1000.0, z as f32 / 1000.0);
                camera.project(Vec3::new(x, if is_ship(e) { 0.0 } else { ground(g, x, z) } + 0.3, z))
            };
            use faultline_core::Order as O;
            let first = match &e.order {
                O::Move { x, z } | O::AttackMove { x, z } | O::Guard { x, z, .. } => Some((*x, *z)),
                O::Attack { target } | O::Build { target } | O::Enter { target } => g.entities.get(target).map(|t| (t.x, t.z)),
                O::Capture { objective } => g.objectives.get(*objective as usize).map(|o| (o.x, o.z)),
                _ => None,
            };
            let mut prev = first.and_then(at).or_else(|| camera.project(Vec3::new(mk.world.0, mk.world.1 + 0.3, mk.world.2)));
            for (k, w) in e.tac.orders.iter().enumerate() {
                let Some(p) = w.at(g).and_then(at) else { continue };
                let c = theme::sig(if w.hostile() { 0xff9944 } else { 0x66ff99 });
                if let Some(a) = prev {
                    dashed(&painter, a, p, theme::alpha(c, 0.6));
                }
                painter.circle_stroke(p, 4.0, Stroke::new(1.6, theme::alpha(c, 0.85)));
                if !numbered {
                    theme::paint_shadowed(&painter, &theme::txt(&format!("{}", k + 2), theme::font(theme::W::Bold, 13.0), c), p + Vec2::new(0.0, -13.0), Align2::CENTER_CENTER);
                }
                prev = Some(p);
            }
            numbered = true;
        }
        // Right-drag aim: where each unit will stand, and the way they face.
        if let Some(((ax, az), Some((fx, fz)))) = m.world.aim {
            let ids = own_units(m);
            let l = (fx * fx + fz * fz).sqrt().max(1e-3);
            let (ux, uz) = (fx / l, fz / l);
            let slots = g.aim_slots(&ids, milli(ax), milli(az), (ux * 1000.0) as i32, (uz * 1000.0) as i32, 0);
            let c = theme::sig(if ui.input(|i| i.modifiers.command) { 0xff9944 } else { 0x66ff99 });
            for (_, (sx, sz)) in &slots {
                let (x, z) = (*sx as f32 / 1000.0, *sz as f32 / 1000.0);
                ring(&painter, (x, ground(g, x, z) + 0.1, z), 1.2, theme::hexa(0x00000060), 3.6);
                ring(&painter, (x, ground(g, x, z) + 0.1, z), 1.2, c, 2.0);
                // A short tick toward the facing.
                if let (Some(a), Some(b)) = (
                    camera.project(Vec3::new(x, ground(g, x, z) + 0.1, z)),
                    camera.project(Vec3::new(x + ux * 2.0, ground(g, x + ux * 2.0, z + uz * 2.0) + 0.1, z + uz * 2.0)),
                ) {
                    painter.line_segment([a, b], Stroke::new(2.2, c));
                }
            }
            // The aim arrow from where the button went down.
            let tip = (ax + ux * 9.0, az + uz * 9.0);
            if let (Some(a), Some(b)) = (
                camera.project(Vec3::new(ax, ground(g, ax, az) + 0.2, az)),
                camera.project(Vec3::new(tip.0, ground(g, tip.0, tip.1) + 0.2, tip.1)),
            ) {
                painter.line_segment([a, b], Stroke::new(3.0, c));
                let d = (b - a).normalized();
                let n = Vec2::new(-d.y, d.x);
                painter.add(Shape::convex_polygon(vec![b + d * 10.0, b + n * 7.0, b - n * 7.0], c, Stroke::NONE));
            }
        }
    }
    // Campaign markers: a slow dashed pulse with a label.
    if let Some(run) = &m.camp {
        let pulse = 0.65 + 0.35 * (time * 2.4).sin();
        for mk in &run.markers {
            let (x, z) = (mk.x as f32 / 1000.0, mk.z as f32 / 1000.0);
            let c = if mk.hostile { theme::sig(0xff6a50) } else { theme::GOLD };
            let y = ground(g, x, z);
            ring(&painter, (x, y, z), mk.r as f32 / 1000.0, theme::alpha(theme::hex(0x000000), 0.55), 4.5);
            ring(&painter, (x, y, z), mk.r as f32 / 1000.0, theme::alpha(c, pulse), 2.2);
            if let Some(p) = camera.project(Vec3::new(x, y + 3.0, z)) {
                let font = egui::FontId::proportional(14.0);
                let label = mk.label.to_uppercase();
                painter.text(p + egui::vec2(1.0, 1.0), egui::Align2::CENTER_BOTTOM, &label, font.clone(), theme::alpha(theme::hex(0x000000), 0.8));
                painter.text(p, egui::Align2::CENTER_BOTTOM, &label, font, c);
            }
        }
    }
    let now = Instant::now();
    m.pings.retain(|p| now.duration_since(p.at).as_secs_f32() < 6.0);
    for p in &m.pings {
        let t = now.duration_since(p.at).as_secs_f32();
        if t < 0.45 {
            let k = t / 0.45;
            let c = theme::alpha(p.color, 1.0 - k);
            ring(&painter, (p.x, ground(g, p.x, p.z), p.z), 2.4 * (0.4 + k), c, 2.0);
            // An attack is crossed, a move is not.
            if theme::shapes() && [theme::sig(0xff5544), theme::sig(0xff9944)].contains(&p.color) {
                if let Some(at) = camera.project(Vec3::new(p.x, ground(g, p.x, p.z) + 0.2, p.z)) {
                    for d in [Vec2::splat(6.0), Vec2::new(6.0, -6.0)] {
                        painter.line_segment([at - d, at + d], Stroke::new(2.5, c));
                    }
                }
            }
        }
    }
    for foot in plots.iter().filter(|f| f.len() == 4) {
        let c = theme::sig(0x66ff99);
        painter.add(Shape::convex_polygon(foot.clone(), theme::alpha(c, 0.08), Stroke::new(1.2, theme::alpha(c, 0.45))));
    }
    if let Some((tone, foot)) = &ghost {
        if foot.len() == 4 {
            let c = theme::sig(*tone);
            painter.add(Shape::convex_polygon(foot.clone(), theme::alpha(c, 0.08), Stroke::new(1.0, theme::alpha(c, 0.6))));
            // The front, where its drive will start.
            painter.line_segment([foot[2], foot[3]], Stroke::new(4.0, c));
            if *tone == 0xff5544 && theme::shapes() {
                painter.line_segment([foot[0], foot[2]], Stroke::new(2.0, c));
                painter.line_segment([foot[1], foot[3]], Stroke::new(2.0, c));
            }
            if let Some(h) = &hint {
                // Under the front edge, on a dark strip: the ghost behind it is bright.
                let low = foot.iter().map(|p| p.y).fold(0.0, f32::max);
                let cx = foot.iter().map(|p| p.x).sum::<f32>() / 4.0;
                let ink = theme::hex(if *tone == CLEAR_FIRST { 0xffe08a } else { 0xffd2c8 });
                let text = painter.layout_no_wrap(h.clone(), egui::FontId::proportional(13.0), ink);
                let r = Rect::from_min_size(Pos2::new(cx - text.size().x / 2.0, low + 10.0), text.size());
                painter.rect_filled(r.expand2(egui::vec2(7.0, 3.0)), 2.0, theme::alpha(theme::hex(0x0b0e10), 0.8));
                painter.galley(r.min, text, ink);
            }
        }
    }
    // Reticles for powers and guard.
    if let (Some(mode), Some((gx, gz))) = (&m.mode, m.world.ground) {
        let (r, c) = match mode {
            Mode::Power(id) => {
                let p = cat::power(id);
                let r = p.map_or(10.0, |p| cat::n(p, "r")) as f32;
                let dmg = p.is_some_and(|p| p.get("dmg").is_some());
                (r, if dmg { theme::sig(0xff5540) } else { theme::hex(0x7fd0ff) })
            }
            Mode::Guard => (30.0, theme::sig(0x66ff99)),
            Mode::Sweep => (14.0, theme::GOLD),
            Mode::RopeDown => (4.0, theme::sig(0x66ff99)),
            Mode::Edge => (3.0, theme::GOLD),
            Mode::Craft => (faultline_core::sim::craft::LIGHT as f32 / 1000.0, theme::GOLD),
            Mode::Clear => (faultline_core::sim::clearing::CLEAR_RADIUS as f32 / 1000.0, theme::hex(0xc8a060)),
            Mode::Mission(doc) => (cat::n(&cat::cat().raw()["autonomousOrders"][doc.as_str()], "r") as f32, theme::hex(0x7fd0ff)),
            _ => (0.0, Color32::WHITE),
        };
        if r > 0.0 {
            let at = |a: f32, k: f32| {
                let (x, z) = (gx + a.cos() * r * k, gz + a.sin() * r * k);
                camera.project(Vec3::new(x, ground(g, x, z) + 0.4, z))
            };
            let rim: Vec<Pos2> = (0..96).filter_map(|i| at(i as f32 / 96.0 * std::f32::consts::TAU, 1.0)).collect();
            if rim.len() == 96 {
                painter.add(Shape::convex_polygon(rim.clone(), theme::alpha(c, 0.13), Stroke::NONE));
                for (w, col) in [(5.0, theme::hexa(0x00000090)), (2.6, c)] {
                    painter.add(Shape::Path(egui::epaint::PathShape::closed_line(rim.clone(), Stroke::new(w, col))));
                }
            }
            // Four ticks and a dot, so the point aimed at is plain.
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2;
                if let (Some(a0), Some(a1)) = (at(a, 0.86), at(a, 1.0)) {
                    painter.line_segment([a0, a1], Stroke::new(2.6, c));
                }
            }
            if let Some(o) = at(0.0, 0.0) {
                painter.circle_filled(o, 4.5, theme::hexa(0x000000b0));
                painter.circle_filled(o, 3.0, c);
            }
            // What is standing in the area, as far as you can see it.
            if let Mode::Power(_) = mode {
                let within = |mk: &&Mark| (mk.world.0 - gx).hypot(mk.world.2 - gz) < r && mk.owner < g.players.len();
                let foes = marks.iter().filter(within).filter(|mk| g.players[mk.owner].team != my_team).count();
                let ours = marks.iter().filter(within).filter(|mk| g.players[mk.owner].team == my_team).count();
                let low = rim.iter().copied().fold(pos2(0.0, f32::MIN), |a, p| if p.y > a.y { p } else { a });
                let mid = rim.iter().map(|p| p.x).sum::<f32>() / rim.len().max(1) as f32;
                let line = |n: usize, what: &str| if n == 0 { format!("no {what}") } else { format!("{n} {what}") };
                let hurts = matches!(mode, Mode::Power(id) if cat::power(id).is_some_and(|p| p.get("dmg").is_some()));
                let warn = hurts && ours > 0;
                let t = theme::txt(&format!("{}  ·  {}", line(foes, "enemy"), line(ours, "yours")), theme::font(theme::W::Bold, 12.0), if warn { theme::hex(0xffb0a0) } else { Color32::WHITE });
                let size = t.size(ui.ctx()) + Vec2::new(16.0, 8.0);
                let below = |r: &&Rect| r.top() > rect.center().y && (r.left()..r.right()).contains(&mid);
                let floor = m.hud.panels.iter().filter(below).map(|r| r.top()).fold(rect.bottom() - theme::sizes(rect.width()).bar, f32::min);
                let y = (low.y + 8.0 + size.y / 2.0).min(floor - size.y);
                let chip = Rect::from_center_size(pos2(mid, y), size);
                painter.rect_filled(chip, 4.0, theme::hexa(0x05080bd8));
                painter.rect_stroke(chip, 4.0, Stroke::new(1.0, if warn { theme::bad() } else { theme::alpha(c, 0.7) }), egui::StrokeKind::Inside);
                t.paint(&painter, chip.center(), Align2::CENTER_CENTER);
            }
        }
    }
    // What a site is worth and who holds it: only on the one under the pointer
    // or the one clicked.
    let site_at = pointer
        .filter(|_| !over_hud && m.mode.is_none() && hover.is_none())
        .and_then(|p| camera.pick(p, |x, z| ground(g, x, z)))
        .and_then(|(x, z)| {
            g.objectives.iter().find(|o| {
                let d = (o.x as f32 / 1000.0 - x).hypot(o.z as f32 / 1000.0 - z);
                d < (o.radius as f32 / 1000.0 + 1.0).max(4.0)
            })
        })
        .map(|o| o.id);
    let shown = site_at.or(m.world.site.filter(|_| m.sel.is_empty()));
    crate::guns::rings(m, &painter, shown, |x, z| camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z)));
    crate::ops::spots(m, &painter, |x, z| camera.project(Vec3::new(x, ground(g, x, z) + 0.3, z)));
    if let Some(o) = shown.and_then(|id| g.objectives.iter().find(|o| o.id == id)) {
        let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
        if let Some(at) = camera.project(Vec3::new(x, ground(g, x, z), z + o.radius as f32 / 1000.0 + 1.0)) {
            let (who, col) = crate::sites::holder(m, o);
            let theirs = o.owner.is_none_or(|p| g.players[p].team != my_team);
            let can = |id: &EntityId| g.entities.get(id).filter(|e| e.owner == me).and_then(cat::def_of).is_some_and(|d| d["capt"].as_bool() == Some(true));
            let line = |t: &str, w: theme::W, s: f32, c: Color32| theme::txt(t, theme::font(w, s), c);
            let plot = o.kind == ObjectiveKind::Mine;
            let head = line(if plot { "Crash site" } else { crate::sites::name(o.kind) }, theme::W::Bold, 13.0, Color32::WHITE);
            let owner = line(&who, theme::W::Semi, 11.5, col);
            let mut rows = vec![line(&crate::sites::worth_now(m, o), theme::W::Semi, 11.5, theme::GOLD)];
            if !crate::sites::does(o.kind).is_empty() && !o.kind.takes_squad() {
                rows.push(line(&crate::sites::does_here(o), theme::W::Regular, 11.5, Color32::WHITE));
            }
            if let Some(s) = o.delivery_in().filter(|_| !theirs || m.spectate) {
                let what = if o.kind == ObjectiveKind::Airhead { "Next flight" } else { "Next tank" };
                rows.push(line(&format!("{what} in {}:{:02}", s / 60, s % 60), theme::W::Semi, 11.5, theme::sig(0x66ff99)));
            }
            rows.extend(crate::pads::rows(m, o).iter().map(|(t, c)| line(t, theme::W::Semi, 11.5, *c)));
            if crate::pads::chosen(m) == Some(o.id) {
                rows.push(line("Right click to choose where they drive", theme::W::Regular, 11.0, theme::DIM));
            }
            rows.extend(crate::guns::rows(m, o).iter().map(|(t, c)| line(t, theme::W::Regular, 11.0, *c)));
            if g.vp.contested.contains(&o.id) && !crate::sites::unseen(m, o) {
                rows.push(line("Contested: no points for now", theme::W::Regular, 11.0, theme::hex(0xffb0a0)));
            } else if theirs && !m.spectate {
                let dozer = |id: &EntityId| g.entities.get(id).is_some_and(|e| e.owner == me && cat::role_of(e) == "builder");
                let how = match (m.sel.iter().any(can), o.held_by_squad()) {
                    _ if plot && m.sel.iter().any(dozer) => "Right click to build a mine here",
                    _ if plot => "A dozer can build a mine here",
                    (true, false) => "Right click to capture",
                    (true, true) => "Right click to capture, with 3 infantry or more",
                    (false, false) => "Rifle infantry can capture it",
                    (false, true) => "3 or more rifle infantry can capture it",
                };
                rows.push(line(how, theme::W::Regular, 11.0, theme::DIM));
            }
            let ctx = ui.ctx();
            let (hs, os) = (head.size(ctx), owner.size(ctx));
            let w = rows.iter().map(|t| t.size(ctx).x).fold(hs.x + 10.0 + os.x, f32::max);
            let h = hs.y + rows.iter().map(|t| t.size(ctx).y + 1.0).sum::<f32>();
            let r = Rect::from_min_size(pos2(at.x - w / 2.0 - 10.0, at.y + 4.0), Vec2::new(w + 20.0, h + 12.0));
            painter.rect_filled(r, 5.0, theme::hexa(0x080c11e8));
            painter.rect_stroke(r, 5.0, Stroke::new(1.0, theme::alpha(col, 0.6)), egui::StrokeKind::Inside);
            let mut y = r.top() + 6.0;
            head.paint(&painter, pos2(r.left() + 10.0, y), Align2::LEFT_TOP);
            owner.paint(&painter, pos2(r.right() - 10.0, y + hs.y / 2.0), Align2::RIGHT_CENTER);
            y += hs.y;
            for t in rows {
                y = t.paint(&painter, pos2(r.left() + 10.0, y + 1.0), Align2::LEFT_TOP).bottom();
            }
        }
    }
    crate::raids::draw(m, &painter, &camera, |x, z| ground(g, x, z));
    for o in g.objectives.iter().filter(|o| o.kind.takes_squad() && shown != Some(o.id)) {
        let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
        if let Some(at) = camera.project(Vec3::new(x, ground(g, x, z), z + o.radius as f32 / 1000.0 + 1.0)).filter(|p| rect.contains(*p)) {
            crate::pads::clock(m, &painter, o, at);
        }
    }
    // Bridges: a health bar on any that is hurt, a rebuild bar on a fallen
    // one, and a name tag under the pointer.
    {
        for (i, b) in g.bridges.iter().enumerate() {
            let hovered = m.world.bridge == Some(i);
            if !(hovered || b.needs_work()) || (fogged && !g.explored(team, b.at.0, b.at.1)) {
                continue;
            }
            let (x, z) = (b.at.0 as f32 / 1000.0, b.at.1 as f32 / 1000.0);
            let mid = Vec3::new(x, deck_top(x, z) + 2.5, z);
            let Some(at) = camera.project(mid) else { continue };
            let dist = (camera.eye() - mid).length().max(1.0);
            let w = (14.0 * px_per_u / dist).clamp(40.0, 120.0);
            let (bx, by) = (at.x - w / 2.0, at.y);
            let k = (b.hp as f32 / b.max_hp.max(1) as f32).clamp(0.0, 1.0);
            painter.rect_filled(Rect::from_min_size(pos2(bx - 1.0, by - 1.0), Vec2::new(w + 2.0, 6.0)), 0.0, theme::hexa(0x000000a6));
            let col = if b.down { theme::hex(0x6fc3ff) } else { theme::hp_col(k) };
            painter.rect_filled(Rect::from_min_size(pos2(bx, by), Vec2::new(w * k, 4.0)), 0.0, col);
            m.world.bridge_tags.push((i, crate::repairs::tag(Rect::from_min_size(pos2(bx, by), Vec2::new(w, 4.0)))));
            if hovered || b.down {
                let label = if b.down {
                    if b.hp > 0 { format!("BRIDGE DOWN · REBUILDING {}%", (k * 100.0) as i32) } else { "BRIDGE DOWN".to_owned() }
                } else {
                    format!("BRIDGE {}/{}", b.hp, b.max_hp)
                };
                theme::paint_shadowed(&painter, &theme::txt(&label, theme::font(theme::W::Bold, 10.0), if b.down { theme::hex(0xf0a545) } else { Color32::WHITE }), pos2(at.x, by - 3.0), Align2::CENTER_BOTTOM);
            }
        }
    }
    for mk in &marks {
        let s = sel.contains(&mk.id);
        let h = hover == Some(mk.id);
        let Some(e) = g.entities.get(&mk.id) else { continue };
        // One going up shows how far along it is, and its health only under fire.
        let rising = e.construction.is_some();
        let fired_on = e.hit_at > 0 && g.tick < e.hit_at + 5 * u64::from(faultline_core::TICKS_PER_SECOND);
        let bar = if rising { h || fired_on } else { h || hurt(mk) || (s && (!crowd || e.max_ammo > 0)) };
        if theme::shapes() && (mk.owner != me || m.spectate) && mk.owner < g.players.len() {
            let w = mk.bar * 2.0;
            let at = pos2(mk.at.x + if bar { w / 2.0 + 9.0 } else { 0.0 }, mk.at.y - mk.top.max(14.0) - 6.0);
            theme::paint_mark(&painter, side_of(m, mk.owner), at, 5.0, player_color(m, mk.owner));
        }
        // Only the top rank, once it is earned, shows without asking.
        let badge = e.vet > 0 && !mk.building && (h || s && !crowd || e.vet >= 3 && e.xp >= faultline_core::RANKS[3].1);
        // A Robot Tank without its link says so even unhurt and unselected.
        let leashed = cat::def_of(e).is_some_and(|d| cat::n(d, "leash") > 0.0);
        let lost = leashed && e.stall && e.owner == me;
        if !bar && !badge && !rising && !lost {
            continue;
        }
        let w = mk.bar * 2.0;
        let x = mk.at.x - w / 2.0;
        let y = mk.at.y - mk.top.max(14.0) - 8.0;
        // An enemy's is red at any length, so yours never is.
        let foe = !m.spectate && g.players.get(mk.owner).is_some_and(|p| p.team != my_team);
        let full = if foe {
            theme::sig(0xff5a40)
        } else if mk.hp <= 0.3 && !m.spectate {
            theme::sig(0xff9944)
        } else {
            theme::hp_col(mk.hp)
        };
        if bar {
            painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, y - 1.0), Vec2::new(w + 2.0, 6.0)), 0.0, theme::hexa(0x000000a6));
            painter.rect_filled(Rect::from_min_size(pos2(x, y), Vec2::new(w * mk.hp, 4.0)), 0.0, full);
            theme::hp_notches(&painter, Rect::from_min_size(pos2(x, y), Vec2::new(w, 4.0)));
            // From the very top of the zoom the class badge has that place.
            if e.owner == me && m.cam.dist < 152.0 && unseen(g, e) {
                unseen_eye(&painter, pos2(mk.at.x, y - if badge { 20.0 } else { 9.0 }));
            }
            // On high ground: a gold chip at the left of the bar.
            if !mk.building && g.terrain_height_at(e.x, e.z).and_then(|h| high_ground(e, h, g.table_level())).is_some() {
                let chip = Rect::from_center_size(pos2(x - 9.0, y + 2.0), Vec2::new(13.0, 11.0));
                painter.rect_filled(chip, 3.0, theme::GOLD);
                painter.text(chip.center(), Align2::CENTER_CENTER, "▲", egui::FontId::proportional(9.0), theme::hex(0x1a1204));
            }
        }
        if badge {
            for i in 0..e.vet {
                let cx = mk.at.x - (e.vet as f32 - 1.0) * 4.0 + i as f32 * 8.0;
                let cy = y - 9.0;
                let pts = vec![pos2(cx - 4.0, cy + 3.0), pos2(cx, cy - 2.0), pos2(cx + 4.0, cy + 3.0), pos2(cx + 4.0, cy + 6.0), pos2(cx, cy + 1.0), pos2(cx - 4.0, cy + 6.0)];
                painter.add(Shape::Path(egui::epaint::PathShape::closed_line(pts.clone(), Stroke::new(2.0, theme::hexa(0x000000cc)))));
                // Two convex halves so the chevron fills correctly.
                painter.add(Shape::convex_polygon(vec![pts[0], pts[1], pts[4], pts[5]], theme::GOLD, Stroke::NONE));
                painter.add(Shape::convex_polygon(vec![pts[1], pts[2], pts[3], pts[4]], theme::GOLD, Stroke::NONE));
            }
        }
        if let Some(c) = &e.construction {
            let k = c.ticks_done as f32 / c.ticks_required.max(1) as f32;
            // Nothing to show yet: an empty black strip would say it is destroyed.
            if k * w < 3.0 {
                continue;
            }
            painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, y + 6.0), Vec2::new(w + 2.0, 5.0)), 0.0, theme::hexa(0x000000a6));
            painter.rect_filled(Rect::from_min_size(pos2(x, y + 7.0), Vec2::new(w * k, 3.0)), 0.0, theme::hex(0x6fc3ff));
        } else if s && e.owner == me && mk.building {
            if let Some(it) = e.production.first() {
                let k = 1.0 - it.ticks_remaining as f32 / it.ticks_total.max(1) as f32;
                painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, y + 6.0), Vec2::new(w + 2.0, 5.0)), 0.0, theme::hexa(0x000000a6));
                painter.rect_filled(Rect::from_min_size(pos2(x, y + 7.0), Vec2::new(w * k, 3.0)), 0.0, theme::GOLD);
            }
        } else if s && e.owner == me && e.max_ammo > 0 {
            for i in 0..e.max_ammo {
                let c = if i < e.ammo { theme::GOLD } else { theme::hexa(0x00000099) };
                painter.rect_filled(Rect::from_min_size(pos2(x + i as f32 * 6.0, y + 7.0), Vec2::new(4.0, 4.0)), 0.0, c);
            }
        } else if s && e.owner == me && e.cargo_capacity > 0 && e.cargo > 0 {
            let k = e.cargo as f32 / e.cargo_capacity as f32;
            painter.rect_filled(Rect::from_min_size(pos2(x, y + 7.0), Vec2::new(w * k, 3.0)), 0.0, theme::hex(0xffe066));
        }
        if !mk.building && e.owner == me && e.stall {
            let size = if leashed { 13.0 } else { 10.0 };
            theme::paint_shadowed(&painter, &theme::txt("NO LINK", theme::font(theme::W::Bold, size), theme::sig(0xf05545)), pos2(mk.at.x, y - 4.0), Align2::CENTER_BOTTOM);
        }
        let dark = e.emp_ticks > 0 && (s || h || e.owner == me);
        if mk.building && e.construction.is_none() && (dark || (e.owner == me && g.players[me].low_power && cat::def_of(e).is_some_and(|d| cat::n(d, "power") < 0.0))) {
            let blink = (ui.input(|i| i.time) * 6.0).sin() > -0.3;
            if blink {
                theme::paint_shadowed(&painter, &theme::txt("⚡", theme::font(theme::W::Bold, 18.0), theme::GOLD), mk.at, Align2::CENTER_CENTER);
            }
        }
    }

    // Only from the very top of the zoom, where a model is a few pixels:
    // small class badges, one to a formation, none for the support crowd.
    let high = ((m.cam.dist - 152.0) / 16.0).clamp(0.0, 1.0) * 0.85;
    if high > 0.0 && crate::prefs::get().badges {
        let r = 7.0;
        let mut groups: Vec<(crate::glyph::Sign, usize, Vec2, f32, usize, bool)> = Vec::new();
        for mk in marks.iter().filter(|mk| !mk.building && rect.expand(20.0).contains(mk.at)) {
            let Some(def) = g.entities.get(&mk.id).and_then(cat::def_of).filter(|d| d["w"].is_object()) else { continue };
            let sign = *m.world.signs.entry(mk.id).or_insert_with(|| crate::glyph::of(def));
            // Clear of the health bar.
            let at = mk.at.to_vec2() - Vec2::new(0.0, if hurt(mk) { mk.top.max(14.0) + r + 11.0 } else { mk.top.max(6.0) + r + 3.0 });
            match groups.iter_mut().find(|t| t.0 == sign && t.1 == mk.owner && (t.2 / t.4 as f32 - at).length() < r * 9.0) {
                Some(t) => {
                    t.2 += at;
                    t.3 = t.3.min(at.y);
                    t.4 += 1;
                    t.5 |= tagged.contains(&mk.id);
                }
                None => groups.push((sign, mk.owner, at, at.y, 1, tagged.contains(&mk.id))),
            }
        }
        groups.sort_by(|a, b| a.3.total_cmp(&b.3));
        for (sign, owner, sum, top, n, marked) in groups {
            let at = pos2(sum.x / n as f32, top);
            crate::glyph::badge(&painter, at, r, sign, player_color(m, owner), n, high);
            if marked {
                let p = at + Vec2::new(-r, -r);
                let dia = |k: f32| vec![p + Vec2::new(0.0, -k), p + Vec2::new(k, 0.0), p + Vec2::new(0.0, k), p + Vec2::new(-k, 0.0)];
                painter.add(Shape::convex_polygon(dia(5.0), theme::hexa(0x000000b0), Stroke::NONE));
                painter.add(Shape::convex_polygon(dia(3.4), theme::hex(0xff8a1f), Stroke::NONE));
            }
        }
    }

    // The sites wear their minimap mark from the very top of the zoom, and
    // those still to take while someone who can is selected.
    let taking = !m.spectate && m.sel.iter().filter_map(|id| g.entities.get(id)).any(|e| e.owner == me && cat::def_of(e).is_some_and(|d| d["capt"].as_bool() == Some(true)));
    for o in &g.objectives {
        let theirs = o.kind.flagged() && o.owner.is_none_or(|p| g.players[p].team != my_team);
        let k = if taking && theirs { 0.9 } else if crate::prefs::get().badges { high } else { 0.0 };
        let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
        let Some(at) = camera.project(Vec3::new(x, ground(g, x, z) + 5.0, z)).filter(|p| k > 0.0 && rect.contains(*p)) else { continue };
        let mut p = painter.clone();
        p.set_opacity(k);
        // Clear of the capture bar.
        let size = crate::sites::mark_size(o.kind) * 1.8;
        let at = at - Vec2::new(0.0, size + 7.0);
        let col = if crate::sites::unseen(m, o) { theme::hex(0xb4c0cc) } else { crate::sites::holder(m, o).1 };
        crate::sites::mark(&p, o.kind, at, size, col);
    }

    for site in &g.objectives {
        if site.capture_ticks == 0 || site.capture_ticks >= site.capture_ticks_required || !in_sight(site.x, site.z) {
            continue;
        }
        let (x, z) = (site.x as f32 / 1000.0, site.z as f32 / 1000.0);
        if let Some(p) = camera.project(Vec3::new(x, ground(g, x, z) + 5.0, z)) {
            let k = site.capture_ticks as f32 / site.capture_ticks_required.max(1) as f32;
            let w = 46.0;
            painter.rect_filled(Rect::from_min_size(pos2(p.x - w / 2.0 - 1.0, p.y - 1.0), Vec2::new(w + 2.0, 6.0)), 0.0, theme::hexa(0x000000a6));
            painter.rect_filled(Rect::from_min_size(pos2(p.x - w / 2.0, p.y), Vec2::new(w * k, 4.0)), 0.0, theme::hex(0xffd24a));
        }
    }

    /* ---------- input ---------- */
    if m.spectate || m.overlay != Overlay::None || m.ended.as_ref().is_some_and(|e| !e.can_watch) {
        // Observers can still hover and click to inspect.
        if m.spectate {
            m.world.hover = pointer.and_then(|p| pick(&marks, p, |_| true));
            middle_drag(ui, &resp, &mut m.world, &mut m.cam, pointer, rect);
        }
        if m.spectate && resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                m.sel = pick(&marks, p, |_| true).into_iter().collect();
            }
        }
        return;
    }
    let mine_pick = |mk: &Mark| mk.owner == me;
    let hover_id = pointer.filter(|_| !over_hud).and_then(|p| pick(&marks, p, |_| true));
    m.world.hover = hover_id;
    let shift = ui.input(|i| i.modifiers.shift);
    // Box select.
    if resp.drag_started_by(egui::PointerButton::Primary) && m.mode.is_none() {
        // From where the button went down, not where the drag was noticed.
        m.world.drag = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos());
    }
    if let Some(start) = m.world.drag {
        if let Some(p) = pointer {
            let r = Rect::from_two_pos(start, p);
            if r.width() > 4.0 || r.height() > 4.0 {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(125, 255, 168, 30));
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, theme::sig(0x7dffa8)), egui::StrokeKind::Inside);
            }
            if resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                m.world.drag = None;
                if r.width() > 4.0 || r.height() > 4.0 {
                    let locked = |id: EntityId| g.entities.get(&id).is_some_and(|e| e.tac.lock);
                    let mut inside: Vec<EntityId> = marks
                        .iter()
                        .filter(|mk| mk.owner == me && mk.kind == EntityKind::Unit && r.contains(mk.at) && !locked(mk.id))
                        .map(|mk| mk.id)
                        .collect();
                    // Builders, haulers and other support stay out of a box
                    // that also catches fighting units.
                    let army: Vec<EntityId> = inside
                        .iter()
                        .copied()
                        .filter(|id| g.entities.get(id).and_then(cat::def_of).is_none_or(|d| cat::s(d, "role").is_empty() && d["auto"].is_null()))
                        .collect();
                    if !army.is_empty() {
                        inside = army;
                    }
                    let list = if inside.is_empty() {
                        marks.iter().filter(|mk| mk.owner == me && r.contains(mk.at) && !locked(mk.id)).map(|mk| mk.id).take(1).collect()
                    } else {
                        inside
                    };
                    if !shift {
                        m.sel.clear();
                    }
                    for id in list {
                        if !m.sel.contains(&id) {
                            m.sel.push(id);
                        }
                    }
                }
            }
        }
    }
    // Standard RTS mouse: left click / drag selects, right click orders
    // (right drag with units aims the formation), middle drag pans, Alt +
    // middle drag turns the camera, the wheel zooms.
    if ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary)) && resp.hovered() && !over_hud {
        m.world.rdown = pointer;
        // Placing: hold the button still for a moment to turn the ghost;
        // a click cancels, as always.
        if matches!(m.mode, Some(Mode::Place { .. })) {
            m.world.place_press = pointer.map(|p| (p, Instant::now()));
        }
    }
    if let Some((p0, t0)) = m.world.place_press {
        let held = ui.input(|i| i.pointer.secondary_down());
        let moved = pointer.is_some_and(|p| (p - p0).length() > 6.0) || m.world.rdrag.is_some();
        if !held || moved || !matches!(m.mode, Some(Mode::Place { .. })) {
            m.world.place_press = None;
        } else if t0.elapsed().as_secs_f32() >= HOLD_TO_TURN {
            m.world.place_press = None;
            if let Some(at) = place_at(m) {
                m.world.place_pin = Some(PlacePin { at, released: None });
            }
        } else {
            ui.ctx().request_repaint();
        }
    }
    let turning = matches!(m.mode, Some(Mode::Place { .. })) && m.world.place_pin.is_some_and(|p| p.released.is_none());
    if turning {
        if let (Some(pin), Some((gx, gz))) = (m.world.place_pin, m.world.ground) {
            let (dx, dz) = (gx - pin.at.0, gz - pin.at.1);
            // Past a metre and a half from the centre the front swings to
            // face the pointer, in 15 degree steps.
            if dx * dx + dz * dz > 2.25 {
                let steps = (dx.atan2(dz) / (std::f32::consts::PI / 12.0)).round() as i32;
                m.world.place_rot = steps.rem_euclid(24) as u8;
            }
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Alias);
    }
    // With units of ours selected, a right drag aims the formation.
    let aiming_ok = m.mode.is_none() && !own_units(m).is_empty();
    if resp.drag_started_by(egui::PointerButton::Secondary) && !turning && aiming_ok {
        if let Some(p) = m.world.rdown.or(resp.interact_pointer_pos()) {
            if let Some(at) = camera.pick(p, |x, z| ground(g, x, z)) {
                m.world.aim = Some((at, None));
            }
        }
    }
    if let (Some((at, _)), Some((gx, gz))) = (m.world.aim, m.world.ground) {
        if ui.input(|i| i.pointer.secondary_down()) {
            let (dx, dz) = (gx - at.0, gz - at.1);
            // Past 2.5 m of drag the formation turns to face the pointer.
            let face = ((dx * dx + dz * dz).sqrt() > 2.5).then_some((dx, dz));
            m.world.aim = Some((at, face));
        }
    }
    middle_drag(ui, &resp, &mut m.world, &mut m.cam, pointer, rect);
    let enemy_hover = hover_id.and_then(|id| g.entities.get(&id)).is_some_and(|e| g.players[e.owner].team != my_team);
    let armed_sel = m.sel.iter().any(|id| g.entities.get(id).is_some_and(|e| e.owner == me && e.spec.damage > 0));
    // Right click: (ground point, target) when the button came up unpanned.
    let mut rorder: Option<Option<(f32, f32, Option<EntityId>)>> = None;
    let mut aimed: Option<(f32, f32, i32, i32, bool)> = None;
    if ui.input(|i| i.pointer.button_released(egui::PointerButton::Secondary)) {
        // An aimed drag deploys the selection facing the way it was dragged.
        if let Some(((ax, az), Some((fx, fz)))) = m.world.aim.take() {
            let l = (fx * fx + fz * fz).sqrt().max(1e-3);
            let attack = ui.input(|i| i.modifiers.command);
            aimed = Some((ax, az, (fx / l * 1000.0).round() as i32, (fz / l * 1000.0).round() as i32, attack));
            m.world.rdown = None;
        }
        m.world.aim = None;
        // Let go of a turned ghost: it stays pinned, placement goes on.
        let turned = turning;
        if let Some(pin) = m.world.place_pin.as_mut().filter(|p| p.released.is_none()) {
            pin.released = pointer.or(Some(Pos2::ZERO));
        }
        let panned = turned;
        if let (Some(p0), false) = (m.world.rdown.take(), panned) {
            rorder = Some(camera.pick(p0, |x, z| ground(g, x, z)).map(|(x, z)| (x, z, pick(&marks, p0, |_| true))));
        }
        m.world.rdown = None;
    }
    if resp.clicked_by(egui::PointerButton::Primary) {
        let p = resp.interact_pointer_pos().unwrap_or_default();
        if let Some(mode) = m.mode.clone() {
            // Build where the ghost stands: a yard may have slid onto the shore.
            let at = if matches!(mode, Mode::Place { .. }) { place_at(m).or(m.world.ground) } else { m.world.ground };
            if let Some((x, z)) = at {
                click_mode(m, mode, x, z, pick(&marks, p, |_| true), shift);
            }
            m.world.place_pin = None;
        } else if let Some(id) = pick(&marks, p, |mk| g.entities.contains_key(&mk.id)) {
            let e = &g.entities[&id];
            let def_id = e.catalog_id.clone().unwrap_or_default();
            let double = m
                .world
                .last_click
                .as_ref()
                .is_some_and(|(t, d)| t.elapsed().as_millis() < 320 && *d == def_id);
            let ctrl = ui.input(|i| i.modifiers.command);
            if (double || ctrl) && e.owner == me && e.kind == EntityKind::Unit {
                let same: Vec<EntityId> = marks
                    .iter()
                    .filter(|mk| mine_pick(mk) && rect.contains(mk.at))
                    .filter(|mk| g.entities[&mk.id].catalog_id.as_deref() == Some(def_id.as_str()) && g.entities[&mk.id].tac.lock == e.tac.lock)
                    .map(|mk| mk.id)
                    .collect();
                if shift {
                    for id in same {
                        if !m.sel.contains(&id) {
                            m.sel.push(id);
                        }
                    }
                } else {
                    m.sel = same;
                }
            } else if shift && e.owner == me {
                if let Some(i) = m.sel.iter().position(|s| *s == id) {
                    m.sel.remove(i);
                } else {
                    m.sel.push(id);
                }
            } else {
                m.sel = vec![id];
            }
            m.world.last_click = Some((Instant::now(), def_id));
        } else if !shift {
            m.sel.clear();
        }
        m.world.site = site_at.filter(|_| m.sel.is_empty());
    }
    // Orders fire when the right button comes up without having panned,
    // however long it was held.
    // Shift + right click (or drag) queues the order behind the current one.
    m.queue_next = shift;
    if let Some((ax, az, fx, fz, attack)) = aimed {
        let ids = own_units(m);
        m.submit(Command::Aim { ids, x: milli(ax), z: milli(az), fx, fz, width: 0, attack });
        m.ping(milli(ax), milli(az), theme::sig(if attack { 0xff9944 } else { 0x66ff99 }));
    }
    if let Some(order) = rorder {
        if m.mode.is_some() {
            m.mode = None;
        } else if let Some((x, z, target)) = order {
            // A battery of ours is chosen: its target.
            if crate::guns::order(m, x, z, target) {
            // Ctrl + right click: force attack whatever is there.
            } else if ui.input(|i| i.modifiers.command) && !own_units(m).is_empty() {
                force_attack(m, x, z, target);
            } else if crate::pads::chosen(m).is_some() {
                crate::pads::send_to(m, milli(x), milli(z));
            } else {
                context(m, x, z, target);
            }
        }
    }
    m.queue_next = false;
    // Cursor and boarding hint.
    if m.world.rdrag.is_some_and(|r| r.2) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if m.world.mdrag.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::AllScroll);
    } else if m.mode.is_some()
        || (enemy_hover && (armed_sel || crate::guns::chosen(m).is_some()))
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    } else if (hover_id.is_some() || site_at.is_some()) && !over_hud {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    } else if !over_hud && m.world.ground.is_some_and(|(x, z)| under_water(m, milli(x), milli(z))) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
    }
}

/// Rain has closed that place to everyone selected.
fn under_water(m: &Match, x: i32, z: i32) -> bool {
    let g = m.game();
    let ids = own_units(m);
    g.under_water(x, z) && !ids.is_empty() && !ids.iter().any(|id| faultline_core::Game::wades(&g.entities[id]))
}

/// Middle drag pans (the ground follows the pointer, 4 px of slop);
/// Alt + middle drag turns the camera.
/// A unit in hiding that no enemy can see right now. One in disguise is seen
/// all right, and aircraft keep their looks.
fn unseen(g: &Game, e: &faultline_core::Entity) -> bool {
    let Some(p) = g.players.get(e.owner) else { return false };
    e.kind == EntityKind::Unit && !e.tac.covert.disguised && e.spec.class != faultline_core::UnitClass::Aircraft && g.players.iter().all(|q| q.team == p.team || g.hidden(q.team, e))
}

/// The sign for it, above its health bar.
fn unseen_eye(painter: &egui::Painter, at: Pos2) {
    let lid = |up: f32| (0..=8).map(|i| i as f32 / 4.0 - 1.0).map(|k| at + Vec2::new(k * 8.0, up * 4.4 * (1.0 - k * k))).collect::<Vec<_>>();
    let slash = [at + Vec2::new(-5.5, 5.5), at + Vec2::new(5.5, -5.5)];
    for (w, col) in [(3.6, theme::hexa(0x000000b0)), (1.6, theme::hex(0xd8ecff))] {
        painter.add(Shape::line(lid(-1.0), Stroke::new(w, col)));
        painter.add(Shape::line(lid(1.0), Stroke::new(w, col)));
        painter.circle_filled(at, 1.0 + w * 0.5, col);
        painter.line_segment(slash, Stroke::new(w, col));
    }
}

fn middle_drag(ui: &egui::Ui, resp: &egui::Response, world: &mut WorldCache, cam: &mut Cam, pointer: Option<Pos2>, rect: Rect) {
    if resp.drag_started_by(egui::PointerButton::Middle) {
        if let Some(p) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()) {
            if ui.input(|i| i.modifiers.alt) {
                world.mdrag = Some((p.x, cam.yaw));
            } else {
                world.rdrag = Some((p, *cam, false));
            }
        }
    }
    let held = ui.input(|i| i.pointer.middle_down());
    if let (Some((x0, yaw0)), Some(p)) = (world.mdrag, pointer) {
        if held {
            cam.yaw = yaw0 - (p.x - x0) * 0.006;
        }
    }
    if let (Some((start, cam0, moved)), Some(p)) = (world.rdrag, pointer) {
        let d = p - start;
        if held && (moved || d.length() > 4.0) {
            let k = cam.dist / rect.height() * 1.25;
            let (cs, sn) = (cam.yaw.cos(), cam.yaw.sin());
            let (dx, dz) = (-d.x * k, -d.y * k * 1.2);
            cam.x = cam0.x + dx * cs + dz * sn;
            cam.z = cam0.z - dx * sn + dz * cs;
            world.rdrag = Some((start, cam0, true));
        }
    }
    if !held {
        world.mdrag = None;
        world.rdrag = None;
    }
}

/// Pick the entity under a screen point: the nearest mark whose disc holds it.
fn pick(marks: &[Mark], p: Pos2, ok: impl Fn(&Mark) -> bool) -> Option<EntityId> {
    marks
        .iter()
        .filter(|mk| ok(mk))
        .map(|mk| ((mk.at - p).length() / mk.r.max(10.0), mk))
        .filter(|(d, _)| *d < 1.0)
        .min_by(|a, b| a.0.total_cmp(&b.0).then((a.1.kind == EntityKind::Building).cmp(&(b.1.kind == EntityKind::Building))))
        .map(|(_, mk)| mk.id)
}

/// A building that fits once the trees or rock on its site are gone.
const CLEAR_FIRST: u32 = 0xffd23c;

/// A site whose trees and rock the builder is still taking away.
fn rough(e: &faultline_core::Entity) -> bool {
    e.construction.as_ref().is_some_and(|c| c.rough)
}

/// Where the building being placed would go: the pinned spot while it is
/// being turned (or was just turned and the pointer has not moved off),
/// otherwise the grid square under the pointer.
/// Player-facing words for what blocks a building site.
pub fn block_text(g: &Game, team: u8, b: PlaceBlock) -> String {
    match b {
        PlaceBlock::Supply => "Too close to a supply pile.".into(),
        PlaceBlock::Site => "Too close to a capture site.".into(),
        PlaceBlock::Edge => "Too close to the map edge.".into(),
        PlaceBlock::Ground => "Nothing can be built on that ground.".into(),
        PlaceBlock::Unexplored => "Scout that ground first.".into(),
        PlaceBlock::NoPlot => "Only on the levelled plot beside a crash site.".into(),
        PlaceBlock::PlotTaken => "Somebody's mine stands there already.".into(),
        PlaceBlock::Headquarters => "Too close to your other headquarters.".into(),
        PlaceBlock::Building(id) => match g.entities.get(&id) {
            Some(e) if g.sees(team, e) => {
                let name = cat::def_of(e).map_or("building", |d| cat::s(d, "name"));
                if g.players.get(e.owner).is_some_and(|p| p.team == team) {
                    format!("Your {name} is in the way.")
                } else {
                    format!("An enemy {name} is in the way.")
                }
            }
            _ => "Something you can't see is in the way.".into(),
        },
    }
}

/// A star-metal mine goes on the plot beside a crash site and nowhere else.
fn has_plot(d: &serde_json::Value) -> bool {
    cat::n(d, "plot") > 0.0
}
/// The free plot under the pointer or close by, else the pointer itself.
fn on_plot(g: &Game, (x, z): (f32, f32)) -> (f32, f32) {
    let at = |o: &faultline_core::Objective| (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
    let off = |p: (f32, f32)| (p.0 - x).hypot(p.1 - z);
    let near = g.objectives.iter().filter(|o| g.plot_free(o)).map(at).filter(|p| off(*p) < 16.0).min_by(|a, b| off(*a).total_cmp(&off(*b)));
    near.unwrap_or((x, z))
}

fn place_at(m: &Match) -> Option<(f32, f32)> {
    let Some(Mode::Place { def, .. }) = &m.mode else {
        return None;
    };
    if let Some(pin) = m.world.place_pin {
        return Some(pin.at);
    }
    let d = cat::cat().building(def)?;
    if has_plot(d) {
        return m.world.ground.map(|p| on_plot(m.game(), p));
    }
    let s = cat::n(d, "size") as f32;
    let (x, z) = snap(s, m.world.ground?.0, m.world.ground?.1);
    // Naval yards slide onto the nearest stretch of shore they fit, within
    // a few metres of the pointer.
    if d["role"] == "navalyard" {
        let g = m.game();
        let fits = |x: f32, z: f32| g.placement_facing(d, (x * 1000.0) as i32, (z * 1000.0) as i32, m.world.place_rot).is_some();
        if !fits(x, z) {
            for r in 1..=4 {
                let ring = (-r..=r).flat_map(|i| [(i, -r), (i, r), (-r, i), (r, i)]);
                let best = ring
                    .map(|(i, j)| (x + i as f32 * 2.0, z + j as f32 * 2.0))
                    .filter(|&(a, b)| fits(a, b))
                    .min_by(|a, b| ((a.0 - x).hypot(a.1 - z)).total_cmp(&(b.0 - x).hypot(b.1 - z)));
                if best.is_some() {
                    return best;
                }
            }
        }
    }
    Some((x, z))
}

/// Seconds the right button must be held still, while placing, before the
/// ghost turns instead of the camera panning.
const HOLD_TO_TURN: f32 = 0.22;

/// Building centre snapped to the 2-unit grid, exactly where the sim puts
/// it (`snap_map_coord`). Odd sizes used to sit on odd metres like JS
/// `G.snapB`, but the sim moves every site onto even metres, so a green
/// ghost for a size-5 building (depot, cosmodrome, launch centre) could be
/// refused one metre over and the click did nothing.
pub fn snap(_size: f32, x: f32, z: f32) -> (f32, f32) {
    let f = |v: f32| (v / 2.0).round() * 2.0;
    (f(x), f(z))
}

fn milli(v: f32) -> i32 {
    (v * 1000.0).round() as i32
}

fn click_mode(m: &mut Match, mode: Mode, x: f32, z: f32, target: Option<EntityId>, shift: bool) {
    let units: Vec<EntityId> = own_units(m);
    match mode {
        Mode::Place { def, builders } => {
            let d = cat::cat().building(&def);
            let s = d.map_or(2.0, |d| cat::n(d, "size")) as f32;
            let (sx, sz) = if d.is_some_and(has_plot) { on_plot(m.game(), (x, z)) } else { snap(s, x, z) };
            // A new site never pulls a builder off the one it is on: an
            // idle builder starts it now, a busy one finishes its current
            // site first and then moves on (up to BUILD_QUEUE waiting).
            // Shift keeps the placement open for the next site.
            let ok = m.submit(Command::QueueBuild { builders, building_id: def, x: milli(sx), z: milli(sz), rot: m.world.place_rot });
            if ok && !shift {
                m.mode = None;
            }
        }
        Mode::Power(id) => {
            m.submit(Command::ActivatePower { power_id: id, x: milli(x), z: milli(z) });
            m.mode = None;
        }
        Mode::Guard => {
            m.queue_next = shift;
            m.submit(Command::Guard { ids: units, x: milli(x), z: milli(z), radius: 30_000 });
            m.queue_next = false;
            m.ping(milli(x), milli(z), theme::sig(0x66ff99));
            m.mode = None;
        }
        Mode::Mission(doc) => {
            let ids: Vec<EntityId> = units
                .iter()
                .copied()
                .filter(|id| m.game().entities.get(id).and_then(cat::def_of).is_some_and(|d| d["auton"].as_array().is_some_and(|a| a.iter().any(|v| v == doc.as_str()))))
                .collect();
            m.submit(Command::Mission { ids, doc, x: milli(x), z: milli(z) });
            m.ping(milli(x), milli(z), theme::hex(0x7fd0ff));
            m.mode = None;
        }
        Mode::Clear => {
            let ids: Vec<EntityId> = units.iter().copied().filter(|id| m.game().entities.get(id).is_some_and(|e| cat::role_of(e) == "builder")).collect();
            if !clearable_near(m.game(), x, z) {
                m.msg("Nothing to clear there: choose trees or rock.", crate::MsgKind::Warn, None);
                return;
            }
            m.submit(Command::Clear { ids, x: milli(x), z: milli(z) });
            m.ping(milli(x), milli(z), theme::hex(0xc8a060));
            m.mode = None;
        }
        Mode::Repair => {
            m.queue_next = shift;
            if crate::repairs::click(m, target) && !shift {
                m.mode = None;
            }
            m.queue_next = false;
        }
        Mode::RopeDown => {
            crate::ops::rope_down(m, units, milli(x), milli(z));
            m.mode = None;
        }
        Mode::Edge => {
            let g = m.game();
            let Some(b) = g.edge_button(m.me, &units) else {
                m.mode = None;
                return;
            };
            let target = target.filter(|t| is_enemy(m, *t));
            if target.is_none() {
                m.msg("Choose an enemy.", crate::MsgKind::Warn, None);
                return;
            }
            if m.submit(Command::Edge { ids: b.ids, at: Some((milli(x), milli(z))), target, on: true }) {
                m.ping(milli(x), milli(z), theme::GOLD);
            }
            m.mode = None;
        }
        Mode::Craft => {
            if let Some(b) = m.game().craft_button(m.me, &units) {
                if m.submit(Command::Craft { ids: b.ids, at: Some((milli(x), milli(z))), on: true }) {
                    m.ping(milli(x), milli(z), theme::GOLD);
                }
            }
            m.mode = None;
        }
        Mode::Sweep => {
            let engs: Vec<EntityId> = units.iter().copied().filter(|id| m.game().entities.get(id).and_then(cat::def_of).is_some_and(|d| d["eng"] == true || d["eng"] == 1)).collect();
            m.submit(Command::Sweep { ids: engs, x: milli(x), z: milli(z) });
            m.ping(milli(x), milli(z), theme::GOLD);
            m.mode = None;
        }
        Mode::Recruit => {
            if let Some(p) = person_at(m.game(), x, z) {
                if m.submit(Command::Convert { ids: units, person: p }) {
                    m.ping(milli(x), milli(z), theme::hex(0xe8d27a));
                }
            } else {
                m.msg("Choose a civilian.", crate::MsgKind::Warn, None);
                return;
            }
            m.mode = None;
        }
        Mode::Sabotage => {
            let Some(t) = target.filter(|t| is_enemy(m, *t)) else {
                m.msg("Choose an enemy building or vehicle.", crate::MsgKind::Warn, None);
                return;
            };
            if m.submit(Command::Sabotage { ids: units, target: t }) {
                m.ping(milli(x), milli(z), theme::sig(0xff6040));
            }
            m.mode = None;
        }
        Mode::FireAt => {
            force_attack(m, x, z, target);
            m.mode = None;
        }
        Mode::AttackMove => {
            let enemy = target.filter(|t| is_enemy(m, *t));
            // Attack on a standing bridge: whoever carries something heavy
            // enough fires on it until it falls.
            let bridge = m.game().bridge_at(milli(x), milli(z)).filter(|&b| enemy.is_none() && !m.game().bridges[b].down);
            let strikers: Vec<EntityId> = units.iter().copied().filter(|id| m.game().entities.get(id).is_some_and(faultline_core::sim::bridges::can_strike)).collect();
            if let (Some(b), false) = (bridge, strikers.is_empty()) {
                m.submit(Command::Bridge { ids: strikers, bridge: b as u32, repair: false });
                m.ping(milli(x), milli(z), theme::sig(0xff9944));
                m.mode = None;
                return;
            }
            // Shift: queue it, and stay in attack-move for the next point.
            m.queue_next = shift;
            if let Some(t) = enemy {
                m.submit(Command::Attack { ids: units, target: t });
            } else {
                m.submit(Command::AttackMove { ids: units, x: milli(x), z: milli(z) });
            }
            m.queue_next = false;
            m.ping(milli(x), milli(z), theme::sig(0xff9944));
            if !shift {
                m.mode = None;
            }
        }
    }
}

/// Force attack: an enemy under the pointer is attacked as usual; anything
/// else (open ground, a bridge, an empty building, scenery) is shelled where
/// it stands until the units get another order.
fn force_attack(m: &mut Match, x: f32, z: f32, target: Option<EntityId>) {
    let g = m.game();
    let ids: Vec<EntityId> = own_units(m)
        .into_iter()
        .filter(|id| g.entities.get(id).is_some_and(faultline_core::sim::fireat::can_fire_at))
        .collect();
    if ids.is_empty() {
        m.msg("Nothing selected can fire on the ground.", crate::MsgKind::Warn, None);
        crate::audio::play(crate::audio::Sfx::Deny);
        return;
    }
    if let Some(t) = target.filter(|t| is_enemy(m, *t)) {
        let (tx, tz) = g.entities.get(&t).map_or((milli(x), milli(z)), |e| (e.x, e.z));
        m.submit(Command::Attack { ids, target: t });
        m.ping(tx, tz, theme::sig(0xff5544));
        return;
    }
    // On an empty civilian building: aim at its middle.
    let (ax, az) = target.and_then(|id| g.civ_vacant(id)).map_or((milli(x), milli(z)), |v| (v.x, v.z));
    if m.submit(Command::FireAt { ids, x: ax, z: az }) {
        m.ping(ax, az, theme::sig(0xff5544));
    }
}

/// The civilian nearest a ground point, within reach of a click.
/// Whether a dozer sent to (x, z) would find trees, fallen trees or rock
/// to clear: on the cell under the pointer or one beside it (trees stand
/// taller than their cell).
pub fn clearable_near(g: &Game, x: f32, z: f32) -> bool {
    let Some(t) = g.terrain.as_ref() else { return false };
    let (cx, cz) = t.world_cell(milli(x), milli(z));
    (-1..=1).any(|dz| (-1..=1).any(|dx| t.clearable(cx + dx, cz + dz).is_some()))
}

pub fn person_at(g: &Game, x: f32, z: f32) -> Option<u32> {
    g.people
        .iter()
        .map(|p| {
            let (dx, dz) = (p.x as f32 / 1000.0 - x, p.z as f32 / 1000.0 - z);
            (dx * dx + dz * dz, p.id)
        })
        .filter(|(d, _)| *d < 2.6 * 2.6)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// Dashes 7 long every 12 from a to b, only where they cross `view`: a point
/// level with the camera lands millions of pixels away.
fn dashes(a: Pos2, b: Pos2, view: Rect) -> Vec<(Pos2, Pos2)> {
    let (view, d) = (view.expand(12.0), b - a);
    let len = d.length();
    if !len.is_finite() || len <= 0.0 {
        return Vec::new();
    }
    let (mut from, mut to) = (0.0f32, 1.0f32);
    for (o, v, lo, hi) in [(a.x, d.x, view.left(), view.right()), (a.y, d.y, view.top(), view.bottom())] {
        if v == 0.0 {
            if o < lo || o > hi {
                return Vec::new();
            }
        } else {
            let (p, q) = ((lo - o) / v, (hi - o) / v);
            (from, to) = (from.max(p.min(q)), to.min(p.max(q)));
        }
    }
    let (dir, start) = (d / len, a + d * from);
    let run = ((to - from) * len).min(view.width() + view.height());
    // Keep the pattern where it would be if the whole line were drawn.
    let lead = (from * len) % 12.0;
    (0..=(run.max(0.0) / 12.0) as usize + 1)
        .map(|i| (i as f32 * 12.0 - lead, i as f32 * 12.0 - lead + 7.0))
        .filter(|(p, q)| *q > 0.0 && *p < run)
        .map(|(p, q)| (start + dir * p.max(0.0), start + dir * q.min(run)))
        .collect()
}

pub fn own_units(m: &Match) -> Vec<EntityId> {
    let g = m.game();
    m.sel
        .iter()
        .filter(|id| g.entities.get(id).is_some_and(|e| e.owner == m.me && e.kind == EntityKind::Unit))
        .copied()
        .collect()
}
fn is_enemy(m: &Match, id: EntityId) -> bool {
    let g = m.game();
    g.entities
        .get(&id)
        .is_some_and(|e| g.players[e.owner].team != m.team())
}

/// Right click with a selection (`context()` in ui.js).
fn context(m: &mut Match, x: f32, z: f32, target: Option<EntityId>) {
    let g = m.game();
    let me = m.me;
    let es: Vec<&faultline_core::Entity> = m.sel.iter().filter_map(|id| g.entities.get(id)).filter(|e| e.owner == me).collect();
    if es.is_empty() {
        return;
    }
    let units: Vec<&faultline_core::Entity> = es.iter().copied().filter(|e| e.kind == EntityKind::Unit).collect();
    let ids: Vec<EntityId> = units.iter().map(|e| e.id).collect();
    if units.is_empty() {
        // Buildings that train units: set the rally point.
        let blds: Vec<EntityId> = es.iter().filter(|e| e.kind == EntityKind::Building && e.construction.is_none()).map(|e| e.id).collect();
        for b in &blds {
            m.submit(Command::Rally { building: *b, x: milli(x), z: milli(z) });
        }
        if !blds.is_empty() {
            m.ping(milli(x), milli(z), theme::sig(0x66ff99));
        }
        return;
    }
    // Recruiters on a civilian: win them over.
    let fk = g.players[me].faction.key();
    if target.is_none() && units.iter().any(|u| u.catalog_id.as_deref().is_some_and(|c| faultline_core::covert::recruits(fk, c))) {
        if let Some(p) = person_at(g, x, z) {
            m.submit(Command::Convert { ids, person: p });
            m.ping(milli(x), milli(z), theme::hex(0xe8d27a));
            return;
        }
    }
    // Saboteur agents on an enemy building or vehicle: plant a charge.
    if let Some(t) = target.filter(|_| units.iter().all(|u| u.tac.covert.agent == Some(faultline_core::Role::Saboteur))) {
        if g.entities.get(&t).is_some_and(|t| g.players[t.owner].team != m.team()) {
            m.submit(Command::Sabotage { ids, target: t });
            m.ping(milli(x), milli(z), theme::sig(0xff6040));
            return;
        }
    }
    // An empty civilian building: whoever fits moves in.
    if let Some(v) = target.and_then(|id| g.civ_vacant(id)) {
        let mut v = v.clone();
        v.owner = me;
        let fits: Vec<EntityId> = units.iter().filter(|u| g.can_enter(u, &v)).map(|u| u.id).collect();
        if !fits.is_empty() {
            let (tx, tz, tid) = (v.x, v.z, v.id);
            m.submit(Command::Enter { ids: fits, target: tid });
            m.ping(tx, tz, theme::hex(0x6fc3ff));
            return;
        }
    }
    // A fallen or damaged bridge: whoever can rebuilds or patches it up.
    if let Some(b) = m.world.bridge.or_else(|| g.bridge_at(milli(x), milli(z))).filter(|&b| crate::repairs::wanted(m, b, target)) {
        crate::repairs::right_click(m, b, milli(x), milli(z));
        return;
    }
    // Builders on trees, fallen trees or rock: clear the ground there.
    if target.is_none() && units.iter().all(|u| cat::def_of(u).is_some_and(|d| cat::s(d, "role") == "builder")) && clearable_near(g, x, z) {
        m.submit(Command::Clear { ids, x: milli(x), z: milli(z) });
        m.ping(milli(x), milli(z), theme::hex(0xc8a060));
        return;
    }
    let t = target.and_then(|id| g.entities.get(&id));
    // Autonomous units on a zone: right click moves the zone.
    let zoned: Vec<(EntityId, String)> = units.iter().filter_map(|u| u.mission.as_ref().map(|ms| (u.id, ms.doc.clone()))).collect();
    if !zoned.is_empty() && zoned.len() == units.len() && !t.is_some_and(|t| g.players[t.owner].team != m.team()) {
        // Orders that cover the whole map narrow to the one they name for a zone.
        let doc = cat::cat().raw()["autonomousOrders"][zoned[0].1.as_str()]["zone"].as_str().map_or_else(|| zoned[0].1.clone(), String::from);
        // A Hive Truck drives to the very spot, and its zone goes with it.
        let (trucks, ids): (Vec<EntityId>, Vec<EntityId>) = zoned.iter().map(|z| z.0).partition(|id| g.entities.get(id).is_some_and(faultline_core::sim::is_hive_truck));
        if !trucks.is_empty() {
            m.submit(Command::Move { ids: trucks, x: milli(x), z: milli(z) });
        }
        if !ids.is_empty() {
            m.submit(Command::Mission { ids, doc, x: milli(x), z: milli(z) });
        }
        m.ping(milli(x), milli(z), theme::hex(0x7fd0ff));
        return;
    }
    // Engineers right-clicking an enemy mine or obstacle sweep it.
    let sweep = t.filter(|t| t.kind == EntityKind::Building && g.players[t.owner].team != m.team()).and_then(|t| {
        let d = cat::def_of(t);
        let obstacle = d.is_some_and(|d| d["mine"].is_object() || d["obst"] == true || d["obst"] == 1);
        let all_eng = units.iter().all(|u| cat::def_of(u).is_some_and(|d| d["eng"] == true || d["eng"] == 1));
        (obstacle && all_eng).then_some((t.x, t.z))
    });
    if let Some((tx, tz)) = sweep {
        m.submit(Command::Sweep { ids, x: tx, z: tz });
        m.ping(tx, tz, theme::GOLD);
        return;
    }
    let t = target.and_then(|id| g.entities.get(&id));
    if let Some(t) = t {
        if g.players[t.owner].team != m.team() {
            let (tx, tz) = (t.x, t.z);
            let tid = t.id;
            if t.kind != EntityKind::Building && !units.iter().any(|u| u.spec.can_hit(t) || faultline_core::sim::is_hive_truck(u)) {
                crate::audio::play(crate::audio::Sfx::Deny);
                return;
            }
            // A fortress gun is taken by walking up to it: whoever can capture
            // does, the rest shoot.
            let battery = g.battery_of(tid).map(|o| o.id);
            let (cap, rest): (Vec<EntityId>, Vec<EntityId>) = units
                .iter()
                .map(|e| (e.id, battery.is_some() && cat::def_of(e).is_some_and(|d| d["capt"].as_bool() == Some(true))))
                .fold((vec![], vec![]), |mut v, (id, c)| {
                    if c { v.0.push(id) } else { v.1.push(id) }
                    v
                });
            if let Some(objective) = battery.filter(|_| !cap.is_empty()) {
                m.submit(Command::Capture { ids: cap, objective });
            }
            if !rest.is_empty() {
                m.submit(Command::Attack { ids: rest, target: tid });
            }
            m.ping(tx, tz, theme::sig(0xff5544));
            return;
        }
    }
    // Derricks and refineries are objectives.
    let mx = milli(x);
    let mz = milli(z);
    if let Some(o) = g.objectives.iter().find(|o| {
        let d = ((o.x - mx) as f64).hypot((o.z - mz) as f64);
        d < f64::from(o.radius.max(4000)) && o.owner.is_none_or(|p| g.players[p].team != m.team())
    }) {
        let plot = o.kind == ObjectiveKind::Mine;
        let cap: Vec<EntityId> = units
            .iter()
            .filter(|e| if plot { cat::role_of(e) == "builder" } else { cat::def_of(e).is_some_and(|d| d["capt"].as_bool() == Some(true)) })
            .map(|e| e.id)
            .collect();
        if !cap.is_empty() && (!plot || g.plot_free(o)) {
            let (oid, ox, oz) = (o.id, o.x, o.z);
            m.submit(Command::Capture { ids: cap, objective: oid });
            m.ping(ox, oz, Color32::WHITE);
            return;
        }
    }
    if let Some(t) = t {
        // Before getting in: a damaged bunker has seats, but none for a Dozer.
        if crate::repairs::mendable(m, t) {
            crate::repairs::mend(m, t.id);
            return;
        }
        if t.owner == me {
            let carrier = t.id;
            let fits: Vec<EntityId> = units.iter().filter(|u| u.id != carrier && g.can_enter(u, t)).map(|u| u.id).collect();
            if !fits.is_empty() {
                let (tx, tz, n) = (t.x, t.z, fits.len());
                m.submit(Command::Enter { ids: fits, target: carrier });
                crate::ops::boarding(m, carrier, n);
                m.ping(tx, tz, theme::hex(0x6fc3ff));
                return;
            }
            if let Some(why) = crate::ops::no_room(g, t, &units) {
                m.msg(&format!("{why}."), crate::MsgKind::Warn, Some("room"));
                crate::audio::play(crate::audio::Sfx::Deny);
                return;
            }
            if t.kind == EntityKind::Building {
                let haulers: Vec<EntityId> = units.iter().filter(|u| cat::role_of(u) == "hauler").map(|u| u.id).collect();
                let role = cat::role_of(t);
                if !haulers.is_empty() && (role == "depot" || role == "hq") {
                    let (tx, tz) = (t.x, t.z);
                    m.submit(Command::Haul { ids: haulers, pile: None });
                    m.ping(tx, tz, theme::sig(0x66ff99));
                    return;
                }
            }
        }
    }
    let haulers: Vec<EntityId> = units.iter().filter(|u| cat::role_of(u) == "hauler").map(|u| u.id).collect();
    if !haulers.is_empty() {
        if let Some(p) = g.piles.iter().find(|p| p.amount > 0 && ((p.x - mx) as f64).hypot((p.z - mz) as f64) < 6000.0) {
            let (pid, px, pz) = (p.id, p.x, p.z);
            m.submit(Command::Haul { ids: haulers, pile: Some(pid) });
            m.ping(px, pz, theme::GOLD);
            return;
        }
    }
    // A supply crate under the click: the nearest selected ground unit
    // drives straight onto it, the rest form up around it.
    if let Some(c) = g.drops.crates.iter().find(|c| ((c.x - mx) as f64).hypot((c.z - mz) as f64) < 6000.0) {
        let (cx, cz) = (c.x, c.z);
        let grab = units
            .iter()
            .filter(|u| !faultline_core::airborne(u))
            .min_by_key(|u| ((u.x - cx) as i64).pow(2) + ((u.z - cz) as i64).pow(2))
            .map(|u| u.id);
        if let Some(gid) = grab {
            let rest: Vec<EntityId> = ids.iter().copied().filter(|id| *id != gid).collect();
            if !rest.is_empty() {
                m.submit(Command::Move { ids: rest, x: cx, z: cz });
            }
            m.submit(Command::Move { ids: vec![gid], x: cx, z: cz });
            m.ping(cx, cz, theme::GOLD);
            return;
        }
    }
    // A radar shadow: big guns shell the spot, the rest go and look.
    if let Some((ex, ez)) = target.is_none().then(|| crate::sense::echo_at(g, m.team(), mx, mz)).flatten() {
        let big = |e: &&faultline_core::Entity| e.spec.min_range_milli > 0 && faultline_core::sim::fireat::can_fire_at(e);
        let guns: Vec<EntityId> = units.iter().copied().filter(|e| big(&e)).map(|e| e.id).collect();
        let go: Vec<EntityId> = units.iter().copied().filter(|e| !big(&e) && e.spec.damage > 0).map(|e| e.id).collect();
        let rest: Vec<EntityId> = units.iter().copied().filter(|e| e.spec.damage <= 0).map(|e| e.id).collect();
        if !guns.is_empty() || !go.is_empty() {
            if !guns.is_empty() {
                m.submit(Command::FireAt { ids: guns, x: ex, z: ez });
            }
            if !go.is_empty() {
                m.submit(Command::AttackMove { ids: go, x: ex, z: ez });
            }
            if !rest.is_empty() {
                m.submit(Command::Move { ids: rest, x: ex, z: ez });
            }
            m.ping(ex, ez, theme::sig(0xff5544));
            return;
        }
    }
    m.submit(Command::Move { ids, x: mx, z: mz });
    m.ping(mx, mz, theme::sig(0x66ff99));
    let _ = MsgKind::Info;
}


/* ---------- 3D scene helpers ---------- */

pub fn point(v: &serde_json::Value) -> Vec3 {
    let c = |i: usize| v[i].as_f64().unwrap_or(0.0) as f32;
    Vec3::new(c(0), c(1), c(2))
}

/// Where a vehicle's or building's gun ends, the way it is aimed now; those
/// with two fire them in turn.
fn muzzle_of(model: &crate::assets3d::Model, base: Mat4, turret: f32, elev: f32, shots: u32) -> Option<Vec3> {
    let two = shots % 2 == 1 && model.meta["muzzle2"].is_array();
    let mz = &model.meta[if two { "muzzle2" } else { "muzzle" }];
    if !mz.is_array() {
        return None;
    }
    let part = |one: &str, other: &str| two.then(|| model.part(other)).flatten().or_else(|| model.part(one));
    let mut p = point(mz);
    if let Some(b) = part("barrel", "barrel2") {
        let at = model.parts[b].pivot;
        p = at + Quat::from_rotation_x(-elev) * (p - at);
    }
    if let Some(t) = part("turret", "turret2") {
        let at = model.parts[t].pivot;
        p = at + Quat::from_rotation_y(turret) * (p - at);
    }
    Some(base.transform_point3(p))
}

/// Tracer colour: green in the east, red in the west.
fn tracer(g: &Game, by: EntityId) -> [f32; 3] {
    let east = g.entities.get(&by).and_then(|e| e.catalog_id.as_deref()).is_some_and(|c| ["m_", "r_", "k_", "meridian_", "russia_", "korea_"].iter().any(|k| c.starts_with(k)));
    if east { [0.42, 1.55, 0.40] } else { [1.75, 0.66, 0.22] }
}

/// A satchel charge: on a building where it is, on anything else in the
/// axes of that.
struct Charge {
    on: EntityId,
    at: Vec3,
    out: Vec3,
    fixed: bool,
    off: f32,
}

impl Charge {
    fn lies(&self, views: &std::collections::HashMap<EntityId, View>) -> Option<(Vec3, Vec3)> {
        if self.fixed {
            return Some((self.at, self.out));
        }
        let v = views.get(&self.on)?;
        let turn = Quat::from_rotation_y(v.rot);
        Some((Vec3::new(v.drawn[0], v.drawn[1], v.drawn[2]) + turn * self.at, turn * self.out))
    }
}

/// Seconds a soldier takes down the rope.
const SLIDE: f32 = 0.9;

/// Per-entity drawing state the simulation doesn't keep: heading, turret,
/// flight height, walk cycle.
pub struct View {
    x: f32,
    z: f32,
    rot: f32,
    turret: f32,
    alt: f32,
    moving: f32,
    /// Last thing it fired at, and when (seconds of `time`).
    aim: Option<(EntityId, f32)>,
    /// Roll of a plane banking through a turn, radians.
    bank: f32,
    /// Flight state of an aircraft (smoothed velocity, attitude).
    fl: Flight,
    /// How a helicopter leans and gathers way.
    hover: crate::hover::Hover,
    /// Last hit: when it lands (seconds of `time`), the shot's ground
    /// direction and how hard (1 = shell or missile, less for bullets).
    hit_at: f32,
    hit_dir: (f32, f32),
    hit_k: f32,
    /// When it last fired a big gun (recoil).
    recoil_at: f32,
    /// Shots so far, how far its barrel is raised, and where its muzzle was
    /// last drawn.
    shots: u32,
    elev: f32,
    /// When the railgun under way with its charge is done.
    charge: u64,
    muzzle: Option<Vec3>,
    /// A machine gun with a mounting of its own (the Viking's, over its cab).
    roof_gun: Option<Vec3>,
    /// A helicopter's cabin doors, its two guns and its two rocket pods.
    doors: Option<[Vec3; 2]>,
    guns: Option<[Vec3; 2]>,
    pods: Option<[Vec3; 2]>,
    /// How someone on foot is moving.
    gait: crate::gait::Gait,
    /// Sideways step out of its neighbours (see spread.rs).
    step: (f32, f32),
    /// Where it was last drawn: x, y, z, heading, turret.
    drawn: [f32; 5],
    /// Its rotors or propellers.
    spin: crate::rotor::Spin,
    /// How far down in a trench it stands, metres.
    sunk: f32,
    /// How much it glows in one of our thermal sights.
    heat: f32,
    /// A building as last drawn.
    stood: Option<(usize, Mat4, view3d::Inst)>,
    /// The line round it behind buildings and trees.
    shade: crate::veil::Shade,
    /// How far it is see-through, because the enemy cannot see it (0 to 1).
    unseen: f32,
    /// How far driving or its rotors have cleared it of snow, 0 to 1.
    cleared: f32,
    /// Where a building's radar has got to, and how fast it goes.
    sweep: (f32, f32),
}

impl WorldCache {
    /// Where `e` was last drawn: x, z, height over the ground and heading.
    pub fn drawn_at(&self, e: &faultline_core::Entity) -> (f32, f32, f32, f32) {
        let v = self.views.get(&e.id);
        let (x, z) = v.map_or((e.x as f32 / 1000.0, e.z as f32 / 1000.0), View::at);
        let turn = if e.kind == EntityKind::Building { building_yaw(e) } else { v.map_or(0.0, View::heading) };
        (x, z, v.map_or(0.0, |v| v.alt), turn)
    }
}

impl View {
    pub fn spot(&self) -> glam::Vec2 {
        glam::Vec2::new(self.drawn[0], self.drawn[2])
    }
    pub fn at(&self) -> (f32, f32) {
        (self.x, self.z)
    }
    pub fn heading(&self) -> f32 {
        self.rot
    }
    /// Under way; for an aircraft, in the air.
    /// The level it flies over; on the ground, the ground.
    fn over(&self, gy: f32) -> f32 {
        if self.alt > 0.5 { self.fl.floor.unwrap_or(gy) } else { gy }
    }
    pub fn going(&self, air: bool) -> bool {
        if air { self.alt > 4.0 } else { self.moving > 0.5 }
    }

    fn new(x: f32, z: f32, rot: f32, alt: f32) -> Self {
        View { x, z, rot, turret: 0.0, alt, moving: 0.0, aim: None, bank: 0.0, fl: Flight::default(), hover: Default::default(), hit_at: -9.0, hit_dir: (0.0, 0.0), hit_k: 0.0, recoil_at: -9.0, shots: 0, elev: 0.0, muzzle: None, roof_gun: None, doors: None, guns: None, pods: None, gait: Default::default(), step: (0.0, 0.0), drawn: [x, alt, z, rot, 0.0], charge: 0, spin: crate::rotor::Spin::new(alt > 0.0, x * 0.37 + z * 0.73), sunk: 0.0, heat: 0.0, stood: None, shade: Default::default(), unseen: 0.0, sweep: (x * 0.31, 1.0), cleared: 1.0 }
    }
}

/// How an aircraft is drawn between simulation ticks and how it sits in
/// the air: the sim moves it 30 times a second, so the view carries it on
/// along its measured velocity in between, and derives bank and pitch from
/// the turn rate, climb and acceleration like a real airframe.
#[derive(Default, Clone, Copy)]
struct Flight {
    /// Measured ground velocity, units per second (wall clock).
    vel: (f32, f32),
    /// When the sim position last changed, and the interval before that.
    seen: f32,
    gap: f32,
    /// Smoothed yaw rate (rad/s), forward speed and its rate of change.
    yaw_rate: f32,
    fwd: f32,
    accel: f32,
    pitch: f32,
    /// Smoothed ground height under it, so it doesn't hop over every bump.
    floor: Option<f32>,
}

impl Flight {
    /// Note the sim position (x, z) that just moved by (dx, dz) and return
    /// where to draw the aircraft now.
    fn track(&mut self, x: f32, z: f32, dx: f32, dz: f32, moved: f32, time: f32, airborne: bool) -> (f32, f32) {
        if moved > 1e-4 {
            let gap = (time - self.seen).clamp(1.0 / 240.0, 0.25);
            let inst = (dx / gap, dz / gap);
            if moved > 30.0 || self.seen == 0.0 {
                // A teleport (pad, spawn): no velocity to speak of.
                self.vel = (0.0, 0.0);
            } else {
                self.vel = (self.vel.0 + (inst.0 - self.vel.0) * 0.6, self.vel.1 + (inst.1 - self.vel.1) * 0.6);
            }
            self.gap = gap;
            self.seen = time;
        } else if time - self.seen > self.gap * 2.0 + 0.05 {
            // Stopped (a helicopter in a hover).
            self.vel = (0.0, 0.0);
        }
        if !airborne {
            return (x, z);
        }
        let since = time - self.seen;
        let s = if since <= self.gap { since } else { (2.0 * self.gap - since).max(0.0) };
        (x + self.vel.0 * s, z + self.vel.1 * s)
    }

    /// Ground height to fly over: eased, and never below the real ground.
    fn ground(&mut self, to: f32, under: f32, dt: f32) -> f32 {
        let f = self.floor.get_or_insert(under);
        *f += (to - *f) * (dt * if to > *f { 2.6 } else { 1.5 }).min(1.0);
        *f = f.max(under - 2.0);
        *f
    }

    /// Bank (roll) and pitch for this frame, radians. `dyaw` is how far the
    /// heading turned this frame and `dalt` the change in height.
    #[allow(clippy::too_many_arguments)]
    fn attitude(&mut self, mk: &str, winged: bool, airborne: bool, dyaw: f32, rot: f32, dalt: f32, dt: f32, top: f32) -> (f32, f32) {
        if dt <= 0.0 {
            return (0.0, self.pitch);
        }
        let k = |r: f32| (dt * r).min(1.0);
        let (vx, vz) = self.vel;
        let speed = (vx * vx + vz * vz).sqrt();
        self.yaw_rate += (dyaw / dt - self.yaw_rate) * k(6.0);
        let fwd = vx * rot.sin() + vz * rot.cos();
        self.accel += ((fwd - self.fwd) / dt - self.accel) * k(3.0);
        self.fwd = fwd;
        let climb = dalt / dt;
        let (bank, pitch) = if !airborne {
            (0.0, 0.0)
        } else if winged {
            // A coordinated turn: tan(bank) = v * omega / g (game-scale g,
            // so a drone's loiter shows a clear but not knife-edge bank).
            let bank = -(speed * self.yaw_rate / 14.0).atan().clamp(-1.15, 1.15);
            // Nose up in a climb, down in a dive (positive pitch is nose down).
            let pitch = -(climb / speed.max(4.0)).atan().clamp(-0.9, 0.5);
            (bank, pitch)
        } else if mk == "blimp" {
            // An airship leans a touch into turns and noses down a little
            // under way.
            let bank = -(speed * self.yaw_rate / 9.8).atan().clamp(-0.08, 0.08);
            (bank, (fwd / top.max(1.0)).clamp(-1.0, 1.0) * 0.04)
        } else {
            // Rotorcraft tilt the rotor disc the way they accelerate: nose
            // down to fly forward, nose up to flare and stop, rolled into
            // the turn. Quadcopters tilt harder.
            let quad = mk == "drone";
            let tilt = if quad { 0.4 } else { 0.2 };
            let pitch = (fwd / top.max(1.0)).clamp(-0.5, 1.2) * tilt + (self.accel * 0.025).clamp(-0.22, 0.22) - (climb / speed.max(4.0)).atan() * 0.5;
            let bank = -(speed * self.yaw_rate / 9.8).atan().clamp(-0.45, 0.45) * if quad { 1.0 } else { 0.7 };
            (bank, pitch.clamp(-0.3, if quad { 0.55 } else { 0.32 }))
        };
        self.pitch += (pitch - self.pitch) * k(4.0);
        // Hand the bank back eased, like the old roll.
        (bank, self.pitch)
    }
}

/// Turn angle `a` toward `b` by at most `step` radians.
fn turn_at(a: f32, b: f32, step: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut d = (b - a) % tau;
    if d > std::f32::consts::PI {
        d -= tau;
    }
    if d < -std::f32::consts::PI {
        d += tau;
    }
    a + d.clamp(-step, step)
}

/// Turn angle `a` toward `b` by fraction `k`, the short way round.
fn turn(a: f32, b: f32, k: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut d = (b - a) % tau;
    if d > std::f32::consts::PI {
        d -= tau;
    }
    if d < -std::f32::consts::PI {
        d += tau;
    }
    a + d * k
}

fn lin(h: u32) -> [f32; 3] {
    crate::assets3d::hex_linear(h)
}

/// Which cell of the flag sheet a side flies (`FLAGS` in flagart.js); the
/// British and Russian navies have ensigns of their own.
fn flag_no(faction: &str) -> Option<usize> {
    crate::crew::NATIONS.iter().position(|f| *f == faction)
}
fn flag_of(faction: &str, afloat: bool) -> Option<usize> {
    Some(match faction {
        "uk" if afloat => 6,
        "russia" if afloat => 7,
        _ => ["coalition", "uk", "meridian", "russia", "korea", "ashfall"].iter().position(|f| *f == faction)?,
    })
}

/// What a wreck worth this much scrap may have been: a vehicle one of the
/// sides here fields.
fn dead_hull(g: &Game, id: u32, amount: i32) -> Option<String> {
    let all = cat::cat().raw()["units"].as_object()?;
    all.iter()
        .filter(|(_, d)| d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "veh")) && !matches!(cat::s(d, "mk"), "ship" | "plane" | "heli" | "drone"))
        .filter(|(_, d)| g.players.iter().any(|p| cat::s(d, "f") == p.faction.key()))
        .enumerate()
        .min_by_key(|(i, (_, d))| ((cat::n(d, "cost") * 0.25 - f64::from(amount)).abs() as i64, (id as usize * 7 + i * 5) % 23))
        .map(|(_, (k, _))| format!("u:{k}"))
}

/// Materials per player and faction (`matFor` in render.js).
struct Mats {
    team: Vec<[f32; 3]>,
    dust: [f32; 3],
    dusty: f32,
}
impl Mats {
    fn new(m: &Match, w: Option<&crate::assets3d::World>) -> Self {
        let colors = cat::colors();
        let team = m
            .seats
            .iter()
            .map(|s| {
                let [r, g, b, _] = colors.get(s.color).map_or(Color32::from_gray(160), |c| c.1).to_array();
                lin(u32::from_be_bytes([0, r, g, b]))
            })
            .collect();
        let dust = w.map_or([0.5, 0.45, 0.38], |w| {
            let mm = &w.info["layerMeans"][0];
            let c = |i: usize| crate::assets3d::srgb_to_linear(mm[i].as_f64().unwrap_or(0.6) as f32) * 1.15;
            // What settles on walls is soil, whatever grows on it: only a third of the ground's own hue.
            let l = c(0) * 0.3 + c(1) * 0.59 + c(2) * 0.11;
            [(c(0) + l * 2.2) / 3.0, (c(1) + l * 1.98) / 3.0, (c(2) + l * 1.66) / 3.0]
        });
        Self { team, dust, dusty: if w.is_some_and(|w| w.ice) { 0.35 } else { 0.4 } }
    }
    fn paint(f: Option<&str>) -> [[f32; 3]; 3] {
        let p = f.and_then(|f| cat::cat().faction(f)).map(|f| f["paint"].clone());
        let h = |i: usize, d: u32| p.as_ref().and_then(|p| p[i].as_u64()).map_or(d, |v| v as u32);
        [lin(h(0, 0x8a8a80)), lin(h(1, 0x6a6a62)), lin(h(2, 0x4a4a44))]
    }
    fn pattern(f: Option<&str>) -> f32 {
        f.and_then(|f| cat::cat().faction(f)).map_or(0.0, |f| cat::n(f, "pat") as f32)
    }
    fn inst(&self, owner: usize, faction: Option<&str>, building: bool) -> view3d::Inst {
        let mut i = view3d::Inst::new(Mat4::IDENTITY);
        let t = self.team.get(owner).copied().unwrap_or([0.6, 0.6, 0.6]);
        let p = Self::paint(faction);
        i.team = [t[0], t[1], t[2], 1e4];
        i.pa = [p[0][0], p[0][1], p[0][2], 0.55 + 10.0 * Self::pattern(faction)];
        i.pb = [p[1][0], p[1][1], p[1][2], self.dusty];
        i.pc = [p[2][0], p[2][1], p[2][2], 0.0];
        i.dust = [self.dust[0], self.dust[1], self.dust[2], if building { 0.5 } else { 0.0 }];
        i.tint[3] = if building { 3.0 } else { 0.0 };
        i
    }
    fn neutral(&self) -> view3d::Inst {
        let mut i = self.inst(usize::MAX, None, true);
        let t = lin(0xa0a0a0);
        i.team = [t[0], t[1], t[2], 1e4];
        i
    }
}

/// The combat camera: frame the selected units and whatever they are
/// fighting, or (spectating, or nothing selected) the busiest fight of the
/// last few seconds; pull out to fit it all, glide rather than jump, and
/// weigh up who is winning it for the strength bar.
#[allow(clippy::too_many_arguments)]
fn combat_camera(g: &Game, w: &mut WorldCache, cam: &mut Cam, sel: &[EntityId], me: usize, spectate: bool, my_team: u8, seats: &[crate::Seat], dt: f32) {
    let time = w.time;
    w.shots.retain(|s| time - s.2 < 4.0);
    let team = if spectate { u8::MAX } else { my_team };
    let fogged = g.fog && !spectate;
    let sees = |e: &faultline_core::Entity| !fogged || g.sees(team, e);
    let pos = |id: &EntityId| -> Option<(f32, f32)> {
        let e = g.entities.get(id).filter(|e| e.inside.is_none() && sees(e))?;
        Some(w.views.get(id).map_or((e.x as f32 / 1000.0, e.z as f32 / 1000.0), |v| (v.x, v.z)))
    };
    let mut pts: Vec<(f32, f32)> = Vec::new();
    let mine: Vec<EntityId> = if spectate { Vec::new() } else { sel.iter().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == me && e.kind == EntityKind::Unit)).copied().collect() };
    for id in &mine {
        let Some(p) = pos(id) else { continue };
        pts.push(p);
        let e = &g.entities[id];
        let target = match &e.order {
            faultline_core::Order::Attack { target } => Some(*target),
            _ => None,
        }
        .or(w.views.get(id).and_then(|v| v.aim).filter(|a| time - a.1 < 3.0).map(|a| a.0));
        if let Some(t) = target.and_then(|t| pos(&t)) {
            // Only what is within reach of the fight, not a far-off strike.
            if (t.0 - p.0).hypot(t.1 - p.1) < 70.0 {
                pts.push(t);
            }
        }
    }
    if pts.is_empty() {
        // The busiest 40 m square of recent shots, with its neighbours.
        let cell = |x: f32| (x / 40.0).floor() as i32;
        let mut count: std::collections::HashMap<(i32, i32), u32> = std::collections::HashMap::new();
        for s in &w.shots {
            *count.entry((cell(s.0), cell(s.1))).or_default() += 1;
        }
        let best = count.keys().map(|&(cx, cz)| {
            let n: u32 = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (cx + dx, cz + dz))).filter_map(|k| count.get(&k)).sum();
            (n, (cx, cz))
        }).max();
        if let Some((n, (cx, cz))) = best.filter(|b| b.0 >= 4) {
            let _ = n;
            pts.extend(w.shots.iter().filter(|s| (cell(s.0) - cx).abs() <= 1 && (cell(s.1) - cz).abs() <= 1).map(|s| (s.0, s.1)));
        }
    }
    if pts.is_empty() {
        w.fight = None;
        return;
    }
    let n = pts.len() as f32;
    let (cx, cz) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
    let r = pts.iter().map(|p| (p.0 - cx).hypot(p.1 - cz)).fold(0.0f32, f32::max);
    let want = (r * 2.5 + 50.0).clamp(55.0, 160.0);
    let k = (dt * 2.2).min(1.0);
    // The HUD covers the bottom of the screen: aim a little past the middle.
    let cz_aim = cz + want * 0.06;
    cam.x += (cx - cam.x) * k;
    cam.z += (cz_aim - cam.z) * k;
    cam.dist += (want - cam.dist) * (dt * 1.2).min(1.0);
    // Who is winning: what each side still has standing in the fight.
    let colors = cat::colors();
    let reach = r + 18.0;
    let mut sides: Vec<(u8, Color32, f32)> = Vec::new();
    for e in g.entities.values() {
        if e.kind != EntityKind::Unit || e.inside.is_some() || !sees(e) || e.owner >= g.players.len() {
            continue;
        }
        let (x, z) = (e.x as f32 / 1000.0, e.z as f32 / 1000.0);
        if (x - cx).hypot(z - cz) > reach || e.spec.damage <= 0 {
            continue;
        }
        let cost = cat::def_of(e).map_or(300.0, |d| cat::n(d, "cost").max(50.0)) as f32;
        let v = cost * (e.hp as f32 / e.spec.hp.max(1) as f32).clamp(0.0, 1.0);
        let t = g.players[e.owner].team;
        let col = seats.get(e.owner).and_then(|s| colors.get(s.color)).map_or(Color32::GRAY, |c| c.1);
        match sides.iter_mut().find(|s| s.0 == t) {
            Some(s) => s.2 += v,
            None => sides.push((t, col, v)),
        }
    }
    sides.sort_by(|a, b| b.2.total_cmp(&a.2));
    w.fight = (sides.len() >= 2).then(|| Fight { at: (cx, cz), r, sides });
}

/// A per-unit ±1, so hits rock neighbours different ways.
fn v_sign(id: EntityId) -> f32 {
    if id % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}

/// Where a town's building stands.
fn town_base(site: &crate::assets3d::Civ) -> Mat4 {
    Mat4::from_translation(Vec3::new(site.x, site.y - 0.15, site.z)) * Mat4::from_rotation_y(-site.rot)
}

/// The half sizes of a building's slab as one number, for `rim_of` in the
/// shader; below 0 for a part up on it.
fn slab_of(m: &crate::assets3d::Model) -> f32 {
    let q = |v: f32| (v * 32.0).floor().min(2047.0);
    if m.slab[0] > 0.0 { q(m.slab[0]) * 2048.0 + q(m.slab[1]) + 0.5 } else { 0.0 }
}

/// How hurt a building with a share `hp` of its health looks, in fifteenths:
/// from four fifths of it down (`wounds` in the shader).
fn worn(hp: f32) -> f32 {
    ((0.8 - hp) / 0.68 * 15.0).clamp(0.0, 15.0).round()
}

/// Every part of a model, placed under `base`, with optional per-part
/// animation rotations about the part's pivot.
fn push_model(out: &mut Vec<view3d::Draw>, model: &crate::assets3d::Model, base: Mat4, inst: view3d::Inst, anim: impl Fn(&str) -> Option<Mat4>) {
    let mut world: Vec<Mat4> = Vec::with_capacity(model.parts.len());
    for (k, p) in model.parts.iter().enumerate() {
        let (parent, pp) = match p.parent.and_then(|i| world.get(i).map(|w| (*w, model.parts[i].pivot))) {
            Some((w, pv)) => (w, pv),
            None => (base, Vec3::ZERO),
        };
        let local = Mat4::from_translation(p.pivot - pp) * anim(&p.name).unwrap_or(Mat4::IDENTITY);
        let w = parent * local;
        world.push(w);
        let mut i = inst;
        i.m = w.to_cols_array_2d();
        i.m[0][3] = inst.m[0][3];
        // Part of a building that does not stand on the ground.
        if inst.tint[3] > 2.95 && inst.tint[3] < 3.5 && p.pivot.y > 0.1 {
            i.pc[3] = -1.0;
        }
        out.push(view3d::Draw { part: model.first + k as u32, inst: i });
    }
}

/// Upload versions shared by every match, so a new match never reuses an old number.
static FOW_VER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Fog-of-war brightness per vision cell, blurred and eased like `updFow`.
impl WorldCache {
    /// Building `id` is sold: draw it going.
    fn leaves(&mut self, id: EntityId, born: f32) {
        if let Some((model, base, inst)) = self.views.get(&id).and_then(|v| v.stood) {
            self.going.push(crate::scaffold::Going { model, base, inst, born });
        }
    }
    /// How building `id` stands, one of a town's (then with its site) or a player's.
    fn stands(&self, g: &Game, models: &crate::assets3d::Models, id: EntityId) -> Option<(usize, Mat4, view3d::Inst, Option<u16>)> {
        let town = self.map3d.as_ref().and_then(|(_, w)| {
            let slot = g.civ.iter().find(|s| s.id == id)?;
            let site = w.civ.get(slot.site as usize)?;
            Some((models.get(&site.model)?, town_base(site), view3d::civ_inst(), Some(slot.site)))
        });
        town.or_else(|| self.views.get(&id).and_then(|v| v.stood).map(|s| (s.0, s.1, s.2, None)))
    }
    /// Someone standing at `hand` sticks a charge to `on`.
    fn plant(&mut self, g: &Game, models: &crate::assets3d::Models, on: EntityId, hand: Vec3, off: f32) {
        let Some(e) = g.entities.get(&on) else { return };
        if e.kind == EntityKind::Building {
            let Some((model, base, ..)) = self.stands(g, models, on) else { return };
            let faces = self.faces.entry(model).or_insert_with(|| crate::fx::Faces::of(models, model));
            let mid = base.transform_point3(Vec3::ZERO).with_y(hand.y);
            let back = base.inverse();
            let (o, d) = (back.transform_point3(hand), back.transform_vector3(mid - hand).normalize_or(Vec3::Z));
            let Some((t, n)) = faces.meet(o, d) else { return };
            let n = base.transform_vector3(n).with_y(0.0).normalize_or((hand - mid).normalize_or(Vec3::Z));
            self.charges.push(Charge { on, at: base.transform_point3(o + d * t) + n * 0.02, out: n, fixed: true, off });
        } else if let (Some(v), Some(mi)) = (self.views.get(&on), cat::def_of(e).and_then(|_| models.get(&format!("u:{}", e.catalog_id.as_deref()?)))) {
            // Onto the side of the hull he came to.
            let turn = Quat::from_rotation_y(-v.rot);
            let to = turn * Vec3::new(hand.x - v.x, 0.0, hand.z - v.z);
            let foot = models.list[mi].foot;
            let (w, l) = (foot[0].max(0.3), if to.z > 0.0 { foot[2] } else { -foot[1] }.max(0.3));
            let (a, b) = (w / to.x.abs().max(0.01), l / to.z.abs().max(0.01));
            let out = if a < b { Vec3::X * to.x.signum() } else { Vec3::Z * to.z.signum() };
            self.charges.push(Charge { on, at: to * a.min(b) * 0.92 + Vec3::Y, out, fixed: false, off });
        }
    }
    /// Where a shot from `from` meets building `id`, and the mark it leaves.
    fn meets(&mut self, g: &Game, models: &crate::assets3d::Models, id: EntityId, from: Vec3, kind: faultline_core::DamageKind, splash: f32) -> Option<(Vec3, Option<crate::fx::Scar>)> {
        if g.entities.get(&id).is_none_or(|e| e.construction.is_some()) {
            return None;
        }
        let (model, base, ..) = self.stands(g, models, id)?;
        let faces = self.faces.entry(model).or_insert_with(|| crate::fx::Faces::of(models, model));
        self.fx.meets(id, faces, &base, from, kind, splash)
    }
    /// Building `id`, one of a town's or a player's, is brought down.
    fn falls(&mut self, g: &Game, models: &crate::assets3d::Models, id: EntityId, born: f32) -> Option<crate::rubble::Ruin> {
        let (model, base, inst, site) = self.stands(g, models, id)?;
        let plan = self.plans.entry(model).or_insert_with(|| crate::scaffold::Plan::of(models, model));
        let f = crate::rubble::Fall::new(models, model, plan, base, inst, born, site, |x, z| ground(g, x, z));
        let how = f.ruin();
        crate::rubble::lay(&mut self.falls, f, born);
        Some(how)
    }
    /// The match's ground for the renderer, copied again only when the sim
    /// has changed it (a pad graded, a tree felled or cleared).
    pub fn ground_of(&mut self, g: &Game) -> Arc<crate::ground::Ground> {
        let rev = g.terrain.as_ref().map(|t| t.revision);
        match (&self.terrain3d, rev, g.terrain.as_ref()) {
            (Some(gr), Some(r), _) if gr.rev == r => gr.clone(),
            (_, _, Some(t)) => {
                let gr = Arc::new(crate::ground::Ground::of(t, g.tick));
                self.terrain3d = Some(gr.clone());
                gr
            }
            _ => self.terrain3d.clone().unwrap_or_else(|| Arc::new(crate::ground::Ground { rev: 0, tick: 0, heights: Vec::new(), blockers: Vec::new(), fallen: Default::default() })),
        }
    }
}

/// How high the camera's target stands at a place: over the level of the land
/// round about, so that it rides up a cliff gently, and never with the eye
/// close to a mountainside.
pub fn level(g: &Game, x: f32, z: f32, dist: f32, yaw: f32, tilt: f32) -> f32 {
    let r = dist * 0.13;
    let round = (0..8).map(|k| (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos()).map(|(s, co)| ground(g, x + s * r, z + co * r)).sum::<f32>();
    let level = (ground(g, x, z) * 4.0 + round) / 12.0;
    let back = tilt.cos() * dist;
    let behind = ground(g, x + yaw.sin() * back, z + yaw.cos() * back);
    level.max(behind + 9.0 - tilt.sin() * dist)
}

fn fow_grid(g: &Game, w: &mut WorldCache, team: u8, fogged: bool, dt: f32) -> (u64, Arc<Vec<u8>>, u32) {
    let n = g.vision.size.max(1);
    if !fogged {
        if w.fow_out.len() != n * n || w.fow_out.first() != Some(&255) {
            w.fow_out = Arc::new(vec![255; n * n]);
            w.fow_ver = FOW_VER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        }
        return (w.fow_ver, w.fow_out.clone(), n as u32);
    }
    let first = w.fow.len() != n * n;
    if first {
        w.fow = vec![0.0; n * n];
        w.fow_of = None;
    }
    // Where it fades to changes only when the rules look round again.
    let seen = g.vision.teams.get(&team);
    if w.fow_of.as_ref().map(|o| (o.0, &o.1)) != seen.map(|s| (team, s)) || seen.is_none() {
        w.fow_of = seen.map(|s| (team, s.clone()));
        w.fow_still = false;
        let bit = |of: &[u64], i: usize| of.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1);
        let a: Vec<f32> = match seen {
            Some(s) => (0..n * n).map(|i| if bit(&s.now, i) { 255.0 } else if bit(&s.seen, i) { 105.0 } else { 0.0 }).collect(),
            None => vec![0.0; n * n],
        };
        let mut b = vec![0f32; n * n];
        for z in 0..n {
            for x in 0..n {
                let i = z * n + x;
                b[i] = (a[i - (x > 0) as usize] + a[i] * 2.0 + a[i + (x < n - 1) as usize]) * 0.25;
            }
        }
        w.fow_aim = (0..n * n).map(|i| (b[if i >= n { i - n } else { i }] + b[i] * 2.0 + b[if i + n < n * n { i + n } else { i }]) * 0.25).collect();
    }
    let k = if first { 1.0 } else { (dt * 6.0).min(1.0) };
    let mut changed = false;
    if !w.fow_still {
        let mut off = 0f32;
        for (c, t) in w.fow.iter_mut().zip(&w.fow_aim) {
            let step = (t - *c) * k;
            changed |= step.abs() > 0.2;
            off = off.max((t - *c).abs());
            *c += step;
        }
        // As good as there.
        if off < 1.5 {
            w.fow_still = true;
            w.fow.clone_from(&w.fow_aim);
            changed = true;
        }
    }
    if std::env::var("FL_DEBUG_FOW").is_ok() {
        let lit = w.fow.iter().filter(|v| **v > 200.0).count();
        eprintln!("fow n={n} lit={lit} dark={}", w.fow.iter().filter(|v| **v < 10.0).count());
    }
    if changed || first || w.fow_out.len() != n * n {
        w.fow_out = Arc::new(w.fow.iter().map(|v| v.clamp(0.0, 255.0) as u8).collect());
        w.fow_ver = FOW_VER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    }
    (w.fow_ver, w.fow_out.clone(), n as u32)
}
