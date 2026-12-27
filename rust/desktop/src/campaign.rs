//! Campaign screen, mission start, objectives panel and progress file.
//! The missions themselves live in `faultline_core::campaign`.

use crate::theme::{self, font, hexa, txt, W};
use crate::{cat, App, Ended, Match, MsgKind, Screen, Seat, Source};
use eframe::egui::{self, pos2, Align2, Rect, Sense, Stroke, Vec2};
use faultline_core::campaign::{self, GoalState, Tone, MISSIONS};
use std::time::Instant;

/// Missions finished, saved as `campaign.json` beside the career.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
pub struct Save {
    #[serde(default)]
    pub done: Vec<String>,
    /// The most bonus objectives done in one win, by mission id.
    #[serde(default)]
    pub best: std::collections::BTreeMap<String, usize>,
}

impl Save {
    fn path() -> Option<std::path::PathBuf> {
        crate::career::data_dir().map(|d| d.join("campaign.json"))
    }
    pub fn load() -> Self {
        let mut s: Self = Self::path().and_then(|p| crate::career::read_json(&p)).unwrap_or_default();
        // FL_CAMPAIGN_ALL=1 opens every mission (screenshots, testing).
        if std::env::var_os("FL_CAMPAIGN_ALL").is_some() {
            s.done = MISSIONS.iter().map(|m| m.id.to_owned()).collect();
        }
        s
    }
    pub fn mark(&mut self, id: &str, bonus: usize) {
        let better = self.best.get(id).is_none_or(|&b| bonus > b);
        if better {
            self.best.insert(id.to_owned(), bonus);
        }
        let new = !self.done.iter().any(|d| d == id);
        if new {
            self.done.push(id.to_owned());
        }
        if new || better {
            if let (Some(p), Ok(bytes)) = (Self::path(), serde_json::to_vec_pretty(self)) {
                let _ = crate::career::write_atomic(&p, &bytes);
            }
        }
    }
    pub fn done(&self, i: usize) -> bool {
        MISSIONS.get(i).is_some_and(|m| self.done.iter().any(|d| d == m.id))
    }
    /// Missions open: every finished one and the first unfinished.
    pub fn open(&self, i: usize) -> bool {
        i == 0 || self.done(i) || self.done(i - 1)
    }
    /// The mission to offer first.
    pub fn next(&self) -> usize {
        (0..MISSIONS.len()).find(|&i| !self.done(i)).unwrap_or(0)
    }
}

/// Build the match for mission `index`.
pub fn start(index: usize) -> Result<Match, String> {
    let seed = crate::menu::seed_now();
    let (game, run) = campaign::start(index, seed).map_err(|e| format!("This mission could not be started ({e:?})."))?;
    let info = run.info();
    let mut setup = crate::menu::Setup::new(info.map);
    setup.seed = seed;
    setup.fog = true;
    let seats: Vec<Seat> = (0..game.players.len())
        .map(|p| Seat {
            name: if p == run.me { "Task Force Kestrel".into() } else { format!("{} forces", campaign::faction_name(game.players[p].faction)) },
            color: if p == run.me { 0 } else { p },
            ai: run.bots.iter().find(|(s, _)| *s == p).map(|(_, l)| *l),
        })
        .collect();
    let mut m = Match::new(Source::Local(Box::new(game)), seats, Some(run.me), setup);
    m.msgs.clear();
    m.msg(&format!("Mission {}: {}. {}", index + 1, info.title, info.system), MsgKind::Good, None);
    m.camp = Some(run);
    sync(&mut m);
    Ok(m)
}

/// Launch mission `index` from the app.
pub fn launch(app: &mut App, index: usize) {
    match start(index) {
        Ok(m) => {
            app.career.trk = None;
            app.career.last = None;
            app.demo = None;
            app.camp_pick = index;
            app.m = Some(m);
            app.screen = Screen::Match;
        }
        Err(e) => {
            app.camp_error = Some(e);
            app.screen = Screen::Campaign;
        }
    }
}

/// Messages, camera moves and the outcome from the mission script.
pub fn sync(m: &mut Match) {
    let Some(run) = m.camp.as_mut() else { return };
    let notes = run.take_notes();
    let focus = run.focus.take();
    let outcome = run.outcome.clone();
    for (tone, text) in notes {
        match tone {
            Tone::Tip => {
                m.camp_tip = Some((text, Instant::now()));
            }
            Tone::Good => m.msg(&text, MsgKind::Good, None),
            Tone::Warn => {
                m.msg(&text, MsgKind::Warn, None);
                crate::audio::play(crate::audio::Sfx::Alert);
            }
            Tone::Info => m.msg(&text, MsgKind::Info, None),
        }
    }
    if let Some((x, z)) = focus {
        m.cam.x = x as f32 / 1000.0;
        m.cam.z = z as f32 / 1000.0;
    }
    if let Some(o) = outcome {
        if m.ended.as_ref().is_none_or(|e| e.can_watch) {
            m.ended = Some(Ended { win: o.win, can_watch: false, at: Instant::now() });
        }
    }
}

/// The mission's verdict for the end screen: (title, why).
pub fn verdict(m: &Match) -> Option<(&'static str, String)> {
    let run = m.camp.as_ref()?;
    let o = run.outcome.as_ref();
    let win = o.map_or(m.ended.as_ref().is_some_and(|e| e.win), |o| o.win);
    let why = o.map_or_else(String::new, |o| {
        let (b, n) = o.bonus;
        if win && n > 0 {
            format!("{} Bonus objectives: {b} of {n}.", o.why)
        } else {
            o.why.clone()
        }
    });
    Some((if win { "Mission complete" } else { "Mission failed" }, why))
}

/// Objectives in the top right corner, the current hint under them.
pub fn panel(ui: &mut egui::Ui, m: &Match) {
    let Some(run) = m.camp.as_ref() else { return };
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    let ctx = ui.ctx().clone();
    let w = 330.0f32.min(screen.width() * 0.3);
    let x = screen.right() - 14.0 - w;
    let mut y = screen.top() + 46.0;
    let info = run.info();
    // Measure first, then draw the box behind.
    let title = txt(&format!("Mission {} · {}", run.mission + 1, info.title), font(W::Heavy, 13.0), theme::TX).spaced(0.12).upper();
    let sys = txt(info.system, font(W::Regular, 11.0), theme::GOLD).spaced(0.14).upper();
    let rows: Vec<(theme::Txt, GoalState)> = run
        .goals
        .iter()
        .map(|g| {
            let mut text = if g.bonus { format!("Bonus: {}", g.text) } else { g.text.clone() };
            if let (Some((a, b)), GoalState::Open) = (g.progress, g.state) {
                if g.clock {
                    text += &format!("  ({} left)", theme::clock((b - a) as f64));
                } else {
                    text += &format!("  ({a}/{b})");
                }
            }
            let col = match g.state {
                GoalState::Open if g.bonus => theme::GOLD,
                GoalState::Open => theme::TX,
                GoalState::Done => theme::DIM,
                GoalState::Failed => theme::BAD,
            };
            (txt(&text, font(W::Regular, 12.5), col).width(w - 44.0).rows(3), g.state)
        })
        .collect();
    let mut h = 12.0 + title.size(&ctx).y + 3.0 + sys.size(&ctx).y + 8.0;
    for (t, _) in &rows {
        h += t.size(&ctx).y + 6.0;
    }
    h += 6.0;
    let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, h));
    p.rect_filled(r, 0.0, hexa(0x0b1016dd));
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(w, 2.0)), 0.0, theme::GOLD);
    theme::ring(&p, r, 0.0, 1.0, theme::LINE);
    y += 12.0;
    y = title.paint(&p, pos2(x + 14.0, y), Align2::LEFT_TOP).bottom() + 3.0;
    y = sys.paint(&p, pos2(x + 14.0, y), Align2::LEFT_TOP).bottom() + 8.0;
    for (t, st) in rows {
        let bx = Rect::from_min_size(pos2(x + 14.0, y + 2.0), Vec2::new(11.0, 11.0));
        match st {
            GoalState::Open => theme::ring(&p, bx, 2.0, 1.5, theme::TX),
            GoalState::Done => {
                p.rect_filled(bx, 2.0, theme::OK);
                p.line_segment([bx.left_center() + Vec2::new(2.0, 0.0), bx.center_bottom() + Vec2::new(0.0, -2.5)], Stroke::new(1.8, theme::BG));
                p.line_segment([bx.center_bottom() + Vec2::new(0.0, -2.5), bx.right_top() + Vec2::new(-2.0, 2.0)], Stroke::new(1.8, theme::BG));
            }
            GoalState::Failed => {
                p.rect_filled(bx, 2.0, theme::BAD);
            }
        }
        y = t.paint(&p, pos2(x + 32.0, y), Align2::LEFT_TOP).bottom() + 6.0;
    }
    // The current hint, until the next one replaces it.
    if let Some((tip, at)) = &m.camp_tip {
        let a = (at.elapsed().as_secs_f32() / 0.3).clamp(0.0, 1.0);
        let label = txt("Field manual", font(W::Bold, 10.5), theme::alpha(theme::ACC, a)).spaced(0.16).upper();
        let body = txt(tip, font(W::Regular, 12.5), theme::alpha(theme::TX, a)).width(w - 28.0).rows(8);
        let th = 10.0 + label.size(&ctx).y + 4.0 + body.size(&ctx).y + 10.0;
        let tr = Rect::from_min_size(pos2(x, r.bottom() + 6.0), Vec2::new(w, th));
        p.rect_filled(tr, 0.0, theme::alpha(hexa(0x0b1016dd), a));
        p.rect_filled(Rect::from_min_size(tr.min, Vec2::new(3.0, th)), 0.0, theme::alpha(theme::ACC, a));
        let ly = label.paint(&p, pos2(x + 14.0, tr.top() + 10.0), Align2::LEFT_TOP).bottom() + 4.0;
        body.paint(&p, pos2(x + 14.0, ly), Align2::LEFT_TOP);
    }
    if let Some((label, until)) = &run.clock {
        let left = until.saturating_sub(m.game().tick) as f64 / faultline_core::TICKS_PER_SECOND as f64;
        if left > 0.0 && run.outcome.is_none() {
            let t = txt(&format!("{label}  {}", theme::clock(left)), font(W::Bold, 15.0), theme::GOLD).spaced(0.1).upper();
            let s = t.size(&ctx);
            let br = Rect::from_center_size(pos2(screen.center().x, 52.0 + s.y / 2.0 + 6.0), s + Vec2::new(30.0, 12.0));
            p.rect_filled(br, 0.0, hexa(0x0b1016e6));
            theme::ring(&p, br, 0.0, 1.0, theme::GOLD);
            t.paint(&p, br.center(), Align2::CENTER_CENTER);
        }
    }
}

/// The campaign screen: missions on the left, the briefing on the right.
pub fn screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let w = 1100.0f32.min(screen.width() - 40.0);
    let h = 640.0f32.min(screen.height() - 30.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(p, r, 0.0, 1.0, theme::ACC);
    txt("Campaign", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(p, r.min + Vec2::new(30.0, 24.0), Align2::LEFT_TOP);
    txt(campaign::PITCH, font(W::Regular, 13.0), theme::DIM).width(w - 280.0).rows(2).paint(p, pos2(r.left() + 30.0, r.top() + 58.0), Align2::LEFT_TOP);
    let save = app.camp_save.clone();
    let list = Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 96.0), pos2(r.left() + 30.0 + 340.0, r.bottom() - 24.0));
    let row_h = ((list.height() - 5.0 * 8.0) / MISSIONS.len() as f32).min(74.0);
    for (i, mi) in MISSIONS.iter().enumerate() {
        let rr = Rect::from_min_size(pos2(list.left(), list.top() + i as f32 * (row_h + 8.0)), Vec2::new(list.width(), row_h));
        let open = save.open(i);
        let resp = ui.interact(rr, ui.scope_id().with(("mission", i)), if open { Sense::click() } else { Sense::hover() });
        let picked = app.camp_pick == i;
        p.rect_filled(rr, 0.0, if picked { theme::PAN2 } else { hexa(0x0e141bff) });
        theme::ring(p, rr, 0.0, 1.0, if picked { theme::ACC } else if resp.hovered() && open { theme::DIM } else { theme::LINE });
        let num = txt(&format!("{}", i + 1), font(W::Black, 28.0), if open { theme::ACC } else { theme::LINE });
        num.paint(p, pos2(rr.left() + 16.0, rr.center().y), Align2::LEFT_CENTER);
        let tc = if open { theme::TX } else { theme::DIM };
        let tr = txt(mi.title, font(W::Bold, 15.0), tc).paint(p, pos2(rr.left() + 56.0, rr.center().y - 3.0), Align2::LEFT_BOTTOM);
        let mapn = cat::map(mi.map).map_or(mi.map, |d| cat::s(d, "name"));
        txt(&format!("{}  ·  {mapn}", mi.system), font(W::Regular, 11.5), theme::DIM).paint(p, pos2(rr.left() + 56.0, rr.center().y + 3.0), Align2::LEFT_TOP);
        let state = if save.done(i) {
            // Best bonus count under the state, on the second line.
            let b = save.best.get(mi.id).copied().unwrap_or(0);
            let col = if b == mi.bonus.len() { theme::GOLD } else { theme::DIM };
            txt(&format!("Bonus {b}/{}", mi.bonus.len()), font(W::Bold, 10.5), col).spaced(0.14).upper().paint(p, pos2(rr.right() - 12.0, rr.center().y + 3.0), Align2::RIGHT_TOP);
            Some(("Complete", theme::OK))
        } else if !open {
            Some(("Locked", theme::LINE))
        } else {
            None
        };
        if let Some((s, c)) = state {
            txt(s, font(W::Bold, 10.5), c).spaced(0.14).upper().paint(p, pos2(rr.right() - 12.0, tr.center().y), Align2::RIGHT_CENTER);
        }
        if resp.clicked() {
            app.camp_pick = i;
        }
        if resp.double_clicked() && open {
            launch(app, i);
            return;
        }
    }
    // Briefing.
    let mi = &MISSIONS[app.camp_pick.min(MISSIONS.len() - 1)];
    let br = Rect::from_min_max(pos2(list.right() + 24.0, r.top() + 96.0), pos2(r.right() - 30.0, r.bottom() - 24.0));
    p.rect_filled(br, 0.0, hexa(0x0e141bff));
    theme::ring(p, br, 0.0, 1.0, theme::LINE);
    let mut y = br.top() + 18.0;
    let lx = br.left() + 22.0;
    let bw = br.width() - 44.0;
    y = txt(&format!("Mission {} · {}", app.camp_pick + 1, mi.system), font(W::Bold, 11.0), theme::GOLD).spaced(0.16).upper().paint(p, pos2(lx, y), Align2::LEFT_TOP).bottom() + 6.0;
    y = txt(mi.title, font(W::Heavy, 26.0), theme::TX).spaced(0.06).paint(p, pos2(lx, y), Align2::LEFT_TOP).bottom() + 6.0;
    let foes: Vec<String> = mi.foes.iter().map(|f| campaign::faction_name(*f)).collect();
    let mapn = cat::map(mi.map).map_or(mi.map, |d| cat::s(d, "name"));
    y = txt(&format!("{mapn}  ·  {} vs {}", campaign::faction_name(mi.you), foes.join(" and ")), font(W::Regular, 12.5), theme::DIM)
        .paint(p, pos2(lx, y), Align2::LEFT_TOP)
        .bottom()
        + 16.0;
    for para in mi.brief {
        y = txt(para, font(W::Regular, 14.0), theme::TX).width(bw).rows(8).paint(p, pos2(lx, y), Align2::LEFT_TOP).bottom() + 12.0;
    }
    if !mi.bonus.is_empty() {
        y = txt("Bonus objectives", font(W::Bold, 11.0), theme::GOLD).spaced(0.16).upper().paint(p, pos2(lx, y + 2.0), Align2::LEFT_TOP).bottom() + 6.0;
        for b in mi.bonus {
            y = txt(&format!("·  {}", b.text), font(W::Regular, 13.0), theme::TX).width(bw).paint(p, pos2(lx, y), Align2::LEFT_TOP).bottom() + 4.0;
        }
    }
    let open = save.open(app.camp_pick);
    if let Some(e) = &app.camp_error {
        txt(e, font(W::Regular, 12.5), theme::BAD).width(bw).paint(p, pos2(lx, br.bottom() - 24.0 - 48.0 - 26.0), Align2::LEFT_TOP);
    }
    let go = Rect::from_min_size(pos2(br.right() - 22.0 - 240.0, br.bottom() - 22.0 - 48.0), Vec2::new(240.0, 48.0));
    let back = Rect::from_min_size(pos2(lx, br.bottom() - 22.0 - 48.0), Vec2::new(160.0, 48.0));
    if theme::big_button(ui, back, "Back", false) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.camp_error = None;
        app.screen = Screen::Menu;
        return;
    }
    if open {
        if theme::big_button(ui, go, if save.done(app.camp_pick) { "Play again" } else { "Deploy" }, true) {
            app.camp_error = None;
            launch(app, app.camp_pick);
        }
    } else {
        txt("Finish the mission before this one to open it.", font(W::Regular, 13.0), theme::DIM).paint(p, go.right_center(), Align2::RIGHT_CENTER);
    }
}
