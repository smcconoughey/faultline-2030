//! Developer hook for pictures of the match screen as a player has it.
//! FL_HUD=<scene>;<scene>... with FL_PLAY, FL_SKIP and FL_FILM: a bot plays your
//! seat until FL_SKIP is over, then each saved frame shows the next scene.
//! A scene is words joined by `+`: `b:<role>` selects that building, `army`,
//! `all`, `air`, `idle`, `hq` do what their buttons do, `one` picks a single
//! unit, `power` aims a ready power, `place:<role>` places a building,
//! `none` clears, `mouse:<x>,<y>` rests the mouse there, `click:<x>,<y>` clicks
//! (`twice:` two times, `right:` with the right button), `keep` leaves the selection as it was, `at:<x>,<z>[,<dist>]` moves the camera.
//! `make[:<n>]` presses the first buttons of the selected building, `fold` folds the console.
//! `run:<secs>` plays on that long and `until:<what>[,<secs>]` until it happens, with the
//! camera there: `site`, `units`, `capture`, `taken`, `contested`, `hit`, `fight`, `end`, `guns` (a heavy
//! battery fires), `mine` (yours does). `battery` clicks the nearest one. `bot` leaves the
//! bot in your seat while the frames run, `end:win` or `end:lose` calls the match.
//! `over:<yours|free|theirs|contested>` looks at such a site with the mouse on it (a
//! 1920x1080 window), `free`, `yours`, `theirs` there too but without the mouse, `hurt` at
//! a damaged building and `foe` at the most enemies in sight; `hold:<landpad|battery>[,<seat>]` hands you
//! (or that seat) the nearest one and looks there; `zoom:<dist>`, `turn:<radians>`; `right` without a place clicks where the mouse is.
//! To play by hand: `wait:<secs>` goes on without the bot, `sel:<unit>[,<n>]` selects your
//! nearest ones, `on:<unit or role>` looks at the nearest and rests the mouse on it, `on:house` on an
//! empty town building, `on:held` on one of theirs with men in it, `enemy:<unit>,<x>,<z>` puts one of theirs down and `inside:<unit>` puts one in the
//! nearest empty house, `theirs_at:<unit>,<role>` sends theirs of that kind at your building,
//! `raided:<power>` is that power used on your headquarters, `key:<name>` presses a key, `press` clicks where the mouse is.
use crate::{cat, hud, Ended, Match, Mode};
use eframe::egui;
use faultline_core::EntityKind;
use std::sync::{Mutex, OnceLock};

static MOUSE: Mutex<Option<egui::Pos2>> = Mutex::new(None);
/// Frames until the last click, and how many clicks.
static CLICK: Mutex<(u8, u8)> = Mutex::new((0, 0));
static KEY: Mutex<Option<egui::Key>> = Mutex::new(None);
static BUTTON: Mutex<egui::PointerButton> = Mutex::new(egui::PointerButton::Primary);

fn scenes() -> &'static [String] {
    static S: OnceLock<Vec<String>> = OnceLock::new();
    S.get_or_init(|| std::env::var("FL_HUD").map(|v| v.split(';').map(str::to_owned).collect()).unwrap_or_default())
}

/// Runs the opening with a bot in your seat, unless there is no FL_HUD.
pub fn skip(m: &mut Match, secs: u32) -> bool {
    if scenes().is_empty() || m.spectate {
        return false;
    }
    let tps = faultline_core::TICKS_PER_SECOND;
    let was = m.seats[m.me].ai.replace(2);
    m.fast_forward(secs.saturating_sub(66) * tps);
    for _ in 0..secs.saturating_sub(6).min(60) {
        m.fast_forward(tps);
        hud::note_income(m);
    }
    // Only the last seconds' messages are still up at this point.
    m.msgs.clear();
    m.hud.anns.clear();
    m.fast_forward(secs.min(6) * tps);
    m.seats[m.me].ai = was;
    // Or the rules go on taking your seat for a bot's.
    let me = m.me;
    m.src.game_mut().bots.remove(&me);
    if secs > 0 {
        m.brief = None;
        m.hud.opening_said = true;
    }
    true
}

pub fn mouse(raw: &mut egui::RawInput) {
    if let Some(key) = KEY.lock().unwrap().take() {
        // Let go again, or the next press of the same key counts as a repeat.
        for pressed in [true, false] {
            raw.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() });
        }
    }
    if let Some(p) = *MOUSE.lock().unwrap() {
        raw.events.push(egui::Event::PointerMoved(p));
        let mut click = CLICK.lock().unwrap();
        if click.0 > 0 && click.0 <= click.1 {
            // Both in one frame: egui takes no press over 0.8 s for a click, and
            // a frame can last longer on the software renderer.
            for pressed in [true, false] {
                raw.events.push(egui::Event::PointerButton { pos: p, button: *BUTTON.lock().unwrap(), pressed, modifiers: Default::default() });
            }
        }
        click.0 = click.0.saturating_sub(1);
    }
}

/// A frame can take seconds here: what was said since the scene began stays up.
pub fn hold(m: &mut Match) {
    if scenes().is_empty() {
        return;
    }
    let now = std::time::Instant::now();
    for msg in &mut m.msgs {
        if msg.tally.is_empty() {
            msg.at = now;
        }
    }
}

/// What the panels hide of the battle, counted in squares of two points.
fn covered(panels: &[egui::Rect]) -> f32 {
    let mut seen = std::collections::HashSet::new();
    for r in panels {
        for y in (r.top().max(0.0) / 2.0) as i32..(r.bottom() / 2.0) as i32 {
            seen.extend(((r.left().max(0.0) / 2.0) as i32..(r.right() / 2.0) as i32).map(|x| (x, y)));
        }
    }
    seen.len() as f32 * 4.0
}

pub fn show(m: &mut Match, k: usize) {
    if k > 0 && k <= scenes().len() {
        let g = m.game();
        let queue: usize = m.sel.iter().filter_map(|id| g.entities.get(id)).map(|e| e.production.len()).sum();
        let own = g.entities.values().filter(|e| e.owner == m.me && e.kind == EntityKind::Building).count();
        let orders: Vec<_> = m.sel.iter().filter_map(|id| g.entities.get(id)).take(4).map(|e| &e.order).collect();
        eprintln!("FL_HUD orders: {orders:?}");
        let state = format!("{} selected, {queue} queued, {own} buildings, ${}, camera {:.0},{:.0}, mode {:?}", m.sel.len(), g.players[m.me].credits, m.cam.x, m.cam.z, m.mode);
        eprintln!("FL_HUD after {}: {state}", scenes()[k - 1]);
        eprintln!("FL_HUD panels: {:.0} square points", covered(&m.hud.panels));
        let said: Vec<&str> = m.msgs.iter().map(|m| m.text.as_str()).collect();
        eprintln!("FL_HUD said: {said:?}");
    }
    let Some(scene) = scenes().get(k) else { return };
    if !scene.contains("keep") {
        m.msgs.clear();
    }
    if !scene.contains("keep") {
        m.mode = None;
        m.sel.clear();
    }
    let me = m.me;
    m.seats[me].ai = scene.split('+').any(|w| w == "bot").then_some(2);
    if !scene.contains("right") {
        *MOUSE.lock().unwrap() = Some(egui::pos2(960.0, 470.0));
    }
    for w in scene.split('+') {
        let (w, arg) = w.split_once(':').unwrap_or((w, ""));
        let n: Vec<f32> = arg.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        match w {
            "none" | "keep" | "bot" | "" => {}
            "run" => play_on(m, n.first().map_or(0, |s| *s as u32), |_, _| None),
            "until" => {
                let (what, secs) = arg.split_once(',').unwrap_or((arg, "600"));
                play_on(m, secs.parse().unwrap_or(600), |m, warned| happening(m, what, warned));
            }
            "end" => m.ended = Some(Ended { win: arg != "lose", can_watch: false, at: std::time::Instant::now() }),
            "at" => {
                if let &[x, z, ..] = &n[..] {
                    (m.cam.x, m.cam.z) = (x, z);
                }
                m.cam.dist = n.get(2).copied().unwrap_or(m.cam.dist);
            }
            "zoom" => m.cam.dist = n.first().copied().unwrap_or(m.cam.dist),
            "turn" => m.cam.yaw = n.first().copied().unwrap_or(m.cam.yaw),
            "battery" => {
                let g = m.game();
                let far = |o: &&faultline_core::Objective| (f64::from(o.x) / 1000.0 - f64::from(m.cam.x)).hypot(f64::from(o.z) / 1000.0 - f64::from(m.cam.z)) as i64;
                m.world.site = g.objectives.iter().filter(|o| o.guns.is_some()).min_by_key(far).map(|o| o.id);
                m.sel.clear();
            }
            "hurt" | "foe" => {
                let g = m.game();
                let seen = |e: &&faultline_core::Entity| g.sees(m.team(), e);
                let foes: Vec<_> = g.entities.values().filter(|e| e.owner != m.me && e.kind == EntityKind::Unit && e.spec.damage > 0 && !faultline_core::airborne(e)).filter(seen).collect();
                let by = |x: i32, z: i32| foes.iter().filter(|e| (i64::from(e.x - x)).pow(2) + (i64::from(e.z - z)).pow(2) < 40_000i64.pow(2)).count();
                let at = if w == "foe" {
                    foes.iter().max_by_key(|e| by(e.x, e.z)).map(|e| (e.x, e.z))
                } else {
                    let worn = |e: &&faultline_core::Entity| e.kind == EntityKind::Building && e.construction.is_none() && e.spec.hp > 400 && e.hp * 20 < e.spec.hp * 13;
                    g.entities.values().filter(worn).filter(seen).min_by_key(|e| e.hp * 100 / e.spec.hp.max(1)).map(|e| (e.x, e.z))
                };
                eprintln!("FL_HUD: {w} at {at:?}");
                if let Some((x, z)) = at {
                    look(m, x, z);
                }
            }
            "over" | "free" | "yours" | "theirs" => {
                let g = m.game();
                let is = |o: &&faultline_core::Objective| match (if w == "over" { arg } else { w }, o.owner) {
                    ("contested", p) => p == Some(m.me) && g.vp.contested.contains(&o.id),
                    ("free", p) => p.is_none(),
                    ("yours", p) => p == Some(m.me),
                    (_, p) => p.is_some_and(|p| p != m.me),
                };
                let near = |o: &&faultline_core::Objective| (f64::from(o.x) / 1000.0 - f64::from(m.cam.x)).hypot(f64::from(o.z) / 1000.0 - f64::from(m.cam.z)) as i64;
                if let Some((x, z)) = g.objectives.iter().filter(is).min_by_key(near).map(|o| (o.x, o.z)) {
                    look(m, x, z);
                    if w == "over" {
                        *MOUSE.lock().unwrap() = Some(egui::pos2(800.0, 450.0));
                    }
                }
            }
            "hold" => {
                let (arg, seat) = arg.split_once(',').unwrap_or((arg, ""));
                let (me, cam) = (seat.parse().unwrap_or(m.me), (m.cam.x, m.cam.z));
                let near = |o: &faultline_core::Objective| (o.x as f32 / 1000.0 - cam.0).hypot(o.z as f32 / 1000.0 - cam.1) as i64;
                let at = m.src.game_mut().objectives.iter_mut().filter(|o| o.kind.id() == arg).min_by_key(|o| near(o)).map(|o| {
                    o.owner = Some(me);
                    (o.x, o.z)
                });
                if let Some((x, z)) = at {
                    look(m, x, z);
                }
            }
            "wait" => {
                m.fast_forward((n.first().copied().unwrap_or(1.0) * faultline_core::TICKS_PER_SECOND as f32) as u32);
                m.world.views.clear();
            }
            "key" => *KEY.lock().unwrap() = egui::Key::from_name(arg),
            "press" => {
                *BUTTON.lock().unwrap() = egui::PointerButton::Primary;
                *CLICK.lock().unwrap() = (3, 1);
            }
            "sel" => {
                let (unit, n) = arg.split_once(',').unwrap_or((arg, "1"));
                let mut own: Vec<_> = near(m, |e| e.owner == me && e.kind == EntityKind::Unit && e.catalog_id.as_deref() == Some(unit));
                own.truncate(n.parse().unwrap_or(1));
                m.sel.extend(own);
            }
            "on" => {
                let g = m.game();
                let house = (arg == "house").then(|| vacant(m)).flatten();
                let named = |e: &faultline_core::Entity| e.catalog_id.as_deref() == Some(arg) || e.owner != me && e.kind == EntityKind::Building && (cat::role_of(e) == arg || arg == "held" && !g.occupants(e).is_empty());
                let e = house.or_else(|| near(m, named).first().and_then(|id| m.game().entities.get(id)).map(|e| (e.x, e.z, cat::def_of(e).map_or(0.0, |d| cat::n(d, "alt")) as f32)));
                if let Some((x, z, alt)) = e {
                    look(m, x, z);
                    let y = crate::world::ground(m.game(), m.cam.x, m.cam.z);
                    m.cam.y = y;
                    if let Some(rect) = m.world.rect {
                        let cam = crate::view3d::Camera::orbit(rect, glam::Vec3::new(m.cam.x, y, m.cam.z), m.cam.dist, m.cam.yaw, 0.98, 34.0);
                        *MOUSE.lock().unwrap() = cam.project(glam::Vec3::new(m.cam.x, y + alt + 0.8, m.cam.z));
                    }
                } else {
                    eprintln!("FL_HUD: no {arg}");
                }
            }
            "enemy" | "inside" => {
                let mut f = arg.split(',');
                let unit = f.next().unwrap_or("").to_owned();
                let mut by = || f.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let (x, z) = (((m.cam.x + by()) * 1000.0) as i32, ((m.cam.z + by()) * 1000.0) as i32);
                let house = (w == "inside").then(|| vacant(m)).flatten();
                let (x, z) = house.map_or((x, z), |h| (h.0 + 9000, h.1));
                let foe = (0..m.game().players.len()).find(|&p| m.game().players[p].team != m.team()).unwrap_or(0);
                m.src.game_mut().players[foe].credits += 3000;
                let had: Vec<_> = m.game().entities.keys().copied().collect();
                let done = m.src.game_mut().command(foe, faultline_core::Command::SpawnCatalogUnit { unit_id: unit, x, z });
                let new: Vec<_> = m.game().entities.keys().copied().filter(|id| !had.contains(id)).collect();
                let target = m.game().civ.iter().find(|s| house.is_some_and(|h| s.vacant.as_ref().is_some_and(|v| (v.x, v.z) == (h.0, h.1)))).map(|s| s.id);
                let went = target.map(|t| m.src.game_mut().command(foe, faultline_core::Command::Enter { ids: new, target: t }));
                eprintln!("FL_HUD: {arg}: {:?} {:?}", done.err(), went);
            }
            "raided" | "theirs_at" => {
                let foe = (0..m.game().players.len()).find(|&p| m.game().players[p].team != m.team()).unwrap_or(0);
                let (what, role) = arg.split_once(',').unwrap_or((arg, "hq"));
                let mine = near(m, |e| e.owner == me && e.kind == EntityKind::Building && e.construction.is_none() && cat::role_of(e) == role).first().copied();
                let Some((target, x, z)) = mine.and_then(|id| m.game().entities.get(&id)).map(|e| (e.id, e.x, e.z)) else { continue };
                let ids: Vec<_> = near(m, |e| e.owner == foe && e.catalog_id.as_deref() == Some(what));
                let g = m.src.game_mut();
                let done = if w == "raided" {
                    let p = &mut g.players[foe];
                    p.rank = p.rank.max(5);
                    p.researched_powers.insert(what.to_owned(), true);
                    p.powers.iter_mut().filter(|s| s.id == what).for_each(|s| s.left = 0);
                    g.command(foe, faultline_core::Command::ActivatePower { power_id: what.to_owned(), x, z })
                } else {
                    g.command(foe, faultline_core::Command::Attack { ids, target })
                };
                eprintln!("FL_HUD: {w} {arg}: {done:?}");
            }
            "mouse" | "click" | "twice" | "right" => {
                if let &[x, y] = &n[..] {
                    *MOUSE.lock().unwrap() = Some(egui::pos2(x, y));
                }
                if n.len() == 2 || w == "right" {
                    *BUTTON.lock().unwrap() = if w == "right" { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
                    *CLICK.lock().unwrap() = match w {
                        "click" | "right" => (3, 1),
                        "twice" => (3, 2),
                        _ => (0, 0),
                    };
                }
            }
            "b" => {
                let at = m.game().entities.values().find(|e| e.owner == m.me && e.kind == EntityKind::Building && e.construction.is_none() && cat::role_of(e) == arg).map(|e| (e.id, e.x, e.z));
                if let Some((id, x, z)) = at {
                    m.sel = vec![id];
                    look(m, x, z);
                } else {
                    eprintln!("FL_HUD: no {arg}");
                }
            }
            // One of those by the middle of the picture: `put:c_apache,-8,4`.
            "put" => {
                let mut f = arg.split(',');
                let unit = f.next().unwrap_or("").to_owned();
                let mut by = || f.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let (x, z) = (((m.cam.x + by()) * 1000.0) as i32, ((m.cam.z + by()) * 1000.0) as i32);
                m.src.game_mut().players[me].credits += 3000;
                if let Err(e) = m.src.game_mut().command(me, faultline_core::Command::SpawnCatalogUnit { unit_id: unit, x, z }) {
                    eprintln!("FL_HUD: {arg}: {e:?}");
                }
            }
            // One of your buildings part done with a builder at it, sold, or shot down.
            "part" | "sell" | "raze" => {
                let (role, pct) = arg.split_once(',').unwrap_or((arg, "60"));
                let (me, pct) = (m.me, pct.parse().unwrap_or(60));
                let g = m.src.game_mut();
                let at = g.entities.values().find(|e| e.owner == me && e.kind == EntityKind::Building && cat::role_of(e) == role).map(|e| (e.id, e.x, e.z));
                let Some((id, x, z)) = at else {
                    eprintln!("FL_HUD: no {role}");
                    continue;
                };
                let crew = g.entities.values().find(|e| e.owner == me && e.kind == EntityKind::Unit && cat::role_of(e) == "builder").map(|e| e.id);
                if w == "sell" {
                    g.command(me, faultline_core::Command::Sell { building: id }).ok();
                } else if let Some(e) = g.entities.get_mut(&id) {
                    if w == "raze" {
                        e.hp = 0;
                    } else {
                        e.construction = Some(faultline_core::sim::Construction { ticks_done: pct * 30, ticks_required: 3000, cost_paid: 0, rough: false });
                        let r = cat::def_of(e).map_or(4.0, |d| cat::halves(d).1) as i32 * 1000 + 2200;
                        if let Some(b) = crew.and_then(|b| g.entities.get_mut(&b)) {
                            (b.x, b.z, b.order) = (x + 1500, z + r, faultline_core::Order::Build { target: id });
                        }
                    }
                }
                look(m, x, z);
            }
            // What is selected has fought, or works on an upgrade.
            // A finished building of that role, half shot up, where the camera looks,
            // the pointer on it.
            "shot" => {
                let g = m.game();
                let def = cat::bld_for(g, me, arg).map(|d| cat::s(d, "id").to_owned());
                let by = g.entities.values().find(|e| e.owner == me && cat::role_of(e) == "builder").map(|e| (e.id, e.order.clone()));
                let (Some(def), Some((by, was))) = (def, by) else { continue };
                let cam = (m.cam.x, m.cam.z);
                let g = m.src.game_mut();
                g.players[me].credits += 5000;
                // The nearest free spot round there.
                let spot = (0..160).map(|k| (k as f32 * 2.4, 12.0 + k as f32 * 0.4)).map(|(a, r)| ((cam.0 + a.cos() * r).round(), (cam.1 + a.sin() * r).round())).find(|&(x, z)| {
                    let (x, z) = (x as i32 * 1000, z as i32 * 1000);
                    g.command(me, faultline_core::Command::Construct { builders: vec![by], building_id: def.clone(), x, z, rot: 0 }).is_ok()
                });
                if let (Some(spot), Some(id)) = (spot, g.entities.keys().max().copied()) {
                    eprintln!("FL_HUD: {arg} is {id}, at {spot:?}");
                    g.entities.get_mut(&by).unwrap().order = was;
                    let e = g.entities.get_mut(&id).unwrap();
                    e.construction = None;
                    e.hp = e.spec.hp / 2;
                    look(m, spot.0 as i32 * 1000, spot.1 as i32 * 1000);
                    *MOUSE.lock().unwrap() = m.world.rect.map(|r| r.center());
                }
            }
            // `bridge:0,down,label`: that bridge fallen, `hurt` or as it is, the pointer on
            // its deck, on its `label` or on the `water` below. `bank:c_dozer,0,1`:
            // one of yours at one end of it.
            "bridge" => {
                let mut f = arg.split(',');
                let i: usize = f.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                let (how, on) = (f.next().unwrap_or("").to_owned(), f.next().unwrap_or("deck").to_owned());
                if i >= m.game().bridges.len() {
                    eprintln!("FL_HUD: no {arg}");
                    continue;
                }
                let (bank, _) = banks(m.game(), i);
                let g = m.src.game_mut();
                if how == "down" && !g.bridges[i].down {
                    g.players[me].credits += 3000;
                    let gun = faultline_core::Command::SpawnCatalogUnit { unit_id: "c_paladin".into(), x: bank.0, z: bank.1 };
                    if g.command(me, gun).is_ok() {
                        let id = g.entities.keys().max().copied().unwrap_or(0);
                        g.bridges[i].hp = 1;
                        g.command(me, faultline_core::Command::Bridge { ids: vec![id], bridge: i as u32, repair: false }).ok();
                        m.fast_forward(4 * faultline_core::TICKS_PER_SECOND);
                        m.src.game_mut().entities.remove(&id);
                        m.world.views.clear();
                    }
                } else if how == "hurt" {
                    g.bridges[i].hp = g.bridges[i].max_hp / 2;
                    g.bridges[i].paid = g.bridges[i].hp;
                }
                let b = &m.game().bridges[i];
                eprintln!("FL_HUD: bridge {i} at {:?}, down {}, {}/{}", b.at, b.down, b.hp, b.max_hp);
                look(m, b.at.0, b.at.1);
                if let Some(rect) = m.world.rect {
                    let y = crate::world::ground(m.game(), m.cam.x, m.cam.z);
                    let up = match on.as_str() {
                        "water" => y,
                        "label" => crate::world::deck_top(m.cam.x, m.cam.z) + 3.2,
                        _ => crate::world::deck_top(m.cam.x, m.cam.z),
                    };
                    m.cam.y = y;
                    let cam = crate::view3d::Camera::orbit(rect, glam::Vec3::new(m.cam.x, y, m.cam.z), m.cam.dist, m.cam.yaw, 0.98, 34.0);
                    *MOUSE.lock().unwrap() = cam.project(glam::Vec3::new(m.cam.x, up, m.cam.z));
                }
            }
            "health" => {
                for e in m.game().entities.values().filter(|e| e.owner == me && cat::role_of(e) == arg) {
                    eprintln!("FL_HUD: {arg} {} has {} of {}", e.id, e.hp, e.spec.hp);
                }
            }
            "money" => m.src.game_mut().players[me].credits = n.first().map_or(0, |n| *n as i32),
            "bank" => {
                let mut f = arg.split(',');
                let unit = f.next().unwrap_or("").to_owned();
                let mut by = || f.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let (i, end) = (by(), by());
                let ends = banks(m.game(), i);
                let (x, z) = if end == 0 { ends.0 } else { ends.1 };
                let g = m.src.game_mut();
                g.players[me].credits += 3000;
                let done = g.command(me, faultline_core::Command::SpawnCatalogUnit { unit_id: unit, x, z });
                eprintln!("FL_HUD: {arg} at {x},{z}: {done:?}");
            }
            "vet" | "study" => {
                for id in m.sel.clone() {
                    let Some(e) = m.src.game_mut().entities.get_mut(&id) else { continue };
                    if w == "vet" {
                        (e.vet, e.kills) = (n.first().map_or(1, |n| *n as u8), 12);
                    } else {
                        e.research = Some(faultline_core::sim::Research { id: arg.to_owned(), upgrade: true, ticks_left: 550, ticks_total: 1000 });
                    }
                }
            }
            "make" => hud::make(m, n.first().map_or(2, |n| *n as usize)),
            "fold" => m.hud.folded = !m.hud.folded,
            "power" => {
                let me = m.me;
                let g = m.src.game_mut();
                let p = &mut g.players[me];
                p.rank = p.rank.max(5);
                let Some(s) = p.powers.iter_mut().find(|s| arg.is_empty() || s.id == arg) else { continue };
                s.left = 0;
                let id = s.id.clone();
                p.researched_powers.insert(id.clone(), true);
                hud::arm_power(m, &id);
            }
            "place" => {
                let def = cat::bld_for(m.game(), m.me, arg).or_else(|| cat::cat().building(arg)).map(|d| cat::s(d, "id").to_owned());
                if let Some(def) = def {
                    m.mode = Some(Mode::Place { def, builders: m.sel.clone() });
                }
            }
            what => {
                hud::quick(m, if what == "one" { "army" } else { what });
                if what == "one" {
                    m.sel.truncate(1);
                }
                let at = m.sel.get(m.sel.len() / 2).and_then(|id| m.game().entities.get(id)).map(|e| (e.x, e.z));
                if let Some((x, z)) = at {
                    look(m, x, z);
                }
            }
        }
    }
}

/// Those that `is` true of, the nearest to the middle of the picture first.
fn near(m: &Match, is: impl Fn(&faultline_core::Entity) -> bool) -> Vec<faultline_core::EntityId> {
    let far = |e: &faultline_core::Entity| ((e.x as f32 / 1000.0 - m.cam.x).hypot(e.z as f32 / 1000.0 - m.cam.z) * 1000.0) as i64;
    let mut all: Vec<_> = m.game().entities.values().filter(|e| e.inside.is_none() && is(e)).map(|e| (far(e), e.id)).collect();
    all.sort();
    all.into_iter().map(|e| e.1).collect()
}

/// The nearest empty town building that men can hold.
fn vacant(m: &Match) -> Option<(i32, i32, f32)> {
    let g = m.game();
    let far = |e: &faultline_core::Entity| ((e.x as f32 / 1000.0 - m.cam.x).hypot(e.z as f32 / 1000.0 - m.cam.z) * 1000.0) as i64;
    g.civ.iter().filter_map(|s| s.vacant.as_deref()).filter(|v| g.seats(v) > 0).min_by_key(|v| far(v)).map(|v| (v.x, v.z, 2.0))
}

/// Open ground a little way off both ends of a bridge.
fn banks(g: &faultline_core::Game, i: usize) -> ((i32, i32), (i32, i32)) {
    let (Some(b), Some(t)) = (g.bridges.get(i), g.terrain.as_ref()) else { return ((0, 0), (0, 0)) };
    let n = t.n as i32;
    let xs = || b.cells.iter().map(|&c| c as i32 % n);
    let zs = || b.cells.iter().map(|&c| c as i32 / n);
    let (x0, x1, z0, z1) = (xs().min().unwrap_or(0), xs().max().unwrap_or(0), zs().min().unwrap_or(0), zs().max().unwrap_or(0));
    let along = if x1 - x0 >= z1 - z0 { (1, 0) } else { (0, 1) };
    let mid = ((x0 + x1) / 2, (z0 + z1) / 2);
    let go = |s: i32| {
        let open = |k: i32| {
            let (x, z) = (mid.0 + along.0 * s * k, mid.1 + along.1 * s * k);
            (t.walkable_cell(x, z, false) && !t.bridge_cell(x, z)).then_some((x, z))
        };
        let first = (1..n).find(|&k| open(k).is_some()).unwrap_or(0);
        let far = (first..first + 6).take_while(|&k| open(k).is_some()).last().unwrap_or(first);
        t.cell_center(mid.0 + along.0 * s * far, mid.1 + along.1 * s * far)
    };
    (go(-1), go(1))
}

fn look(m: &mut Match, x: i32, z: i32) {
    (m.cam.x, m.cam.z) = (x as f32 / 1000.0, z as f32 / 1000.0);
}

/// Plays on with a bot in your seat until `stop` names a place, and looks there.
fn play_on(m: &mut Match, secs: u32, stop: impl Fn(&Match, Option<u64>) -> Option<(i32, i32)>) {
    let me = m.me;
    let (was, warned) = (m.seats[me].ai.replace(2), m.warned);
    m.msgs.clear();
    m.hud.anns.clear();
    let mut at = None;
    for _ in 0..secs {
        at = stop(m, warned);
        if at.is_some() || m.ended.is_some() {
            break;
        }
        m.fast_forward(faultline_core::TICKS_PER_SECOND);
        hud::note_income(m);
    }
    m.seats[me].ai = was;
    m.world.views.clear();
    eprintln!("FL_HUD: at {} looking {at:?}, ended {}", crate::theme::clock(m.seconds()), m.ended.is_some());
    if let Some((x, z)) = at {
        look(m, x, z);
    }
}

fn happening(m: &Match, what: &str, warned: Option<u64>) -> Option<(i32, i32)> {
    let g = m.game();
    let site = |f: &dyn Fn(&faultline_core::Objective) -> bool| g.objectives.iter().find(|o| f(o)).map(|o| (o.x, o.z));
    match what {
        "site" => {
            let building = |e: &&faultline_core::Entity| e.owner == m.me && e.construction.as_ref().is_some_and(|c| c.ticks_done * 5 > c.ticks_required * 2);
            g.entities.values().find(building).map(|e| (e.x, e.z))
        }
        // The first few that can fight.
        "units" => {
            let mut army = g.entities.values().filter(|e| e.owner == m.me && e.kind == EntityKind::Unit && e.spec.damage > 0);
            army.clone().nth(5).and(army.next()).map(|e| (e.x, e.z))
        }
        "capture" => site(&|o| o.capture_by == Some(m.me) && o.capture_ticks * 3 > o.capture_ticks_required),
        "taken" => site(&|o| o.owner == Some(m.me)),
        // A heavy battery in the middle of a salvo, and one of your own.
        "guns" => site(&|o| o.guns.as_ref().is_some_and(|n| n.salvo > 0)),
        "mine" => site(&|o| o.owner == Some(m.me) && o.guns.as_ref().is_some_and(|n| n.salvo > 0)),
        "contested" => site(&|o| o.owner == Some(m.me) && g.vp.contested.contains(&o.id)),
        "hit" => (m.warned != warned).then_some(m.alert_at).flatten().map(|(x, z)| ((x * 1000.0) as i32, (z * 1000.0) as i32)),
        // Where the most of both sides stand close together.
        "fight" => {
            let army: Vec<_> = g.entities.values().filter(|e| e.kind == EntityKind::Unit && e.spec.damage > 0).collect();
            let near = |x: i32, z: i32, mine: bool| {
                army.iter().filter(|e| (e.owner == m.me) == mine && (i64::from(e.x - x)).pow(2) + (i64::from(e.z - z)).pow(2) < 40_000i64.pow(2)).count()
            };
            let best = army.iter().filter(|e| e.owner == m.me).max_by_key(|e| near(e.x, e.z, true).min(near(e.x, e.z, false)))?;
            (near(best.x, best.z, true).min(near(best.x, best.z, false)) >= 8).then_some((best.x, best.z))
        }
        _ => None,
    }
}
