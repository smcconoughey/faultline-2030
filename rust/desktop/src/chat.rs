//! Text chat and map pings in online matches. The host passes each line only
//! to those it is for (`LanHost::chat`); here is the box to write in, the log
//! above it and the marker a ping leaves on the ground.

use crate::theme::{self, font, hexa, txt, W};
use crate::{audio, world, Match, Overlay, Ping, Source};
use eframe::egui::{self, pos2, Align2, Color32, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use faultline_core::{LanEvent, CHAT_CHARS};
use std::time::Instant;

/// Lines kept to read back.
const KEEP: usize = 100;
/// Lines shown while the box is open, and while it is not.
const OPEN_LINES: usize = 12;
const LAST_LINES: usize = 6;
/// How long a new line stays up on its own, in seconds.
const STAY: f32 = 14.0;
const WIDTH: f32 = 380.0;

struct Line {
    at: Instant,
    /// Nobody: a word from the game itself.
    name: String,
    color: Color32,
    /// Who else reads it, when that is not everyone.
    tag: &'static str,
    text: String,
}

#[derive(Default)]
pub struct Chat {
    lines: Vec<Line>,
    draft: String,
    /// The box in the match is open.
    open: bool,
    allies: bool,
}

impl Chat {
    fn push(&mut self, line: Line) {
        self.lines.push(line);
        let over = self.lines.len().saturating_sub(KEEP);
        self.lines.drain(..over);
    }
    /// Say in the log why something could not be sent.
    pub fn refuse(&mut self, why: String) {
        if self.lines.last().is_some_and(|l| l.name.is_empty() && l.text == why && l.at.elapsed().as_secs_f32() < 3.0) {
            return;
        }
        self.push(Line { at: Instant::now(), name: String::new(), color: theme::WARN_TX, tag: "", text: why });
    }
}

fn box_id() -> egui::Id {
    egui::Id::new("chat-box")
}

/// Whether another person is on our side.
fn has_allies(m: &Match) -> bool {
    let g = m.game();
    let team = |i: usize| g.players.get(i).map(|p| p.team);
    !m.spectate && m.seats.iter().enumerate().any(|(i, s)| i != m.me && s.ai.is_none() && team(i) == team(m.me))
}

/// A chat line or a ping has come in.
pub fn on_event(m: &mut Match, ev: LanEvent) {
    match ev {
        LanEvent::Chat { from, name, allies, text } => {
            let color = from.map_or(theme::DIM, |p| world::player_color(m, p));
            let tag = if allies {
                "Allies"
            } else if from.is_none() {
                "Observer"
            } else {
                ""
            };
            if from != Some(m.me) || m.spectate {
                audio::play(audio::Sfx::Click);
            }
            m.chat.push(Line { at: Instant::now(), name, color, tag, text });
        }
        LanEvent::MapPing { player, x, z } => {
            let own = player == m.me;
            let by = m.seats.get(player).map_or_else(String::new, |s| s.name.clone());
            let color = world::player_color(m, player);
            let (fx, fz) = (x as f32 / 1000.0, z as f32 / 1000.0);
            // One marker each: a new one moves it.
            m.pings.retain(|p| p.by.as_ref() != Some(&by));
            m.pings.push(Ping { x: fx, z: fz, at: Instant::now(), color, alert: true, by: Some(by.clone()) });
            audio::play(audio::Sfx::Alert);
            if !own {
                m.alert_at = Some((fx, fz));
                m.msg_from((x, z), &format!("{by} pinged the map."), crate::MsgKind::Info);
            }
        }
        _ => {}
    }
}

/// Open the box in a match: to your side if someone is on it, else (or with
/// `everyone`) to all. False when there is nobody to write to.
pub fn open(m: &mut Match, everyone: bool) -> bool {
    if m.src.online() {
        m.chat.open = true;
        m.chat.allies = !everyone && has_allies(m);
    }
    m.chat.open
}
/// What was typed in the same frame as the key that opened the box.
pub fn begin(m: &mut Match, typed: &str) {
    m.chat.draft.push_str(typed);
}

fn send(m: &mut Match, allies: bool) {
    let text = std::mem::take(&mut m.chat.draft);
    let sent = match &mut m.src {
        Source::Host(run) => run.lock().side.chat(&text, allies),
        Source::Client(run) => run.lock().side.chat(&text, allies),
        _ => Ok(()),
    };
    if let Err(why) = sent {
        // Nothing typed is lost.
        m.chat.draft = text;
        m.chat.refuse(why);
    }
}

pub fn can_ping(m: &Match) -> bool {
    m.src.online() && !m.spectate && !m.in_lobby()
}

/// Mark a place, in metres, for everyone on our side.
pub fn ping(m: &mut Match, (x, z): (f32, f32)) {
    if !can_ping(m) {
        return;
    }
    if !has_allies(m) {
        m.msg("No allies to ping: nobody else is on your team.", crate::MsgKind::Info, Some("ping"));
        return;
    }
    let (x, z) = ((x * 1000.0) as i32, (z * 1000.0) as i32);
    let sent = match &mut m.src {
        Source::Host(run) => run.lock().side.map_ping(x, z),
        Source::Client(run) => run.lock().side.map_ping(x, z),
        _ => Ok(()),
    };
    if let Err(why) = sent {
        m.chat.refuse(why);
    }
}

/// Mark what the pointer is on, on the ground or on the minimap.
pub fn ping_pointer(ctx: &egui::Context, m: &mut Match) {
    let Some(p) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let ground = if m.hud.panels.iter().any(|r| r.contains(p)) { None } else { m.world.ground };
    if let Some(at) = m.hud.mini_at.or(ground) {
        ping(m, at);
    }
}

/// A key the box acted on.
#[derive(PartialEq)]
enum Did {
    Nothing,
    Send,
    Switch,
    Close,
}

/// The text box itself. It keeps Enter, Escape, Tab and the arrows to itself,
/// so the match behind it does not also act on them. They count after the
/// letters typed before them, which can come in the same frame.
fn edit(ui: &mut egui::Ui, draft: &mut String, r: Rect, hint: &str) -> (egui::Response, Did) {
    let filter = egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
    let resp = ui.put(
        r,
        egui::TextEdit::singleline(draft)
            .id(box_id())
            .char_limit(CHAT_CHARS)
            .event_filter(filter)
            .return_key(None)
            .hint_text(hint)
            .font(font(W::Regular, 13.0))
            .margin(Vec2::new(8.0, 5.0)),
    );
    let take = |key: Key| resp.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, key) || i.consume_key(Modifiers::SHIFT, key));
    let did = if take(Key::Escape) {
        Did::Close
    } else if take(Key::Enter) {
        Did::Send
    } else if take(Key::Tab) {
        Did::Switch
    } else {
        Did::Nothing
    };
    (resp, did)
}

/// One line laid out: the name in its player's colour, then the words.
fn layout(ctx: &egui::Context, l: &Line, width: f32, a: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    let part = |w: W, c: Color32| egui::TextFormat { font_id: font(w, 13.0), color: theme::alpha(c, a), ..Default::default() };
    if !l.tag.is_empty() {
        job.append(&format!("[{}] ", l.tag), 0.0, part(W::Regular, theme::DIM));
    }
    if !l.name.is_empty() {
        job.append(&format!("{}: ", l.name), 0.0, part(W::Bold, legible(l.color)));
    }
    job.append(&l.text, 0.0, part(W::Regular, if l.name.is_empty() { l.color } else { theme::TX }));
    job.wrap.max_width = width;
    ctx.fonts_mut(|f| f.layout_job(job))
}

/// Dark player colours lifted enough to read on the dark log.
fn legible(c: Color32) -> Color32 {
    let light = 0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b());
    if light >= 120.0 {
        return c;
    }
    let k = (120.0 - light) / (255.0 - light);
    let up = |v: u8| (f32::from(v) + (255.0 - f32::from(v)) * k) as u8;
    Color32::from_rgb(up(c.r()), up(c.g()), up(c.b()))
}

/// Lines from `bottom` up, newest last, as many as fit above `top`.
fn log(p: &egui::Painter, lines: &[Line], area: Rect, shade: bool, fade: bool) {
    let mut y = area.bottom();
    for l in lines.iter().rev() {
        let age = l.at.elapsed().as_secs_f32();
        let a = if fade { ((STAY - age) / 1.5).clamp(0.0, 1.0) } else { 1.0 };
        if a <= 0.0 {
            break;
        }
        let g = layout(p.ctx(), l, area.width() - 16.0, a);
        let h = g.size().y + 4.0;
        if y - h < area.top() {
            break;
        }
        y -= h;
        if shade {
            p.rect_filled(Rect::from_min_size(pos2(area.left(), y), Vec2::new(area.width(), h)), 0.0, theme::alpha(hexa(0x0b1016cc), a));
        }
        p.galley(pos2(area.left() + 8.0, y + 2.0), g, theme::TX);
    }
}

/// The log and the box in a match, over the panels at the lower left.
pub fn draw(ui: &mut egui::Ui, m: &mut Match, screen: Rect) {
    if !m.src.online() {
        return;
    }
    let left = screen.left() + 14.0;
    let width = WIDTH.min(screen.width() - 28.0);
    let over = |r: &&Rect| r.top() > screen.center().y && r.left() < left + width;
    let floor = m.hud.panels.iter().filter(over).map(|r| r.top()).fold(screen.bottom(), f32::min) - 10.0;
    let p = ui.painter().clone();
    if m.overlay != Overlay::None {
        m.chat.open = false;
        ui.memory_mut(|mem| mem.surrender_focus(box_id()));
        return;
    }
    if !m.chat.open {
        let from = m.chat.lines.len().saturating_sub(LAST_LINES);
        log(&p, &m.chat.lines[from..], Rect::from_min_max(pos2(left, screen.center().y - 80.0), pos2(left + width, floor)), true, true);
        return;
    }
    let bar = Rect::from_min_max(pos2(left, floor - 30.0), pos2(left + width, floor));
    p.rect_filled(bar, 0.0, hexa(0x05080bf0));
    // Who reads it: a click changes it, as Tab does.
    let teams = has_allies(m);
    let to = if m.spectate {
        "Observers"
    } else if m.chat.allies && teams {
        "Allies"
    } else {
        "Everyone"
    };
    let ally = to == "Allies";
    let label = txt(to, font(W::Bold, 12.0), if ally { theme::ok() } else { theme::GOLD });
    let chip = Rect::from_min_size(bar.min, Vec2::new(label.size(ui.ctx()).x + 20.0, bar.height()));
    let resp = ui.interact(chip, ui.scope_id().with("chat-to"), if teams { Sense::click() } else { Sense::hover() });
    p.rect_filled(chip, 0.0, if teams && resp.hovered() { hexa(0x22303dff) } else { hexa(0x15202bff) });
    label.paint(&p, chip.center(), Align2::CENTER_CENTER);
    if teams && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        m.chat.allies = !m.chat.allies;
    }
    let hint = if teams { "Enter sends, Tab changes who reads it" } else { "Enter sends, Esc closes" };
    let r = Rect::from_min_max(pos2(chip.right(), bar.top()), bar.max);
    let (edit, did) = edit(ui, &mut m.chat.draft, r, hint);
    if !edit.has_focus() {
        edit.request_focus();
    }
    match did {
        Did::Send => {
            send(m, ally);
            m.chat.open = !m.chat.draft.is_empty();
        }
        Did::Close => {
            m.chat.draft.clear();
            m.chat.open = false;
        }
        Did::Switch if teams => m.chat.allies = !ally,
        _ => {}
    }
    if !m.chat.open {
        edit.surrender_focus();
    }
    theme::ring(&p, bar, 0.0, 1.0, if ally { theme::ok() } else { theme::GOLD });
    let from = m.chat.lines.len().saturating_sub(OPEN_LINES);
    log(&p, &m.chat.lines[from..], Rect::from_min_max(pos2(left, screen.top() + 200.0), pos2(left + width, bar.top() - 3.0)), true, false);
    m.hud.panels.push(bar);
}

/// Chat in the lobby: always open, to everyone there.
pub fn lobby(ui: &mut egui::Ui, m: &mut Match, r: Rect) {
    let p = ui.painter().clone();
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::LINE);
    let bar = Rect::from_min_max(pos2(r.left() + 1.0, r.bottom() - 31.0), r.max - Vec2::splat(1.0));
    match edit(ui, &mut m.chat.draft, bar, "Chat with everyone here") {
        (_, Did::Send) => send(m, false),
        (edit, Did::Close) => edit.surrender_focus(),
        _ => {}
    }
    let area = Rect::from_min_max(r.min + Vec2::new(2.0, 4.0), pos2(r.right() - 2.0, bar.top() - 3.0));
    if m.chat.lines.is_empty() {
        txt("No messages yet.", font(W::Regular, 12.5), theme::DIM).paint(&p, pos2(area.left() + 8.0, area.bottom() - 4.0), Align2::LEFT_BOTTOM);
    } else {
        log(&p, &m.chat.lines, area, false, false);
    }
}

/// The pin over a pinged place with the name of who marked it. When the place
/// is out of view it stands at the edge of the screen and points `off` there.
pub fn pin(p: &egui::Painter, rect: Rect, at: Option<Pos2>, off: Vec2, color: Color32, by: &str, a: f32) {
    let c = theme::alpha(color, a);
    let dark = theme::alpha(Color32::BLACK, a * 0.8);
    let (tip, way) = match at.filter(|at| rect.contains(*at)) {
        Some(at) => (at, Vec2::new(0.0, 1.0)),
        None => {
            // Clear of the bars at the top and bottom.
            let room = Rect::from_min_max(rect.min + Vec2::new(110.0, 100.0), rect.max - Vec2::new(110.0, 130.0));
            let way = off.normalized();
            let reach = |half: f32, d: f32| if d.abs() > 1e-3 { half / d.abs() } else { f32::MAX };
            (room.center() + way * reach(room.width() / 2.0, way.x).min(reach(room.height() / 2.0, way.y)), way)
        }
    };
    let side = Vec2::new(-way.y, way.x);
    let head = vec![tip, tip - way * 20.0 + side * 10.0, tip - way * 14.0, tip - way * 20.0 - side * 10.0];
    p.add(Shape::convex_polygon(vec![head[0], head[1], head[2]], c, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![head[0], head[2], head[3]], c, Stroke::NONE));
    p.add(Shape::closed_line(head, Stroke::new(1.5, dark)));
    let name = txt(by, font(W::Bold, 13.0), theme::alpha(Color32::WHITE, a));
    theme::paint_shadowed(p, &name, tip - way * if way.x.abs() > 0.7 { 50.0 } else { 34.0 }, Align2::CENTER_CENTER);
}
