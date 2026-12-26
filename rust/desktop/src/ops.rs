//! What special operations have to say on screen: what a right click would do
//! with the soldiers selected, why a helicopter takes nobody else, and the
//! clocks of a night raid and of the charges set.
use crate::skin::Skin;
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{cat, world, Match, MsgKind, Overlay};
use eframe::egui::{self, pos2, Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, Vec2};
use faultline_core::sim::limp::Limp;
use faultline_core::sim::naval;
use faultline_core::sim::raid::{Raid, Stage, HOLD, REACH, WAIT};
use faultline_core::{Command, Entity, EntityId, EntityKind, Game, GameEvent, Order, UnitClass, TICKS_PER_SECOND};

const TPS: u64 = TICKS_PER_SECOND as u64;

/// A charge that is about to go off.
pub struct Charge {
    target: EntityId,
    name: String,
    at: (i32, i32),
    due: u64,
    mine: bool,
}

fn has(e: &Entity, key: &str) -> bool {
    cat::def_of(e).is_some_and(|d| cat::n(d, key) > 0.0)
}

fn sets_charges(e: &Entity) -> bool {
    cat::def_of(e).is_some_and(|d| d["c4"].is_object())
}

fn secs(ticks: u64) -> u64 {
    ticks.div_ceil(TPS)
}

fn near(e: &Entity, at: (i32, i32)) -> bool {
    f64::from(e.x - at.0).hypot(f64::from(e.z - at.1)) < REACH as f64
}

/// Why none of `units` can get into `c`; `None` if one can, or if nobody asked.
pub fn no_room(g: &Game, c: &Entity, units: &[&Entity]) -> Option<String> {
    let mut men = units.iter().filter(|u| u.id != c.id && u.spec.class != UnitClass::Aircraft && !naval::is_naval(u)).peekable();
    men.peek()?;
    if g.seats(c) == 0 || units.iter().any(|u| g.can_enter(u, c)) {
        return None;
    }
    let name = cat::def_of(c).map_or("transport", |d| cat::s(d, "name"));
    let free = g.seats(c) - g.seats_used(c);
    if free <= 0 {
        Some(format!("The {name} is full"))
    } else if men.any(|u| u.spec.class == UnitClass::Infantry) {
        None
    } else if has(c, "carry") && !has(c, "ropes") {
        Some(format!("No room for that in the {name}"))
    } else {
        Some(format!("Only soldiers fit in the {name}"))
    }
}

/// After the order to get into `c`: how many of the `n` sent stay behind.
pub fn boarding(m: &mut Match, c: EntityId, n: usize) {
    let g = m.game();
    let Some((name, free)) = g.entities.get(&c).map(|c| (cat::def_of(c).map_or("", |d| cat::s(d, "name")).to_owned(), g.seats(c) - g.seats_used(c))) else { return };
    // Someone already on his way there has a seat too.
    let sent = g.entities.values().filter(|e| e.owner == m.me && matches!(e.order, Order::Enter { target } if target == c)).count().max(n);
    if sent as i32 > free {
        m.msg(&format!("The {name} has {free} free {}: {} stay behind.", if free == 1 { "seat" } else { "seats" }, sent as i32 - free), MsgKind::Info, Some("room"));
    }
}

/// The helicopters with ropes among those selected, with men aboard.
fn laden(m: &Match, ids: &[EntityId]) -> Vec<EntityId> {
    let g = m.game();
    ids.iter().copied().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == m.me && !e.tac.raid && has(e, "ropes") && !g.occupants(e).is_empty())).collect()
}

pub fn can_rope(m: &Match) -> bool {
    !laden(m, &m.sel).is_empty()
}

/// So far soldiers are called to an empty helicopter, thousandths of a metre.
const CALL: i32 = 45_000;

/// The selected helicopters with ropes, when nobody sits in any of them.
fn empty(m: &Match) -> Vec<EntityId> {
    let g = m.game();
    let ours: Vec<&Entity> = m.sel.iter().filter_map(|id| g.entities.get(id)).filter(|e| e.owner == m.me && !e.tac.raid && has(e, "ropes")).collect();
    if ours.iter().any(|e| !g.occupants(e).is_empty()) { Vec::new() } else { ours.iter().map(|e| e.id).collect() }
}

pub fn can_load(m: &Match) -> bool {
    !empty(m).is_empty()
}

/// Soldiers into the empty helicopters selected: those selected with them, or
/// else the nearest with nothing to do. The helicopter comes to them.
pub fn load(m: &mut Match) {
    let g = m.game();
    let mut taken: Vec<EntityId> = Vec::new();
    let mut plan = Vec::new();
    for c in empty(m).iter().filter_map(|id| g.entities.get(id)) {
        let free = (g.seats(c) - g.seats_used(c)).max(0) as usize;
        let mut men: Vec<EntityId> = m.sel.iter().filter(|id| !taken.contains(id) && g.entities.get(id).is_some_and(|u| g.can_enter(u, c))).copied().take(free).collect();
        if men.is_empty() {
            men = g.men_for(c, CALL, |u| !taken.contains(&u.id));
        }
        let n = men.len() as i64;
        if n == 0 {
            continue;
        }
        let sum = men.iter().map(|id| &g.entities[id]).fold((0, 0), |s, u| (s.0 + i64::from(u.x), s.1 + i64::from(u.z)));
        let at = ((sum.0 / n) as i32, (sum.1 / n) as i32);
        let far = f64::from(c.x - at.0).hypot(f64::from(c.z - at.1)) > 6000.0;
        taken.extend(&men);
        plan.push((c.id, men, at, far));
    }
    if plan.is_empty() {
        m.msg("No soldiers free within 45 m.", MsgKind::Info, Some("load"));
        return;
    }
    for (c, ids, at, far) in plan {
        m.submit(Command::Enter { ids, target: c });
        if far {
            m.submit(Command::Move { ids: vec![c], x: at.0, z: at.1 });
        }
        m.ping(at.0, at.1, theme::hex(0x6fc3ff));
    }
}

pub fn rope_down(m: &mut Match, units: Vec<EntityId>, x: i32, z: i32) {
    let ids = laden(m, &units);
    if ids.is_empty() {
        m.msg("Nobody aboard.", MsgKind::Info, Some("ropes"));
    } else if m.submit(Command::UnloadAt { ids, x, z }) {
        m.ping(x, z, theme::sig(0x66ff99));
    }
}

/// What a right click on the thing under the pointer would do, where that is
/// more than moving or shooting.
fn hint(m: &Match) -> Option<String> {
    let mending = m.mode == Some(crate::Mode::Repair);
    if m.spectate || m.mode.is_some() && !mending || m.overlay != Overlay::None {
        return None;
    }
    if let Some(text) = crate::repairs::hint(m) {
        return Some(text);
    }
    if mending {
        return None;
    }
    let g = m.game();
    let id = m.world.hover?;
    let own = world::own_units(m);
    let units: Vec<&Entity> = own.iter().filter_map(|i| g.entities.get(i)).collect();
    if let Some(v) = g.civ_vacant(id) {
        let mut v = v.clone();
        v.owner = m.me;
        return units.iter().any(|u| g.can_enter(u, &v)).then(|| format!("Right click: move in  ·  room for {}", g.seats(&v)));
    }
    let t = g.entities.get(&id)?;
    if g.players[t.owner].team != m.team() {
        let building = t.kind == EntityKind::Building;
        if building && units.iter().any(|u| has(u, "storm")) && g.entities.values().any(|u| u.inside == Some(id)) {
            return Some("Right click: storm it and throw them out".into());
        }
        if building || t.parked || naval::is_naval(t) {
            let ready = units.iter().filter(|u| sets_charges(u)).map(|u| u.tac.c4_ready).min()?;
            if ready > g.tick {
                return Some(format!("Next charge in {} s", secs(ready - g.tick)));
            }
            // Whether those they have with them are enough.
            let each = units.iter().filter_map(|u| cat::def_of(u)).map(|d| cat::n(&d["c4"], "dmg") as i32).max().unwrap_or(1).max(1);
            let with = units.iter().filter(|u| sets_charges(u) && u.tac.c4_ready <= g.tick).count() as i32;
            let need = (t.hp + each - 1) / each;
            return Some(match with {
                _ if with >= need => "Right click: blow it up".into(),
                1 => format!("Right click: set a charge  ·  {need} bring it down"),
                _ => format!("Right click: set {with} charges  ·  {need} bring it down"),
            });
        }
        return None;
    }
    if t.owner != m.me || t.construction.is_some() {
        return None;
    }
    if units.iter().any(|u| g.can_enter(u, t)) {
        let (n, used) = (g.seats(t), g.seats_used(t));
        return Some(format!("Right click: get in  ·  {} of {n} seats free", n - used));
    }
    no_room(g, t, &units).filter(|_| t.kind == EntityKind::Unit)
}

pub fn draw_hint(p: &Painter, m: &Match, screen: Rect) {
    let Some((text, at)) = hint(m).zip(p.ctx().input(|i| i.pointer.latest_pos())) else { return };
    let t = txt(&text, font(W::Semi, 12.5), Color32::WHITE);
    let size = t.size(p.ctx()) + Vec2::new(16.0, 8.0);
    let mut r = Rect::from_min_size(at + Vec2::new(16.0, 18.0), size);
    if r.right() > screen.right() - 6.0 {
        r = r.translate(Vec2::new(-size.x - 28.0, 0.0));
    }
    p.rect_filled(r, 4.0, hexa(0x080c11e8));
    p.rect_stroke(r, 4.0, Stroke::new(1.0, theme::line()), egui::StrokeKind::Inside);
    t.paint(p, r.center(), Align2::CENTER_CENTER);
}

/// What the card of a selected unit says beside its weapon and seats.
pub fn chips(g: &Game, e: &Entity) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(c) = cat::def_of(e).map(|d| &d["c4"]).filter(|c| c.is_object()) {
        let plant = (cat::n(c, "plant") * TPS as f64) as u64;
        let at_work = e.tac.work > 0 && matches!(e.order, Order::Attack { target } if target == e.tac.work_on);
        let how = if at_work {
            format!("Setting it, {} s", secs(plant.saturating_sub(u64::from(e.tac.work))))
        } else if e.tac.c4_ready > g.tick {
            format!("Next in {} s", secs(e.tac.c4_ready - g.tick))
        } else {
            "Ready".into()
        };
        out.push(("Charge".into(), how));
    }
    if has(e, "infil") {
        let own = g.players[e.owner].team;
        let seen = g.players.iter().any(|p| p.team != own && !g.hidden(p.team, e));
        out.push(("Enemy".into(), if seen { "Sees them" } else { "Doesn't see them" }.into()));
    }
    if let Some(Limp::Away { at, .. }) = &e.tac.limp {
        let there = f64::from(e.x - at.0).hypot(f64::from(e.z - at.1)) < 8000.0;
        out.push(("Badly hit".into(), if there { "Being repaired, then back" } else { "Flying home for repairs" }.into()));
    }
    if let Some((x, z, _)) = e.tac.ashore {
        let left = f64::from(e.x - x).hypot(f64::from(e.z - z)) / f64::from(e.spec.speed_milli.max(1));
        out.push(("Rope down".into(), format!("In {} s", left.ceil())));
    }
    out
}

fn astray(k: usize) -> String {
    let men = if k == 1 { "one man".to_owned() } else { format!("{k} men") };
    format!("{men} outside the circle, click to select")
}

/// What a raid is at, and whether somebody is about to be left behind.
fn stand(g: &Game, r: &Raid) -> Option<(String, bool)> {
    let since = g.tick.saturating_sub(r.since);
    let men: Vec<&Entity> = r.team.iter().filter_map(|id| g.entities.get(id)).filter(|e| e.hp > 0).collect();
    let n = men.len();
    let there = men.iter().filter(|e| e.inside.is_none() && near(e, r.at)).count();
    let craft = r.chinook.and_then(|c| g.entities.get(&c));
    let aboard = craft.map_or(0, |c| men.iter().filter(|e| e.inside == Some(c.id)).count());
    let taken = if r.prisoner.is_some() { "Prisoner taken  ·  " } else { "" };
    Some(match r.stage {
        Stage::Called | Stage::Inbound => ("Helicopters on their way in".into(), false),
        Stage::Roping => ("The team is going down".into(), false),
        Stage::Ground | Stage::Return if n == 0 => ("The team is lost".into(), true),
        Stage::Ground | Stage::Return => {
            let left = secs(r.pickup.unwrap_or(0).saturating_sub(g.tick));
            if let Some((_, held)) = r.held {
                (format!("Holding the headquarters: {} of {} s  ·  pick-up in {}", held / TICKS_PER_SECOND, HOLD / TICKS_PER_SECOND, theme::clock(left as f64)), false)
            } else {
                let who = if there < n { astray(n - there) } else { format!("all {n} at the spot") };
                (format!("{taken}Pick-up in {}  ·  {who}", theme::clock(left as f64)), left <= 15 && there < n)
            }
        }
        Stage::Boarding => {
            let left = secs(WAIT.saturating_sub(since));
            let when = if left > 0 { format!("leaves in {left} s") } else { "leaving now".into() };
            let out = n.saturating_sub(aboard + there);
            let who = if out > 0 { format!("  ·  {}", astray(out)) } else { String::new() };
            (format!("{taken}{aboard} of {n} aboard  ·  {when}{who}"), out > 0)
        }
        Stage::Out => {
            let k = craft.map_or(0, |c| g.occupants(c).len());
            let who = if k == 1 { "one man".to_owned() } else { format!("{k} men") };
            (format!("Flying home with {who}{}", if r.prisoner.is_some() { " and the prisoner" } else { "" }), false)
        }
        Stage::Over => return None,
    })
}

/// The clocks under the top bar, from `top` down. Returns where they end.
pub fn clocks(ui: &mut egui::Ui, p: &Painter, m: &mut Match, screen: Rect, top: f32, skin: Option<&Skin>) -> f32 {
    if m.spectate {
        return top;
    }
    let g = m.src.game();
    let tick = g.tick;
    let mut blown = None;
    // A moment later it is clear what the blast has done.
    let (done, left): (Vec<Charge>, Vec<Charge>) = std::mem::take(&mut m.hud.charges).into_iter().partition(|c| c.due + 3 <= tick);
    m.hud.charges = left;
    let mut result = None;
    for c in done {
        if !c.mine {
            blown = Some((c.name, c.at));
        } else if !m.hud.charges.iter().any(|b| b.mine && b.target == c.target) {
            result = Some(match g.entities.get(&c.target).filter(|e| e.hp > 0) {
                None => (format!("The {} is destroyed.", c.name), MsgKind::Good),
                Some(e) if g.sees(g.players[m.me].team, e) => (format!("The {} still stands, at {}%.", c.name, (e.hp * 100 / e.spec.hp.max(1)).max(1)), MsgKind::Info),
                Some(_) => (format!("The charge on the {} went off.", c.name), MsgKind::Info),
            });
        }
    }
    let mut lines: Vec<(String, String, bool, Option<(i32, i32)>, Vec<EntityId>)> = Vec::new();
    for r in g.raids.iter().filter(|r| r.owner == m.me) {
        if let Some((text, bad)) = stand(g, r) {
            let out = |far: bool| -> Vec<EntityId> {
                let on_foot = |id: &EntityId| g.entities.get(id).is_some_and(|e| e.inside.is_none() && !(far && near(e, r.at)));
                r.team.iter().copied().filter(on_foot).collect()
            };
            // Those who would miss the flight first, they need an order.
            let men = Some(out(true)).filter(|l| !l.is_empty()).unwrap_or_else(|| out(false));
            lines.push(("Night Raid".into(), text, bad, Some(r.at), men));
        }
    }
    for r in g.raids.iter() {
        let Some((hq, held)) = r.held.filter(|h| g.entities.get(&h.0).is_some_and(|e| e.owner == m.me)) else { continue };
        let at = g.entities.get(&hq).map(|e| (e.x, e.z));
        lines.push(("Raiders at your headquarters".into(), format!("{} s to drive them off", (HOLD - held.min(HOLD)).div_ceil(TICKS_PER_SECOND)), true, at, Vec::new()));
    }
    for r in g.raids.iter().filter(|r| r.prisoner == Some(m.me)) {
        let craft = r.chinook.and_then(|c| g.entities.get(&c)).filter(|c| g.sees(g.players[m.me].team, c));
        lines.push(("Your commander is taken".into(), "Shoot down the Chinook before it leaves the map".into(), true, craft.map(|c| (c.x, c.z)), Vec::new()));
    }
    for (i, q) in g.players.iter().enumerate().filter(|(_, q)| q.captive_until > tick) {
        let who = if i == m.me { "Your commander is a prisoner".into() } else { format!("Commander of {} captured", m.seats.get(i).map_or("", |s| s.name.as_str())) };
        lines.push((who, format!("No powers for {}", theme::clock(secs(q.captive_until - tick) as f64)), i == m.me, None, Vec::new()));
    }
    // Several on one target make one row.
    let mine: Vec<&Charge> = m.hud.charges.iter().filter(|c| c.mine).collect();
    for (i, c) in mine.iter().enumerate().filter(|(i, c)| mine[..*i].iter().all(|b| b.at != c.at)) {
        let n = mine[i..].iter().filter(|b| b.at == c.at).count();
        let (what, go) = if n > 1 { (format!("{n} charges on the {}", c.name), "go off") } else { (format!("Charge on the {}", c.name), "goes off") };
        lines.push((what, format!("{go} in {} s", secs(c.due.saturating_sub(tick))), false, Some(c.at), Vec::new()));
    }
    if let Some((text, kind)) = result {
        m.msg(&text, kind, None);
    }
    if let Some((name, at)) = blown {
        if m.msg_every(15, &format!("A charge went off at your {name}. Whoever set it is still close by."), MsgKind::Warn, "charge") {
            m.alert_ping(at.0, at.1, theme::sig(0xff4030));
        }
    }
    let ctx = p.ctx().clone();
    let mut y = top;
    for (i, (what, text, bad, at, men)) in lines.into_iter().enumerate() {
        let tt = txt(&what, font(W::Bold, 14.0), theme::gold());
        let ht = txt(&text, font(W::Semi, 13.0), if bad { hex(0xffb0a0) } else { theme::tx() });
        let (s, hs) = (tt.size(&ctx), ht.size(&ctx));
        let w = s.x + hs.x + 42.0;
        // In the middle, but clear of the messages on a narrow screen.
        let x = (screen.center().x - w / 2.0).max(screen.left() + 412.0).min(screen.right() - w - 10.0);
        let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, s.y + 12.0));
        let resp = ui.interact(r, ui.scope_id().with(("clock", i)), Sense::click());
        m.hud.panels.push(r);
        match skin {
            Some(s) => s.frame(p, "plate", r.expand2(Vec2::new(4.0, 5.0)), Color32::WHITE),
            None => {
                p.rect_filled(r, 5.0, hexa(0x0b1016e6));
                theme::ring(p, r, 5.0, 1.0, if bad { theme::bad() } else { theme::line() });
            }
        }
        if resp.hovered() {
            theme::ring(p, r, 4.0, 1.5, theme::gold());
        }
        tt.paint(p, pos2(r.left() + 15.0, r.center().y), Align2::LEFT_CENTER);
        ht.paint(p, pos2(r.right() - 15.0, r.center().y), Align2::RIGHT_CENTER);
        // A click goes there and picks out whoever is on the ground.
        if let (true, Some((x, z))) = (resp.clicked(), at) {
            crate::audio::play(crate::audio::Sfx::Click);
            (m.cam.x, m.cam.z) = (x as f32 / 1000.0, z as f32 / 1000.0);
            if !men.is_empty() {
                m.sel = men;
            }
        }
        y = r.bottom() + 14.0;
    }
    y
}

/// The place where your own raid is picked up, drawn on the ground once the
/// men are down.
pub fn spots(m: &Match, p: &Painter, at: impl Fn(f32, f32) -> Option<Pos2>) {
    let down = |r: &&Raid| r.owner == m.me && !m.spectate && matches!(r.stage, Stage::Ground | Stage::Return | Stage::Boarding);
    for (x, z) in m.game().raids.iter().filter(down).map(|r| r.at) {
        let rim: Vec<Pos2> = (0..64)
            .filter_map(|i| {
                let (s, c) = (i as f32 / 64.0 * std::f32::consts::TAU).sin_cos();
                let r = REACH as f32 / 1000.0;
                at(x as f32 / 1000.0 + c * r, z as f32 / 1000.0 + s * r)
            })
            .collect();
        if rim.len() < 64 {
            continue;
        }
        for (w, c) in [(3.0, hexa(0x00000080)), (1.4, theme::sig(0x66ff99))] {
            p.add(egui::Shape::Path(egui::epaint::PathShape::closed_line(rim.clone(), Stroke::new(w, c))));
        }
    }
}

/// Where the Chinook takes your men up again, while there is still one to come.
pub fn pickups(m: &Match) -> Vec<(i32, i32)> {
    if m.spectate {
        return Vec::new();
    }
    let on = |r: &&Raid| r.owner == m.me && !matches!(r.stage, Stage::Out | Stage::Over);
    m.game().raids.iter().filter(on).map(|r| r.at).collect()
}

pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let g = m.game();
    match *ev {
        GameEvent::ChargeSet { by, target, at, ticks } => {
            let Some(t) = g.entities.get(&target) else { return };
            let mine = !m.spectate && g.entities.get(&by).is_some_and(|e| e.owner == m.me);
            if m.spectate || !(mine || t.owner == m.me) {
                return;
            }
            let name = cat::def_of(t).map_or("target", |d| cat::s(d, "name")).to_owned();
            m.hud.charges.push(Charge { name, target, at, due: g.tick + u64::from(ticks), mine });
        }
        // Thrown out of a building, not sent out: he is dazed for a while.
        GameEvent::Exited { id, carrier } => {
            let Some(u) = g.entities.get(&id).filter(|u| !m.spectate && u.tac.pin_until > g.tick + TPS) else { return };
            let Some(c) = g.entities.get(&carrier).or_else(|| g.civ_vacant(carrier)).filter(|c| c.kind == EntityKind::Building) else { return };
            let name = cat::def_of(c).map_or("building", |d| cat::s(d, "name")).to_owned();
            if u.owner == m.me {
                let at = (c.x, c.z);
                if m.msg_every(15, &format!("Enemy commandos are throwing your men out of the {name}."), MsgKind::Warn, "stormed") {
                    m.alert_ping(at.0, at.1, theme::sig(0xff4030));
                }
            } else if g.entities.values().any(|e| e.owner == m.me && e.tac.work_on == carrier) && !g.entities.values().any(|e| e.inside == Some(carrier)) {
                m.msg(&format!("{name} cleared."), MsgKind::Good, Some("cleared"));
            }
        }
        _ => {}
    }
}
