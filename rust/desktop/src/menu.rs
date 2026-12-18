//! Full-screen pages (`.scr` in the browser game): the main menu with the
//! career card, skirmish setup, how to play, photo credits, service record,
//! LAN multiplayer, pause, and the after-action report.

use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{art::Art, career, cat, App, Match, Overlay, Screen};
use eframe::egui::{self, pos2, text::LayoutJob, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use faultline_core::{Faction, Game, LanClient, LanHost};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotKind {
    You,
    Ai(u8),
    /// A seat for a player joining over the network (LAN setup only).
    Guest,
    Closed,
}
#[derive(Clone, Debug)]
pub struct Slot {
    pub kind: SlotKind,
    pub faction: Option<Faction>,
    pub general: Option<String>,
    /// 0 none, 1-4 team number.
    pub team: u8,
    pub color: usize,
}
#[derive(Clone, Debug)]
pub struct Setup {
    pub map: String,
    pub slots: Vec<Slot>,
    pub credits: i32,
    pub fog: bool,
    pub drops: bool,
    pub vp: bool,
    pub seed: u32,
    pub error: Option<String>,
}
impl Setup {
    pub fn new(map: &str) -> Self {
        let mut s = Self {
            map: map.into(),
            slots: Vec::new(),
            credits: 5000,
            fog: true,
            drops: true,
            vp: true,
            seed: seed_now(),
            error: None,
        };
        s.default_slots();
        s
    }
    /// One slot per start: you, then medium bots (`defaultSlots`).
    pub fn default_slots(&mut self) {
        let d = cat::map(&self.map);
        let n = d.and_then(|d| d["players"].as_u64()).unwrap_or(2) as usize;
        let teams: Vec<u8> = d
            .and_then(|d| d["teams"].as_array())
            .map(|a| a.iter().map(|v| v.as_u64().unwrap_or(0) as u8).collect())
            .unwrap_or_default();
        self.slots = (0..n)
            .map(|i| Slot {
                kind: if i == 0 { SlotKind::You } else { SlotKind::Ai(1) },
                faction: None,
                general: None,
                team: teams.get(i).copied().unwrap_or(0),
                color: i,
            })
            .collect();
    }
}
fn seed_now() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| (d.as_nanos() as u32) | 1)
}

#[derive(Default)]
pub struct LanForm {
    pub name: String,
    pub address: String,
    pub code: String,
    pub status: String,
    pub last_scan: Option<Instant>,
    /// Listens for LAN games without blocking the frame.
    pub scanner: Option<faultline_core::LanScanner>,
    /// Match service address (optional), kept in `lan.json`: lists games
    /// and gets internet guests through NATs and firewalls.
    pub directory: String,
    /// Ask the router to forward the game port (UPnP / NAT-PMP / PCP).
    pub open_router: bool,
    /// Windows Firewall state, and a check or fix in progress.
    pub firewall: crate::firewall::Rule,
    pub firewall_job: Option<std::sync::mpsc::Receiver<crate::firewall::Rule>>,
    /// Put the join code in LAN adverts.
    pub show_code: bool,
    /// Publish a hosted game on the match directory.
    pub list_online: bool,
    /// A join in progress (address lookup and handshake off the UI thread).
    pub joining: Option<std::sync::mpsc::Receiver<Result<LanClient, String>>>,
    /// A directory search in progress, and what it found.
    pub finding: Option<std::sync::mpsc::Receiver<Result<Vec<faultline_core::LanAdvertisement>, String>>>,
    pub online: Vec<faultline_core::LanAdvertisement>,
    loaded: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct LanSaved {
    name: String,
    directory: String,
    hide_code: bool,
    list_online: bool,
    no_router: bool,
}

impl LanForm {
    fn path() -> Option<std::path::PathBuf> {
        career::data_dir().map(|d| d.join("lan.json"))
    }
    /// Name, directory and the two switches from the last session.
    pub fn load_saved(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let saved: LanSaved = Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        self.name = if saved.name.trim().is_empty() { "Player".into() } else { saved.name };
        self.directory = saved.directory;
        self.show_code = !saved.hide_code;
        self.list_online = saved.list_online;
        self.open_router = !saved.no_router;
        if cfg!(windows) {
            self.firewall = crate::firewall::Rule::Checking;
            self.firewall_job = Some(crate::firewall::check_async());
        }
    }
    pub fn save(&self) {
        let saved = LanSaved {
            name: self.name.clone(),
            directory: self.directory.clone(),
            hide_code: !self.show_code,
            list_online: self.list_online,
            no_router: !self.open_router,
        };
        if let (Some(p), Ok(s)) = (Self::path(), serde_json::to_string_pretty(&saved)) {
            let _ = career::write_atomic(&p, s.as_bytes());
        }
    }
}

/// A bot battle for the menu backdrop (the browser menu shows one too).
pub fn demo_match() -> Option<Match> {
    let maps: Vec<&str> = cat::maps()
        .into_iter()
        .filter(|m| m["players"].as_u64().unwrap_or(9) <= 4)
        .filter_map(|m| m["id"].as_str())
        .filter(|id| crate::world::mini_colors(id).is_some())
        .collect();
    if maps.is_empty() {
        return None;
    }
    let seed = seed_now();
    let mut s = Setup::new(maps[seed as usize % maps.len()]);
    s.seed = seed;
    for sl in &mut s.slots {
        sl.kind = SlotKind::Ai(2);
    }
    let mut m = crate::start_match(&s, true).ok()?;
    m.spectate = true;
    // Start a couple of minutes in so there is something to look at.
    if let crate::Source::Local(g) = &mut m.src {
        for _ in 0..30 * 90 {
            for i in 0..g.players.len() {
                g.ai_step(i, 2).ok();
            }
            g.step();
        }
        g.drain_events();
    }
    Some(m)
}

/// `.scr` background: radial vignette over the battlefield.
fn scr_bg(p: &egui::Painter, r: Rect, center: Color32, edge: Color32) {
    theme::radial(p, r, 0.0, Vec2::new(0.5, 0.3), center, edge, r.width().max(r.height()) * 0.62);
}

fn block_input(ui: &mut egui::Ui, r: Rect, id: &str) {
    ui.interact(r, ui.scope_id().with(("block", id)), Sense::click_and_drag());
}

pub fn screens(ui: &mut egui::Ui, app: &mut App) {
    let screen = ui.ctx().content_rect();
    block_input(ui, screen, "scr");
    let p = ui.painter().clone();
    match app.screen {
        Screen::Menu => main_menu(ui, &p, app, screen),
        Screen::Setup => setup_screen(ui, &p, app, screen),
        Screen::Help => {
            if help_box(ui, &p, screen, theme::ACC) {
                app.screen = Screen::Menu;
            }
        }
        Screen::Credits => credits_screen(ui, &p, app, screen),
        Screen::Record => record_screen(ui, &p, app, screen),
        Screen::Multi => multi_screen(ui, &p, app, screen),
        Screen::Options => {
            let esc = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
            if options_box(ui, &p, screen) || esc {
                app.screen = Screen::Menu;
            }
        }
        Screen::Match => {}
    }
}

fn main_menu(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    scr_bg(p, screen, hexa(0x1a263359), hexa(0x06090de0));
    let ctx = ui.ctx().clone();
    let acc = theme::ACC;
    // Title block centred with the buttons.
    let h_total = 64.0 + 8.0 + 16.0 + 34.0 + 7.0 * (48.0 + 14.0);
    let mut y = screen.center().y - h_total / 2.0;
    let t1 = txt("FAULT", font(W::Heavy, 64.0), theme::TX).spaced(0.2);
    let t2 = txt("LINE", font(W::Heavy, 64.0), acc).spaced(0.2);
    let (w1, w2) = (t1.galley(&ctx).size().x, t2.size(&ctx).x);
    let x0 = screen.center().x - (w1 + w2) / 2.0;
    t1.paint(p, pos2(x0, y), Align2::LEFT_TOP);
    t2.paint(p, pos2(x0 + w1, y), Align2::LEFT_TOP);
    y += 64.0 + 8.0;
    txt("2030  ·  modern warfare skirmish", font(W::Regular, 12.0), theme::DIM)
        .spaced(0.34)
        .upper()
        .paint(p, pos2(screen.center().x, y), Align2::CENTER_TOP);
    y += 16.0 + 34.0;
    let items = [("Skirmish", true), ("Quick battle", false), ("Multiplayer", false), ("Options", false), ("How to play", false), ("Photo credits", false), ("Exit game", false)];
    for (i, (label, go)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(screen.center().x - 150.0, y), Vec2::new(300.0, 48.0));
        if theme::big_button(ui, r, label, *go) {
            match i {
                0 => {
                    app.lan_setup = false;
                    for sl in &mut app.setup.slots {
                        if sl.kind == SlotKind::Guest {
                            sl.kind = SlotKind::Ai(1);
                        }
                    }
                    app.screen = Screen::Setup;
                }
                1 => {
                    let small: Vec<&str> = cat::maps()
                        .into_iter()
                        .filter(|m| m["players"].as_u64().unwrap_or(9) <= 4)
                        .filter_map(|m| m["id"].as_str())
                        .collect();
                    let map = small[seed_now() as usize % small.len().max(1)];
                    let mut s = Setup::new(map);
                    s.seed = seed_now();
                    app.loading = Some((s, 0));
                }
                2 => app.screen = Screen::Multi,
                3 => app.screen = Screen::Options,
                4 => app.screen = Screen::Help,
                5 => app.screen = Screen::Credits,
                _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
        y += 48.0 + 14.0;
    }
    // Career card.
    let card = Rect::from_min_size(pos2(screen.right() - 34.0 - 300.0, screen.center().y - 133.0), Vec2::new(300.0, 266.0));
    let resp = ui.interact(card, ui.scope_id().with("career"), Sense::click());
    career_card(p, &ctx, &mut app.art, &app.career, card, acc, resp.hovered());
    if resp.clicked() {
        app.screen = Screen::Record;
    }
    crate::update::menu_badge(ui, p, screen);
}

fn career_card(p: &egui::Painter, ctx: &egui::Context, art: &mut Art, c: &career::CareerFile, r: Rect, acc: Color32, hov: bool) {
    theme::vgrad(p, r, 0.0, &[(0.0, hexa(0x111a23ee)), (1.0, hexa(0x090d12ee))]);
    theme::ring(p, r, 0.0, 1.0, if hov { acc } else { theme::LINE });
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)), 0.0, acc);
    let l = career::lv_pct(c.d.xp);
    let inner = r.shrink2(Vec2::new(16.0, 14.0));
    let mut y = inner.top();
    if let Some(ins) = art.icons.insignia(ctx, l.lv, acc) {
        let [w, h] = ins.resolution();
        let ih = 34.0;
        let iw = ih * w as f32 / h as f32;
        let ir = Rect::from_min_size(pos2(inner.left(), y + 2.0), Vec2::new(iw, ih));
        p.image(ins.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        let tx = ir.right() + 12.0;
        txt(career::title(l.lv), font(W::Bold, 16.0), theme::TX).spaced(0.04).paint(p, pos2(tx, y + 2.0), Align2::LEFT_TOP);
        txt(&format!("Command level {}", l.lv), font(W::Regular, 11.0), theme::DIM).spaced(0.1).upper().paint(p, pos2(tx, y + 24.0), Align2::LEFT_TOP);
    }
    y += 40.0 + 10.0;
    xp_bar(p, Rect::from_min_size(pos2(inner.left(), y), Vec2::new(inner.width(), 8.0)), l.p);
    y += 12.0;
    txt(&format!("{} / {} XP", theme::thousands(l.into as i64), theme::thousands(l.need as i64)), font(W::Regular, 11.0), theme::DIM).paint(p, pos2(inner.left(), y), Align2::LEFT_TOP);
    txt(&career::next_title(l.lv), font(W::Regular, 11.0), theme::DIM).paint(p, pos2(inner.right(), y), Align2::RIGHT_TOP);
    y += 26.0;
    let mut x = inner.left();
    for (v, label) in [
        (c.d.wins.to_string(), "Wins"),
        (c.d.streak.to_string(), "Streak"),
        (format!("{}/{}", c.d.medals.len(), career::MEDALS.len()), "Medals"),
    ] {
        let a = txt(&v, font(W::Bold, 15.0), theme::TX).paint(p, pos2(x, y), Align2::LEFT_TOP);
        let b = txt(label, font(W::Regular, 12.0), theme::DIM).paint(p, pos2(x, a.bottom() + 1.0), Align2::LEFT_TOP);
        x = a.right().max(b.right()) + 14.0;
    }
    y += 44.0;
    contracts(p, Rect::from_min_max(pos2(inner.left(), y), inner.max), &c.d.contracts, acc);
}

fn xp_bar(p: &egui::Painter, r: Rect, k: f32) {
    p.rect_filled(r, r.height() / 2.0, hex(0x04070a));
    let f = Rect::from_min_size(r.min, Vec2::new(r.width() * k.clamp(0.0, 1.0), r.height()));
    if f.width() > 1.0 {
        let mut m = egui::Mesh::default();
        m.colored_vertex(f.left_top(), hex(0xb8860b));
        m.colored_vertex(f.right_top(), theme::GOLD);
        m.colored_vertex(f.right_bottom(), theme::GOLD);
        m.colored_vertex(f.left_bottom(), hex(0xb8860b));
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(m));
    }
}

fn contracts(p: &egui::Painter, r: Rect, list: &[career::Contract], acc: Color32) -> f32 {
    let mut y = r.top();
    txt("Contracts", font(W::Bold, 10.0), acc).spaced(0.16).upper().paint(p, pos2(r.left(), y), Align2::LEFT_TOP);
    y += 16.0;
    for k in list {
        y += 6.0;
        txt(&k.text(), font(W::Regular, 12.0), theme::TX).width(r.width() - 70.0).paint(p, pos2(r.left(), y), Align2::LEFT_TOP);
        txt(&format!("+{} XP", theme::thousands(k.xp() as i64)), font(W::Regular, 12.0), theme::GOLD).paint(p, pos2(r.right(), y), Align2::RIGHT_TOP);
        y += 18.0;
        let bar = Rect::from_min_size(pos2(r.left(), y), Vec2::new(r.width(), 4.0));
        p.rect_filled(bar, 2.0, hex(0x04070a));
        p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * k.have as f32 / k.goal.max(1) as f32, 4.0)), 2.0, theme::OK);
        y += 4.0;
    }
    y
}

/* ---------- skirmish setup ---------- */

fn combo<T: Clone + PartialEq>(ui: &mut egui::Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, value: &mut T, opts: &[(T, String)]) -> bool {
    let mut changed = false;
    let cur = opts.iter().find(|o| o.0 == *value).map_or(String::new(), |o| o.1.clone());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    egui::ComboBox::from_id_salt(id)
        .selected_text(egui::RichText::new(cur).size(13.0))
        .width(r.width() - 8.0)
        .show_ui(&mut child, |ui| {
            for (v, label) in opts {
                if ui.selectable_label(*v == *value, egui::RichText::new(label).size(13.0)).clicked() {
                    *value = v.clone();
                    changed = true;
                }
            }
        });
    changed
}

fn setup_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x070b10e6));
    let inner = screen.shrink2(Vec2::new(34.0, 22.0));
    // The same page sets up a LAN game: "LAN player" seats wait for guests.
    let lan = app.lan_setup;
    let title = if lan { "Host a LAN game" } else { "Skirmish setup" };
    txt(title, font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(p, inner.min, Align2::LEFT_TOP);
    let row_top = inner.top() + 24.0 + 14.0;
    // Map list.
    let mut y = row_top;
    let s = &mut app.setup;
    for d in cat::maps() {
        let id = cat::s(d, "id").to_owned();
        let r = Rect::from_min_size(pos2(inner.left(), y), Vec2::new(250.0, 44.0));
        let resp = ui.interact(r, ui.scope_id().with(("mc", id.as_str())), Sense::click());
        let on = s.map == id;
        p.rect_filled(r, 0.0, if on { hex(0x1e2c3a) } else { theme::PAN });
        theme::ring(p, r, 0.0, 1.0, if on || resp.hovered() { theme::ACC } else { theme::LINE });
        txt(cat::s(d, "name"), font(W::Bold, 14.0), theme::TX).spaced(0.04).paint(p, pos2(r.left() + 11.0, r.top() + 7.0), Align2::LEFT_TOP);
        txt(&format!("{} players · {}", cat::n(d, "players"), cat::s(d, "biome")), font(W::Regular, 11.0), theme::DIM).paint(p, pos2(r.left() + 11.0, r.top() + 26.0), Align2::LEFT_TOP);
        if resp.clicked() && !on {
            s.map = id.clone();
            s.default_slots();
        }
        y += 44.0 + 6.0;
        if y > inner.bottom() - 44.0 {
            break;
        }
    }
    // Preview.
    let pv = Rect::from_min_size(pos2(inner.left() + 250.0 + 22.0, row_top), Vec2::splat(330.0));
    p.rect_filled(pv, 0.0, Color32::BLACK);
    if let Some(tex) = app.art.mini(&ctx, &s.map) {
        p.image(tex.id(), pv, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    theme::ring(p, pv, 0.0, 1.0, theme::LINE);
    let colors = cat::colors();
    if let Some(layout) = cat::cat().map_layout(&s.map) {
        let half = layout.grid_size as f32;
        let to = |x: f64, z: f64| pos2(pv.left() + (x as f32 + half) / (2.0 * half) * 330.0, pv.top() + (z as f32 + half) / (2.0 * half) * 330.0);
        for pt in &layout.supply_piles {
            p.rect_filled(Rect::from_center_size(to(pt.x, pt.z), Vec2::splat(4.0)), 0.0, theme::GOLD);
        }
        for pt in &layout.derricks {
            let c = to(pt.x, pt.z);
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(6.0)), 0.0, hex(0x111111));
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(4.0)), 0.0, Color32::WHITE);
        }
        for (i, st) in layout.starts.iter().enumerate() {
            let c = to(st.x, st.z);
            let col = s.slots.get(i).filter(|sl| sl.kind != SlotKind::Closed).and_then(|sl| colors.get(sl.color)).map_or(hex(0x444444), |c| c.1);
            p.circle_filled(c, 11.0, col);
            p.circle_stroke(c, 11.0, Stroke::new(2.0, Color32::BLACK));
            txt(&(i + 1).to_string(), font(W::Bold, 12.0), Color32::WHITE).paint(p, c + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER);
        }
    }
    if let Some(d) = cat::map(&s.map) {
        let biome = cat::biome(cat::s(d, "biome")).map_or("", |b| cat::s(b, "name"));
        let mut job = LayoutJob::default();
        let fmt = |c: Color32, w: W| egui::TextFormat { font_id: font(w, 13.0), color: c, ..Default::default() };
        job.append(cat::s(d, "name"), 0.0, fmt(theme::TX, W::Bold));
        job.append(&format!(" · {} players · {biome}\n{}", cat::n(d, "players"), cat::s(d, "desc")), 0.0, fmt(theme::DIM, W::Regular));
        job.wrap.max_width = 330.0;
        let g = ctx.fonts_mut(|f| f.layout_job(job));
        p.galley(pos2(pv.left(), pv.bottom() + 8.0), g, theme::DIM);
    }
    // Slots table.
    let tl = pv.right() + 22.0;
    let tw = (inner.right() - tl).max(420.0);
    let cols = [0.05, 0.27, 0.26, 0.22, 0.14, 0.06];
    let xs: Vec<f32> = cols.iter().scan(tl, |acc, w| {
        let x = *acc;
        *acc += w * tw;
        Some(x)
    }).collect();
    for (i, h) in ["", "Player", "Faction", "General", "Team", ""].iter().enumerate() {
        txt(h, font(W::Regular, 11.0), theme::DIM).spaced(0.1).upper().paint(p, pos2(xs[i] + 5.0, row_top + 4.0), Align2::LEFT_TOP);
    }
    let mut ry = row_top + 26.0;
    let n = s.slots.len();
    let mut set_you = None;
    for i in 0..n {
        let row_h = 34.0;
        let cell = |c: usize| Rect::from_min_size(pos2(xs[c] + 5.0, ry + 2.0), Vec2::new(cols[c] * tw - 10.0, 30.0));
        txt(&(i + 1).to_string(), font(W::Bold, 13.0), theme::TX).paint(p, cell(0).left_center(), Align2::LEFT_CENTER);
        let sl = &mut s.slots[i];
        let mut kind = sl.kind;
        let mut kinds = vec![(SlotKind::You, "You".to_string())];
        if lan && i > 0 {
            kinds.push((SlotKind::Guest, "LAN player".to_string()));
        }
        for (k, (_, name)) in cat::difficulty_names().iter().enumerate() {
            kinds.push((SlotKind::Ai(k as u8), format!("{name} AI")));
        }
        kinds.push((SlotKind::Closed, "Closed".into()));
        if combo(ui, cell(1), ("kind", i), &mut kind, &kinds) {
            if kind == SlotKind::You {
                set_you = Some(i);
            }
            sl.kind = kind;
        }
        if sl.kind != SlotKind::Closed {
            let mut f = sl.faction;
            let mut fo = vec![(None, "Random".to_string())];
            fo.extend(cat::FACTIONS.iter().map(|f| (Some(*f), cat::faction_name(*f).to_string())));
            if combo(ui, cell(2), ("fac", i), &mut f, &fo) {
                sl.faction = f;
                sl.general = None;
            }
            let mut gsel = sl.general.clone();
            let mut go = vec![(None, "Random".to_string())];
            if let Some(f) = sl.faction {
                for gid in Game::generals_of(f) {
                    let t = cat::general(&gid).map_or("", |g| cat::s(g, "title")).to_string();
                    go.push((Some(gid), t));
                }
            }
            if combo(ui, cell(3), ("gen", i), &mut gsel, &go) {
                sl.general = gsel;
            }
            let mut team = sl.team;
            let to: Vec<(u8, String)> = (0..=4).map(|t| (t, if t == 0 { "None".into() } else { format!("Team {t}") })).collect();
            if combo(ui, cell(4), ("team", i), &mut team, &to) {
                sl.team = team;
            }
            let sw = Rect::from_min_size(cell(5).left_center() - Vec2::new(0.0, 11.0), Vec2::splat(22.0));
            let resp = ui.interact(sw, ui.scope_id().with(("sw", i)), Sense::click());
            p.rect_filled(sw, 0.0, colors.get(sl.color).map_or(Color32::GRAY, |c| c.1));
            theme::ring(p, sw, 0.0, 2.0, Color32::BLACK);
            theme::outline(p, sw, 0.0, 1.0, theme::LINE);
            if resp.clicked() {
                let used: Vec<usize> = s.slots.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| o.color).collect();
                let mut c = s.slots[i].color;
                for _ in 0..colors.len() {
                    c = (c + 1) % colors.len().max(1);
                    if !used.contains(&c) {
                        break;
                    }
                }
                s.slots[i].color = c;
            }
        }
        ry += row_h;
    }
    if let Some(i) = set_you {
        for (j, o) in s.slots.iter_mut().enumerate() {
            if j != i && o.kind == SlotKind::You {
                o.kind = SlotKind::Ai(1);
            }
        }
    }
    // General description box.
    let gd = Rect::from_min_size(pos2(tl, ry + 10.0), Vec2::new(tw, 64.0f32.max(84.0)));
    p.rect_filled(gd, 0.0, theme::PAN);
    theme::ring(p, gd, 0.0, 1.0, theme::LINE);
    let mut job = LayoutJob::default();
    let fmt = |c: Color32, w: W| egui::TextFormat { font_id: font(w, 13.0), color: c, ..Default::default() };
    if let Some(e) = &s.error {
        job.append(e, 0.0, fmt(hex(0xf08070), W::Bold));
    } else {
        match s.slots.iter().find(|o| o.kind == SlotKind::You) {
            None => {
                job.append("Observer mode.", 0.0, fmt(theme::TX, W::Bold));
                job.append(" No human player: you will watch the bots fight with the whole map revealed.", 0.0, fmt(theme::DIM, W::Regular));
            }
            Some(you) => match you.faction {
                None => {
                    job.append("Random faction.", 0.0, fmt(theme::TX, W::Bold));
                    job.append(" Pick a faction to choose your general.", 0.0, fmt(theme::DIM, W::Regular));
                }
                Some(f) => {
                    let fd = cat::faction(f);
                    job.append(&format!("{}.", cat::s(fd, "name")), 0.0, fmt(cat::faction_ui(f), W::Bold));
                    job.append(&format!(" {}", cat::s(fd, "blurb")), 0.0, fmt(theme::DIM, W::Regular));
                    match you.general.as_ref().and_then(|g| cat::general(g)) {
                        Some(g) => {
                            job.append(&format!("\n{}, {}.", cat::s(g, "name"), cat::s(g, "title")), 0.0, fmt(theme::TX, W::Bold));
                            let pw: Vec<&str> = g["powers"]
                                .as_array()
                                .map(|a| a.iter().filter_map(|v| v.as_str()).map(|id| cat::power(id).map_or(id, |p| cat::s(p, "name"))).collect())
                                .unwrap_or_default();
                            job.append(&format!(" {} Powers: {}.", cat::s(g, "desc"), pw.join(", ")), 0.0, fmt(theme::DIM, W::Regular));
                        }
                        None => job.append("\nGeneral: random.", 0.0, fmt(theme::DIM, W::Regular)),
                    }
                }
            },
        }
    }
    job.wrap.max_width = gd.width() - 24.0;
    let gal = ctx.fonts_mut(|f| f.layout_job(job));
    let gd = Rect::from_min_size(gd.min, Vec2::new(gd.width(), (gal.size().y + 20.0).max(64.0)));
    p.galley(gd.min + Vec2::new(12.0, 10.0), gal, theme::DIM);
    // Options.
    let oy = gd.bottom() + 10.0;
    let mut ox = tl;
    let opt_label = |p: &egui::Painter, x: f32, t: &str| {
        txt(t, font(W::Regular, 11.0), theme::DIM).spaced(0.1).upper().paint(p, pos2(x, oy), Align2::LEFT_TOP);
    };
    opt_label(p, ox, "Starting cash");
    let cash: Vec<(i32, String)> = [3000, 5000, 8000, 12000, 20000].iter().map(|c| (*c, format!("${}", theme::thousands(*c as i64)))).collect();
    combo(ui, Rect::from_min_size(pos2(ox, oy + 17.0), Vec2::new(140.0, 30.0)), "ocash", &mut s.credits, &cash);
    ox += 156.0;
    let onoff = vec![(true, "On".to_string()), (false, "Off".to_string())];
    opt_label(p, ox, "Fog of war");
    combo(ui, Rect::from_min_size(pos2(ox, oy + 17.0), Vec2::new(140.0, 30.0)), "ofog", &mut s.fog, &onoff);
    ox += 156.0;
    opt_label(p, ox, "Supply drops");
    combo(ui, Rect::from_min_size(pos2(ox, oy + 17.0), Vec2::new(140.0, 30.0)), "odrop", &mut s.drops, &onoff);
    ox += 156.0;
    opt_label(p, ox, "Strategic points");
    combo(ui, Rect::from_min_size(pos2(ox, oy + 17.0), Vec2::new(140.0, 30.0)), "ovp", &mut s.vp, &onoff);
    // Buttons.
    let by = oy + 17.0 + 30.0 + 16.0;
    let start = Rect::from_min_size(pos2(tl, by), Vec2::new(220.0, 48.0));
    let back = Rect::from_min_size(pos2(tl + 232.0, by), Vec2::new(220.0, 48.0));
    if lan {
        if theme::big_button(ui, start, "Open LAN game", true) {
            s.error = None;
            let mut s2 = s.clone();
            s2.seed = seed_now();
            if let Err(e) = open_lan(app, s2) {
                app.setup.error = Some(e);
            }
            return;
        }
        if theme::big_button(ui, back, "Back", false) {
            app.screen = Screen::Multi;
        }
        return;
    }
    if theme::big_button(ui, start, "Start battle", true) {
        s.error = None;
        let mut s2 = s.clone();
        s2.seed = seed_now();
        match crate::start_match(&s2, false) {
            Ok(_) => app.loading = Some((s2, 0)),
            Err(e) => app.setup.error = Some(e),
        }
        return;
    }
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
}

/* ---------- boxes: help, credits, record, multiplayer, pause ---------- */

fn box_frame(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(p, r, 0.0, 1.0, theme::ACC);
}
fn h2(p: &egui::Painter, at: Pos2, t: &str, align: Align2) -> Rect {
    txt(t, font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(p, at, align)
}

/// Rich paragraph: **bold** and ⟦key⟧ markup from assets/help.txt.
fn rich(ctx: &egui::Context, text: &str, width: f32, size: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    let plain = egui::TextFormat { font_id: font(W::Regular, size), color: theme::TX, line_height: Some(size * 1.6), ..Default::default() };
    let bold = egui::TextFormat { font_id: font(W::Bold, size), ..plain.clone() };
    let kbd = egui::TextFormat {
        font_id: font(W::Mono, size - 1.0),
        color: theme::GOLD,
        background: hex(0x05080b),
        expand_bg: 2.0,
        ..plain.clone()
    };
    let mut rest = text;
    while !rest.is_empty() {
        let b = rest.find("**");
        let k = rest.find('⟦');
        match (b, k) {
            (Some(bi), ki) if ki.is_none_or(|ki| bi < ki) => {
                job.append(&rest[..bi], 0.0, plain.clone());
                let after = &rest[bi + 2..];
                let end = after.find("**").unwrap_or(after.len());
                job.append(&after[..end], 0.0, bold.clone());
                rest = after.get(end + 2..).unwrap_or("");
            }
            (_, Some(ki)) => {
                job.append(&rest[..ki], 0.0, plain.clone());
                let after = &rest[ki + '⟦'.len_utf8()..];
                let end = after.find('⟧').unwrap_or(after.len());
                job.append(&format!(" {} ", &after[..end]), 0.0, kbd.clone());
                rest = after.get(end + '⟧'.len_utf8()..).unwrap_or("");
            }
            _ => {
                job.append(rest, 0.0, plain.clone());
                rest = "";
            }
        }
    }
    job.wrap.max_width = width;
    ctx.fonts_mut(|f| f.layout_job(job))
}

/// How to play. Returns true when Back is pressed.
pub fn help_box(ui: &mut egui::Ui, p: &egui::Painter, screen: Rect, _acc: Color32) -> bool {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let w = 860.0f32.min(screen.width() - 40.0);
    let paras: Vec<&str> = include_str!("../assets/help.txt").split("\n\n").collect();
    let mut gals = Vec::new();
    let mut h = 24.0 + 24.0 + 14.0;
    for t in &paras {
        let g = rich(&ctx, t.trim(), w - 60.0, 13.0);
        h += g.size().y + 13.0;
        gals.push(g);
    }
    h += 48.0 + 14.0 + 24.0;
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h.min(screen.height() - 20.0)));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "How to play", Align2::LEFT_TOP);
    let mut y = r.top() + 24.0 + 24.0 + 14.0;
    for g in gals {
        let gh = g.size().y;
        p.galley(pos2(r.left() + 30.0, y), g, theme::TX);
        y += gh + 13.0;
    }
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, (r.bottom() - 24.0 - 48.0).min(y + 7.0)), Vec2::new(300.0, 48.0));
    theme::big_button(ui, back, "Back", false)
}

fn credits_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let w = 860.0f32.min(screen.width() - 40.0);
    let h = (screen.height() * 0.46 + 260.0).min(screen.height() - 20.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Photo credits", Align2::LEFT_TOP);
    let intro = txt(
        "Portraits are cropped from photographs on Wikimedia Commons, each labeled there as public domain or CC BY. Unit names are those of the real vehicles; this game is not affiliated with or endorsed by any manufacturer or armed force.",
        font(W::Regular, 13.0),
        theme::TX,
    )
    .width(w - 60.0)
    .rows(4);
    let ir = intro.paint(p, pos2(r.left() + 30.0, r.top() + 62.0), Align2::LEFT_TOP);
    let list = Rect::from_min_max(pos2(r.left() + 30.0, ir.bottom() + 10.0), pos2(r.right() - 30.0, r.bottom() - 24.0 - 48.0 - 10.0));
    theme::ring(p, list, 0.0, 1.0, theme::LINE);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list.shrink2(Vec2::new(12.0, 8.0))));
    egui::ScrollArea::vertical().id_salt("credl").show(&mut child, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for [title, page, lic, credit] in crate::art::credits() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.hyperlink_to(egui::RichText::new(&title).size(12.0).color(theme::ACC), &page);
                ui.label(egui::RichText::new(format!(" · {lic} · {credit}")).size(12.0).color(theme::DIM));
            });
        }
    });
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
    let _ = ctx;
}

fn record_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let c = &app.career.d;
    let l = career::lv_pct(c.xp);
    let r = Rect::from_center_size(screen.center(), Vec2::new(760.0, 620.0f32.min(screen.height() - 20.0)));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Service record", Align2::LEFT_TOP);
    let mut y = r.top() + 70.0;
    if let Some(ins) = app.art.icons.insignia(&ctx, l.lv, theme::ACC) {
        let [w, h] = ins.resolution();
        let ir = Rect::from_min_size(pos2(r.left() + 30.0, y), Vec2::new(34.0 * w as f32 / h as f32, 34.0));
        p.image(ins.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        txt(&format!("{} · level {}", career::title(l.lv), l.lv), font(W::Bold, 16.0), theme::TX).paint(p, pos2(ir.right() + 12.0, y), Align2::LEFT_TOP);
        txt(
            &format!(
                "{} career XP · {} matches · {} wins · best streak {}",
                theme::thousands(c.xp as i64),
                c.played,
                c.wins,
                c.best_streak
            ),
            font(W::Regular, 11.0),
            theme::DIM,
        )
        .spaced(0.1)
        .upper()
        .paint(p, pos2(ir.right() + 12.0, y + 22.0), Align2::LEFT_TOP);
    }
    y += 50.0;
    let fr: Vec<String> = cat::FACTIONS
        .iter()
        .map(|f| {
            let wl = c.by_f.get(f.key()).cloned().unwrap_or_default();
            format!("{}: {}–{}", cat::s(cat::faction(*f), "short"), wl.w, wl.l)
        })
        .collect();
    let t = |k: &str| c.totals.get(k).copied().unwrap_or(0);
    let rows = [
        ("Record by faction", fr.join(" · ")),
        ("Enemy units destroyed", theme::thousands(t("kills") as i64)),
        ("Buildings razed", theme::thousands(t("bld") as i64)),
        ("Supply crates opened", t("crates").to_string()),
        ("Heroic units raised", t("heroic").to_string()),
        ("Best score", theme::thousands(c.best.get("score").copied().unwrap_or(0) as i64)),
    ];
    for (a, b) in rows {
        txt(a, font(W::Regular, 12.5), theme::DIM).paint(p, pos2(r.left() + 30.0, y), Align2::LEFT_TOP);
        txt(&b, font(W::Regular, 12.5), theme::TX).paint(p, pos2(r.left() + 30.0 + 520.0, y), Align2::RIGHT_TOP);
        y += 19.0;
    }
    y += 12.0;
    let cols = 4;
    let cw = (r.width() - 60.0 - 8.0 * (cols - 1) as f32) / cols as f32;
    for (i, md) in career::MEDALS.iter().enumerate() {
        let (row, col) = (i / cols, i % cols);
        let mr = Rect::from_min_size(pos2(r.left() + 30.0 + col as f32 * (cw + 8.0), y + row as f32 * 58.0), Vec2::new(cw, 50.0));
        let have = c.medals.get(md.id).copied().unwrap_or(0);
        let a = if have > 0 { 1.0 } else { 0.35 };
        p.rect_filled(mr, 6.0, hex(0x05080b));
        theme::ring(p, mr, 6.0, 1.0, theme::alpha(theme::LINE, a));
        txt(md.ic, font(W::Regular, 22.0), theme::alpha(if have > 0 { theme::GOLD } else { Color32::GRAY }, a)).paint(p, pos2(mr.left() + 20.0, mr.center().y), Align2::CENTER_CENTER);
        let nm = if have > 0 { format!("{} ×{have}", md.name) } else { md.name.to_string() };
        txt(&nm, font(W::Bold, 12.0), theme::alpha(theme::TX, a)).paint(p, pos2(mr.left() + 38.0, mr.top() + 7.0), Align2::LEFT_TOP);
        txt(md.desc, font(W::Regular, 10.5), theme::alpha(theme::DIM, a)).width(cw - 44.0).rows(2).paint(p, pos2(mr.left() + 38.0, mr.top() + 23.0), Align2::LEFT_TOP);
    }
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
}

fn multi_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let r = Rect::from_center_size(screen.center(), Vec2::new(900.0, 600.0f32.min(screen.height() - 20.0)));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Multiplayer", Align2::LEFT_TOP);
    txt(
        "On the same network: the host opens a game and reads out the join code; guests pick it from the list, or type the host address and the code. Over the internet: set a match service, and the host reads out the room (like K7QM-2XPA) and the join code. Guests type both. The game finds a way through routers and firewalls by itself: direct, peer-to-peer, or relayed by the match service.",
        font(W::Regular, 13.0),
        theme::TX,
    )
    .width(840.0)
    .rows(3)
    .paint(p, pos2(r.left() + 30.0, r.top() + 62.0), Align2::LEFT_TOP);
    let f = &mut app.lan;
    f.load_saved();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 122.0), pos2(r.right() - 30.0, r.bottom() - 90.0))));
    child.horizontal(|ui| {
        ui.label(egui::RichText::new("Your name").color(theme::DIM));
        if ui.add(egui::TextEdit::singleline(&mut f.name).desired_width(180.0).char_limit(16)).lost_focus() {
            f.save();
        }
        ui.add_space(20.0);
        ui.label(egui::RichText::new("Match service").color(theme::DIM));
        if ui
            .add(egui::TextEdit::singleline(&mut f.directory).desired_width(200.0).hint_text("for internet games, host:20302"))
            .lost_focus()
        {
            f.save();
        }
    });
    // Windows Firewall: only direct connections need it, so say so plainly.
    if let Some(rx) = &f.firewall_job {
        if let Ok(rule) = rx.try_recv() {
            f.firewall = rule;
            f.firewall_job = None;
        }
    }
    let fw = f.firewall.describe();
    if !fw.is_empty() {
        child.horizontal(|ui| {
            let ok = f.firewall == crate::firewall::Rule::Allowed;
            ui.label(egui::RichText::new(&fw).color(if ok { theme::DIM } else { theme::GOLD }));
            if f.firewall.can_fix() && f.firewall_job.is_none() && ui.button("Allow in Windows Firewall…").clicked() {
                f.firewall = crate::firewall::Rule::Checking;
                f.firewall_job = Some(crate::firewall::allow_async());
            }
        });
    }
    child.add_space(10.0);
    let col_w = (r.width() - 60.0 - 22.0) / 2.0;
    let mut host_setup = false;
    let mut join: Option<String> = None;
    child.horizontal_top(|ui| {
        ui.allocate_ui(Vec2::new(col_w, 330.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("HOST A GAME").size(13.0).color(theme::ACC).extra_letter_spacing(1.5));
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Pick the map, your faction and the seats: LAN player seats wait for guests, AI seats are played by the computer.").color(theme::DIM));
                ui.add_space(4.0);
                ui.checkbox(&mut f.show_code, "Guests on this network can join without typing the code");
                ui.checkbox(&mut f.list_online, "List the game publicly on the match service");
                ui.checkbox(&mut f.open_router, "Open the game port on my router automatically (UPnP)");
                ui.add_space(6.0);
                if ui.button("Set up seats and open…").clicked() {
                    host_setup = true;
                }
            });
        });
        ui.add_space(22.0);
        ui.allocate_ui(Vec2::new(col_w, 330.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("JOIN A GAME").size(13.0).color(theme::ACC).extra_letter_spacing(1.5));
                ui.add_space(6.0);
                let scanner = f.scanner.get_or_insert_with(|| faultline_core::LanScanner::new(faultline_core::DEFAULT_DISCOVERY_PORT));
                app.discovered = scanner.poll();
                f.last_scan = Some(Instant::now());
                ui.ctx().request_repaint_after(Duration::from_millis(250));
                if app.discovered.is_empty() {
                    ui.label(egui::RichText::new("Looking for games on this network…").color(theme::DIM));
                }
                for a in app.discovered.clone() {
                    let full = a.started || a.players >= a.capacity;
                    let label = format!("{} · {} · {}/{}{}", a.name, a.map, a.players, a.capacity, if a.started { " · in progress" } else { "" });
                    if ui.add_enabled(!full && f.joining.is_none(), egui::Button::new(label)).clicked() {
                        f.address = a.address.to_string();
                        if !a.code.is_empty() {
                            f.code = a.code.clone();
                            join = Some(a.address.to_string());
                        } else {
                            f.status = "Type the join code the host reads out, then Join.".into();
                        }
                    }
                }
                // Games listed on the match directory (the internet).
                if let Some(rx) = &f.finding {
                    if let Ok(found) = rx.try_recv() {
                        f.finding = None;
                        match found {
                            Ok(list) => {
                                f.status = if list.is_empty() { "No open games on the directory.".into() } else { String::new() };
                                f.online = list;
                            }
                            Err(e) => f.status = format!("Directory: {e}"),
                        }
                    }
                }
                let can_find = f.finding.is_none() && !f.directory.trim().is_empty();
                if ui.add_enabled(can_find, egui::Button::new(if f.finding.is_some() { "Searching the directory…" } else { "Find games on the directory" })).clicked() {
                    let dir = f.directory.trim().to_owned();
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let r = resolve(&dir, 20302).and_then(|a| LanClient::discover_directory(a, Duration::from_secs(3)).map_err(|e| e.to_string()));
                        let _ = tx.send(r);
                    });
                    f.finding = Some(rx);
                }
                for a in f.online.clone() {
                    let label = format!("{} · {} · {}/{}", a.name, a.map, a.players, a.capacity);
                    if ui.add_enabled(f.joining.is_none(), egui::Button::new(label)).clicked() {
                        f.address = if a.room.len() == 8 { format!("{}-{}", &a.room[..4], &a.room[4..]) } else { a.address.to_string() };
                        f.status = "Type the join code the host gave you, then Join.".into();
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Room or address").color(theme::DIM));
                    ui.add(egui::TextEdit::singleline(&mut f.address).desired_width(180.0).hint_text("K7QM-2XPA or 192.168.1.20"));
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Code").color(theme::DIM));
                    ui.add(egui::TextEdit::singleline(&mut f.code).desired_width(100.0));
                    if ui.add_enabled(f.joining.is_none(), egui::Button::new(if f.joining.is_some() { "Joining…" } else { "Join" })).clicked() {
                        join = Some(f.address.trim().to_owned());
                    }
                });
                ui.label(egui::RichText::new(&f.status).color(theme::DIM));
            });
        });
    });
    if host_setup {
        f.save();
        app.lan_setup = true;
        // At least one seat for a guest.
        if !app.setup.slots.iter().any(|s| s.kind == SlotKind::Guest) {
            if let Some(s) = app.setup.slots.iter_mut().skip(1).find(|s| s.kind != SlotKind::You) {
                s.kind = SlotKind::Guest;
            }
        }
        app.screen = Screen::Setup;
    }
    if let Some(text) = join {
        // Connecting (name lookup and handshake) runs off the UI thread.
        f.save();
        let (code, name, service) = (f.code.trim().to_owned(), f.name.clone(), f.directory.trim().to_owned());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = if is_room(&text) {
                // Internet: through the match service, whatever the routers do.
                if service.is_empty() {
                    Err("Set the match service the host uses to join by room.".to_owned())
                } else {
                    resolve(&service, faultline_core::DEFAULT_SERVICE_PORT)
                        .map_err(|_| "The match service address did not work.".to_owned())
                        .and_then(|svc| LanClient::connect_room(svc, &text, &code, &name, Duration::from_secs(10)))
                }
            } else {
                resolve(&text, faultline_core::DEFAULT_TCP_PORT)
                    .map_err(|_| "That address did not work.".to_owned())
                    .and_then(|addr| LanClient::connect(addr, &code, &name, None, Duration::from_secs(4)))
            };
            let _ = tx.send(r);
        });
        f.joining = Some(rx);
        f.status = "Joining…".into();
    }
    if let Some(rx) = &f.joining {
        match rx.try_recv() {
            Ok(Ok(c)) => {
                f.joining = None;
                f.status.clear();
                let me = c.player;
                let mut s = app.setup.clone();
                s.map = c.map_id.clone();
                let n = c.game.players.len();
                let ai = c.ai_seats();
                let seats = (0..n)
                    .map(|i| crate::Seat {
                        name: if i == me { f.name.clone() } else if ai.contains(&i) { format!("AI {}", i + 1) } else { format!("Player {}", i + 1) },
                        color: i,
                        ai: ai.contains(&i).then_some(faultline_core::TAKEOVER_LEVEL),
                    })
                    .collect();
                let path = c.path.label();
                let mut m = Match::new(crate::Source::Client(Box::new(c)), seats, Some(me), s);
                m.status = format!("Connected ({path}). Waiting for the host to start the match.");
                app.career.trk = Some(career::Tracker::new(me));
                app.m = Some(m);
                app.screen = Screen::Match;
            }
            Ok(Err(e)) => {
                f.joining = None;
                f.status = format!("Could not join: {e}");
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => f.joining = None,
        }
    }
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
}

/// "host", "host:port", "1.2.3.4", "[v6]:port" to a socket address (may
/// look the name up, so call it off the UI thread).
/// A match service room code like `K7QM-2XPA` (not a host name or address).
fn is_room(text: &str) -> bool {
    let t = text.trim();
    let parts: Vec<&str> = t.split('-').collect();
    parts.len() == 2 && parts.iter().all(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn resolve(text: &str, default_port: u16) -> Result<std::net::SocketAddr, String> {
    use std::net::ToSocketAddrs;
    let text = text.trim();
    let with_port = match text.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V6(ip)) => format!("[{ip}]:{default_port}"),
        Ok(_) => format!("{text}:{default_port}"),
        Err(_) if !text.contains(':') => format!("{text}:{default_port}"),
        Err(_) => text.to_owned(),
    };
    with_port
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or_else(|| "no address found".to_owned())
}

/// Open the LAN game the setup page describes: you take seat 0, "LAN
/// player" seats wait for guests, AI seats play from the start.
pub(crate) fn open_lan(app: &mut App, setup: Setup) -> Result<(), String> {
    let mut active: Vec<Slot> = setup.slots.iter().filter(|s| s.kind != SlotKind::Closed).cloned().collect();
    let Some(you) = active.iter().position(|s| s.kind == SlotKind::You) else {
        return Err("Take a seat yourself (You) to host.".into());
    };
    let me = active.remove(you);
    active.insert(0, me);
    if !active.iter().any(|s| s.kind == SlotKind::Guest) {
        return Err("Set at least one seat to LAN player.".into());
    }
    let teams: Vec<u8> = active.iter().enumerate().map(|(i, s)| if s.team == 0 { 100 + i as u8 } else { s.team }).collect();
    let mut distinct = teams.clone();
    distinct.sort();
    distinct.dedup();
    if distinct.len() < 2 {
        return Err("Need at least two players on different teams.".into());
    }
    let seats: Vec<faultline_core::SeatSetup> = active
        .iter()
        .zip(&teams)
        .enumerate()
        .map(|(i, (s, team))| {
            let faction = s.faction.unwrap_or_else(|| cat::PLAYABLE[faultline_core::lan::seat_roll(setup.seed, i, 1, cat::PLAYABLE.len())]);
            let gens = Game::generals_of(faction);
            let general = s.general.clone().filter(|g| gens.contains(g)).or_else(|| {
                (!gens.is_empty()).then(|| gens[faultline_core::lan::seat_roll(setup.seed, i, 2, gens.len())].clone())
            });
            faultline_core::SeatSetup {
                faction,
                general,
                team: *team,
                credits: setup.credits,
                ai: match s.kind {
                    SlotKind::Ai(l) => Some(l),
                    _ => None,
                },
            }
        })
        .collect();
    let f = &mut app.lan;
    let mut host = LanHost::open(&setup.map, setup.seed, seats, faultline_core::DEFAULT_TCP_PORT, faultline_core::DEFAULT_DISCOVERY_PORT)
        .map_err(|e| format!("Could not open a LAN game: {e}"))?;
    host.set_rules(faultline_core::MatchRules { fog: setup.fog, drops: setup.drops, vp: setup.vp })?;
    host.set_manual_start(true);
    host.set_host_name(&f.name);
    host.advertise_code = f.show_code;
    let mut note = String::new();
    if !f.directory.trim().is_empty() {
        // Registered for internet guests always; listed only if asked.
        host.listed = f.list_online;
        if f.open_router {
            host.open_router_port();
        }
        match resolve(&f.directory, faultline_core::DEFAULT_SERVICE_PORT).map_err(std::io::Error::other).and_then(|a| host.publish_to_directory(a)) {
            Ok(()) => note = format!(" Internet room {}.", host.room()),
            Err(e) => note = format!(" (match service: {e})"),
        }
    }
    let code = host.join_code().to_owned();
    let port = host.tcp_port;
    let seats = active
        .iter()
        .enumerate()
        .map(|(i, s)| crate::Seat {
            name: match s.kind {
                SlotKind::You => f.name.clone(),
                SlotKind::Ai(l) => format!("{} AI {}", cat::difficulty_names()[usize::from(l.min(3))].1, i + 1),
                _ => "Open seat".into(),
            },
            color: s.color,
            ai: match s.kind {
                SlotKind::Ai(l) => Some(l),
                _ => None,
            },
        })
        .collect();
    let mut m = Match::new(crate::Source::Host(Box::new(crate::hosting::HostRun::new(host))), seats, Some(0), setup);
    m.status = format!("LAN game open on port {port}. Join code {code}.{note}");
    app.career.trk = Some(career::Tracker::new(0));
    app.m = Some(m);
    app.lan_setup = false;
    app.screen = Screen::Match;
    Ok(())
}

/// The lobby over a LAN match before it starts: who is in, their factions,
/// generals and teams, and (for the host) the Start button. True when the
/// player chose to leave.
pub fn lobby(ui: &mut egui::Ui, m: &mut Match) -> bool {
    if !m.src.online() || m.src.game().tick > 0 {
        return false;
    }
    let mut leave = false;
    let ctx = ui.ctx().clone();
    let me = m.me;
    let names: Vec<String> = m.seats.iter().map(|s| s.name.clone()).collect();
    let ai: Vec<bool> = m.seats.iter().map(|s| s.ai.is_some()).collect();
    let status = m.status.clone();
    egui::Window::new("Lobby")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&ctx, |ui| {
            ui.label(egui::RichText::new(&status).color(theme::DIM));
            ui.add_space(6.0);
            let host = matches!(m.src, crate::Source::Host(_));
            let g = m.src.game().clone();
            let mut change: Option<(usize, Faction, Option<String>, u8)> = None;
            let mut pick: Option<(Option<Faction>, Option<String>)> = None;
            egui::Grid::new("lobby-seats").num_columns(4).spacing([14.0, 6.0]).show(ui, |ui| {
                for (i, pl) in g.players.iter().enumerate() {
                    let name = names.get(i).cloned().unwrap_or_else(|| format!("Player {}", i + 1));
                    ui.label(egui::RichText::new(if i == me { format!("{name} (you)") } else { name }).strong());
                    // Your own seat, or (host) the computer seats.
                    let mine = i == me || (host && ai.get(i).copied().unwrap_or(false));
                    let mut fsel = pl.faction;
                    let mut gsel = pl.general.clone();
                    if mine {
                        egui::ComboBox::from_id_salt(("lf", i)).selected_text(cat::faction_name(fsel)).show_ui(ui, |ui| {
                            for f in Faction::ALL {
                                ui.selectable_value(&mut fsel, f, cat::faction_name(f));
                            }
                        });
                        let title = |g: &str| cat::general(g).map_or("—", |v| cat::s(v, "title")).to_owned();
                        egui::ComboBox::from_id_salt(("lg", i)).selected_text(title(&gsel)).show_ui(ui, |ui| {
                            for gid in Game::generals_of(fsel) {
                                let t = title(&gid);
                                ui.selectable_value(&mut gsel, gid, t);
                            }
                        });
                    } else {
                        ui.label(cat::faction_name(fsel));
                        ui.label(cat::general(&gsel).map_or("—", |v| cat::s(v, "title")));
                    }
                    let mut team = pl.team;
                    if host {
                        egui::ComboBox::from_id_salt(("lt", i))
                            .selected_text(if team >= 100 { "No team".to_owned() } else { format!("Team {team}") })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut team, 100 + i as u8, "No team");
                                for t in 1..=4u8 {
                                    ui.selectable_value(&mut team, t, format!("Team {t}"));
                                }
                            });
                    } else {
                        ui.label(if team >= 100 { "No team".to_owned() } else { format!("Team {team}") });
                    }
                    ui.end_row();
                    if fsel != pl.faction || gsel != pl.general || team != pl.team {
                        let general = if fsel != pl.faction { None } else { Some(gsel) };
                        if host {
                            change = Some((i, fsel, general, team));
                        } else {
                            pick = Some((Some(fsel), general));
                        }
                    }
                }
            });
            ui.add_space(8.0);
            match &mut m.src {
                crate::Source::Host(run) => {
                    let mut h = run.lock();
                    if let Some((seat, f, g, t)) = change {
                        if let Err(e) = h.host.configure_seat(seat, f, g, t) {
                            m.status = e;
                        }
                    }
                    let ready = h.host.everyone_ready();
                    ui.horizontal(|ui| {
                        if ui.add_enabled(ready, egui::Button::new("Start match")).clicked() {
                            h.host.start();
                        }
                        if !ready {
                            ui.label(egui::RichText::new("Waiting for every seat to fill…").color(theme::DIM));
                        }
                        if ui.button("Close game").clicked() {
                            leave = true;
                        }
                    });
                }
                crate::Source::Client(c) => {
                    if let Some((f, g)) = pick {
                        let _ = c.pick(f, g.as_deref());
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("The host starts the match when everyone is in.").color(theme::DIM));
                        if ui.button("Leave").clicked() {
                            leave = true;
                        }
                    });
                }
                crate::Source::Local(_) => {}
            }
        });
    leave
}

pub enum MatchAct {
    None,
    Quit,
    Restart,
    /// Leave the match and close the game.
    Exit,
}

/// Pause menu, help from pause, and the after-action report.
pub fn match_overlays(ui: &mut egui::Ui, m: &mut Match, art: &mut Art, career: &mut career::CareerFile) -> MatchAct {
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    // Feed kills and captures to the career tracker.
    let now = m.seconds();
    for k in std::mem::take(&mut m.kills) {
        for a in career.on_kill(k, now) {
            announce(m, a);
        }
    }
    for o in std::mem::take(&mut m.captures) {
        for a in career.on_capture(o) {
            announce(m, a);
        }
    }
    for v in std::mem::take(&mut m.promos) {
        for a in career.on_promo(v, now) {
            announce(m, a);
        }
    }
    for _ in std::mem::take(&mut m.crates) {
        for a in career.on_crate(now) {
            announce(m, a);
        }
    }
    if let Some(t) = &career.trk {
        m.hud.score = t.score(m.stats.get(m.me).map_or(0, |s| s.earned));
    }
    if let Some(e) = &m.ended {
        if career.last.as_ref().is_none_or(|_| career.trk.is_some()) && !m.spectate {
            let (win, watch) = (e.win, e.can_watch);
            career.finish(m, win && !watch, false);
        }
        if m.overlay == Overlay::None && !(m.ended.as_ref().is_some_and(|e| e.can_watch && e.at.elapsed() > Duration::from_secs(3600))) {
            return end_screen(ui, &p, m, art, career, screen);
        }
    }
    match m.overlay {
        Overlay::None => MatchAct::None,
        Overlay::Help => {
            block_input(ui, screen, "help");
            if help_box(ui, &p, screen, crate::hud::acc(m)) {
                m.overlay = Overlay::Pause;
            }
            MatchAct::None
        }
        Overlay::Options => {
            block_input(ui, screen, "options");
            if options_box(ui, &p, screen) {
                m.overlay = Overlay::Pause;
            }
            MatchAct::None
        }
        Overlay::Pause => {
            block_input(ui, screen, "pause");
            p.rect_filled(screen, 0.0, hexa(0x05080bd9));
            let online = m.src.online();
            let n_btn = if online { 5 } else { 6 };
            let h = 24.0 + 24.0 + 14.0 + n_btn as f32 * 62.0 + if online { 10.0 } else { 46.0 };
            let r = Rect::from_center_size(screen.center(), Vec2::new(380.0, h));
            box_frame(&p, r);
            h2(&p, pos2(r.center().x, r.top() + 24.0), "Paused", Align2::CENTER_TOP);
            let mut y = r.top() + 24.0 + 24.0 + 14.0 + 7.0;
            let mut act = MatchAct::None;
            let mut item = |ui: &mut egui::Ui, label: &str, go: bool| {
                let b = Rect::from_min_size(pos2(r.center().x - 150.0, y), Vec2::new(300.0, 48.0));
                y += 62.0;
                theme::big_button(ui, b, label, go)
            };
            if item(ui, "Resume", true) {
                m.overlay = Overlay::None;
            }
            if !online && item(ui, "Restart", false) {
                act = MatchAct::Restart;
            }
            if item(ui, "Options", false) {
                m.overlay = Overlay::Options;
            }
            if item(ui, "How to play", false) {
                m.overlay = Overlay::Help;
            }
            if item(ui, "Quit to menu", false) {
                act = MatchAct::Quit;
            }
            if item(ui, "Exit game", false) {
                act = MatchAct::Exit;
            }
            if !online {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(r.left() + 60.0, y + 4.0), Vec2::new(260.0, 30.0))));
                child.horizontal(|ui| {
                    ui.label(egui::RichText::new("Speed").color(theme::DIM));
                    for (v, l) in [(1.0, "Normal"), (1.5, "Fast"), (2.0, "Faster")] {
                        if ui.selectable_label((m.speed - v).abs() < 0.01, l).clicked() {
                            m.speed = v;
                        }
                    }
                });
            }
            act
        }
    }
}

/// The Options box (main menu and pause menu). True when Back is pressed.
fn options_box(ui: &mut egui::Ui, p: &egui::Painter, screen: Rect) -> bool {
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let w = 620.0f32.min(screen.width() - 40.0);
    let h = 640.0f32.min(screen.height() - 20.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Options", Align2::LEFT_TOP);
    if theme::tb_button(ui, Rect::from_min_size(pos2(r.right() - 30.0 - 96.0, r.top() + 23.0), Vec2::new(96.0, 26.0)), "Updates") {
        crate::update::open();
    }
    let body = Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 66.0), pos2(r.right() - 30.0, r.bottom() - 24.0 - 48.0 - 12.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    egui::ScrollArea::vertical().id_salt("options").show(&mut child, |ui| {
        ui.set_width(body.width() - 12.0);
        crate::prefs::options(ui, body.width() - 12.0);
    });
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    theme::big_button(ui, back, "Back", true)
}

fn announce(m: &mut Match, a: career::Announce) {
    let now = Instant::now();
    crate::audio::play(match &a {
        career::Announce::Multi(_) => crate::audio::Sfx::Multi,
        _ => crate::audio::Sfx::Medal,
    });
    match a {
        career::Announce::Medal(id) => {
            if let Some(md) = career::medal(&id) {
                m.hud.anns.push((format!("{}  Medal: {}", md.ic, md.name), md.desc.into(), "medal", now));
            }
        }
        career::Announce::Contract(text) => m.hud.anns.push(("Contract complete".into(), text, "con", now)),
        career::Announce::Multi(n) => {
            let t = match n {
                6 => "Multi kill",
                12 => "Rampage",
                _ => "Unstoppable",
            };
            m.hud.anns.push((t.into(), format!("{n} kills in 4 seconds"), "multi", now));
        }
    }
    while m.hud.anns.len() > 3 {
        m.hud.anns.remove(0);
    }
}

/* ---------- after-action report ---------- */

fn end_screen(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, art: &mut Art, career: &mut career::CareerFile, screen: Rect) -> MatchAct {
    let ctx = ui.ctx().clone();
    block_input(ui, screen, "end");
    let e = m.ended.as_ref().unwrap();
    let (win, can_watch, t0) = (e.win, e.can_watch, e.at);
    let res_col = if m.spectate || win { theme::OK } else { theme::BAD };
    let age = t0.elapsed().as_secs_f32();
    theme::radial(p, screen, 0.0, Vec2::new(0.5, 0.0), theme::alpha(res_col, 0.18), hexa(0x04070bd9), screen.height() * 0.6);
    p.rect_filled(screen, 0.0, hexa(0x04070b80));
    let w = (screen.width() * 0.96).min(1240.0);
    let h = (screen.height() * 0.96).min(820.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    theme::shadow(p, r, 10.0, 30.0, 80.0, hexa(0x000000cc));
    theme::vgrad(p, r, 10.0, &[(0.0, hexa(0x0d151ef2)), (1.0, hexa(0x070b10f5))]);
    theme::ring(p, r, 10.0, 1.0, hexa(0xffffff14));
    p.rect_filled(Rect::from_min_max(r.min + Vec2::new(6.0, 0.0), pos2(r.right() - 6.0, r.top() + 3.0)), 0.0, res_col);
    let inner = r.shrink2(Vec2::new(26.0, 20.0));
    let rv = |d: f32| ((age - d) / 0.55).clamp(0.0, 1.0);
    // Head: verdict and subtitle.
    let verdict = if m.spectate {
        "Battle over"
    } else if m.me_player().faction.surrenders() {
        "You Surrendered"
    } else if win {
        "Victory"
    } else {
        "Defeat"
    };
    let k = (age / 1.0).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k).powi(3);
    let vt = txt(verdict, font(W::Black, 46.0), theme::alpha(res_col, ease)).spaced(0.9 - 0.6 * ease).upper();
    theme::glow(p, Rect::from_min_size(inner.min + Vec2::new(0.0, 10.0), Vec2::new(vt.size(&ctx).x, 30.0)), 15.0, 30.0, theme::alpha(res_col, 0.25 * ease));
    vt.paint(p, inner.min, Align2::LEFT_TOP);
    let mapn = cat::map(&m.map_id).map_or("", |d| cat::s(d, "name"));
    let g = m.src.game();
    let mut sub = format!("{mapn} · {}", theme::clock(m.seconds()));
    if !m.spectate {
        let pl = m.me_player();
        let gen = cat::general(&pl.general).map_or("", |g| cat::s(g, "title"));
        let foes: Vec<String> = (0..g.players.len())
            .filter(|&i| g.players[i].team != pl.team)
            .map(|i| {
                let s = &m.seats[i];
                format!("{} ({})", s.name, s.ai.map_or("Human", |l| cat::difficulty_names()[l as usize].1))
            })
            .collect();
        sub += &format!(" · {}, {gen} vs {}", cat::faction_name(pl.faction), foes.join(", "));
    }
    txt(&sub, font(W::Regular, 13.0), theme::alpha(theme::DIM, rv(0.3))).paint(p, inner.min + Vec2::new(0.0, 56.0), Align2::LEFT_TOP);
    let res = if m.spectate { None } else { career.last.clone() };
    // Grade stamp.
    if let Some(rs) = &res {
        let gc = match rs.grade {
            'S' => hex(0xffd040),
            'A' => hex(0x4ade80),
            'B' => hex(0x6fc3ff),
            'C' => hex(0xc8d2dc),
            _ => hex(0xf08070),
        };
        let gt = match rs.grade {
            'S' => "Outstanding",
            'A' => "Excellent",
            'B' => "Solid",
            'C' => "Hard fought",
            _ => "Rough day",
        };
        let ks = ((age - 0.5) / 0.45).clamp(0.0, 1.0);
        if ks > 0.0 {
            let scale = 3.0 - 2.0 * ks;
            let c = pos2(inner.right() - 50.0, inner.top() + 48.0);
            let rad = 48.0 * scale;
            p.circle_filled(c, rad, hexa(0x00000040));
            theme::glow(p, Rect::from_center_size(c, Vec2::splat(rad * 1.6)), rad, 24.0, theme::alpha(gc, 0.35 * ks));
            p.circle_stroke(c, rad - 2.0, Stroke::new(4.0, theme::alpha(gc, ks)));
            txt(&rs.grade.to_string(), font(W::Black, 58.0 * scale), theme::alpha(gc, ks)).paint(p, c + Vec2::new(0.0, -6.0), Align2::CENTER_CENTER);
            txt(gt, font(W::Bold, 9.5), theme::alpha(gc, ks)).spaced(0.16).upper().paint(p, c + Vec2::new(0.0, 26.0 * scale), Align2::CENTER_CENTER);
        }
    }
    let mut y = inner.top() + 96.0;
    let card = |p: &egui::Painter, r: Rect, d: f32, title: &str| {
        let a = rv(d);
        let r = r.translate(Vec2::new(0.0, 14.0 * (1.0 - a)));
        p.rect_filled(r, 8.0, theme::alpha(hexa(0xffffff06), a));
        theme::ring(p, r, 8.0, 1.0, theme::alpha(hexa(0xffffff12), a));
        txt(title, font(W::Bold, 10.5), theme::alpha(theme::ACC, a)).spaced(0.16).upper().paint(p, r.min + Vec2::new(14.0, 12.0), Align2::LEFT_TOP);
        (r, a)
    };
    let k_dollars = |v: i64| {
        if v >= 10000 {
            format!("${}k", (v as f64 / 1000.0).round())
        } else {
            format!("${}", theme::thousands(v))
        }
    };
    if let Some(rs) = &res {
        let t = &rs.trk;
        // Hero row: score card + tiles.
        let sc = Rect::from_min_size(pos2(inner.left(), y), Vec2::new(330.0, 150.0));
        let (sc, a) = card(p, sc, 0.35, "Score");
        if rs.recs.iter().any(|x| x == "Highest score") {
            let nb = Rect::from_min_size(sc.min + Vec2::new(66.0, 10.0), Vec2::new(70.0, 16.0));
            p.rect_filled(nb, 3.0, theme::alpha(theme::GOLD, a));
            txt("New best", font(W::Bold, 10.0), hex(0x1a1200)).spaced(0.08).upper().paint(p, nb.center(), Align2::CENTER_CENTER);
        }
        let kk = ((age - 0.5) / 1.6).clamp(0.0, 1.0);
        let shown = (rs.score as f32 * (1.0 - (1.0 - kk).powi(3))) as i64;
        txt(&theme::thousands(shown), font(W::Black, 58.0), theme::alpha(theme::GOLD, a)).paint(p, sc.min + Vec2::new(14.0, 32.0), Align2::LEFT_TOP);
        let earned = m.stats.get(m.me).map_or(0, |s| s.earned);
        let mut job = LayoutJob::default();
        let f1 = egui::TextFormat { font_id: font(W::Regular, 12.5), color: theme::alpha(theme::DIM, a), ..Default::default() };
        let f2 = egui::TextFormat { font_id: font(W::Bold, 12.5), color: theme::alpha(theme::TX, a), ..Default::default() };
        job.append("You destroyed ", 0.0, f1.clone());
        job.append(&k_dollars(t.value), 0.0, f2.clone());
        job.append(" of enemy hardware and lost ", 0.0, f1.clone());
        job.append(&k_dollars(t.lost_v), 0.0, f2.clone());
        if t.lost_b > 0 {
            job.append(&format!(" and {} building{}", t.lost_b, if t.lost_b > 1 { "s" } else { "" }), 0.0, f1.clone());
        }
        job.append(".", 0.0, f1);
        job.wrap.max_width = 300.0;
        let gal = ctx.fonts_mut(|f| f.layout_job(job));
        p.galley(sc.min + Vec2::new(14.0, 100.0), gal, theme::DIM);
        let ratio = (t.value + 1) as f64 / (t.lost_v + 1) as f64;
        let tiles = [
            ("Kills", t.kills.to_string(), format!("{} vehicles", t.veh)),
            ("Losses", t.lost_n.to_string(), if t.lost_b > 0 { format!("{} buildings", t.lost_b) } else { "no buildings".into() }),
            ("Trade ratio", if ratio >= 10.0 { format!("{} : 1", ratio.round()) } else { format!("{ratio:.1} : 1") }, "value for value".into()),
            ("Razed", t.bld.to_string(), "buildings".into()),
            ("Income", k_dollars(earned), format!("{} derricks taken", t.derrick)),
            ("Best burst", t.best.to_string(), "kills in 4 s".into()),
        ];
        let tx0 = sc.right() + 14.0;
        let tw = (inner.right() - tx0 - 20.0) / 3.0;
        for (i, (l, v, s)) in tiles.iter().enumerate() {
            let tr = Rect::from_min_size(pos2(tx0 + (i % 3) as f32 * (tw + 10.0), y + (i / 3) as f32 * 75.0), Vec2::new(tw, 70.0));
            let a = rv(0.5 + i as f32 * 0.08);
            let tr = tr.translate(Vec2::new(0.0, 14.0 * (1.0 - a)));
            p.rect_filled(tr, 8.0, theme::alpha(hexa(0xffffff06), a));
            theme::ring(p, tr, 8.0, 1.0, theme::alpha(hexa(0xffffff12), a));
            txt(l, font(W::Regular, 10.0), theme::alpha(theme::DIM, a)).spaced(0.14).upper().paint(p, tr.min + Vec2::new(12.0, 10.0), Align2::LEFT_TOP);
            txt(v, font(W::Heavy, 26.0), theme::alpha(theme::TX, a)).paint(p, tr.min + Vec2::new(12.0, 24.0), Align2::LEFT_TOP);
            txt(s, font(W::Regular, 11.0), theme::alpha(theme::DIM, a)).paint(p, tr.min + Vec2::new(12.0, 52.0), Align2::LEFT_TOP);
        }
        y += 164.0;
        // Timeline + command level.
        let tl = Rect::from_min_max(pos2(inner.left(), y), pos2(inner.right() - 344.0, y + 236.0));
        let (tl, a) = card(p, tl, 1.0, "Battle timeline");
        txt("army value on the field", font(W::Regular, 10.5), theme::alpha(theme::DIM, a)).paint(p, tl.min + Vec2::new(140.0, 12.5), Align2::LEFT_TOP);
        graph(p, &ctx, Rect::from_min_max(tl.min + Vec2::new(14.0, 32.0), tl.max - Vec2::new(14.0, 30.0)), m, t, ((age - 1.1) / 1.5).clamp(0.0, 1.0));
        let mut lx = tl.left() + 14.0;
        for (i, s) in m.seats.iter().enumerate() {
            let c = crate::world::player_color(m, i);
            p.rect_filled(Rect::from_min_size(pos2(lx, tl.bottom() - 20.0), Vec2::splat(10.0)), 2.0, c);
            let lr = txt(&s.name, font(W::Regular, 11.0), theme::DIM).paint(p, pos2(lx + 15.0, tl.bottom() - 15.0), Align2::LEFT_CENTER);
            lx = lr.right() + 12.0;
        }
        txt("◆ moments", font(W::Regular, 11.0), theme::GOLD).paint(p, pos2(lx, tl.bottom() - 15.0), Align2::LEFT_CENTER);
        let lv = Rect::from_min_max(pos2(inner.right() - 330.0, y), pos2(inner.right(), y + 236.0));
        let (lv, a) = card(p, lv, 1.15, "Command level");
        let before = career::lv_pct(rs.before);
        let after = career::lv_pct(rs.after);
        if let Some(ins) = art.icons.insignia(&ctx, after.lv, theme::ACC) {
            let [iw, ih] = ins.resolution();
            let ir = Rect::from_min_size(lv.min + Vec2::new(14.0, 34.0), Vec2::new(34.0 * iw as f32 / ih as f32, 34.0));
            p.image(ins.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), theme::alpha(Color32::WHITE, a));
            txt(career::title(after.lv), font(W::Bold, 16.0), theme::alpha(theme::TX, a)).paint(p, pos2(ir.right() + 12.0, ir.top()), Align2::LEFT_TOP);
            let lvl_shown = if age > 2.9 { after.lv } else { before.lv };
            let streak = if rs.win && rs.streak > 1 { format!(" · {} wins in a row", rs.streak) } else { String::new() };
            txt(&format!("Level {lvl_shown}{streak}"), font(W::Regular, 11.0), theme::alpha(theme::DIM, a)).spaced(0.1).upper().paint(p, pos2(ir.right() + 12.0, ir.top() + 22.0), Align2::LEFT_TOP);
        }
        let kx = ((age - 2.0) / 0.85).clamp(0.0, 1.0);
        let crossed = after.lv > before.lv;
        let frac = if crossed {
            if kx < 0.5 {
                before.p + (1.0 - before.p) * kx * 2.0
            } else {
                after.p * (kx - 0.5) * 2.0
            }
        } else {
            before.p + (after.p - before.p) * kx
        };
        xp_bar(p, Rect::from_min_size(lv.min + Vec2::new(14.0, 80.0), Vec2::new(lv.width() - 28.0, 12.0)), frac);
        let cur = if kx >= 1.0 { &after } else { &before };
        txt(&format!("{} / {} XP", theme::thousands(cur.into as i64), theme::thousands(cur.need as i64)), font(W::Regular, 11.0), theme::alpha(theme::DIM, a)).paint(p, lv.min + Vec2::new(14.0, 96.0), Align2::LEFT_TOP);
        txt(&format!("+{} XP", theme::thousands(rs.gained as i64)), font(W::Bold, 11.0), theme::alpha(theme::GOLD, a)).paint(p, pos2(lv.right() - 14.0, lv.top() + 96.0), Align2::RIGHT_TOP);
        let rows = [("Score", rs.score_xp), ("Victory", rs.win_xp), ("Battle fought", rs.play_xp), ("Medals", rs.med_xp), ("Contracts", rs.con_xp)];
        let mut ry = lv.top() + 118.0;
        for (i, (l, v)) in rows.iter().filter(|x| x.1 > 0).enumerate() {
            let a = ((age - 2.0 - i as f32 * 0.35) / 0.4).clamp(0.0, 1.0);
            txt(l, font(W::Regular, 12.5), theme::alpha(theme::DIM, a)).paint(p, pos2(lv.left() + 14.0, ry), Align2::LEFT_TOP);
            txt(&format!("+{}", theme::thousands(*v as i64)), font(W::Regular, 12.5), theme::alpha(theme::GOLD, a)).paint(p, pos2(lv.right() - 14.0, ry), Align2::RIGHT_TOP);
            p.line_segment([pos2(lv.left() + 14.0, ry + 19.0), pos2(lv.right() - 14.0, ry + 19.0)], Stroke::new(1.0, theme::alpha(hexa(0xffffff0a), a)));
            ry += 22.0;
        }
        if crossed && age > 2.9 {
            let b = Rect::from_min_size(pos2(lv.left() + 14.0, lv.bottom() - 40.0), Vec2::new(lv.width() - 28.0, 30.0));
            p.rect_filled(b, 6.0, hexa(0xffd04012));
            theme::ring(p, b, 6.0, 1.0, hexa(0xffd04060));
            txt(&format!("Level up · {}", career::title(after.lv)), font(W::Black, 13.0), theme::GOLD).spaced(0.2).upper().paint(p, b.center(), Align2::CENTER_CENTER);
        }
        y += 250.0;
        // Row 3: top units, medals, destroyed.
        let cw = (inner.width() - 28.0) / 3.0;
        let row_h = (inner.bottom() - 64.0 - y).max(150.0);
        let (c1, a1) = card(p, Rect::from_min_size(pos2(inner.left(), y), Vec2::new(cw * 1.1, row_h)), 1.4, "Top units");
        let mut uy = c1.top() + 34.0;
        if rs.top.is_empty() {
            txt("No kills this match.", font(W::Regular, 11.0), theme::alpha(theme::DIM, a1)).paint(p, pos2(c1.left() + 14.0, uy), Align2::LEFT_TOP);
        }
        for (i, u) in rs.top.iter().enumerate() {
            let ur = Rect::from_min_size(pos2(c1.left() + 14.0, uy), Vec2::new(c1.width() - 28.0, 72.0));
            p.rect_filled(ur, 7.0, theme::alpha(hexa(0x00000030), a1));
            theme::ring(p, ur, 7.0, 1.0, theme::alpha(if i == 0 { hexa(0xffd04070) } else { hexa(0xffffff10) }, a1));
            let pr = Rect::from_min_size(ur.min + Vec2::new(7.0, 7.0), Vec2::new(78.0, 58.0));
            if let Some(tex) = art.any(&ctx, &u.def) {
                theme::cover(p, pr, 5.0, &tex, theme::alpha(Color32::WHITE, a1));
            }
            let d = cat::cat().unit(&u.def);
            let mut ty = ur.top() + 6.0;
            if i == 0 {
                let tg = Rect::from_min_size(pos2(pr.right() + 10.0, ty), Vec2::new(34.0, 13.0));
                p.rect_filled(tg, 3.0, theme::GOLD);
                txt("MVP", font(W::Black, 9.0), hex(0x1a1200)).spaced(0.14).paint(p, tg.center(), Align2::CENTER_CENTER);
                ty += 15.0;
            }
            let nr = txt(d.map_or("", |d| cat::s(d, "name")), font(W::Bold, 13.0), theme::alpha(theme::TX, a1)).paint(p, pos2(pr.right() + 10.0, ty), Align2::LEFT_TOP);
            txt(&format!("“{}”", career::callsign(u.id)), font(W::Regular, 12.0), theme::alpha(theme::TX, a1)).paint(p, pos2(nr.right() + 8.0, ty + 1.0), Align2::LEFT_TOP);
            txt(&format!("{} kills · {} destroyed", u.kills, k_dollars(u.value)), font(W::Regular, 11.0), theme::alpha(theme::DIM, a1)).paint(p, pos2(pr.right() + 10.0, nr.bottom() + 1.0), Align2::LEFT_TOP);
            let (st, sc) = if u.alive { ("Still in the fight", hex(0x7cf0a6)) } else { ("Killed in action", hex(0xf08070)) };
            txt(st, font(W::Regular, 11.0), theme::alpha(sc, a1)).paint(p, pos2(pr.right() + 10.0, nr.bottom() + 15.0), Align2::LEFT_TOP);
            uy += 79.0;
        }
        let (c2, a2) = card(p, Rect::from_min_size(pos2(c1.right() + 14.0, y), Vec2::new(cw * 0.95, row_h)), 1.55, "Medals");
        let mut mx = c2.left() + 14.0;
        let mut my = c2.top() + 34.0;
        if rs.medals.is_empty() {
            txt("No medals this time. Check the service record for what earns them.", font(W::Regular, 11.0), theme::alpha(theme::DIM, a2))
                .width(c2.width() - 28.0)
                .rows(3)
                .paint(p, pos2(mx, my), Align2::LEFT_TOP);
            my += 34.0;
        }
        for (i, id) in rs.medals.iter().enumerate() {
            let Some(md) = career::medal(id) else { continue };
            let km = ((age - 2.6 - i as f32 * 0.45) / 0.4).clamp(0.0, 1.0);
            if mx + 92.0 > c2.right() - 14.0 {
                mx = c2.left() + 14.0;
                my += 84.0;
            }
            let s = 2.6 - 1.6 * km;
            let mr = Rect::from_center_size(pos2(mx + 46.0, my + 38.0), Vec2::new(92.0, 76.0) * s);
            p.rect_filled(mr, 8.0, theme::alpha(hexa(0xffd04026), km));
            theme::ring(p, mr, 8.0, 1.0, theme::alpha(hexa(0xffd04050), km));
            txt(md.ic, font(W::Regular, 26.0 * s), theme::alpha(theme::GOLD, km)).paint(p, mr.center() - Vec2::new(0.0, 10.0 * s), Align2::CENTER_CENTER);
            txt(md.name, font(W::Bold, 11.0 * s), theme::alpha(theme::TX, km)).paint(p, mr.center() + Vec2::new(0.0, 20.0 * s), Align2::CENTER_CENTER);
            mx += 100.0;
        }
        my += 90.0;
        if !rs.recs.is_empty() {
            txt("Records", font(W::Bold, 10.5), theme::alpha(theme::ACC, a2)).spaced(0.16).upper().paint(p, pos2(c2.left() + 14.0, my), Align2::LEFT_TOP);
            my += 18.0;
            let mut cx = c2.left() + 14.0;
            for r in &rs.recs {
                cx = chip(p, &ctx, pos2(cx, my), &format!("★ {r}"), hex(0x14202c), theme::ACC, a2) + 6.0;
            }
            my += 30.0;
        }
        if !rs.done_c.is_empty() {
            txt("Contracts complete", font(W::Bold, 10.5), theme::alpha(theme::ACC, a2)).spaced(0.16).upper().paint(p, pos2(c2.left() + 14.0, my), Align2::LEFT_TOP);
            my += 18.0;
            for (t, xp) in &rs.done_c {
                chip(p, &ctx, pos2(c2.left() + 14.0, my), &format!("✓ {t} · +{} XP", theme::thousands(*xp as i64)), hex(0x0b3a22), hexa(0x4ade8080), a2);
                my += 28.0;
            }
        }
        let (c3, a3) = card(p, Rect::from_min_max(pos2(c2.right() + 14.0, y), pos2(inner.right(), y + row_h)), 1.7, "What you destroyed");
        let bars = [("Infantry", t.inf), ("Vehicles", t.veh), ("Aircraft", t.air), ("Buildings", t.bld)];
        let bm = bars.iter().map(|b| b.1).max().unwrap_or(1).max(1);
        let mut by = c3.top() + 36.0;
        let kg = ((age - 1.9) / 1.0).clamp(0.0, 1.0);
        for (l, v) in bars {
            txt(l, font(W::Regular, 12.0), theme::alpha(theme::DIM, a3)).paint(p, pos2(c3.left() + 14.0, by + 4.0), Align2::LEFT_CENTER);
            let br = Rect::from_min_max(pos2(c3.left() + 92.0, by), pos2(c3.right() - 56.0, by + 8.0));
            p.rect_filled(br, 4.0, hex(0x04070a));
            let fw = br.width() * v as f32 / bm as f32 * (1.0 - (1.0 - kg).powi(3));
            if fw > 1.0 {
                theme::hgrad(p, Rect::from_min_size(br.min, Vec2::new(fw, 8.0)), &[(0.0, theme::ACC), (1.0, theme::GOLD)]);
            }
            txt(&v.to_string(), font(W::Regular, 12.0), theme::alpha(theme::TX, a3)).paint(p, pos2(c3.right() - 14.0, by + 4.0), Align2::RIGHT_CENTER);
            by += 21.0;
        }
        by += 8.0;
        txt("Next contracts", font(W::Bold, 10.5), theme::alpha(theme::ACC, a3)).spaced(0.16).upper().paint(p, pos2(c3.left() + 14.0, by), Align2::LEFT_TOP);
        contracts(p, Rect::from_min_max(pos2(c3.left() + 14.0, by - 16.0 + 4.0), pos2(c3.right() - 14.0, c3.bottom())), &career.d.contracts, theme::alpha(theme::ACC, 0.0));
    } else {
        // Observer: commanders table only.
        let (c, a) = card(p, Rect::from_min_max(pos2(inner.left(), y), pos2(inner.right(), y + 60.0 + 26.0 * m.seats.len() as f32)), 0.4, "Commanders");
        let heads = ["Player", "Kills", "Lost", "Razed", "Income"];
        let xs = [c.left() + 14.0, c.left() + c.width() * 0.45, c.left() + c.width() * 0.58, c.left() + c.width() * 0.71, c.left() + c.width() * 0.84];
        for (i, h) in heads.iter().enumerate() {
            txt(h, font(W::Regular, 10.0), theme::alpha(theme::DIM, a)).spaced(0.1).upper().paint(p, pos_at(xs[i], c.top() + 34.0), Align2::LEFT_TOP);
        }
        for (i, s) in m.seats.iter().enumerate() {
            let yy = c.top() + 54.0 + i as f32 * 26.0;
            let st = m.stats.get(i).cloned().unwrap_or_default();
            p.rect_filled(Rect::from_min_size(pos2(xs[0], yy + 3.0), Vec2::splat(10.0)), 2.0, crate::world::player_color(m, i));
            txt(&s.name, font(W::Regular, 12.0), theme::alpha(theme::TX, a)).paint(p, pos_at(xs[0] + 15.0, yy), Align2::LEFT_TOP);
            for (j, v) in [st.kills.to_string(), st.lost.to_string(), st.razed.to_string(), k_dollars(st.earned)].iter().enumerate() {
                txt(v, font(W::Regular, 12.0), theme::alpha(theme::TX, a)).paint(p, pos_at(xs[j + 1], yy), Align2::LEFT_TOP);
            }
        }
    }
    // Buttons.
    let online = m.src.online();
    let mut labels: Vec<(&str, bool, u8)> = Vec::new();
    if !online {
        labels.push(("Play again", true, 0));
    }
    if can_watch {
        labels.push(("Keep watching", false, 1));
    }
    labels.push(("Main menu", false, 2));
    labels.push(("Exit game", false, 3));
    let total = labels.len() as f32 * 220.0 + (labels.len() - 1) as f32 * 12.0;
    let mut bx = r.center().x - total / 2.0;
    let by = r.bottom() - 20.0 - 48.0;
    let mut act = MatchAct::None;
    for (l, go, k) in labels {
        if theme::big_button(ui, Rect::from_min_size(pos2(bx, by), Vec2::new(220.0, 48.0)), l, go) {
            match k {
                0 => act = MatchAct::Restart,
                3 => act = MatchAct::Exit,
                1 => {
                    m.spectate = true;
                    if let Some(e) = &mut m.ended {
                        e.at = Instant::now() - Duration::from_secs(100_000);
                    }
                }
                _ => act = MatchAct::Quit,
            }
        }
        bx += 232.0;
    }
    act
}

fn pos_at(x: f32, y: f32) -> Pos2 {
    pos2(x, y)
}

fn chip(p: &egui::Painter, ctx: &egui::Context, at: Pos2, t: &str, bg: Color32, edge: Color32, a: f32) -> f32 {
    let tt = txt(t, font(W::Regular, 12.0), theme::alpha(theme::TX, a));
    let s = tt.size(ctx);
    let r = Rect::from_min_size(at, Vec2::new(s.x + 18.0, 24.0));
    p.rect_filled(r, 12.0, theme::alpha(bg, a));
    theme::ring(p, r, 12.0, 1.0, theme::alpha(edge, a));
    tt.paint(p, r.center(), Align2::CENTER_CENTER);
    r.right()
}

/// Battle timeline: one line per commander, the player's filled.
fn graph(p: &egui::Painter, ctx: &egui::Context, r: Rect, m: &Match, t: &career::Tracker, k: f32) {
    let hs: Vec<&Vec<i64>> = m.stats.iter().map(|s| &s.hist).collect();
    let n = hs.iter().map(|h| h.len()).max().unwrap_or(0).max(2);
    let mx = hs.iter().flat_map(|h| h.iter()).copied().max().unwrap_or(0).max(1000) as f32 * 1.12;
    let pad_b = 18.0;
    let x_of = |j: usize| r.left() + j as f32 / (n - 1) as f32 * r.width();
    let y_of = |v: f32| r.bottom() - pad_b - v / mx * (r.height() - pad_b - 8.0);
    for i in 0..=4 {
        let y = y_of(mx / 1.12 * i as f32 / 4.0);
        p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0, hexa(0xffffff10)));
    }
    txt(&format!("${}k", (mx / 1.12 / 1000.0).round()), font(W::Regular, 10.0), hex(0x7f8b97)).paint(p, pos2(r.left() + 4.0, y_of(mx / 1.12) - 3.0), Align2::LEFT_BOTTOM);
    let end = m.seconds().max(1.0);
    let step = if end > 1200.0 { 300.0 } else { 120.0 };
    let mut tm = 0.0;
    while tm <= end {
        let x = (r.left() + (tm / end) as f32 * r.width()).clamp(r.left() + 14.0, r.right() - 14.0);
        txt(&theme::clock(tm), font(W::Regular, 10.0), hex(0x7f8b97)).paint(p, pos2(x, r.bottom() - 4.0), Align2::CENTER_BOTTOM);
        tm += step;
    }
    let cut = r.left() + r.width() * (1.0 - (1.0 - k).powi(2));
    let clip = p.with_clip_rect(Rect::from_min_max(r.min, pos2(cut, r.bottom())));
    for (i, h) in hs.iter().enumerate() {
        if h.is_empty() {
            continue;
        }
        let col = crate::world::player_color(m, i);
        let mine = i == m.me && !m.spectate;
        let pts: Vec<Pos2> = h.iter().enumerate().map(|(j, v)| pos2(x_of(j), y_of(*v as f32))).collect();
        if mine {
            let mut mesh = egui::Mesh::default();
            for (j, q) in pts.iter().enumerate() {
                mesh.colored_vertex(*q, theme::alpha(col, 0.33));
                mesh.colored_vertex(pos2(q.x, y_of(0.0)), theme::alpha(col, 0.0));
                if j > 0 {
                    let b = (j * 2) as u32;
                    mesh.add_triangle(b - 2, b - 1, b);
                    mesh.add_triangle(b - 1, b + 1, b);
                }
            }
            clip.add(egui::Shape::mesh(mesh));
        }
        clip.add(egui::Shape::line(pts, Stroke::new(if mine { 2.6 } else { 1.5 }, theme::alpha(col, if mine { 1.0 } else { 0.75 }))));
    }
    let colors = |kd: &str| match kd {
        "fb" => hex(0xff5a4a),
        "hero" => hex(0xffe27a),
        "crate" => hex(0xd9b44a),
        "hq" => hex(0xf05545),
        _ => theme::GOLD,
    };
    let mut rows: Vec<Vec<(f32, f32)>> = vec![Vec::new(); 3];
    for mo in t.moments.iter().take(14) {
        let x = r.left() + (mo.t / end).clamp(0.0, 1.0) as f32 * r.width();
        if x > cut {
            continue;
        }
        let c = colors(mo.k);
        let y0 = r.bottom() - pad_b;
        p.add(egui::Shape::dashed_line(&[pos2(x, r.top() + 10.0), pos2(x, y0)], Stroke::new(1.0, theme::alpha(c, 0.45)), 3.0, 3.0));
        p.add(egui::Shape::convex_polygon(
            vec![pos2(x, y0 - 6.0), pos2(x + 5.0, y0 - 1.0), pos2(x, y0 + 4.0), pos2(x - 5.0, y0 - 1.0)],
            c,
            Stroke::NONE,
        ));
        let tt = txt(&mo.text, font(W::Semi, 10.0), c);
        let tw = tt.size(ctx).x + 10.0;
        let rt = x > r.right() - tw;
        let x0 = if rt { x - tw } else { x };
        let Some(ri) = rows.iter().position(|rw| rw.iter().all(|(a, b)| x0 + tw < *a || x0 > *b)) else {
            continue;
        };
        rows[ri].push((x0, x0 + tw));
        let ty = r.top() + 12.0 + ri as f32 * 12.0;
        theme::paint_shadowed(p, &tt, pos2(if rt { x - 4.0 } else { x + 4.0 }, ty), if rt { Align2::RIGHT_BOTTOM } else { Align2::LEFT_BOTTOM });
    }
}
