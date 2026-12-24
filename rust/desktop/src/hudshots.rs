//! Developer hook for pictures of the match screen as a player has it.
//! FL_HUD=<scene>;<scene>... with FL_PLAY, FL_SKIP and FL_FILM: a bot plays your
//! seat until FL_SKIP is over, then each saved frame shows the next scene.
//! A scene is words joined by `+`: `b:<role>` selects that building, `army`,
//! `all`, `air`, `idle`, `hq` do what their buttons do, `one` picks a single
//! unit, `power` aims a ready power, `place:<role>` places a building,
//! `none` clears, `mouse:<x>,<y>` rests the mouse there, `click:<x>,<y>` clicks
//! (`twice:` two times), `keep` leaves the selection as it was, `at:<x>,<z>[,<dist>]` moves the camera.
use crate::{cat, hud, Match, Mode};
use eframe::egui;
use faultline_core::EntityKind;
use std::sync::{Mutex, OnceLock};

static MOUSE: Mutex<Option<egui::Pos2>> = Mutex::new(None);
/// Frames until the last click, and how many clicks.
static CLICK: Mutex<(u8, u8)> = Mutex::new((0, 0));

fn scenes() -> &'static [String] {
    static S: OnceLock<Vec<String>> = OnceLock::new();
    S.get_or_init(|| std::env::var("FL_HUD").map(|v| v.split(';').map(str::to_owned).collect()).unwrap_or_default())
}

/// Runs the opening with a bot in your seat; true when FL_HUD is set.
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
    if secs > 0 {
        m.brief = None;
        m.hud.opening_said = true;
    }
    show(m, 0);
    true
}

pub fn mouse(raw: &mut egui::RawInput) {
    if let Some(p) = *MOUSE.lock().unwrap() {
        raw.events.push(egui::Event::PointerMoved(p));
        let mut click = CLICK.lock().unwrap();
        if click.0 > 0 && click.0 <= click.1 {
            // Both in one frame: egui takes no press over 0.8 s for a click, and
            // a frame can last longer on the software renderer.
            for pressed in [true, false] {
                raw.events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            }
        }
        click.0 = click.0.saturating_sub(1);
    }
}

pub fn show(m: &mut Match, k: usize) {
    if k > 0 && k <= scenes().len() {
        let g = m.game();
        let queue: usize = m.sel.iter().filter_map(|id| g.entities.get(id)).map(|e| e.production.len()).sum();
        let own = g.entities.values().filter(|e| e.owner == m.me && e.kind == EntityKind::Building).count();
        let state = format!("{} selected, {queue} queued, {own} buildings, ${}, camera {:.0},{:.0}, mode {:?}", m.sel.len(), g.players[m.me].credits, m.cam.x, m.cam.z, m.mode);
        eprintln!("FL_HUD after {}: {state}", scenes()[k - 1]);
    }
    let Some(scene) = scenes().get(k) else { return };
    if !scene.contains("keep") {
        m.mode = None;
        m.sel.clear();
    }
    *MOUSE.lock().unwrap() = Some(egui::pos2(960.0, 470.0));
    for w in scene.split('+') {
        let (w, arg) = w.split_once(':').unwrap_or((w, ""));
        let n: Vec<f32> = arg.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        match w {
            "none" | "keep" | "" => {}
            "at" => {
                if let &[x, z, ..] = &n[..] {
                    (m.cam.x, m.cam.z) = (x, z);
                }
                m.cam.dist = n.get(2).copied().unwrap_or(m.cam.dist);
            }
            "mouse" | "click" | "twice" => {
                if let &[x, y] = &n[..] {
                    *MOUSE.lock().unwrap() = Some(egui::pos2(x, y));
                    *CLICK.lock().unwrap() = match w {
                        "click" => (3, 1),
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
            "power" => {
                let me = m.me;
                let g = m.src.game_mut();
                let p = &mut g.players[me];
                p.rank = p.rank.max(1);
                let Some(s) = p.powers.iter_mut().find(|s| arg.is_empty() || s.id == arg) else { continue };
                s.left = 0;
                let id = s.id.clone();
                p.researched_powers.insert(id.clone(), true);
                hud::arm_power(m, &id);
            }
            "place" => {
                let def = cat::bld_for(m.game(), m.me, arg).map(|d| cat::s(d, "id").to_owned());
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

fn look(m: &mut Match, x: i32, z: i32) {
    (m.cam.x, m.cam.z) = (x as f32 / 1000.0, z as f32 / 1000.0);
}
