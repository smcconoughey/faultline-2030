//! Observer mode and replay playback: the player panel every observer gets
//! (all-bot skirmishes, a defeated player who keeps watching, replays),
//! vision through one side's eyes, and the replay transport bar.
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{cat, replays, Match, Seat, Source};
use eframe::egui::{self, pos2, Align2, Color32, Rect, Sense, Stroke, Vec2};
use faultline_core::{EntityKind, Playback, TICKS_PER_SECOND};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Replay speeds offered on the bar and with +/-.
const SPEEDS: [f32; 6] = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0];
/// Ticks a seek may run per frame before drawing again.
const SEEK_BUDGET: u64 = 1200;

pub struct ReplayCtl {
    pub path: PathBuf,
    pub title: String,
    /// Tick to go to; playback runs there over the next frames.
    pub seek: Option<u64>,
    /// Scrubber position while dragged, 0..1.
    scrub: Option<f32>,
    pub kind: String,
}

/// Open a saved replay as a match to watch.
pub fn open(path: &Path) -> Result<Match, String> {
    let r = replays::load(path)?;
    if cat::map(&r.info.map).is_none() {
        return Err(format!("This replay is on a map this version does not have ({}).", r.info.map));
    }
    let seats: Vec<Seat> = r.info.seats.iter().map(|s| Seat { name: s.name.clone(), color: s.color, ai: s.ai }).collect();
    let mut setup = crate::menu::Setup::new(&r.info.map);
    for (slot, s) in setup.slots.iter_mut().zip(&r.info.seats) {
        slot.color = s.color;
    }
    let title = format!(
        "{} · {}",
        cat::map(&r.info.map).map_or(r.info.map.as_str(), |d| cat::s(d, "name")),
        replays::date_text(r.info.saved)
    );
    let kind = r.info.kind.clone();
    setup.seed = crate::daylight::seed(&r.start);
    let pb = Playback::new(r);
    let mut m = Match::new(Source::Replay(Box::new(pb)), seats, None, setup);
    m.replay = Some(ReplayCtl { path: path.to_path_buf(), title, seek: None, scrub: None, kind });
    m.msgs.clear();
    Ok(m)
}

fn playback(m: &Match) -> Option<&Playback> {
    match &m.src {
        Source::Replay(p) => Some(p),
        _ => None,
    }
}

/// Run a pending seek (part of it per frame). True while seeking: the
/// match does not advance on its own meanwhile.
pub fn seeking(m: &mut Match) -> bool {
    let Some(target) = m.replay.as_ref().and_then(|c| c.seek) else {
        return false;
    };
    let Source::Replay(p) = &mut m.src else {
        return false;
    };
    let back = target < p.tick();
    let done = p.seek(target, SEEK_BUDGET);
    p.game.events.clear();
    if back {
        // Counts from the part played before no longer apply.
        let n = p.game.players.len();
        m.stats = vec![crate::Stats::default(); n];
        m.world.wound_back = true;
        m.prev_credits = p.game.players.iter().map(|pl| pl.credits).collect();
    }
    m.world.fx_events.clear();
    m.ended = None;
    if done {
        if let Some(c) = &mut m.replay {
            c.seek = None;
        }
        m.last = Instant::now();
        let finished = playback(m).is_some_and(Playback::finished);
        m.paused = finished;
    }
    true
}

fn seek_by(m: &mut Match, secs: i64) {
    let Some(p) = playback(m) else {
        return;
    };
    let now = m.replay.as_ref().and_then(|c| c.seek).unwrap_or(p.tick()) as i64;
    let t = (now + secs * TICKS_PER_SECOND as i64).max(p.replay.start_tick() as i64) as u64;
    let t = t.min(p.end_tick());
    if let Some(c) = &mut m.replay {
        c.seek = Some(t);
    }
}

fn speed_step(m: &mut Match, up: bool) {
    let i = SPEEDS.iter().position(|s| (s - m.speed).abs() < 0.01).unwrap_or(1);
    let j = if up { (i + 1).min(SPEEDS.len() - 1) } else { i.saturating_sub(1) };
    m.speed = SPEEDS[j];
}

fn toggle_play(m: &mut Match) {
    if playback(m).is_some_and(Playback::finished) {
        let start = playback(m).map_or(0, |p| p.replay.start_tick());
        if let Some(c) = &mut m.replay {
            c.seek = Some(start);
        }
        m.paused = false;
    } else {
        m.paused = !m.paused;
    }
}

/// See through one seat's eyes, or everything with `None`.
pub fn view_as(m: &mut Match, seat: Option<usize>) {
    match seat {
        Some(s) if s < m.game().players.len() => {
            m.me = s;
            m.see_all = false;
        }
        _ => m.see_all = true,
    }
}

/// Observer keys (from the HUD's keyboard handler). True when used.
pub fn key(m: &mut Match, key: egui::Key, mods: egui::Modifiers) -> bool {
    use egui::Key as K;
    if !m.spectate || mods.ctrl || mods.command || mods.alt {
        return false;
    }
    let digit = [K::Num0, K::Num1, K::Num2, K::Num3, K::Num4, K::Num5, K::Num6, K::Num7, K::Num8, K::Num9].iter().position(|k| *k == key);
    if let Some(d) = digit {
        view_as(m, d.checked_sub(1));
        return true;
    }
    if m.replay.is_none() {
        return false;
    }
    match key {
        K::Space => toggle_play(m),
        K::Comma => seek_by(m, if mods.shift { -60 } else { -10 }),
        K::Period => seek_by(m, if mods.shift { 60 } else { 10 }),
        K::Plus | K::Equals => speed_step(m, true),
        K::Minus => speed_step(m, false),
        K::Home => seek_by(m, -1_000_000),
        _ => return false,
    }
    true
}

/// One seat's numbers for the observer panel.
struct Line {
    seat: usize,
    name: String,
    color: Color32,
    faction: String,
    team: u8,
    out: bool,
    cash: i32,
    army: i64,
    units: usize,
    buildings: usize,
    rank: u8,
}

fn lines(m: &Match) -> Vec<Line> {
    let g = m.game();
    let colors = cat::colors();
    g.players
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mine = g.entities.values().filter(|e| e.owner == i && e.construction.is_none());
            let (mut army, mut units, mut buildings) = (0i64, 0usize, 0usize);
            for e in mine {
                match e.kind {
                    EntityKind::Unit => {
                        units += 1;
                        if e.spec.damage > 0 {
                            army += i64::from(e.spec.cost);
                        }
                    }
                    EntityKind::Building => buildings += 1,
                }
            }
            let seat = m.seats.get(i);
            Line {
                seat: i,
                name: seat.map_or_else(|| format!("Player {}", i + 1), |s| s.name.clone()),
                color: seat.and_then(|s| colors.get(s.color)).map_or(Color32::GRAY, |c| c.1),
                faction: cat::faction_name(p.faction).to_owned(),
                team: p.team,
                out: p.defeated,
                cash: p.credits,
                army,
                units,
                buildings,
                rank: p.rank,
            }
        })
        .collect()
}

/// The observer panel and, for replays, the transport bar.
pub fn draw(ui: &mut egui::Ui, m: &mut Match) {
    if m.replay.is_some() {
        // A replay does not end the match screen: it pauses at the end.
        m.ended = None;
    }
    if !m.spectate || m.quiet {
        return;
    }
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    let ctx = ui.ctx().clone();
    let mut y = 46.0;
    if m.replay.is_some() {
        y = replay_bar(ui, &p, m, screen, y) + 8.0;
    }
    // Player panel, top right.
    let rows = lines(m);
    let w = 450.0;
    let x0 = screen.right() - w - 12.0;
    let head_h = 26.0;
    let row_h = 34.0;
    // Every side for itself: no team numbers to tell.
    let teams = rows.iter().any(|a| rows.iter().any(|b| a.seat != b.seat && a.team == b.team));
    let vp = m.game().vp.clone();
    let panel = Rect::from_min_size(pos2(x0, y), Vec2::new(w, head_h + row_h * rows.len() as f32 + 30.0));
    crate::menu::block_input(ui, panel, "observer-panel");
    p.rect_filled(panel, 0.0, hexa(0x0b1016e0));
    theme::ring(&p, panel, 0.0, 1.0, theme::LINE);
    let cols = [("", 0.0), ("Cash", 180.0), ("Army", 248.0), ("Units", 312.0), ("Bldg", 357.0), (if vp.on { "Points" } else { "Rank" }, 397.0)];
    for (t, cx) in cols {
        txt(t, font(W::Regular, 10.0), theme::DIM).spaced(0.1).upper().paint(&p, pos2(x0 + cx, y + 8.0), Align2::LEFT_TOP);
    }
    let all = m.see_all;
    let eye = |p: &egui::Painter, r: Rect, on: bool| {
        p.rect_filled(r, 3.0, if on { hexa(0x6fa8dc40) } else { Color32::TRANSPARENT });
        theme::ring(p, r, 3.0, 1.0, if on { theme::ACC } else { theme::LINE });
    };
    let mut pick: Option<Option<usize>> = None;
    for (k, l) in rows.iter().enumerate() {
        let ry = y + head_h + k as f32 * row_h;
        let row = Rect::from_min_size(pos2(x0 + 4.0, ry), Vec2::new(w - 8.0, row_h - 2.0));
        let viewing = !all && m.me == l.seat;
        let resp = ui.interact(row, ui.scope_id().with(("obs-row", k)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        eye(&p, row, viewing || resp.hovered());
        if resp.clicked() {
            pick = Some(if viewing { None } else { Some(l.seat) });
        }
        p.rect_filled(Rect::from_min_size(pos2(row.left() + 4.0, ry + 5.0), Vec2::new(5.0, row_h - 12.0)), 0.0, l.color);
        let name_col = if l.out { theme::DIM } else { theme::lifted(l.color) };
        let name = format!("{}  {}", l.seat + 1, l.name);
        let nt = txt(&name, font(W::Bold, 12.0), name_col).paint(&p, pos2(row.left() + 14.0, ry + 3.0), Align2::LEFT_TOP);
        let _ = nt;
        let sub = if l.out { "Defeated".to_owned() } else if teams { format!("{} · team {}", l.faction, l.team) } else { l.faction.to_string() };
        txt(&sub, font(W::Regular, 10.0), theme::DIM).paint(&p, pos2(row.left() + 14.0, ry + 16.0), Align2::LEFT_TOP);
        let num = |p: &egui::Painter, cx: f32, s: String, c: Color32| {
            txt(&s, font(W::Bold, 12.0), c).paint(p, pos2(x0 + cx, ry + row_h / 2.0 - 1.0), Align2::LEFT_CENTER);
        };
        num(&p, 180.0, format!("${}", theme::thousands(i64::from(l.cash))), theme::GOLD);
        num(&p, 248.0, format!("${}", short_money(l.army)), theme::TX);
        num(&p, 312.0, l.units.to_string(), theme::TX);
        num(&p, 357.0, l.buildings.to_string(), theme::TX);
        let last = if vp.on {
            let s = vp.score.get(&l.team).copied().unwrap_or(0);
            format!("{}%", (s * 100 / vp.goal.max(1)).clamp(0, 100))
        } else {
            ["I", "II", "III"].get(l.rank as usize).copied().unwrap_or("III").to_owned()
        };
        num(&p, 397.0, last, theme::TX);
    }
    // Vision line.
    let fy = y + head_h + rows.len() as f32 * row_h + 4.0;
    let all_r = Rect::from_min_size(pos2(x0 + 8.0, fy), Vec2::new(92.0, 20.0));
    let resp = ui.interact(all_r, ui.scope_id().with("obs-all"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    eye(&p, all_r, all || resp.hovered());
    txt("All vision", font(W::Bold, 11.0), if all { theme::TX } else { theme::DIM }).paint(&p, all_r.center(), Align2::CENTER_CENTER);
    if resp.clicked() {
        pick = Some(None);
    }
    let hint = if all {
        "Click a player or press 1-8 for their view · 0 for all".to_owned()
    } else {
        format!("Seeing as {} · 0 for all", rows.get(m.me).map_or("", |l| l.name.as_str()))
    };
    txt(&hint, font(W::Regular, 10.0), theme::DIM).paint(&p, pos2(all_r.right() + 10.0, all_r.center().y), Align2::LEFT_CENTER);
    let _ = ctx;
    if let Some(s) = pick {
        view_as(m, s);
    }
}

fn short_money(v: i64) -> String {
    if v >= 10_000 {
        format!("{:.1}k", v as f64 / 1000.0)
    } else {
        theme::thousands(v)
    }
}

/// The replay transport bar. Returns its bottom edge.
fn replay_bar(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, screen: Rect, y: f32) -> f32 {
    let Some(pb) = playback(m) else {
        return y;
    };
    let (start, end, now, desync) = (pb.replay.start_tick(), pb.end_tick(), pb.tick(), pb.desync);
    let ctl = m.replay.as_ref().expect("replay");
    let target = ctl.seek;
    let w = 620.0f32.min(screen.width() - 480.0).max(420.0);
    let r = Rect::from_min_size(pos2(screen.center().x - w / 2.0, y), Vec2::new(w, 58.0));
    crate::menu::block_input(ui, r, "replay-bar");
    p.rect_filled(r, 0.0, hexa(0x0b1016e6));
    theme::ring(p, r, 0.0, 1.0, theme::LINE);
    let status = match (target, desync) {
        (Some(_), _) => "Seeking…".to_owned(),
        (None, Some(t)) => format!("Another version: differs after {}", replays::clock(t)),
        _ if now >= end => "End of the recording".to_owned(),
        _ if m.paused => "Paused".to_owned(),
        _ => String::new(),
    };
    let said = txt(&status, font(W::Regular, 10.5), if desync.is_some() && target.is_none() { theme::MID } else { theme::DIM })
        .paint(p, pos2(r.right() - 12.0, r.top() + 8.0), Align2::RIGHT_TOP);
    // Title, in what the status leaves free.
    let title = txt(&format!("Replay · {}", ctl.title), font(W::Bold, 11.0), theme::ACC).spaced(0.08).upper();
    theme::fit_line(title, said.left() - r.left() - 28.0, p.ctx()).paint(p, pos2(r.left() + 12.0, r.top() + 7.0), Align2::LEFT_TOP);
    // Buttons.
    let by = r.top() + 26.0;
    let mut bx = r.left() + 10.0;
    let mut button = |ui: &mut egui::Ui, label: &str, wide: f32, on: bool, tip: &str| -> bool {
        let br = Rect::from_min_size(pos2(bx, by), Vec2::new(wide, 24.0));
        bx += wide + 4.0;
        let resp = ui.interact(br, ui.scope_id().with(("rb", label)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
        p.rect_filled(br, 3.0, if on { hex(0x1e2c3a) } else if resp.hovered() { hex(0x18222d) } else { theme::PAN });
        theme::ring(p, br, 3.0, 1.0, if on || resp.hovered() { theme::ACC } else { theme::LINE });
        txt(label, font(W::Bold, 11.0), theme::TX).paint(p, br.center(), Align2::CENTER_CENTER);
        resp.clicked()
    };
    let playing = !m.paused && now < end;
    let mut act: Option<u8> = None;
    if button(ui, "-10s", 40.0, false, "Back 10 seconds (,)  Shift: 1 minute") {
        act = Some(0);
    }
    if button(ui, if playing { "Pause" } else { "Play" }, 52.0, false, "Play / pause (Space)") {
        act = Some(1);
    }
    if button(ui, "+10s", 40.0, false, "Forward 10 seconds (.)  Shift: 1 minute") {
        act = Some(2);
    }
    let mut speed = None;
    for s in SPEEDS {
        let label = if s < 1.0 { "½×".to_owned() } else { format!("{s}×") };
        if button(ui, &label, 30.0, (m.speed - s).abs() < 0.01, "Speed (+ and -)") {
            speed = Some(s);
        }
    }
    match act {
        Some(0) => seek_by(m, -10),
        Some(1) => toggle_play(m),
        Some(2) => seek_by(m, 10),
        _ => {}
    }
    if let Some(s) = speed {
        m.speed = s;
    }
    // Timeline.
    let tl = Rect::from_min_max(pos2(bx + 8.0, by + 4.0), pos2(r.right() - 92.0, by + 20.0));
    let span = end.saturating_sub(start).max(1) as f32;
    let resp = ui.interact(tl, ui.scope_id().with("replay-scrub"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let frac_at = |x: f32| ((x - tl.left()) / tl.width()).clamp(0.0, 1.0);
    let ctl = m.replay.as_mut().expect("replay");
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.is_pointer_button_down_on() {
            ctl.scrub = Some(frac_at(pos.x));
        }
        if resp.drag_stopped() || resp.clicked() {
            ctl.seek = Some(start + (frac_at(pos.x) * span) as u64);
            ctl.scrub = None;
        }
    } else if !resp.dragged() {
        ctl.scrub = None;
    }
    let shown = ctl.scrub.unwrap_or_else(|| (ctl.seek.unwrap_or(now).saturating_sub(start)) as f32 / span);
    let mid = tl.center().y;
    p.rect_filled(Rect::from_min_max(pos2(tl.left(), mid - 2.0), pos2(tl.right(), mid + 2.0)), 2.0, theme::LINE);
    let played = (now.saturating_sub(start)) as f32 / span;
    p.rect_filled(Rect::from_min_max(pos2(tl.left(), mid - 2.0), pos2(tl.left() + tl.width() * played, mid + 2.0)), 2.0, theme::ACC);
    if let Some(t) = desync {
        let x = tl.left() + tl.width() * (t.saturating_sub(start)) as f32 / span;
        p.line_segment([pos2(x, mid - 6.0), pos2(x, mid + 6.0)], Stroke::new(2.0, theme::MID));
    }
    let hx = tl.left() + tl.width() * shown;
    p.circle_filled(pos2(hx, mid), 6.0, theme::TX);
    p.circle_stroke(pos2(hx, mid), 6.0, Stroke::new(1.5, theme::ACC));
    let at = start + (shown * span) as u64;
    txt(
        &format!("{} / {}", replays::clock(at), replays::clock(end)),
        font(W::Bold, 11.0),
        theme::TX,
    )
    .paint(p, pos2(r.right() - 12.0, mid), Align2::RIGHT_CENTER);
    r.bottom()
}
