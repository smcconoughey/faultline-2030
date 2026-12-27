//! The after-action report: the result, what was destroyed and lost, each
//! opponent, the battle over time, the best units, the medals earned and the
//! career progress, read top to bottom. Detail sits in hover cards.

use crate::career::{self, plural, Emblem, Group, Medal, Res, Tracker, CLASSES};
use crate::menu::{block_input, xp_bar, MatchAct};
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{art::Art, cat, Match};
use eframe::egui::{self, pos2, Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};

const PAD: f32 = 14.0;
const GAP: f32 = 12.0;
/// Narrowest a medal and its name can be.
const CELL_W: f32 = 66.0;
const HEAD_H: f32 = 92.0;
const FOOT_H: f32 = 72.0;

/* ---------- small helpers ---------- */

fn k_dollars(v: i64) -> String {
    if v >= 10_000 {
        format!("${}k", (v as f64 / 1000.0).round())
    } else {
        format!("${}", theme::thousands(v))
    }
}
fn dollars(v: i64) -> String {
    format!("${}", theme::thousands(v))
}
fn caption(p: &egui::Painter, at: Pos2, t: &str) -> Rect {
    txt(t, font(W::Bold, 10.5), theme::ACC).spaced(0.16).upper().paint(p, at, Align2::LEFT_TOP)
}
fn card(p: &egui::Painter, r: Rect, title: &str) -> Rect {
    p.rect_filled(r, 8.0, hexa(0xffffff05));
    theme::ring(p, r, 8.0, 1.0, hexa(0xffffff10));
    caption(p, r.min + Vec2::new(PAD, 12.0), title)
}
/// Wrapped text centred on `at.x`; returns its height.
fn centered(p: &egui::Painter, text: &str, f: egui::FontId, color: Color32, at: Pos2, width: f32, rows: usize) -> f32 {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat { font_id: f, color, ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
    job.halign = egui::Align::Center;
    let g = p.ctx().fonts_mut(|f| f.layout_job(job));
    let h = g.size().y;
    p.galley(at, g, color);
    h
}

/// `FL_DEBRIEF_TIP=<key>` pins one hover card open (screenshots).
fn pinned(key: &str) -> bool {
    static PIN: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PIN.get_or_init(|| std::env::var("FL_DEBRIEF_TIP").ok()).as_deref() == Some(key)
}
/// A hover area with a card of detail. True while the pointer is on it.
fn tip(ui: &mut egui::Ui, r: Rect, key: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let resp = ui.interact(r, ui.scope_id().with(("tip", key)), Sense::hover());
    let hov = resp.hovered();
    if hov || pinned(key) {
        egui::Tooltip::for_widget(&resp).width(width).show(|ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.spacing_mut().interact_size.y = 16.0;
            add(ui);
        });
    }
    hov
}
fn t_head(ui: &mut egui::Ui, s: &str) {
    ui.label(RichText::new(s).font(font(W::Bold, 14.0)).color(theme::TX));
}
fn t_text(ui: &mut egui::Ui, s: &str) {
    ui.label(RichText::new(s).font(font(W::Regular, 12.5)).color(theme::TX));
}
fn t_dim(ui: &mut egui::Ui, s: &str) {
    ui.label(RichText::new(s).font(font(W::Regular, 12.0)).color(theme::DIM));
}
fn t_row(ui: &mut egui::Ui, l: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(l).font(font(W::Regular, 12.5)).color(theme::DIM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(v).font(font(W::Semi, 12.5)).color(theme::TX));
        });
    });
}
/// A name and what there is to say about it, wrapped as one paragraph.
fn t_pair(ui: &mut egui::Ui, a: &str, b: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(a).font(font(W::Semi, 12.5)).color(theme::TX));
        ui.label(RichText::new(b).font(font(W::Regular, 12.5)).color(theme::DIM));
    });
}
fn t_rule(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, theme::LINE));
}

fn seat_name(m: &Match, i: usize) -> String {
    m.seats.get(i).map_or_else(|| format!("Player {}", i + 1), |s| s.name.clone())
}
/// "Medium computer, Russia, Armor General"
fn seat_detail(m: &Match, i: usize) -> String {
    let g = m.game();
    let who = m.seats.get(i).and_then(|s| s.ai).map_or("Human".to_owned(), |l| {
        // Hard and Brutal, when the match gave them more than people get.
        let more = if l >= 2 && g.ai_bonus { " with bonus" } else { "" };
        format!("{} computer{more}", cat::difficulty_names()[usize::from(l.min(3))].1)
    });
    let Some(pl) = g.players.get(i) else { return who };
    let gen = cat::general(&pl.general).map_or("", |g| cat::s(g, "title"));
    let sep = if gen.is_empty() { "" } else { ", " };
    format!("{who}, {}{sep}{gen}", cat::faction_name(pl.faction))
}

/// How busy a commander was: actions in all, per minute they were in the
/// match, in their busiest minute, and per minute every ten seconds.
struct Pace {
    total: u32,
    rate: u32,
    busiest: i64,
    curve: Vec<i64>,
}
fn pace(m: &Match, i: usize) -> Pace {
    let g = m.game();
    let a = m.actions(i);
    let total = a.last().copied().unwrap_or(0);
    let ticks = g.players.get(i).and_then(|p| p.out_at).unwrap_or(g.tick);
    let mins = ticks as f64 / f64::from(faultline_core::TICKS_PER_SECOND) / 60.0;
    let n = m.stats.get(i).map_or(0, |s| s.hist.len()).min(a.len());
    // Over the minute before; the first half minute is too short to go by.
    let curve: Vec<i64> = (0..n)
        .map(|j| {
            let before = j.checked_sub(6).map_or(0, |k| a[k]);
            let secs = ((j as i64 + 1) * 10).clamp(30, 60);
            i64::from(a[j].saturating_sub(before)) * 60 / secs
        })
        .collect();
    let rate = (f64::from(total) / mins.max(0.5)).round() as u32;
    let busiest = curve.iter().skip(5).copied().max().unwrap_or(0).max(i64::from(rate));
    Pace { total, rate, busiest, curve }
}

/* ---------- the report ---------- */

pub fn end_screen(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, art: &mut Art, career: &mut career::CareerFile, screen: Rect) -> MatchAct {
    let ctx = ui.ctx().clone();
    block_input(ui, screen, "end");
    let e = m.ended.as_ref().unwrap();
    let (win, can_watch, age) = (e.win, e.can_watch, e.at.elapsed().as_secs_f32());
    let res_col = if m.spectate || win { theme::ok() } else { theme::bad() };
    theme::radial(p, screen, 0.0, Vec2::new(0.5, 0.0), theme::alpha(res_col, 0.18), hexa(0x04070bd9), screen.height() * 0.6);
    p.rect_filled(screen, 0.0, hexa(0x04070b80));
    let res = if m.spectate { None } else { career.last.as_ref() };
    let players = m.game().players.len();

    // Sections of the body and their heights.
    let w = (screen.width() - 40.0).min(1320.0);
    let bw = w - 56.0 - 12.0;
    let left_w = (bw * 0.44).floor();
    let rows = players.max(1) as f32;
    let h1 = 116.0;
    let mut h2 = (60.0 + rows * 20.0).max(200.0);
    let medal_w = bw - left_w - GAP - 2.0 * PAD;
    let per_row = ((medal_w / CELL_W).floor() as usize).max(1);
    let n_medals = res.map_or(0, |r| r.medals.len());
    // Few medals spread out and are drawn a little larger.
    let cell_w = (medal_w / n_medals.clamp(1, per_row) as f32).clamp(CELL_W, 90.0);
    let scale = (cell_w / CELL_W).min(1.25);
    let cell = Vec2::new(cell_w, 16.0 + 68.0 * scale + 42.0);
    let h3 = (36.0 + n_medals.div_ceil(per_row).max(1) as f32 * cell.y + 6.0).max(36.0 + 3.0 * 42.0 + 4.0);
    let h4 = 112.0;
    let fixed = HEAD_H + FOOT_H + 8.0 + if res.is_some() { h1 + h3 + h4 + 3.0 * GAP } else { 0.0 };
    // A taller window gives the timeline and the opponents more room.
    h2 += (screen.height() - 24.0 - fixed - h2).clamp(0.0, 90.0);
    let content = fixed - HEAD_H - FOOT_H - 8.0 + h2;
    let h = (fixed + h2).min(screen.height() - 24.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    theme::shadow(p, r, 10.0, 30.0, 80.0, hexa(0x000000cc));
    theme::vgrad(p, r, 10.0, &[(0.0, hexa(0x0d151ef5)), (1.0, hexa(0x070b10f7))]);
    theme::ring(p, r, 10.0, 1.0, hexa(0xffffff14));
    p.rect_filled(Rect::from_min_max(r.min + Vec2::new(6.0, 0.0), pos2(r.right() - 6.0, r.top() + 3.0)), 0.0, res_col);
    let inner = Rect::from_min_max(pos2(r.left() + 28.0, r.top()), pos2(r.right() - 28.0, r.bottom()));

    header(ui, p, m, res, inner, res_col, win, age);

    let body = Rect::from_min_max(pos2(inner.left(), r.top() + HEAD_H), pos2(inner.right(), r.bottom() - FOOT_H));
    p.line_segment([pos2(inner.left(), body.top() - 8.0), pos2(inner.right(), body.top() - 8.0)], Stroke::new(1.0, hexa(0xffffff10)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    child.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
    child.style_mut().spacing.scroll.bar_width = 6.0;
    let m_ro: &Match = m;
    let out = egui::ScrollArea::vertical().id_salt("aar").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.set_opacity((age / 0.35).clamp(0.0, 1.0));
        let (area, _) = ui.allocate_exact_size(Vec2::new(bw, content), Sense::hover());
        let mut y = area.top();
        let mut take = |h: f32| {
            let s = Rect::from_min_size(pos2(area.left(), y), Vec2::new(bw, h));
            y += h + GAP;
            s
        };
        if let Some(rs) = res {
            headline(ui, take(h1), rs, age);
            let s = take(h2);
            commanders(ui, Rect::from_min_size(s.min, Vec2::new(left_w, s.height())), m_ro, Some(rs));
            timeline(ui, Rect::from_min_max(pos2(s.left() + left_w + GAP, s.top()), s.max), m_ro, Some(&rs.trk), age);
            let s = take(h3);
            top_units(ui, Rect::from_min_size(s.min, Vec2::new(left_w, s.height())), m_ro, art, rs);
            medals(ui, Rect::from_min_max(pos2(s.left() + left_w + GAP, s.top()), s.max), rs, per_row, cell, age);
            progress(ui, take(h4), art, rs, &career.d.contracts, age);
        } else {
            let s = take(h2);
            commanders(ui, Rect::from_min_size(s.min, Vec2::new(left_w, s.height())), m_ro, None);
            timeline(ui, Rect::from_min_max(pos2(s.left() + left_w + GAP, s.top()), s.max), m_ro, None, age);
        }
    });
    // More above or below: fade that edge of the body.
    if out.state.clamped_offset().y > 2.0 {
        let f = Rect::from_min_max(body.min, pos2(body.right() - 10.0, body.top() + 14.0));
        theme::vgrad(p, f, 0.0, &[(0.0, hexa(0x0c131bf0)), (1.0, hexa(0x0c131b00))]);
    }
    if out.state.clamped_offset().y + out.inner_rect.height() < out.content_size.y - 2.0 {
        let f = Rect::from_min_max(pos2(body.left(), body.bottom() - 46.0), pos2(body.right() - 10.0, body.bottom()));
        theme::vgrad(p, f, 0.0, &[(0.0, hexa(0x080c1200)), (0.55, hexa(0x080c12fa)), (1.0, hexa(0x080c12ff))]);
        txt("Scroll for more", font(W::Regular, 10.5), theme::DIM).spaced(0.1).upper().paint(p, pos2(body.center().x, body.bottom() - 2.0), Align2::CENTER_BOTTOM);
    }

    // Buttons.
    let online = m.src.online();
    let mut labels: Vec<(&str, bool, u8)> = Vec::new();
    let next = m.camp.as_ref().map(|c| c.mission + 1).filter(|&n| n < faultline_core::campaign::MISSIONS.len());
    if m.camp.is_some() {
        if win && next.is_some() {
            labels.push(("Next mission", true, 4));
            labels.push(("Replay mission", false, 0));
        } else {
            labels.push((if win { "Replay mission" } else { "Retry mission" }, true, 0));
        }
        labels.push(("Campaign", false, 2));
    } else {
        if !online {
            labels.push(("Play again", true, 0));
        }
        if can_watch {
            labels.push(("Keep watching", false, 1));
        }
        labels.push(("Main menu", false, 2));
    }
    labels.push(("Exit game", false, 3));
    let bwid = 200.0;
    let total = labels.len() as f32 * bwid + (labels.len() - 1) as f32 * 12.0;
    let mut bx = r.center().x - total / 2.0;
    let by = r.bottom() - 16.0 - 44.0;
    let mut act = MatchAct::None;
    for (l, go, k) in labels {
        if theme::big_button(ui, Rect::from_min_size(pos2(bx, by), Vec2::new(bwid, 44.0)), l, go) {
            match k {
                0 => act = MatchAct::Restart,
                3 => act = MatchAct::Exit,
                4 => act = MatchAct::Mission(next.unwrap_or(0)),
                1 => m.spectate = true,
                _ => act = MatchAct::Quit,
            }
        }
        bx += bwid + 12.0;
    }
    let _ = ctx;
    act
}

/// Verdict, where and how long, who against, and the grade.
#[allow(clippy::too_many_arguments)]
fn header(ui: &mut egui::Ui, p: &egui::Painter, m: &Match, res: Option<&Res>, inner: Rect, res_col: Color32, win: bool, age: f32) {
    let ctx = ui.ctx().clone();
    let top = inner.top() + 16.0;
    let g = m.game();
    let points = g.won_on_points();
    let draw = g.over && g.win_team.is_none();
    let mission = crate::campaign::verdict(m);
    let verdict = if let Some((v, _)) = &mission {
        *v
    } else if m.spectate {
        "Battle over"
    } else if m.me_player().faction.surrenders() {
        "You Surrendered"
    } else if win {
        if points { "Strategic Victory" } else { "Victory" }
    } else if draw {
        "Draw"
    } else if points {
        "Strategic Defeat"
    } else {
        "Defeat"
    };
    let ease = 1.0 - (1.0 - age.clamp(0.0, 1.0)).powi(3);
    let vt = txt(verdict, font(W::Black, 38.0), theme::alpha(res_col, ease)).spaced(0.7 - 0.45 * ease).upper();
    theme::glow(p, Rect::from_min_size(pos2(inner.left(), top + 10.0), Vec2::new(vt.size(&ctx).x, 24.0)), 12.0, 26.0, theme::alpha(res_col, 0.2 * ease));
    let vr = vt.paint(p, pos2(inner.left(), top), Align2::LEFT_TOP);
    // Say why when it was not a straight knockout.
    let why = if let Some((_, w)) = mission.as_ref().filter(|(_, w)| !w.is_empty()) {
        Some(w.as_str())
    } else if points && (win || m.spectate) {
        Some("Won on strategic points: more of the map held, for long enough.")
    } else if points {
        Some("Lost on strategic points: the enemy held more of the map for long enough.")
    } else if draw && !m.spectate {
        Some("No side was left standing.")
    } else {
        None
    };
    if let Some(why) = why {
        // Between the verdict and the grade badge on the right.
        let w = (inner.right() - 200.0 - vr.right() - 18.0).max(120.0);
        txt(why, font(W::Regular, 13.0), theme::alpha(theme::TX, ease)).width(w).rows(2).paint(p, pos2(vr.right() + 18.0, top + 4.0), Align2::LEFT_TOP);
    }
    let mapn = cat::map(&m.map_id).map_or("", |d| cat::s(d, "name"));
    let mut sub = format!("{mapn}  ·  {}", theme::clock(m.seconds()));
    let y = top + 47.0;
    if m.spectate {
        sub += &format!("  ·  {} commanders", g.players.len());
        txt(&sub, font(W::Regular, 13.0), theme::DIM).paint(p, pos2(inner.left(), y), Align2::LEFT_TOP);
    } else {
        let pl = m.me_player();
        let gen = cat::general(&pl.general).map_or("", |g| cat::s(g, "title"));
        sub += &format!("  ·  {}", cat::faction_name(pl.faction));
        if !gen.is_empty() {
            sub += &format!(", {gen}");
        }
        sub += "  ·  ";
        let a = txt(&sub, font(W::Regular, 13.0), theme::DIM).paint(p, pos2(inner.left(), y), Align2::LEFT_TOP);
        let foes: Vec<usize> = (0..g.players.len()).filter(|&i| g.players[i].team != pl.team).collect();
        let allies: Vec<usize> = (0..g.players.len()).filter(|&i| i != m.me && g.players[i].team == pl.team).collect();
        let mut vs = match foes.as_slice() {
            [one] => format!("vs {}", seat_name(m, *one)),
            _ => format!("vs {} opponents", foes.len()),
        };
        if !allies.is_empty() {
            vs += &format!(", with {}", if allies.len() == 1 { "1 ally".to_owned() } else { format!("{} allies", allies.len()) });
        }
        let b = txt(&vs, font(W::Semi, 13.0), theme::TX).paint(p, pos2(a.right(), y), Align2::LEFT_TOP);
        p.add(egui::Shape::dashed_line(&[pos2(b.left(), b.bottom() + 1.0), pos2(b.right(), b.bottom() + 1.0)], Stroke::new(1.0, theme::DIM), 2.0, 2.0));
        if let Some((t, by)) = res.and_then(|rs| rs.trk.out.get(&m.me)) {
            let who = by.map_or(String::new(), |i| format!(" by {}", seat_name(m, i)));
            txt(&format!("  ·  knocked out at {}{who}", theme::clock(*t)), font(W::Regular, 13.0), theme::DIM).paint(p, pos2(b.right(), y), Align2::LEFT_TOP);
        }
        tip(ui, b.expand(4.0), "vs", 380.0, |ui| {
            t_head(ui, "Opponents");
            for &i in &foes {
                t_pair(ui, &seat_name(m, i), &seat_detail(m, i));
            }
            if !allies.is_empty() {
                t_rule(ui);
                t_head(ui, "Allies");
                for &i in &allies {
                    t_pair(ui, &seat_name(m, i), &seat_detail(m, i));
                }
            }
        });
    }
    // Grade.
    let Some(rs) = res else { return };
    let (gc, gt) = match rs.grade {
        'S' => (hex(0xffd040), "Outstanding"),
        'A' => (hex(0x4ade80), "Excellent"),
        'B' => (hex(0x6fc3ff), "Solid"),
        'C' => (hex(0xc8d2dc), "Hard fought"),
        _ => (hex(0xf08070), "Rough day"),
    };
    let ks = ((age - 0.3) / 0.4).clamp(0.0, 1.0);
    let c = pos2(inner.right() - 30.0, top + 29.0);
    p.circle_filled(c, 29.0, hexa(0x00000050));
    p.circle_stroke(c, 28.0, Stroke::new(3.0, theme::alpha(gc, ks)));
    txt(&rs.grade.to_string(), font(W::Black, 34.0), theme::alpha(gc, ks)).paint(p, c + Vec2::new(0.0, -1.0), Align2::CENTER_CENTER);
    let pts: f32 = rs.grade_pts.iter().sum();
    let tx = c.x - 42.0;
    txt("Grade", font(W::Bold, 10.5), theme::DIM).spaced(0.16).upper().paint(p, pos2(tx, top + 6.0), Align2::RIGHT_TOP);
    let word = txt(gt, font(W::Bold, 16.0), theme::alpha(gc, ks)).paint(p, pos2(tx, top + 20.0), Align2::RIGHT_TOP);
    txt(&format!("{pts:.0} of 100 points"), font(W::Regular, 11.5), theme::DIM).paint(p, pos2(tx, top + 42.0), Align2::RIGHT_TOP);
    let area = Rect::from_min_max(pos2(word.left().min(tx - 110.0), top), pos2(inner.right(), top + 60.0));
    tip(ui, area, "grade", 330.0, |ui| {
        t_head(ui, &format!("Grade {}: {gt}", rs.grade));
        t_row(ui, "Result", &format!("{:.0} of 40", rs.grade_pts[0]));
        t_row(ui, "Pace: score per minute", &format!("{:.0} of 35", rs.grade_pts[1]));
        t_row(ui, "Exchange: value destroyed to lost", &format!("{:.0} of 25", rs.grade_pts[2]));
        t_rule(ui);
        t_dim(ui, "S from 85 points, A from 70, B from 55, C from 40.");
    });
}

/// Score, the forces destroyed and lost by class, and the economy.
fn headline(ui: &mut egui::Ui, r: Rect, rs: &Res, age: f32) {
    let p = ui.painter().clone();
    let t = &rs.trk;
    let (w1, w3) = ((r.width() * 0.255).floor(), (r.width() * 0.28).floor());
    let c1 = Rect::from_min_size(r.min, Vec2::new(w1, r.height()));
    let c3 = Rect::from_min_max(pos2(r.right() - w3, r.top()), r.max);
    let c2 = Rect::from_min_max(pos2(c1.right() + 28.0, r.top()), pos2(c3.left() - 28.0, r.bottom()));
    for x in [c1.right() + 14.0, c3.left() - 14.0] {
        p.line_segment([pos2(x, r.top() + 2.0), pos2(x, r.bottom() - 6.0)], Stroke::new(1.0, hexa(0xffffff12)));
    }

    // Score.
    let cap = caption(&p, c1.min, "Score");
    if rs.new_best {
        let nb = Rect::from_min_size(pos2(cap.right() + 10.0, c1.top() - 2.0), Vec2::new(66.0, 15.0));
        p.rect_filled(nb, 3.0, theme::GOLD);
        txt("New best", font(W::Bold, 9.5), hex(0x1a1200)).spaced(0.08).upper().paint(&p, nb.center(), Align2::CENTER_CENTER);
    }
    let k = ((age - 0.2) / 1.2).clamp(0.0, 1.0);
    let shown = (rs.score as f32 * (1.0 - (1.0 - k).powi(3))).round() as i64;
    txt(&theme::thousands(shown), font(W::Black, 46.0), theme::GOLD).paint(&p, c1.min + Vec2::new(0.0, 13.0), Align2::LEFT_TOP);
    let parts = t.score_parts(rs.income);
    let n = |v: f64| theme::thousands(v.round() as i64);
    txt(&format!("{} destruction  ·  {} economy  ·  {} field", n(parts[0]), n(parts[1]), n(parts[2])), font(W::Regular, 11.5), theme::DIM)
        .width(w1 - 4.0)
        .rows(2)
        .paint(&p, c1.min + Vec2::new(0.0, 74.0), Align2::LEFT_TOP);
    tip(ui, c1, "score", 340.0, |ui| {
        t_head(ui, &format!("Score {}", theme::thousands(i64::from(rs.score))));
        t_row(ui, "Destruction", &n(parts[0]));
        t_dim(ui, &format!("A tenth of the value of what you destroyed ({}); buildings count half again.", dollars(t.kv.iter().sum())));
        t_row(ui, "Economy", &n(parts[1]));
        t_dim(ui, &format!("2% of the {} you earned.", dollars(rs.income)));
        t_row(ui, "Field actions", &n(parts[2]));
        t_dim(
            ui,
            &format!(
                "{} supply crates × 150, {} promotions × 40, {} Heroic units × 250, {} sites captured × 60.",
                t.crates, t.promo, t.heroic, t.derrick
            ),
        );
    });

    // Forces.
    caption(&p, c2.min, "Forces destroyed and lost");
    let label_w = 82.0;
    let cw = (c2.width() - label_w) / 7.0;
    let col_x = |i: usize| c2.left() + label_w + cw * (i as f32 + 1.0);
    let (hy, y1, y2) = (c2.top() + 20.0, c2.top() + 35.0, c2.top() + 60.0);
    for (i, h) in CLASSES.iter().copied().chain(["Total", "Value"]).enumerate() {
        txt(h, font(W::Regular, 10.5), theme::DIM).paint(&p, pos2(col_x(i), hy), Align2::RIGHT_TOP);
    }
    p.line_segment([pos2(c2.left(), y2 - 3.0), pos2(c2.right(), y2 - 3.0)], Stroke::new(1.0, hexa(0xffffff0c)));
    let side = [("Destroyed", theme::ok(), &t.kc, &t.kv, &t.kd, y1, "k"), ("Lost", theme::bad(), &t.lost, &t.lv, &t.ld, y2, "l")];
    for (label, dot, n, v, defs, y, key) in side {
        p.circle_filled(pos2(c2.left() + 4.0, y + 11.0), 3.0, dot);
        txt(label, font(W::Semi, 12.5), theme::TX).paint(&p, pos2(c2.left() + 13.0, y + 11.0), Align2::LEFT_CENTER);
        for ci in 0..5 {
            let cell = Rect::from_min_max(pos2(col_x(ci) - cw + 6.0, y), pos2(col_x(ci) + 4.0, y + 22.0));
            let hov = n[ci] > 0
                && tip(ui, cell, &format!("{key}{ci}"), 280.0, |ui| {
                    t_head(ui, &format!("{} {}: {}", CLASSES[ci], label.to_lowercase(), n[ci]));
                    t_dim(ui, &format!("{} at catalog cost", dollars(v[ci])));
                    if key == "k" && ci == 1 && t.veh_by_inf > 0 {
                        t_dim(ui, &format!("{} of them destroyed by infantry", t.veh_by_inf));
                    }
                    t_rule(ui);
                    let mut kinds: Vec<(&String, &u32)> = defs.iter().filter(|(d, _)| career::class_of(d) == ci).collect();
                    kinds.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                    for (d, c) in kinds.iter().take(8) {
                        t_row(ui, career::def_name(d), &c.to_string());
                    }
                    if kinds.len() > 8 {
                        t_dim(ui, &format!("and {} other types", kinds.len() - 8));
                    }
                });
            if hov {
                p.rect_filled(cell, 4.0, hexa(0xffffff0c));
            }
            let (s, c) = if n[ci] == 0 { ("–".to_owned(), theme::DIM) } else { (n[ci].to_string(), theme::TX) };
            txt(&s, font(W::Bold, 16.0), c).paint(&p, pos2(col_x(ci), y + 11.0), Align2::RIGHT_CENTER);
        }
        txt(&n.iter().sum::<u32>().to_string(), font(W::Bold, 16.0), theme::TX).paint(&p, pos2(col_x(5), y + 11.0), Align2::RIGHT_CENTER);
        txt(&k_dollars(v.iter().sum()), font(W::Bold, 16.0), theme::GOLD).paint(&p, pos2(col_x(6), y + 11.0), Align2::RIGHT_CENTER);
    }
    let (dealt, lost) = (t.kv.iter().sum::<i64>(), t.lv.iter().sum::<i64>());
    let exch = if lost == 0 {
        "Nothing lost.".to_owned()
    } else {
        let ratio = dealt as f64 / lost as f64;
        format!("Exchange {ratio:.1} : 1, ${ratio:.2} of enemy forces destroyed for every $1 lost.")
    };
    let lost_units: u32 = t.lost[..4].iter().sum();
    let fielded = lost_units + rs.alive;
    let fielded = if fielded > 0 {
        format!("  You fielded {} and built {}; {}% of the units were lost.", plural(fielded, "unit", "units"), plural(t.made_b, "building", "buildings"), lost_units * 100 / fielded)
    } else {
        String::new()
    };
    txt(&format!("{exch}{fielded}"), font(W::Regular, 11.5), theme::DIM)
        .width(c2.width())
        .rows(2)
        .paint(&p, pos2(c2.left(), c2.top() + 86.0), Align2::LEFT_TOP);

    // Economy.
    caption(&p, c3.min, "Economy");
    let other = (rs.income - t.cash_oil - t.cash_other).max(0);
    let rows = [
        ("Income", k_dollars(rs.income), true),
        ("supply, trade and bounties", k_dollars(t.cash_other + other), false),
        ("captured sites", k_dollars(t.cash_oil), false),
        ("Spent", k_dollars(rs.spent), true),
        ("Sites", format!("{} captured, {} of {} held", t.derrick, rs.held, rs.sites), true),
    ];
    let mut y = c3.top() + 20.0;
    for (l, v, main) in rows {
        let (lc, f, x) = if main { (theme::TX, W::Semi, 0.0) } else { (theme::DIM, W::Regular, 12.0) };
        txt(l, font(f, 12.5), lc).paint(&p, pos2(c3.left() + x, y), Align2::LEFT_TOP);
        txt(&v, font(W::Semi, 12.5), if main { theme::TX } else { theme::DIM }).paint(&p, pos2(c3.right(), y), Align2::RIGHT_TOP);
        y += 18.5;
    }
    tip(ui, c3, "eco", 320.0, |ui| {
        t_head(ui, "Economy");
        t_row(ui, "Income", &dollars(rs.income));
        t_row(ui, "Captured sites", &dollars(t.cash_oil));
        t_row(ui, "Supply hauled and income buildings", &dollars(t.cash_other));
        t_row(ui, "Crates, salvage, refunds and other", &dollars(other));
        t_rule(ui);
        t_row(ui, "Spent, upkeep included", &dollars(rs.spent));
        t_row(ui, "Supply crates opened", &t.crates.to_string());
        t_row(ui, "Sites held at the end", &format!("{} of {}", rs.held, rs.sites));
    });
}

/// One row per commander, you first: what you did to each other, how busy
/// they were and how they ended. An observer sees everyone's totals.
fn commanders(ui: &mut egui::Ui, r: Rect, m: &Match, res: Option<&Res>) {
    let p = ui.painter().clone();
    card(&p, r, "Commanders");
    let g = m.game();
    let my_team = m.team();
    let own = |i: usize| res.is_some() && i == m.me;
    let mut list: Vec<usize> = (0..g.players.len()).collect();
    list.sort_by_key(|&i| !own(i));
    let x0 = r.left() + PAD;
    let xa = r.left() + r.width() * 0.44;
    let xb = r.left() + r.width() * 0.62;
    let xm = r.left() + r.width() * 0.70;
    let xc = xm + 12.0;
    let hy = r.top() + 36.0;
    let head = |t: &str, x: f32, al: Align2| {
        txt(t, font(W::Regular, 9.5), theme::DIM).spaced(0.04).upper().paint(&p, pos2(x, hy), al);
    };
    let (ha, hb) = if res.is_some() { ("You destroyed", "Lost to them") } else { ("Destroyed", "Lost") };
    head("Commander", x0, Align2::LEFT_TOP);
    head(ha, xa, Align2::RIGHT_TOP);
    head(hb, xb, Align2::RIGHT_TOP);
    head("APM", xm, Align2::RIGHT_TOP);
    head("Outcome", xc, Align2::LEFT_TOP);
    let nums = |i: usize| -> (u32, u32) {
        match res {
            Some(rs) => rs.trk.vs.get(&i).map_or((0, 0), |v| (v.killed, v.lost)),
            None => m.stats.get(i).map_or((0, 0), |s| (s.kills + s.razed, s.lost)),
        }
    };
    let (ma, mb) = list.iter().map(|&i| nums(i)).fold((1, 1), |a, b| (a.0.max(b.0), a.1.max(b.1)));
    // A few commanders get a second line each with their match totals.
    let rh = (r.bottom() - hy - 24.0) / list.len().max(1) as f32;
    let roomy = rh >= 40.0;
    let rh = rh.min(if roomy { 46.0 } else { 26.0 });
    for (k, &i) in list.iter().enumerate() {
        let y = hy + 18.0 + k as f32 * rh;
        let row = Rect::from_min_max(pos2(r.left() + 6.0, y), pos2(r.right() - 6.0, y + rh));
        let (a, b) = nums(i);
        let st = m.stats.get(i).cloned().unwrap_or_default();
        let pace = pace(m, i);
        let ally = res.is_some() && g.players[i].team == my_team;
        let out = res.and_then(|rs| rs.trk.out.get(&i).copied());
        let (how, hc, full) = match out {
            Some((t, Some(by))) if by == m.me && res.is_some() => {
                (format!("Out {}, by you", theme::clock(t)), theme::ok(), format!("Knocked out at {} by your forces.", theme::clock(t)))
            }
            Some((t, Some(by))) => (
                format!("Out {}, {}", theme::clock(t), seat_name(m, by)),
                theme::DIM,
                format!("Knocked out at {}; the last blow was {}'s.", theme::clock(t), seat_name(m, by)),
            ),
            Some((t, None)) => (format!("Out {}", theme::clock(t)), theme::DIM, format!("Knocked out at {}.", theme::clock(t))),
            None if g.players[i].defeated => ("Defeated".to_owned(), theme::DIM, "Defeated.".to_owned()),
            None if own(i) => ("You, standing".to_owned(), theme::TX, "You, still standing at the end.".to_owned()),
            None if ally => ("Ally, standing".to_owned(), theme::TX, "Your ally, still standing at the end.".to_owned()),
            None => ("Standing".to_owned(), theme::TX, "Still standing at the end.".to_owned()),
        };
        let hov = tip(ui, row, &format!("foe{k}"), 320.0, |ui| {
            t_head(ui, &seat_name(m, i));
            t_dim(ui, &seat_detail(m, i));
            t_text(ui, &full);
            t_rule(ui);
            if let Some(v) = res.and_then(|rs| rs.trk.vs.get(&i)) {
                t_row(ui, "You destroyed of theirs", &format!("{} ({})", v.killed, dollars(v.value)));
                t_row(ui, "They destroyed of yours", &format!("{} ({})", v.lost, dollars(v.lost_v)));
                t_rule(ui);
            }
            t_dim(ui, "Over the whole match");
            t_row(ui, "Units destroyed", &st.kills.to_string());
            t_row(ui, "Buildings razed", &st.razed.to_string());
            t_row(ui, "Units and buildings lost", &st.lost.to_string());
            t_row(ui, "Income", &dollars(st.earned));
            t_rule(ui);
            t_row(ui, "Actions per minute", &pace.rate.to_string());
            t_row(ui, "Busiest minute", &pace.busiest.to_string());
            t_row(ui, "Actions in all", &theme::thousands(i64::from(pace.total)));
            let pl = &g.players[i];
            let what = if m.seats.get(i).is_some_and(|s| s.ai.is_some()) || m.camp.is_some() && i != m.me {
                "Every order a computer gives counts as an action."
            } else if pl.inputs == 0 && pl.orders[0] > 0 {
                "Orders only: this player's version of the game does not count clicks."
            } else {
                "Clicks and hotkeys; the camera keys do not count."
            };
            t_dim(ui, what);
        });
        if hov {
            p.rect_filled(row, 4.0, hexa(0xffffff0a));
        }
        let cy = if roomy { y + 13.0 } else { y + rh / 2.0 };
        if roomy {
            txt(
                &format!("Whole match: {} and {} destroyed, {} income", plural(st.kills, "unit", "units"), plural(st.razed, "building", "buildings"), k_dollars(st.earned)),
                font(W::Regular, 11.0),
                theme::DIM,
            )
            .width(r.width() - 2.0 * PAD - 17.0)
            .paint(&p, pos2(x0 + 17.0, y + 31.0), Align2::LEFT_CENTER);
        }
        p.rect_filled(Rect::from_center_size(pos2(x0 + 5.0, cy), Vec2::splat(10.0)), 2.0, crate::world::player_color(m, i));
        let short = txt(cat::s(cat::faction(g.players[i].faction), "short"), font(W::Regular, 11.0), theme::DIM);
        let room = xa - 70.0 - (x0 + 17.0);
        let nr = txt(&seat_name(m, i), font(W::Semi, 12.5), theme::lifted(crate::world::player_color(m, i))).width(room).paint(&p, pos2(x0 + 17.0, cy), Align2::LEFT_CENTER);
        if nr.right() + 7.0 + short.size(ui.ctx()).x < xa - 66.0 {
            short.paint(&p, pos2(nr.right() + 7.0, cy + 0.5), Align2::LEFT_CENTER);
        }
        txt(&pace.rate.to_string(), font(W::Semi, 12.5), theme::TX).paint(&p, pos2(xm, cy), Align2::RIGHT_CENTER);
        for (v, mx, x, col) in [(a, ma, xa, theme::ok()), (b, mb, xb, theme::bad())] {
            if own(i) {
                txt("–", font(W::Regular, 12.5), theme::DIM).paint(&p, pos2(x, cy), Align2::RIGHT_CENTER);
                continue;
            }
            let top = v == mx && v > 0 && list.len() > 1;
            txt(&v.to_string(), font(if top { W::Bold } else { W::Regular }, 12.5), if v == 0 { theme::DIM } else { theme::TX }).paint(&p, pos2(x, cy), Align2::RIGHT_CENTER);
            let bar = Rect::from_min_size(pos2(x - 62.0, cy - 2.0), Vec2::new(30.0, 4.0));
            p.rect_filled(bar, 2.0, hex(0x04070a));
            let fw = bar.width() * v as f32 / mx as f32;
            if fw > 0.5 {
                p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(fw.max(2.0), 4.0)), 2.0, theme::alpha(col, if top { 1.0 } else { 0.55 }));
            }
        }
        txt(&how, font(W::Regular, 11.5), hc).width(r.right() - 8.0 - xc).paint(&p, pos2(xc, cy), Align2::LEFT_CENTER);
    }
}

fn moment_color(k: &str) -> Color32 {
    match k {
        "fb" | "hq" => theme::bad(),
        "hero" => hex(0xffe27a),
        "crate" => hex(0xb89a52),
        "out" => hex(0xdfe7ee),
        "land" => hex(0x4fd1c5),
        "take" => hex(0x7fd0ff),
        _ => theme::GOLD,
    }
}

/// Army value or actions per minute over time, one line per commander, with
/// the match's events as markers along the bottom. Hover reads values and
/// events at that time.
fn timeline(ui: &mut egui::Ui, card_r: Rect, m: &Match, trk: Option<&Tracker>, age: f32) {
    let p = ui.painter().clone();
    let title = card(&p, card_r, "Battle timeline");
    let id = egui::Id::new("aar timeline");
    let apm = pinned("apm") || ui.data(|d| d.get_temp(id)).unwrap_or(false);
    let mut tx = title.right() + 14.0;
    for (which, name) in [(false, "Army value"), (true, "Actions per minute")] {
        let on = apm == which;
        let t = txt(name, font(if on { W::Semi } else { W::Regular }, 11.5), if on { theme::TX } else { theme::DIM });
        let b = Rect::from_min_size(pos2(tx, card_r.top() + 7.0), Vec2::new(t.size(ui.ctx()).x + 18.0, 21.0));
        let resp = ui.interact(b, id.with(which), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if on || resp.hovered() {
            p.rect_filled(b, 4.0, hexa(if on { 0xffffff1c } else { 0xffffff0c }));
        }
        t.paint(&p, b.center(), Align2::CENTER_CENTER);
        if resp.clicked() {
            ui.data_mut(|d| d.insert_temp(id, which));
        }
        tx = b.right() + 4.0;
    }
    // Legend: the commanders in this match, wrapped; then the plot above it.
    let font_l = font(W::Regular, 11.0);
    let widths: Vec<f32> = m.seats.iter().map(|s| txt(&s.name, font_l.clone(), theme::DIM).size(ui.ctx()).x + 27.0).collect();
    let avail = card_r.width() - 2.0 * PAD - 120.0;
    let lines = if widths.iter().sum::<f32>() > avail { 2 } else { 1 };
    let per_line = widths.len().div_ceil(lines);
    for (i, s) in m.seats.iter().enumerate() {
        let (row, first) = (i / per_line, i / per_line * per_line);
        let x = card_r.left() + PAD + widths[first..i].iter().sum::<f32>();
        let y = card_r.bottom() - 12.0 - (lines - 1 - row) as f32 * 15.0;
        p.rect_filled(Rect::from_center_size(pos2(x + 5.0, y), Vec2::splat(9.0)), 2.0, crate::world::player_color(m, i));
        txt(&s.name, font_l.clone(), theme::lifted(crate::world::player_color(m, i))).paint(&p, pos2(x + 14.0, y), Align2::LEFT_CENTER);
    }
    if trk.is_some() {
        txt("◆ events: hover", font_l, theme::GOLD).paint(&p, pos2(card_r.right() - PAD, card_r.bottom() - 12.0), Align2::RIGHT_CENTER);
    }
    let r = Rect::from_min_max(card_r.min + Vec2::new(PAD, 34.0), card_r.max - Vec2::new(PAD, 8.0 + lines as f32 * 15.0 + 4.0));

    let hs: Vec<Vec<i64>> = m.stats.iter().enumerate().map(|(i, s)| if apm { pace(m, i).curve } else { s.hist.clone() }).collect();
    let unit = |v: i64| if apm { theme::thousands(v) } else { dollars(v) };
    let n = hs.iter().map(|h| h.len()).max().unwrap_or(0).max(2);
    let top = hs.iter().flat_map(|h| h.iter()).copied().max().unwrap_or(0).max(if apm { 20 } else { 1000 }) as f32;
    let mx = top * 1.12;
    let pad_b = 16.0;
    let base = r.bottom() - pad_b;
    let x_of = |j: usize| r.left() + j as f32 / (n - 1) as f32 * r.width();
    let y_of = |v: f32| base - v / mx * (base - r.top() - 4.0);
    for i in 0..=4 {
        let y = y_of(top * i as f32 / 4.0);
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0, hexa(0xffffff0d)));
    }
    txt(&if apm { unit(top as i64) } else { k_dollars(top as i64) }, font(W::Regular, 10.0), hex(0x7f8b97)).paint(&p, pos2(r.left() + 4.0, y_of(top) + 3.0), Align2::LEFT_TOP);
    let end = m.seconds().max(1.0);
    let step = [60.0, 120.0, 300.0, 600.0, 900.0].into_iter().find(|s| end / s <= 9.0).unwrap_or(1800.0);
    let mut tm = 0.0;
    while tm <= end {
        let x = (r.left() + (tm / end) as f32 * r.width()).clamp(r.left() + 12.0, r.right() - 12.0);
        txt(&theme::clock(tm), font(W::Regular, 10.0), hex(0x7f8b97)).paint(&p, pos2(x, r.bottom()), Align2::CENTER_BOTTOM);
        tm += step;
    }
    let k = ((age - 0.4) / 1.2).clamp(0.0, 1.0);
    let cut = r.left() + r.width() * (1.0 - (1.0 - k).powi(2));
    let clip = p.with_clip_rect(Rect::from_min_max(r.min, pos2(cut, r.bottom())).intersect(p.clip_rect()));
    let mine = |i: usize| i == m.me && !m.spectate;
    for (i, h) in hs.iter().enumerate().filter(|(i, h)| !h.is_empty() && !mine(*i)).chain(hs.iter().enumerate().filter(|(i, h)| !h.is_empty() && mine(*i))) {
        let col = crate::world::player_color(m, i);
        let pts: Vec<Pos2> = h.iter().enumerate().map(|(j, v)| pos2(x_of(j), y_of(*v as f32))).collect();
        if mine(i) {
            let mut mesh = egui::Mesh::default();
            for (j, q) in pts.iter().enumerate() {
                mesh.colored_vertex(*q, theme::alpha(col, 0.3));
                mesh.colored_vertex(pos2(q.x, base), theme::alpha(col, 0.0));
                if j > 0 {
                    let b = (j * 2) as u32;
                    mesh.add_triangle(b - 2, b - 1, b);
                    mesh.add_triangle(b - 1, b + 1, b);
                }
            }
            clip.add(egui::Shape::mesh(mesh));
        }
        clip.add(egui::Shape::line(pts, Stroke::new(if mine(i) { 2.4 } else { 1.3 }, theme::alpha(col, if mine(i) { 1.0 } else { 0.7 }))));
    }
    p.line_segment([pos2(r.left(), base), pos2(r.right(), base)], Stroke::new(1.0, hexa(0xffffff26)));
    let moments: &[career::Moment] = trk.map_or(&[], |t| &t.moments);
    let mx_of = |t: f64| r.left() + (t / end).clamp(0.0, 1.0) as f32 * r.width();

    // Hover: values and events at that time.
    let resp = ui.interact(r, ui.scope_id().with("timeline"), Sense::hover());
    let at = resp.hover_pos().map(|q| q.x).or_else(|| pinned("time").then(|| r.left() + r.width() * 0.62));
    let near = |t: f64, x: f32| (mx_of(t) - x).abs() <= 6.0;
    for mo in moments {
        let x = mx_of(mo.t);
        if x > cut {
            continue;
        }
        let c = moment_color(&mo.k);
        let big = at.is_some_and(|ax| near(mo.t, ax));
        let s = if big { 5.5 } else { 3.8 };
        p.add(egui::Shape::convex_polygon(vec![pos2(x, base - s), pos2(x + s, base), pos2(x, base + s), pos2(x - s, base)], c, Stroke::new(1.0, hex(0x0a0f14))));
    }
    let Some(ax) = at else { return };
    let j = (((ax - r.left()) / r.width()) * (n - 1) as f32).round().clamp(0.0, (n - 1) as f32) as usize;
    let x = x_of(j);
    p.line_segment([pos2(x, r.top()), pos2(x, base)], Stroke::new(1.0, hexa(0xffffff40)));
    let mut vals: Vec<(usize, i64)> = hs.iter().enumerate().filter_map(|(i, h)| h.get(j).map(|v| (i, *v))).collect();
    for (i, v) in &vals {
        p.circle_filled(pos2(x, y_of(*v as f32)), 3.0, crate::world::player_color(m, *i));
    }
    vals.sort_by(|a, b| b.1.cmp(&a.1));
    let here: Vec<&career::Moment> = moments.iter().filter(|mo| near(mo.t, ax)).collect();
    let mut tt = egui::Tooltip::for_widget(&resp).width(260.0);
    if resp.hover_pos().is_some() {
        tt = tt.at_pointer().gap(14.0);
    }
    tt.show(|ui| {
        ui.set_max_width(260.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.spacing_mut().interact_size.y = 16.0;
        t_head(ui, &theme::clock((j as f64 + 1.0) * 10.0));
        for mo in here.iter().take(6) {
            ui.label(RichText::new(format!("◆ {}  {}", theme::clock(mo.t), mo.text)).font(font(W::Regular, 12.5)).color(moment_color(&mo.k)));
        }
        if here.len() > 6 {
            t_dim(ui, &format!("and {} more", here.len() - 6));
        }
        if !here.is_empty() {
            t_rule(ui);
        }
        for (i, v) in &vals {
            ui.horizontal(|ui| {
                let (sq, _) = ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                ui.painter().rect_filled(sq, 2.0, crate::world::player_color(m, *i));
                ui.label(RichText::new(seat_name(m, *i)).font(font(W::Regular, 12.5)).color(theme::lifted(crate::world::player_color(m, *i))));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(unit(*v)).font(font(W::Semi, 12.5)).color(theme::TX));
                });
            });
        }
    });
}

/// The units that destroyed the most, with their records.
fn top_units(ui: &mut egui::Ui, r: Rect, m: &Match, art: &mut Art, rs: &Res) {
    let p = ui.painter().clone();
    let ctx = ui.ctx().clone();
    card(&p, r, "Top units");
    txt("by value destroyed", font(W::Regular, 10.5), theme::DIM).paint(&p, r.min + Vec2::new(PAD + 82.0, 12.5), Align2::LEFT_TOP);
    if rs.top.is_empty() {
        txt("No unit scored a kill this match.", font(W::Regular, 12.0), theme::DIM).paint(&p, r.min + Vec2::new(PAD, 40.0), Align2::LEFT_TOP);
    }
    for (i, u) in rs.top.iter().enumerate() {
        let row = Rect::from_min_size(pos2(r.left() + 6.0, r.top() + 34.0 + i as f32 * 42.0), Vec2::new(r.width() - 12.0, 40.0));
        if row.bottom() > r.bottom() - 2.0 {
            break;
        }
        let unit = cat::cat().unit(&u.def);
        let def = unit.or_else(|| cat::cat().building(&u.def));
        let name = def.map_or("Unit", |d| cat::s(d, "name"));
        let cost = def.map_or(0.0, |d| cat::n(d, "cost"));
        let rank = faultline_core::RANKS[usize::from(u.vet.min(3))].0;
        let fate = match &u.lost {
            Some((t, by, owner)) => {
                let what = by.as_deref().map_or("enemy fire".to_owned(), |d| format!("a {}", career::def_name(d)));
                let whose = if *owner == usize::MAX { String::new() } else { format!(" of {}", seat_name(m, *owner)) };
                format!("Destroyed at {} by {what}{whose}.", theme::clock(*t))
            }
            None if u.alive && !rank.is_empty() => format!("Survived the match, ranked {rank}."),
            None if u.alive => "Survived the match.".to_owned(),
            None => "Lost before the end.".to_owned(),
        };
        let hov = tip(ui, row, &format!("unit{i}"), 300.0, |ui| {
            t_head(ui, &career::unit_label(u.id, &u.def));
            t_text(ui, &fate);
            t_rule(ui);
            for (ci, c) in CLASSES.iter().enumerate() {
                if u.by[ci] > 0 {
                    t_row(ui, &format!("{c} destroyed"), &u.by[ci].to_string());
                }
            }
            t_row(ui, "Value destroyed", &dollars(u.value));
            if cost > 0.0 {
                t_row(ui, "Its own cost", &dollars(cost as i64));
                t_dim(ui, &format!("It destroyed {:.1} times what it cost.", u.value as f64 / cost));
            }
        });
        if hov {
            p.rect_filled(row, 5.0, hexa(0xffffff0a));
        }
        let pr = Rect::from_min_size(row.min + Vec2::new(8.0, 3.0), Vec2::new(50.0, 34.0));
        let pic = def.map_or(u.def.clone(), cat::pic_id);
        if let Some(tex) = art.any(&ctx, &pic) {
            theme::cover(&p, pr, 4.0, &tex, Color32::WHITE);
        }
        theme::ring(&p, pr, 4.0, 1.0, if i == 0 { hexa(0xffd04090) } else { hexa(0xffffff18) });
        let tx = pr.right() + 10.0;
        let nr = txt(name, font(W::Bold, 13.0), theme::TX).paint(&p, pos2(tx, row.top() + 4.0), Align2::LEFT_TOP);
        let mut nx = nr.right() + 6.0;
        if unit.is_some() {
            nx = txt(&format!("“{}”", career::callsign(u.id)), font(W::Regular, 12.5), theme::DIM).paint(&p, pos2(nx, row.top() + 4.5), Align2::LEFT_TOP).right() + 8.0;
        }
        if i == 0 {
            let tg = Rect::from_min_size(pos2(nx, row.top() + 6.0), Vec2::new(30.0, 13.0));
            p.rect_filled(tg, 3.0, theme::GOLD);
            txt("MVP", font(W::Black, 9.0), hex(0x1a1200)).spaced(0.12).paint(&p, tg.center(), Align2::CENTER_CENTER);
        }
        let kills = if unit.is_some() || u.kills > 0 { format!("{}  ·  ", plural(u.kills, "kill", "kills")) } else { String::new() };
        txt(&format!("{kills}{} destroyed", k_dollars(u.value)), font(W::Regular, 11.5), theme::DIM).paint(&p, pos2(tx, row.top() + 22.0), Align2::LEFT_TOP);
        let (st, sc) = match (&u.lost, u.alive) {
            (Some((t, _, _)), _) => (format!("Lost {}", theme::clock(*t)), hex(0xf08070)),
            (None, true) if !rank.is_empty() => (format!("Survived · {rank}"), hex(0x7cf0a6)),
            (None, true) => ("Survived".to_owned(), hex(0x7cf0a6)),
            (None, false) => ("Lost".to_owned(), hex(0xf08070)),
        };
        txt(&st, font(W::Regular, 11.5), sc).paint(&p, pos2(row.right() - 8.0, row.top() + 22.0), Align2::RIGHT_TOP);
    }
}

/* ---------- medals ---------- */

/// Base, highlight and shadow of bronze, silver and gold.
const METALS: [(u32, u32, u32); 3] = [(0xb5763f, 0xedc097, 0x643a1b), (0xb1bcc7, 0xf4f7fa, 0x5d6873), (0xe0ae22, 0xffe99a, 0x86600a)];

fn fan(p: &egui::Painter, c: Pos2, pts: Vec<Pos2>, col: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(c, col);
    for q in &pts {
        mesh.colored_vertex(*q, col);
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(egui::Shape::mesh(mesh));
    p.add(egui::Shape::closed_line(pts, Stroke::new(1.0, col)));
}
fn ngon(c: Pos2, n: usize, r0: f32, r1: f32, rot: f32) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = rot + i as f32 / n as f32 * std::f32::consts::TAU;
            let r = if i % 2 == 0 { r0 } else { r1 };
            pos2(c.x + a.cos() * r, c.y + a.sin() * r)
        })
        .collect()
}

/// A ribbon with the medal hanging from it, 44 by 68 points times `s`,
/// `top` its top centre. `metal` None draws it unearned, in grey.
pub fn draw_medal(p: &egui::Painter, top: Pos2, s: f32, md: &Medal, metal: Option<usize>, a: f32) {
    let grey = |c: Color32| {
        let l = (0.3 * f32::from(c.r()) + 0.59 * f32::from(c.g()) + 0.11 * f32::from(c.b())) * 0.55 + 20.0;
        Color32::from_gray(l as u8)
    };
    let col = |v: u32| theme::alpha(if metal.is_some() { hex(v) } else { grey(hex(v)) }, a);
    let (base, light, dark) = metal.map_or((0x5a636c, 0x8f99a3, 0x30363c), |i| METALS[i.min(2)]);
    let (base, light, dark) = (theme::alpha(hex(base), a), theme::alpha(hex(light), a), theme::alpha(hex(dark), a));
    let shade = |k: f32| theme::alpha(Color32::BLACK, k * a);

    // Ribbon.
    let (hw, y0, y1) = (13.0 * s, top.y + 3.0 * s, top.y + 27.0 * s);
    let rib = Rect::from_min_max(pos2(top.x - hw, y0), pos2(top.x + hw, y1));
    let (field, stripe, layout) = md.ribbon;
    p.rect_filled(rib, 0.0, col(field));
    let band = |x0: f32, x1: f32| {
        p.rect_filled(Rect::from_min_max(pos2(rib.left() + rib.width() * x0, y0), pos2(rib.left() + rib.width() * x1, y1)), 0.0, col(stripe));
    };
    match layout {
        0 => band(0.38, 0.62),
        1 => {
            band(0.08, 0.24);
            band(0.76, 0.92);
        }
        2 => {
            band(0.2, 0.3);
            band(0.45, 0.55);
            band(0.7, 0.8);
        }
        3 => {
            band(0.0, 0.1);
            band(0.32, 0.68);
            band(0.9, 1.0);
        }
        4 => band(0.5, 1.0),
        _ => {
            band(0.27, 0.41);
            band(0.59, 0.73);
        }
    }
    p.rect_filled(Rect::from_min_max(rib.min, pos2(rib.left() + 2.5 * s, y1)), 0.0, shade(0.22));
    p.rect_filled(Rect::from_min_max(pos2(rib.right() - 2.5 * s, y0), rib.max), 0.0, shade(0.22));
    // The fold down to the ring, and the bar the ribbon hangs from.
    fan(p, pos2(top.x, y1 + 2.0 * s), vec![pos2(rib.left(), y1), pos2(rib.right(), y1), pos2(top.x, y1 + 6.5 * s)], theme::mix(col(field), Color32::BLACK, 0.45));
    p.rect_filled(Rect::from_min_max(pos2(top.x - hw - 2.0 * s, top.y), pos2(top.x + hw + 2.0 * s, top.y + 4.0 * s)), 1.5 * s, dark);
    p.rect_filled(Rect::from_min_max(pos2(top.x - hw - 1.0 * s, top.y + 0.8 * s), pos2(top.x + hw + 1.0 * s, top.y + 2.2 * s)), 0.5 * s, base);
    p.circle_stroke(pos2(top.x, y1 + 6.5 * s), 2.6 * s, Stroke::new(1.4 * s, base));

    // The medal: round for combat, six-sided for operations, a star for command.
    let rr = 16.0 * s;
    let c = pos2(top.x, y1 + 8.5 * s + rr);
    let inner = theme::mix(base, dark, 0.62);
    match md.group {
        Group::Combat => {
            p.circle_filled(c, rr, dark);
            p.circle_filled(c, rr - 1.4 * s, base);
            p.circle_filled(c, rr - 4.0 * s, inner);
        }
        Group::Operations => {
            let rot = -std::f32::consts::FRAC_PI_2;
            fan(p, c, ngon(c, 6, rr + 1.5 * s, rr + 1.5 * s, rot), dark);
            fan(p, c, ngon(c, 6, rr, rr, rot), base);
            fan(p, c, ngon(c, 6, rr - 3.4 * s, rr - 3.4 * s, rot), inner);
        }
        Group::Command => {
            let rot = -std::f32::consts::FRAC_PI_2;
            fan(p, c, ngon(c, 16, rr + 2.5 * s, rr - 2.5 * s, rot), dark);
            fan(p, c, ngon(c, 16, rr + 1.0 * s, rr - 3.6 * s, rot), base);
            p.circle_filled(c, rr - 4.6 * s, inner);
            p.circle_stroke(c, rr - 4.6 * s, Stroke::new(0.8 * s, dark));
        }
    }
    let arc: Vec<Pos2> = (0..=10)
        .map(|i| {
            let t = 3.35 + i as f32 * 0.13;
            pos2(c.x + t.cos() * (rr - 2.6 * s), c.y + t.sin() * (rr - 2.6 * s))
        })
        .collect();
    p.add(egui::Shape::line(arc, Stroke::new(1.1 * s, theme::alpha(light, 0.7))));
    emblem(p, c, s, md.emblem, light, inner);
}

/// The device on a medal's face, within about 9 points of `c` times `s`.
fn emblem(p: &egui::Painter, c: Pos2, s: f32, e: Emblem, col: Color32, back: Color32) {
    let q = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let line = |a: Pos2, b: Pos2, w: f32| {
        p.line_segment([a, b], Stroke::new(w * s, col));
    };
    let path = |pts: Vec<Pos2>, w: f32| {
        p.add(egui::Shape::line(pts, Stroke::new(w * s, col)));
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(q(x0, y0), q(x1, y1)), 0.6 * s, c);
    };
    match e {
        Emblem::Drop => fan(p, q(0.0, 2.0), vec![q(0.0, -8.0), q(3.2, -2.0), q(5.0, 2.0), q(4.0, 5.5), q(0.0, 7.5), q(-4.0, 5.5), q(-5.0, 2.0), q(-3.2, -2.0)], col),
        Emblem::Burst => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let r1 = if k % 2 == 0 { 8.5 } else { 6.2 };
                line(q(a.cos() * 3.4, a.sin() * 3.4), q(a.cos() * r1, a.sin() * r1), 1.5);
            }
            p.circle_filled(c, 2.0 * s, col);
        }
        Emblem::Tank => {
            rect(-7.0, -0.5, 7.0, 3.5, col);
            p.rect_filled(Rect::from_min_max(q(-8.5, 4.2), q(8.5, 7.2)), 1.5 * s, col);
            rect(-4.0, -4.5, 2.5, -0.5, col);
            line(q(2.5, -2.8), q(9.0, -2.8), 1.6);
        }
        Emblem::Wing => fan(
            p,
            q(0.0, 1.0),
            vec![
                q(0.0, -8.5),
                q(1.6, -3.0),
                q(8.5, 3.5),
                q(8.5, 5.0),
                q(1.6, 3.5),
                q(1.2, 6.0),
                q(3.6, 8.0),
                q(-3.6, 8.0),
                q(-1.2, 6.0),
                q(-1.6, 3.5),
                q(-8.5, 5.0),
                q(-8.5, 3.5),
                q(-1.6, -3.0),
            ],
            col,
        ),
        Emblem::Anchor => {
            p.circle_stroke(q(0.0, -6.6), 1.8 * s, Stroke::new(1.3 * s, col));
            line(q(0.0, -4.8), q(0.0, 7.2), 1.7);
            line(q(-3.6, -2.4), q(3.6, -2.4), 1.5);
            path((0..=12).map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::PI;
                q(a.cos() * 6.2, 1.6 + a.sin() * 5.6)
            }).collect(), 1.6);
        }
        Emblem::Wall => {
            p.rect_stroke(Rect::from_min_max(q(-7.5, -5.5), q(7.5, 5.5)), 0.0, Stroke::new(1.3 * s, col), egui::StrokeKind::Middle);
            for y in [-1.8, 1.8] {
                line(q(-7.5, y), q(7.5, y), 1.1);
            }
            for (x, y0, y1) in [(-2.5, -5.5, -1.8), (2.5, -5.5, -1.8), (-5.0, -1.8, 1.8), (0.0, -1.8, 1.8), (5.0, -1.8, 1.8), (-2.5, 1.8, 5.5), (2.5, 1.8, 5.5)] {
                line(q(x, y0), q(x, y1), 1.1);
            }
        }
        Emblem::Crosshair => {
            p.circle_stroke(c, 5.6 * s, Stroke::new(1.4 * s, col));
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                line(q(x * 3.6, y * 3.6), q(x * 9.0, y * 9.0), 1.4);
            }
            p.circle_filled(c, 1.4 * s, col);
        }
        Emblem::Star => fan(p, c, ngon(c, 10, 8.8 * s, 3.7 * s, -std::f32::consts::FRAC_PI_2), col),
        Emblem::Wave => {
            for y0 in [3.0, 7.0] {
                path((0..=16).map(|i| {
                    let x = -8.0 + i as f32;
                    q(x, y0 + 1.3 * (x * 0.95).sin())
                }).collect(), 1.5);
            }
            path(vec![q(-4.0, -3.5), q(0.0, -8.0), q(4.0, -3.5)], 1.8);
            line(q(0.0, -7.5), q(0.0, 0.0), 1.8);
        }
        Emblem::Derrick => {
            line(q(-5.5, 7.5), q(0.0, -8.5), 1.5);
            line(q(5.5, 7.5), q(0.0, -8.5), 1.5);
            line(q(-3.8, 2.5), q(3.8, 2.5), 1.2);
            line(q(-2.1, -2.5), q(2.1, -2.5), 1.2);
            line(q(-3.8, 2.5), q(2.1, -2.5), 0.9);
            line(q(3.8, 2.5), q(-2.1, -2.5), 0.9);
            line(q(-7.5, 7.5), q(7.5, 7.5), 1.6);
        }
        Emblem::Flag => {
            line(q(-5.0, -8.0), q(-5.0, 8.0), 1.7);
            p.add(egui::Shape::convex_polygon(vec![q(-4.2, -7.5), q(7.5, -3.8), q(-4.2, 0.0)], col, Stroke::NONE));
        }
        Emblem::Crate => {
            p.rect_stroke(Rect::from_min_max(q(-6.5, -6.5), q(6.5, 6.5)), 0.0, Stroke::new(1.5 * s, col), egui::StrokeKind::Middle);
            line(q(-6.5, -6.5), q(6.5, 6.5), 1.1);
            line(q(6.5, -6.5), q(-6.5, 6.5), 1.1);
        }
        Emblem::Coin => {
            txt("$", font(W::Black, 16.0 * s), col).paint(p, c, Align2::CENTER_CENTER);
        }
        Emblem::Crown => {
            fan(p, q(0.0, 3.0), vec![q(-7.5, 6.0), q(-7.5, -4.5), q(-3.7, 0.5), q(0.0, -6.5), q(3.7, 0.5), q(7.5, -4.5), q(7.5, 6.0)], col);
        }
        Emblem::Scales => {
            line(q(0.0, -6.8), q(0.0, 6.8), 1.5);
            line(q(-7.0, -4.8), q(7.0, -4.8), 1.4);
            line(q(-3.6, 7.0), q(3.6, 7.0), 1.8);
            for x in [-7.0f32, 7.0] {
                line(q(x, -4.8), q(x - 2.4, 1.4), 0.9);
                line(q(x, -4.8), q(x + 2.4, 1.4), 0.9);
                line(q(x - 3.0, 1.8), q(x + 3.0, 1.8), 1.9);
            }
        }
        Emblem::Bolt => fan(p, q(0.0, 0.0), vec![q(2.5, -8.5), q(-5.0, 1.2), q(-0.8, 1.2), q(-2.5, 8.5), q(5.0, -1.2), q(0.8, -1.2)], col),
        Emblem::Tower => {
            rect(-5.0, -3.0, 5.0, 7.5, col);
            for x in [-6.5, -1.65, 3.2] {
                rect(x, -7.5, x + 3.3, -2.5, col);
            }
            rect(-1.7, 2.5, 1.7, 7.5, back);
        }
        Emblem::Shield => {
            p.add(egui::Shape::convex_polygon(vec![q(-6.5, -7.0), q(6.5, -7.0), q(6.5, 0.5), q(0.0, 8.0), q(-6.5, 0.5)], col, Stroke::NONE));
            p.add(egui::Shape::line(vec![q(-3.2, -1.2), q(-0.8, 1.6), q(3.4, -3.6)], Stroke::new(1.8 * s, back)));
        }
        Emblem::Arrow => {
            path(vec![q(-7.5, 5.5), q(-2.5, 0.5), q(0.5, 3.5), q(6.5, -4.5)], 1.8);
            path(vec![q(2.0, -4.6), q(6.5, -4.5), q(6.3, 0.0)], 1.8);
        }
        Emblem::Flame => {
            fan(p, q(0.0, 3.0), vec![q(0.5, -8.5), q(4.2, -2.5), q(5.5, 2.5), q(3.0, 7.0), q(-3.0, 7.0), q(-5.5, 2.5), q(-3.6, -1.5), q(-1.5, 0.5)], col);
            fan(p, q(0.0, 4.5), vec![q(0.3, 0.0), q(2.2, 3.6), q(1.2, 6.0), q(-1.2, 6.0), q(-2.2, 3.6)], back);
        }
        Emblem::Sword => {
            line(q(0.0, -8.5), q(0.0, 3.5), 2.2);
            line(q(-4.5, 3.5), q(4.5, 3.5), 1.8);
            line(q(0.0, 3.5), q(0.0, 7.2), 1.5);
            p.circle_filled(q(0.0, 8.0), 1.4 * s, col);
        }
    }
}

/// "×3" on the lower right of a medal.
fn count_badge(p: &egui::Painter, at: Pos2, n: u32) {
    let t = txt(&format!("×{n}"), font(W::Bold, 10.0), theme::TX);
    let w = t.size(p.ctx()).x + 9.0;
    let b = Rect::from_center_size(at, Vec2::new(w, 15.0));
    p.rect_filled(b, 7.5, hex(0x0a0f14));
    theme::ring(p, b, 7.5, 1.0, hexa(0xffffff50));
    t.paint(p, b.center(), Align2::CENTER_CENTER);
}

/// The grades of a medal as hover-card lines, the ones reached marked.
fn grade_lines(ui: &mut egui::Ui, md: &Medal, grade: u8) {
    for (i, t) in md.tiers.iter().enumerate() {
        let got = usize::from(grade) > i;
        let c = if got { hex(METALS[i].1) } else { theme::DIM };
        let mark = if got { "●" } else { "○" };
        ui.label(RichText::new(format!("{mark} {}: {}", career::GRADES[i], md.goal(*t))).font(font(W::Regular, 12.5)).color(c));
    }
}

fn medals(ui: &mut egui::Ui, r: Rect, rs: &Res, per_row: usize, size: Vec2, age: f32) {
    let s = (size.y - 58.0) / 68.0;
    let p = ui.painter().clone();
    card(&p, r, "Medals");
    if rs.medals.is_empty() {
        txt("No medals this match. The service record lists what earns each one.", font(W::Regular, 12.0), theme::DIM)
            .width(r.width() - 2.0 * PAD)
            .rows(2)
            .paint(&p, r.min + Vec2::new(PAD, 40.0), Align2::LEFT_TOP);
        return;
    }
    txt(&format!("{} earned  ·  +{} XP  ·  hover for the citation", rs.medals.len(), theme::thousands(rs.med_xp as i64)), font(W::Regular, 10.5), theme::DIM)
        .paint(&p, pos2(r.right() - PAD, r.top() + 12.5), Align2::RIGHT_TOP);
    let mut last: Option<Group> = None;
    for (i, e) in rs.medals.iter().enumerate() {
        let Some(md) = career::medal(e.id) else { continue };
        let (row, colm) = (i / per_row, i % per_row);
        let cell = Rect::from_min_size(pos2(r.left() + PAD + colm as f32 * size.x, r.top() + 34.0 + row as f32 * size.y), size);
        if last != Some(md.group) {
            if last.is_some() && colm > 0 {
                p.line_segment([pos2(cell.left(), cell.top() + 2.0), pos2(cell.left(), cell.bottom() - 42.0)], Stroke::new(1.0, hexa(0xffffff12)));
            }
            txt(md.group.name(), font(W::Regular, 9.5), theme::DIM).spaced(0.02).upper().paint(&p, cell.min + Vec2::new(4.0, 0.0), Align2::LEFT_TOP);
            last = Some(md.group);
        }
        let hov = tip(ui, cell.shrink2(Vec2::new(2.0, 0.0)), &format!("medal{i}"), 320.0, |ui| {
            ui.horizontal(|ui| {
                t_head(ui, md.name);
                if md.graded() {
                    ui.label(RichText::new(md.grade_name(e.grade).to_uppercase()).font(font(W::Bold, 11.0)).color(hex(METALS[md.metal(e.grade)].1)));
                }
            });
            t_text(ui, &e.cite);
            t_rule(ui);
            if md.graded() {
                grade_lines(ui, md, e.grade);
                match md.tiers.get(usize::from(e.grade)) {
                    Some(next) if md.unit.is_empty() => t_dim(ui, &format!("Next grade: {}.", md.goal(*next))),
                    Some(next) => t_dim(ui, &format!("Next grade at {next}: {} to go.", next.saturating_sub(e.have))),
                    None => t_dim(ui, "Highest grade."),
                }
            } else {
                t_dim(ui, &format!("Awarded for: {}", md.desc));
            }
            t_rule(ui);
            let times = if e.career == 1 { "Awarded for the first time.".to_owned() } else { format!("Awarded in {} matches of your career.", e.career) };
            let best = if md.graded() && e.best_before > 0 && e.grade > e.best_before {
                format!(" New best grade (was {}).", md.grade_name(e.best_before))
            } else if md.graded() && e.best_before > e.grade {
                format!(" Best grade so far: {}.", md.grade_name(e.best_before))
            } else {
                String::new()
            };
            t_dim(ui, &format!("{times}{best}"));
        });
        if hov {
            p.rect_filled(cell.shrink2(Vec2::new(2.0, 0.0)).translate(Vec2::new(0.0, 4.0)), 6.0, hexa(0xffffff0a));
        }
        let a = ((age - 0.9 - i as f32 * 0.12) / 0.3).clamp(0.0, 1.0);
        let top = pos2(cell.center().x, cell.top() + 16.0 + 6.0 * (1.0 - a));
        draw_medal(&p, top, s, md, Some(md.metal(e.grade)), a);
        if e.count > 1 {
            count_badge(&p, top + Vec2::new(15.0, 62.0) * s, e.count);
        }
        let below = cell.top() + 16.0 + 68.0 * s;
        if md.graded() {
            txt(md.grade_name(e.grade), font(W::Bold, 8.5), theme::alpha(hex(METALS[md.metal(e.grade)].0), a))
                .spaced(0.14)
                .upper()
                .paint(&p, pos2(cell.center().x, below + 3.0), Align2::CENTER_TOP);
        }
        centered(&p, md.name, font(W::Semi, 10.5), theme::alpha(theme::TX, a), pos2(cell.center().x, below + 15.0), size.x - 4.0, 2);
    }
}

/// Every medal of the game for the service record: earned ones in their best
/// grade with how often, the rest in grey. Hover says what earns each.
pub fn record_medals(ui: &mut egui::Ui, r: Rect, d: &career::Data) {
    let p = ui.painter().clone();
    let cols = 7;
    let rows = career::MEDALS.len().div_ceil(cols);
    let cw = r.width() / cols as f32;
    let ch = (r.height() / rows as f32).min(98.0);
    for (i, md) in career::MEDALS.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + (i % cols) as f32 * cw, r.top() + (i / cols) as f32 * ch), Vec2::new(cw, ch));
        let have = d.medals.get(md.id).copied().unwrap_or(0);
        let best = d.medal_best.get(md.id).copied().unwrap_or(u8::from(have > 0)).max(u8::from(have > 0));
        let hov = tip(ui, cell.shrink(2.0), &format!("rec{i}"), 300.0, |ui| {
            t_head(ui, md.name);
            t_dim(ui, md.group.name());
            if md.graded() {
                grade_lines(ui, md, best);
            } else {
                t_text(ui, md.desc);
            }
            t_rule(ui);
            t_dim(ui, &if have == 0 { "Not earned yet.".to_owned() } else { format!("Awarded in {have} matches.") });
        });
        if hov {
            p.rect_filled(cell.shrink(2.0), 6.0, hexa(0xffffff0a));
        }
        let s = 0.8;
        let top = pos2(cell.center().x, cell.top() + 5.0);
        draw_medal(&p, top, s, md, (have > 0).then(|| md.metal(best)), if have > 0 { 1.0 } else { 0.6 });
        if have > 1 {
            count_badge(&p, top + Vec2::new(15.0, 62.0) * s, have);
        }
        centered(&p, md.name, font(W::Semi, 10.5), theme::alpha(theme::TX, if have > 0 { 1.0 } else { 0.45 }), pos2(cell.center().x, cell.top() + 5.0 + 70.0 * s), cw - 6.0, 2);
    }
}

/* ---------- career ---------- */

/// Command level and XP, what the XP came from, contracts and records.
fn progress(ui: &mut egui::Ui, r: Rect, art: &mut Art, rs: &Res, next: &[career::Contract], age: f32) {
    let p = ui.painter().clone();
    let ctx = ui.ctx().clone();
    p.rect_filled(r, 8.0, hexa(0xffffff05));
    theme::ring(&p, r, 8.0, 1.0, hexa(0xffffff10));
    let w1 = 300.0f32.min(r.width() * 0.28);
    let w2 = 220.0f32.min(r.width() * 0.2);
    let c1 = Rect::from_min_size(r.min + Vec2::new(PAD, 12.0), Vec2::new(w1, r.height() - 22.0));
    let c2 = Rect::from_min_size(pos2(c1.right() + 28.0, c1.top()), Vec2::new(w2, c1.height()));
    let rest = r.right() - PAD - c2.right() - 28.0;
    let c3 = Rect::from_min_size(pos2(c2.right() + 28.0, c1.top()), Vec2::new((rest * 0.58).floor() - 14.0, c1.height()));
    let c4 = Rect::from_min_max(pos2(c3.right() + 28.0, c1.top()), pos2(r.right() - PAD, c1.bottom()));
    for x in [c2.left() - 14.0, c3.left() - 14.0, c4.left() - 14.0] {
        p.line_segment([pos2(x, r.top() + 12.0), pos2(x, r.bottom() - 12.0)], Stroke::new(1.0, hexa(0xffffff10)));
    }

    // Command level.
    let before = career::lv_pct(rs.before);
    let after = career::lv_pct(rs.after);
    let crossed = after.lv > before.lv;
    let kx = ((age - 1.2) / 0.9).clamp(0.0, 1.0);
    caption(&p, c1.min, "Command level");
    let mut tx = c1.left();
    if let Some(ins) = art.icons.insignia(&ctx, after.lv, theme::ACC) {
        let [iw, ih] = ins.resolution();
        let ir = Rect::from_min_size(c1.min + Vec2::new(0.0, 19.0), Vec2::new(30.0 * iw as f32 / ih as f32, 30.0));
        p.image(ins.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        tx = ir.right() + 10.0;
    }
    let tr = txt(career::title(after.lv), font(W::Bold, 15.0), theme::TX).paint(&p, pos2(tx, c1.top() + 18.0), Align2::LEFT_TOP);
    if crossed && kx >= 0.5 {
        let tg = Rect::from_min_size(pos2(tr.right() + 8.0, c1.top() + 20.0), Vec2::new(58.0, 14.0));
        p.rect_filled(tg, 3.0, theme::GOLD);
        txt("Level up", font(W::Bold, 9.0), hex(0x1a1200)).spaced(0.08).upper().paint(&p, tg.center(), Align2::CENTER_CENTER);
    }
    let streak = if rs.win && rs.streak > 1 { format!("  ·  {} wins in a row", rs.streak) } else { String::new() };
    let lvl = if kx >= 0.5 { after.lv } else { before.lv };
    txt(&format!("Level {lvl}{streak}"), font(W::Regular, 11.5), theme::DIM).paint(&p, pos2(tx, c1.top() + 37.0), Align2::LEFT_TOP);
    let frac = if crossed {
        if kx < 0.5 {
            before.p + (1.0 - before.p) * kx * 2.0
        } else {
            after.p * (kx - 0.5) * 2.0
        }
    } else {
        before.p + (after.p - before.p) * kx
    };
    xp_bar(&p, Rect::from_min_size(pos2(c1.left(), c1.top() + 58.0), Vec2::new(c1.width(), 8.0)), frac);
    let cur = if kx >= 0.5 { &after } else { &before };
    txt(&format!("{} / {} XP", theme::thousands(cur.into as i64), theme::thousands(cur.need as i64)), font(W::Regular, 11.0), theme::DIM)
        .paint(&p, pos2(c1.left(), c1.top() + 71.0), Align2::LEFT_TOP);
    txt(&career::next_title(after.lv), font(W::Regular, 11.0), theme::DIM).paint(&p, pos2(c1.right(), c1.top() + 71.0), Align2::RIGHT_TOP);

    // Where the XP came from.
    caption(&p, c2.min, "XP earned");
    txt(&format!("+{}", theme::thousands(rs.gained as i64)), font(W::Bold, 11.5), theme::GOLD).paint(&p, pos2(c2.right(), c2.top() - 1.0), Align2::RIGHT_TOP);
    let rows = [("Score", rs.score_xp), ("Victory", rs.win_xp), ("Battle fought", rs.play_xp), ("Medals", rs.med_xp), ("Contracts", rs.con_xp)];
    let mut y = c2.top() + 19.0;
    for (l, v) in rows.iter().filter(|x| x.1 > 0) {
        txt(l, font(W::Regular, 12.0), theme::DIM).paint(&p, pos2(c2.left(), y), Align2::LEFT_TOP);
        txt(&format!("+{}", theme::thousands(*v as i64)), font(W::Regular, 12.0), theme::TX).paint(&p, pos2(c2.right(), y), Align2::RIGHT_TOP);
        y += 14.5;
    }
    tip(ui, c2, "xp", 300.0, |ui| {
        t_head(ui, &format!("+{} XP", theme::thousands(rs.gained as i64)));
        t_row(ui, "Score × 0.4", &theme::thousands(rs.score_xp as i64));
        t_row(ui, "Victory, by the hardest opponent", &theme::thousands(rs.win_xp as i64));
        t_row(ui, "Battle fought to the end", &theme::thousands(rs.play_xp as i64));
        t_row(ui, "Medals: 100 each, 50 more per grade", &theme::thousands(rs.med_xp as i64));
        t_row(ui, "Contracts completed", &theme::thousands(rs.con_xp as i64));
    });

    // Contracts: the ones this match completed, then what is open.
    caption(&p, c3.min, "Contracts");
    let mut y = c3.top() + 19.0;
    let mut lines = 0;
    for (t, xp) in rs.done_c.iter().take(4) {
        txt(&format!("✓ {t}"), font(W::Regular, 12.0), theme::ok()).width(c3.width() - 64.0).paint(&p, pos2(c3.left(), y), Align2::LEFT_TOP);
        txt(&format!("+{}", theme::thousands(*xp as i64)), font(W::Regular, 12.0), theme::GOLD).paint(&p, pos2(c3.right(), y), Align2::RIGHT_TOP);
        y += 14.5;
        lines += 1;
    }
    for k in next.iter().take(5 - lines) {
        txt(&format!("○ {}", k.text()), font(W::Regular, 12.0), theme::DIM).width(c3.width() - 64.0).paint(&p, pos2(c3.left(), y), Align2::LEFT_TOP);
        txt(&format!("{} / {}", k.have, k.goal), font(W::Regular, 12.0), theme::DIM).paint(&p, pos2(c3.right(), y), Align2::RIGHT_TOP);
        y += 14.5;
    }
    tip(ui, c3, "contracts", 320.0, |ui| {
        if !rs.done_c.is_empty() {
            t_head(ui, "Completed this match");
            for (t, xp) in &rs.done_c {
                t_row(ui, t, &format!("+{} XP", theme::thousands(*xp as i64)));
            }
            t_rule(ui);
        }
        t_head(ui, "Open contracts");
        for k in next {
            t_row(ui, &format!("{} ({} of {})", k.text(), k.have, k.goal), &format!("+{} XP", theme::thousands(k.xp() as i64)));
        }
    });

    // Records.
    caption(&p, c4.min, "Records");
    let mut y = c4.top() + 19.0;
    if rs.recs.is_empty() {
        txt("No career record broken.", font(W::Regular, 12.0), theme::DIM).width(c4.width()).paint(&p, pos2(c4.left(), y), Align2::LEFT_TOP);
    }
    for rec in rs.recs.iter().take(5) {
        txt(&format!("★ {rec}"), font(W::Regular, 12.0), theme::GOLD).width(c4.width()).paint(&p, pos2(c4.left(), y), Align2::LEFT_TOP);
        y += 14.5;
    }
    if !rs.recs.is_empty() {
        tip(ui, c4, "records", 300.0, |ui| {
            t_head(ui, "New career records");
            for rec in &rs.recs {
                t_text(ui, rec);
            }
        });
    }
}
