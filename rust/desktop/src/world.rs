//! The battlefield: camera like render.js (34° lens, 0.98 rad pitch, zoom
//! 30-190, yaw on [ and ]), the terrain coloured from the original map
//! builder, units and buildings, selection rings, health bars, box select,
//! right-click orders and the placement ghost.

use crate::{cat, theme, view3d, Cam, Match, Mode, MsgKind, Overlay};
use eframe::egui::{self, pos2, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use faultline_core::{Command, EntityId, EntityKind, Game, ObjectiveKind, UnitClass};
use glam::Vec3;
use std::sync::Arc;
use std::time::Instant;

#[derive(Default)]
pub struct WorldCache {
    mesh: Option<(u64, Arc<Vec<view3d::TerrainVertex>>, u32)>,
    mini: Option<Vec<u8>>,
    /// Box-select start (screen) while the left button is held.
    pub drag: Option<Pos2>,
    /// Right-drag pan: where it started and the camera then.
    rdrag: Option<(Pos2, Cam, bool)>,
    pub hover: Option<EntityId>,
    last_click: Option<(Instant, String)>,
    /// Ground point under the mouse.
    pub ground: Option<(f32, f32)>,
    /// Camera of the last frame, for the minimap view box.
    pub camera: Option<view3d::Camera>,
    pub rect: Option<Rect>,
    pub demo_t: f32,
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
        "slagworks", "starfall", "manifold", "sixwinds", "circuit", "twinfronts"
    )
}

pub fn player_color(m: &Match, owner: usize) -> Color32 {
    let colors = cat::colors();
    m.seats
        .get(owner)
        .and_then(|s| colors.get(s.color))
        .map_or(Color32::GRAY, |c| c.1)
}

fn to_f(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
}

/// Ground height in map units.
pub fn ground(g: &Game, x: f32, z: f32) -> f32 {
    g.terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32)
        .unwrap_or(0.0) as f32
}

/// What the cursor is over, in priority: units then buildings.
struct Mark {
    id: EntityId,
    owner: usize,
    kind: EntityKind,
    /// Screen centre and radius in pixels.
    at: Pos2,
    r: f32,
    top: f32,
    hp: f32,
    world: (f32, f32, f32),
    ring: f32,
    building: bool,
}

pub fn draw(ui: &mut egui::Ui, m: &mut Match, gpu: bool, _art: &mut crate::art::Art, demo: bool) {
    let rect = ui.ctx().content_rect();
    let resp = ui.interact(rect, ui.scope_id().with("world"), Sense::click_and_drag());
    let sizes = theme::sizes(rect.width());
    let bar_h = if demo { 0.0 } else { sizes.bar };
    m.world.rect = Some(rect);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let g = m.src.game();
    let half = g.half_extent_milli as f32 / 1000.0;

    /* ---------- camera ---------- */
    if demo {
        m.world.demo_t += dt;
        let t = m.world.demo_t * 0.035;
        m.cam.dist = 120.0;
        m.cam.x = (t * 1.3).sin() * half * 0.45;
        m.cam.z = (t).cos() * half * 0.45;
        m.cam.yaw = t * 0.5;
    } else if m.overlay == Overlay::None && m.ended.as_ref().is_none_or(|e| e.can_watch) {
        let c = &mut m.cam;
        let sp = c.dist * 1.25 * dt;
        let (mut dx, mut dz) = (0.0, 0.0);
        let focus = ui.ctx().memory(|mem| mem.focused().is_none());
        ui.input(|i| {
            if focus {
                if i.key_down(egui::Key::ArrowLeft) {
                    dx -= 1.0;
                }
                if i.key_down(egui::Key::ArrowRight) {
                    dx += 1.0;
                }
                if i.key_down(egui::Key::ArrowUp) {
                    dz -= 1.0;
                }
                if i.key_down(egui::Key::ArrowDown) {
                    dz += 1.0;
                }
                if i.key_down(egui::Key::OpenBracket) {
                    c.yaw += dt * 1.4;
                }
                if i.key_down(egui::Key::CloseBracket) {
                    c.yaw -= dt * 1.4;
                }
            }
            // Screen-edge scrolling, 10 px band, while nothing is being dragged.
            if let Some(p) = i.pointer.latest_pos() {
                if m.world.drag.is_none() && i.viewport().focused.unwrap_or(true) {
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
            let (cs, sn) = (c.yaw.cos(), c.yaw.sin());
            c.x += (dx * cs + dz * sn) * sp;
            c.z += (-dx * sn + dz * cs) * sp;
        }
        let over_hud = ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| p.y > rect.bottom() - bar_h);
        if resp.hovered() && !over_hud {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                c.dist *= (-scroll * 0.0016).exp();
            }
        }
        c.dist = c.dist.clamp(30.0, 190.0);
    }
    // Keep at most about half the playfield off the map (clampView).
    {
        let c = &mut m.cam;
        let lim = half * 1.0;
        c.x = c.x.clamp(-lim, lim);
        c.z = c.z.clamp(-lim, lim + c.dist * 0.25);
        let gy = ground(g, c.x, c.z);
        c.y += (gy - c.y) * (dt * 4.0).min(1.0);
    }
    let camera = view3d::Camera::orbit(rect, Vec3::new(m.cam.x, m.cam.y, m.cam.z), m.cam.dist, m.cam.yaw, 0.98, 34.0);
    m.world.camera = Some(camera);
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let over_hud = pointer.is_some_and(|p| p.y > rect.bottom() - bar_h);
    let gh = |x: f32, z: f32| ground(g, x, z);
    m.world.ground = pointer.filter(|_| !over_hud).and_then(|p| camera.pick(p, gh));

    /* ---------- scene ---------- */
    let team = if m.spectate { u8::MAX } else { m.team() };
    let sees = |e: &faultline_core::Entity| m.spectate || !g.fog || g.sees(team, e);
    let px_per_u = rect.height() / (2.0 * (34f32.to_radians() / 2.0).tan());
    let mut instances = Vec::new();
    let mut marks: Vec<Mark> = Vec::new();
    for e in g.entities.values().filter(|e| e.inside.is_none() && sees(e)) {
        let x = e.x as f32 / 1000.0;
        let z = e.z as f32 / 1000.0;
        let y = ground(g, x, z);
        let def = cat::def_of(e);
        let col = to_f(player_color(m, e.owner));
        let (size, lift, ring) = if e.kind == EntityKind::Building {
            let s = def.map_or(2.0, |d| cat::n(d, "size")) as f32;
            let built = e.construction.as_ref().map_or(1.0, |c| {
                0.25 + 0.75 * c.ticks_done as f32 / c.ticks_required.max(1) as f32
            });
            ([s * 1.8, (1.2 + s * 0.7) * built, s * 1.8], 0.0, s * 2.0 * 0.62)
        } else {
            let r = def.map_or(1.4, |d| cat::n(d, "r")) as f32;
            let sz = match e.spec.class {
                UnitClass::Infantry => [0.8, 1.7, 0.8],
                UnitClass::Aircraft => [2.6, 0.9, 2.6],
                UnitClass::HeavyVehicle => [2.6, 1.6, 3.4],
                _ => [2.0, 1.3, 2.8],
            };
            let lift = if e.spec.class == UnitClass::Aircraft && !e.parked { 9.0 } else { 0.0 };
            (sz, lift, r * 1.25 + 0.3)
        };
        let mut c = col;
        if e.construction.is_some() {
            c = [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6, 1.0];
        }
        instances.push(view3d::Instance { base: [x, y + lift, z], size, color: c });
        let mid = Vec3::new(x, y + lift + size[1] * 0.45, z);
        if let Some(at) = camera.project(mid) {
            let dist = (camera.eye() - mid).length().max(1.0);
            let r = (size[0].max(size[2]) * 0.5).max(1.0) * px_per_u / dist * 1.15;
            marks.push(Mark {
                id: e.id,
                owner: e.owner,
                kind: e.kind,
                at,
                r,
                top: r * if e.kind == EntityKind::Building { 0.9 } else { 1.25 },
                hp: (e.hp as f32 / e.spec.hp.max(1) as f32).clamp(0.0, 1.0),
                world: (x, y + lift, z),
                ring,
                building: e.kind == EntityKind::Building,
            });
        }
    }
    for o in &g.objectives {
        let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
        if !(m.spectate || !g.fog || g.explored(team, o.x, o.z)) {
            continue;
        }
        let c = o.owner.map_or([0.62, 0.62, 0.58, 1.0], |p| to_f(player_color(m, p)));
        let (s, h) = if o.kind == ObjectiveKind::Refinery { (5.0, 3.0) } else { (1.4, 4.5) };
        instances.push(view3d::Instance { base: [x, ground(g, x, z), z], size: [s, h, s], color: c });
    }
    for p in &g.piles {
        if p.amount <= 0 || !(m.spectate || !g.fog || g.explored(team, p.x, p.z)) {
            continue;
        }
        let (x, z) = (p.x as f32 / 1000.0, p.z as f32 / 1000.0);
        instances.push(view3d::Instance {
            base: [x, ground(g, x, z), z],
            size: [2.6, 1.1, 2.6],
            color: [0.78, 0.62, 0.28, 1.0],
        });
    }
    // Placement ghost.
    let mut ghost: Option<(Rect, bool, Vec<Pos2>)> = None;
    if let (Some(Mode::Place { def, .. }), Some((gx, gz))) = (&m.mode, m.world.ground) {
        if let Some(d) = cat::cat().building(def) {
            let s = cat::n(d, "size") as f32;
            let (sx, sz) = snap(s, gx, gz);
            let ok = g.can_place_building(d, (sx * 1000.0) as i32, (sz * 1000.0) as i32)
                && (m.spectate || !g.fog || g.sees_point(team, (sx * 1000.0) as i32, (sz * 1000.0) as i32))
                && m.me_player().credits >= g.cost_for(m.me, d);
            let y = ground(g, sx, sz);
            instances.push(view3d::Instance {
                base: [sx, y + 0.1, sz],
                size: [s * 1.8, 1.2 + s * 0.7, s * 1.8],
                color: if ok { [0.4, 1.0, 0.6, 1.0] } else { [1.0, 0.33, 0.27, 1.0] },
            });
            let foot: Vec<Pos2> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .filter_map(|(a, b)| camera.project(Vec3::new(sx + a * s, y + 0.25, sz + b * s)))
                .collect();
            ghost = Some((Rect::NOTHING, ok, foot));
        }
    }

    // Terrain mesh from the minimap colours, shaded by slope, under fog.
    let version = if m.spectate || !g.fog { 1 } else { g.tick / faultline_core::VISION_TICKS + 2 };
    if m.world.mini.is_none() {
        m.world.mini = mini_colors(&m.map_id).map(<[u8]>::to_vec);
    }
    let stale = m.world.mesh.as_ref().is_none_or(|(v, _, _)| *v != version);
    if stale {
        if let Some(mesh) = terrain_mesh(g, m.world.mini.as_deref(), if m.spectate { None } else { Some(team) }) {
            m.world.mesh = Some((version, Arc::new(mesh.0), mesh.1));
        }
    }
    let sky = cat::map(&m.map_id)
        .and_then(|d| cat::biome(cat::s(d, "biome")))
        .and_then(|b| b["fog"].as_u64())
        .map_or([0.6, 0.6, 0.6], |f| {
            let c = theme::hex(f as u32);
            [c.r() as f64 / 255.0, c.g() as f64 / 255.0, c.b() as f64 / 255.0]
        });
    let painter = ui.painter_at(rect);
    if let (true, Some((v, mesh, side))) = (gpu, &m.world.mesh) {
        painter.add(egui::Shape::Callback(eframe::egui_wgpu::Callback::new_paint_callback(
            rect,
            view3d::Frame {
                camera,
                terrain: mesh.clone(),
                terrain_side: *side,
                terrain_version: *v,
                instances,
                sky: if g.fog && !m.spectate { [sky[0] * 0.25, sky[1] * 0.25, sky[2] * 0.25] } else { sky },
            },
        )));
    } else {
        painter.rect_filled(rect, 0.0, theme::hex(0x1a1f24));
    }
    if demo {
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
    for mk in &marks {
        if sel.contains(&mk.id) || hover == Some(mk.id) {
            let own = mk.owner == me && !m.spectate;
            let tm = g.players.get(mk.owner).map_or(255, |p| p.team);
            let c = if own {
                theme::hex(0x55ff88)
            } else if tm == my_team {
                theme::hex(0x66bbff)
            } else {
                theme::hex(0xff5544)
            };
            ring(&painter, mk.world, mk.ring, theme::alpha(c, 0.9), 2.0);
        }
    }
    let now = Instant::now();
    m.pings.retain(|p| now.duration_since(p.at).as_secs_f32() < 6.0);
    for p in &m.pings {
        let t = now.duration_since(p.at).as_secs_f32();
        if t < 0.45 {
            let k = t / 0.45;
            ring(&painter, (p.x, ground(g, p.x, p.z), p.z), 2.4 * (0.4 + k), theme::alpha(p.color, 1.0 - k), 2.0);
        }
    }
    if let Some((_, ok, foot)) = &ghost {
        if foot.len() == 4 {
            let c = if *ok { theme::hex(0x66ff99) } else { theme::hex(0xff5544) };
            painter.add(Shape::convex_polygon(foot.clone(), theme::alpha(c, 0.3), Stroke::new(1.5, c)));
        }
    }
    // Reticles for powers and guard.
    if let (Some(mode), Some((gx, gz))) = (&m.mode, m.world.ground) {
        let (r, c) = match mode {
            Mode::Power(id) => {
                let p = cat::power(id);
                let r = p.map_or(10.0, |p| cat::n(p, "r")) as f32;
                let dmg = p.is_some_and(|p| p.get("dmg").is_some());
                (r, if dmg { theme::hex(0xff5540) } else { theme::hex(0x7fd0ff) })
            }
            Mode::Guard => (30.0, theme::hex(0x66ff99)),
            _ => (0.0, Color32::WHITE),
        };
        if r > 0.0 {
            ring(&painter, (gx, ground(g, gx, gz) + 0.4, gz), r, theme::alpha(c, 0.85), 2.0);
        }
    }
    for mk in &marks {
        let s = sel.contains(&mk.id);
        let h = hover == Some(mk.id);
        let e = &g.entities[&mk.id];
        if !(s || h || mk.hp < 1.0) {
            continue;
        }
        let w = (mk.r * 1.7).clamp(22.0, 110.0);
        let x = mk.at.x - w / 2.0;
        let y = mk.at.y - mk.top.max(14.0) - 8.0;
        painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, y - 1.0), Vec2::new(w + 2.0, 6.0)), 0.0, theme::hexa(0x000000a6));
        painter.rect_filled(Rect::from_min_size(pos2(x, y), Vec2::new(w * mk.hp, 4.0)), 0.0, theme::hp_col(mk.hp));
        if let Some(c) = &e.construction {
            let k = c.ticks_done as f32 / c.ticks_required.max(1) as f32;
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
        if mk.building && e.owner == me && e.construction.is_none() && g.players[me].low_power && cat::def_of(e).is_some_and(|d| cat::n(d, "power") < 0.0) {
            let blink = (ui.input(|i| i.time) * 6.0).sin() > -0.3;
            if blink {
                theme::paint_shadowed(&painter, &theme::txt("⚡", theme::font(theme::W::Bold, 18.0), theme::GOLD), mk.at, Align2::CENTER_CENTER);
            }
        }
    }

    /* ---------- input ---------- */
    if m.spectate || m.overlay != Overlay::None || m.ended.as_ref().is_some_and(|e| !e.can_watch) {
        // Observers can still click to inspect.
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
        m.world.drag = resp.interact_pointer_pos();
    }
    if let Some(start) = m.world.drag {
        if let Some(p) = pointer {
            let r = Rect::from_two_pos(start, p);
            if r.width() > 4.0 || r.height() > 4.0 {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(125, 255, 168, 30));
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, theme::hex(0x7dffa8)), egui::StrokeKind::Inside);
            }
            if resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                m.world.drag = None;
                if r.width() > 4.0 || r.height() > 4.0 {
                    let inside: Vec<EntityId> = marks
                        .iter()
                        .filter(|mk| mk.owner == me && mk.kind == EntityKind::Unit && r.contains(mk.at))
                        .map(|mk| mk.id)
                        .collect();
                    let list = if inside.is_empty() {
                        marks.iter().filter(|mk| mk.owner == me && r.contains(mk.at)).map(|mk| mk.id).take(1).collect()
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
    // Right drag pans; a right click without movement gives an order.
    if resp.drag_started_by(egui::PointerButton::Secondary) || resp.drag_started_by(egui::PointerButton::Middle) {
        if let Some(p) = resp.interact_pointer_pos() {
            m.world.rdrag = Some((p, m.cam, false));
        }
    }
    if let (Some((start, cam0, _)), Some(p)) = (m.world.rdrag, pointer) {
        if ui.input(|i| i.pointer.secondary_down() || i.pointer.middle_down()) {
            let d = p - start;
            if d.length() > 4.0 {
                let k = m.cam.dist / rect.height() * 1.25;
                let (cs, sn) = (m.cam.yaw.cos(), m.cam.yaw.sin());
                let (dx, dz) = (-d.x * k, -d.y * k * 1.2);
                m.cam.x = cam0.x + dx * cs + dz * sn;
                m.cam.z = cam0.z - dx * sn + dz * cs;
                m.world.rdrag = Some((start, cam0, true));
            }
        } else {
            m.world.rdrag = None;
        }
    }
    let enemy_hover = hover_id.and_then(|id| g.entities.get(&id)).is_some_and(|e| g.players[e.owner].team != my_team);
    if resp.clicked_by(egui::PointerButton::Primary) {
        let p = resp.interact_pointer_pos().unwrap_or_default();
        if let Some(mode) = m.mode.clone() {
            if let Some((x, z)) = m.world.ground {
                click_mode(m, mode, x, z, pick(&marks, p, |_| true), shift);
            }
        } else if let Some(id) = pick(&marks, p, |_| true) {
            let e = &g.entities[&id];
            let def_id = e.catalog_id.clone().unwrap_or_default();
            let double = m
                .world
                .last_click
                .as_ref()
                .is_some_and(|(t, d)| t.elapsed().as_millis() < 320 && *d == def_id);
            if double && e.owner == me && e.kind == EntityKind::Unit {
                let same: Vec<EntityId> = marks
                    .iter()
                    .filter(|mk| mine_pick(mk) && rect.contains(mk.at))
                    .filter(|mk| g.entities[&mk.id].catalog_id.as_deref() == Some(def_id.as_str()))
                    .map(|mk| mk.id)
                    .collect();
                m.sel = same;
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
    }
    let right_click = resp.clicked_by(egui::PointerButton::Secondary);
    if right_click {
        if m.mode.is_some() {
            m.mode = None;
        } else if let (Some((x, z)), Some(p)) = (m.world.ground, resp.interact_pointer_pos()) {
            let target = pick(&marks, p, |_| true);
            context(m, x, z, target);
        }
    }
    // Cursor and boarding hint.
    if m.mode.is_some() || (enemy_hover && !m.sel.is_empty()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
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

/// Building centre snapped to the 2-unit grid (`G.snapB`).
pub fn snap(size: f32, x: f32, z: f32) -> (f32, f32) {
    let cs = 2.0;
    let odd = (size as i32) % 2 == 1;
    let f = |v: f32| {
        if odd {
            (v / cs).floor() * cs + cs / 2.0
        } else {
            (v / cs).round() * cs
        }
    };
    (f(x), f(z))
}

fn milli(v: f32) -> i32 {
    (v * 1000.0).round() as i32
}

fn click_mode(m: &mut Match, mode: Mode, x: f32, z: f32, target: Option<EntityId>, shift: bool) {
    let units: Vec<EntityId> = own_units(m);
    match mode {
        Mode::Place { def, builders } => {
            let s = cat::cat().building(&def).map_or(2.0, |d| cat::n(d, "size")) as f32;
            let (sx, sz) = snap(s, x, z);
            let ok = m.submit(Command::Construct {
                builders,
                building_id: def,
                x: milli(sx),
                z: milli(sz),
            });
            if ok && !shift {
                m.mode = None;
            }
        }
        Mode::Power(id) => {
            m.submit(Command::ActivatePower { power_id: id, x: milli(x), z: milli(z) });
            m.mode = None;
        }
        Mode::Guard => {
            m.submit(Command::Guard { ids: units, x: milli(x), z: milli(z), radius: 30_000 });
            m.ping(milli(x), milli(z), theme::hex(0x66ff99));
            m.mode = None;
        }
        Mode::AttackMove => {
            let enemy = target.filter(|t| is_enemy(m, *t));
            if let Some(t) = enemy {
                m.submit(Command::Attack { ids: units, target: t });
            } else {
                m.submit(Command::AttackMove { ids: units, x: milli(x), z: milli(z) });
            }
            m.ping(milli(x), milli(z), theme::hex(0xff9944));
            m.mode = None;
        }
    }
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
        // Buildings: no rally points in the port yet.
        return;
    }
    let t = target.and_then(|id| g.entities.get(&id));
    if let Some(t) = t {
        if g.players[t.owner].team != m.team() {
            let (tx, tz) = (t.x, t.z);
            let tid = t.id;
            m.submit(Command::Attack { ids, target: tid });
            m.ping(tx, tz, theme::hex(0xff5544));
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
        let cap: Vec<EntityId> = units
            .iter()
            .filter(|e| cat::def_of(e).is_some_and(|d| d["capt"].as_bool() == Some(true)))
            .map(|e| e.id)
            .collect();
        if !cap.is_empty() {
            let (oid, ox, oz) = (o.id, o.x, o.z);
            m.submit(Command::Capture { ids: cap, objective: oid });
            m.ping(ox, oz, Color32::WHITE);
            return;
        }
    }
    if let Some(t) = t {
        if t.owner == me {
            let carrier = t.id;
            let fits: Vec<EntityId> = units.iter().filter(|u| u.id != carrier && g.can_enter(u, t)).map(|u| u.id).collect();
            if !fits.is_empty() {
                let (tx, tz) = (t.x, t.z);
                m.submit(Command::Enter { ids: fits, target: carrier });
                m.ping(tx, tz, theme::hex(0x6fc3ff));
                return;
            }
            if t.kind == EntityKind::Building {
                let builders: Vec<EntityId> = units.iter().filter(|u| cat::role_of(u) == "builder").map(|u| u.id).collect();
                if !builders.is_empty() && (t.construction.is_some() || t.hp < t.spec.hp) {
                    let (tx, tz, tid) = (t.x, t.z, t.id);
                    m.submit(Command::Work { builders, building: tid });
                    m.ping(tx, tz, theme::hex(0x6fc3ff));
                    return;
                }
                let haulers: Vec<EntityId> = units.iter().filter(|u| cat::role_of(u) == "hauler").map(|u| u.id).collect();
                let role = cat::role_of(t);
                if !haulers.is_empty() && (role == "depot" || role == "hq") {
                    m.submit(Command::Haul { ids: haulers, pile: None });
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
    m.submit(Command::Move { ids, x: mx, z: mz });
    m.ping(mx, mz, theme::hex(0x66ff99));
    let _ = MsgKind::Info;
}

/// Terrain vertices: colour from the minimap picture, light from the slope,
/// darkened by fog for `team` (None shows everything).
fn terrain_mesh(g: &Game, mini: Option<&[u8]>, team: Option<u8>) -> Option<(Vec<view3d::TerrainVertex>, u32)> {
    let t = g.terrain.as_ref()?;
    let n = t.n as i32;
    let side = (n + 1) as u32;
    let half = t.half_extent_milli;
    let cell = half * 2 / n;
    let h = |x: i32, z: i32| t.height_at(x.clamp(-half, half), z.clamp(-half, half)) as f32;
    let mut out = Vec::with_capacity((side * side) as usize);
    let fog = g.fog;
    for cz in 0..=n {
        for cx in 0..=n {
            let x = -half + cx * cell;
            let z = -half + cz * cell;
            let y = h(x, z);
            let dx = h(x + cell, z) - h(x - cell, z);
            let dz = h(x, z + cell) - h(x, z - cell);
            let normal = Vec3::new(-dx, 2.0 * cell as f32 / 1000.0, -dz).normalize();
            let light = 0.62 + 0.5 * normal.dot(Vec3::new(-0.45, 1.0, -0.3).normalize()).max(0.0);
            let base = mini
                .and_then(|px| {
                    let (ix, iz) = (cx.min(n - 1) as usize, cz.min(n - 1) as usize);
                    let i = (iz * t.n + ix) * 3;
                    px.get(i..i + 3).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0])
                })
                .unwrap_or([0.6, 0.55, 0.45]);
            let f = match team {
                Some(tm) if fog => {
                    if g.sees_point(tm, x, z) {
                        1.0
                    } else if g.explored(tm, x, z) {
                        0.45
                    } else {
                        0.12
                    }
                }
                _ => 1.0,
            };
            let k = light * f * 0.85;
            out.push(view3d::TerrainVertex {
                pos: [x as f32 / 1000.0, y, z as f32 / 1000.0],
                color: [base[0] * k, base[1] * k, base[2] * k],
            });
        }
    }
    Some((out, side))
}
