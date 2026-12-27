//! Full-screen pages (`.scr` in the browser game): the main menu with the
//! career card, skirmish setup, how to play, photo credits, service record,
//! LAN multiplayer, pause, and the after-action report.

use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{art::Art, career, cat, keys, saves, sites, App, Match, Overlay, Screen};
use eframe::egui::{self, pos2, text::LayoutJob, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use faultline_core::{Faction, Game, LanClient, LanHost, ObjectiveKind};
use serde_json::Value;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SlotKind {
    You,
    Ai(u8),
    /// A seat for a player joining over the network (LAN setup only).
    Guest,
    Closed,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Slot {
    pub kind: SlotKind,
    pub faction: Option<Faction>,
    pub general: Option<String>,
    /// 0 none, 1-4 team number.
    pub team: u8,
    pub color: usize,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Setup {
    pub map: String,
    pub slots: Vec<Slot>,
    pub credits: i32,
    pub fog: bool,
    pub drops: bool,
    pub vp: bool,
    /// Day, night and weather.
    pub sky: bool,
    /// Hard and Brutal AI get bonus income and production speed.
    #[serde(default)]
    pub ai_bonus: bool,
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
            sky: true,
            ai_bonus: false,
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
        // You get your saved colour; the others take the rest in order.
        let mine = crate::prefs::color().min(cat::colors().len().saturating_sub(1));
        let mut others = (0..).filter(|c| *c != mine);
        self.slots = (0..n)
            .map(|i| Slot {
                kind: if i == 0 { SlotKind::You } else { SlotKind::Ai(1) },
                faction: None,
                general: None,
                team: teams.get(i).copied().unwrap_or(0),
                color: if i == 0 { mine } else { others.next().unwrap_or(i) },
            })
            .collect();
    }
    fn last_path() -> Option<std::path::PathBuf> {
        career::data_dir().map(|d| d.join("skirmish.json"))
    }
    /// The skirmish started last, if it still fits its map.
    pub fn last() -> Option<Self> {
        let mut s: Self = serde_json::from_str(&std::fs::read_to_string(Self::last_path()?).ok()?).ok()?;
        if cat::map(&s.map).is_some_and(|m| m["old"] == true) {
            s.map.push('2');
        }
        if !s.fits() || s.slots.iter().any(|o| o.kind == SlotKind::Guest) {
            return None;
        }
        s.seed = seed_now();
        s.error = None;
        Some(s)
    }
    /// Does this saved setup still fit its map and the game's lists?
    fn fits(&self) -> bool {
        let Some(seats) = cat::map(&self.map).and_then(|d| d["players"].as_u64()) else { return false };
        let seats = seats as usize;
        let mut colors: Vec<usize> = self.slots.iter().map(|o| o.color).collect();
        colors.sort_unstable();
        colors.dedup();
        self.slots.len() == seats
            && colors.len() == seats
            && colors.iter().all(|c| *c < cat::colors().len())
            && self.slots.iter().filter(|o| o.kind == SlotKind::You).count() <= 1
            && self.slots.iter().all(|o| o.team <= 4 && !matches!(o.kind, SlotKind::Ai(4..)))
            && self.slots.iter().all(|o| o.faction.is_none_or(|f| cat::PLAYABLE.contains(&f)))
    }
    /// A game to host for the first time: you on start 1, the rest open.
    fn to_host(map: &str) -> Self {
        let mut s = Self::new(map);
        for sl in s.slots.iter_mut().skip(1) {
            sl.kind = SlotKind::Guest;
        }
        s
    }
    /// The lobby as it stands, to open the next game the same way.
    fn of_lobby(host: &LanHost) -> Self {
        let mut s = Self::new(&host.map_id);
        let mut spare: Vec<usize> = (0..cat::colors().len()).filter(|c| !host.colors().contains(&(*c as u8))).collect();
        for (k, sl) in s.slots.iter_mut().enumerate() {
            let at = host.seat_setups().iter().position(|o| o.start == Some(k as u8));
            let Some(i) = at else {
                sl.kind = SlotKind::Closed;
                sl.color = if spare.is_empty() { 0 } else { spare.remove(0) };
                continue;
            };
            let o = &host.seat_setups()[i];
            sl.kind = match o.ai {
                _ if i == 0 => SlotKind::You,
                Some(l) => SlotKind::Ai(l),
                None => SlotKind::Guest,
            };
            sl.faction = Some(o.faction);
            sl.general = o.general.clone();
            sl.team = if o.team <= 4 { o.team } else { 0 };
            sl.color = usize::from(host.colors()[i]);
        }
        s.credits = host.seat_setups()[0].credits;
        s.fog = host.rules.fog;
        s.drops = host.rules.drops;
        s.vp = host.rules.vp;
        s.sky = host.rules.sky;
        s.ai_bonus = host.rules.ai_bonus;
        s
    }
    fn remember(&self) {
        if let (Some(p), Ok(t)) = (Self::last_path(), serde_json::to_string_pretty(self)) {
            let _ = career::write_atomic(&p, t.as_bytes());
        }
    }
    /// Quick line-ups: a duel with the farthest start, everyone for
    /// themselves, two even sides, or all of them against you.
    fn line_up(&mut self, how: LineUp) {
        let you = self.slots.iter().position(|s| s.kind == SlotKind::You).unwrap_or(0);
        let level = self.slots.iter().find_map(|s| if let SlotKind::Ai(l) = s.kind { Some(l) } else { None }).unwrap_or(1);
        let starts: Vec<(f64, f64)> = cat::cat().map_layout(&self.map).map(|l| l.starts.iter().map(|p| (p.x, p.z)).collect()).unwrap_or_default();
        let far = |i: usize| match (starts.get(you), starts.get(i)) {
            (Some(a), Some(b)) => (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2),
            _ => 0.0,
        };
        let mut order: Vec<usize> = (0..self.slots.len()).filter(|i| *i != you).collect();
        order.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
        let mates = self.slots.len() / 2;
        for (rank, &i) in order.iter().enumerate() {
            let duel = how == LineUp::Duel && rank + 1 != order.len();
            self.slots[i].kind = if duel { SlotKind::Closed } else { SlotKind::Ai(level) };
            self.slots[i].team = match how {
                LineUp::Free => 0,
                LineUp::Teams if rank + 1 < mates => 1,
                _ => 2,
            };
        }
        self.slots[you].kind = SlotKind::You;
        self.slots[you].team = u8::from(how != LineUp::Free);
    }
    /// Give slot `i` colour `c`; a slot that had it takes `i`'s old one.
    /// A 1v1 on a pool map: you and a medium bot on the pool's two starts,
    /// every other start closed.
    pub fn pool_1v1(map: &str) -> Self {
        let mut s = Self::new(map);
        s.make_1v1();
        s
    }
    /// Close every start but the pool's two (does nothing off the pool).
    pub fn make_1v1(&mut self) {
        let Some(pm) = faultline_core::pool::pool_map(&self.map) else {
            return;
        };
        for (i, sl) in self.slots.iter_mut().enumerate() {
            if i == pm.starts[0] {
                sl.kind = SlotKind::You;
                sl.team = 1;
            } else if i == pm.starts[1] {
                sl.kind = SlotKind::Ai(1);
                sl.team = 2;
            } else {
                sl.kind = SlotKind::Closed;
            }
        }
    }
    pub fn set_color(&mut self, i: usize, c: usize) {
        let Some(old) = self.slots.get(i).map(|s| s.color) else { return };
        if let Some(j) = self.slots.iter().position(|s| s.color == c) {
            self.slots[j].color = old;
        }
        self.slots[i].color = c;
        if self.slots[i].kind == SlotKind::You {
            crate::prefs::set_color(c);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum LineUp {
    Duel,
    Free,
    Teams,
    Alone,
}
pub(crate) fn seed_now() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| (d.as_nanos() as u32) | 1)
}

#[derive(Default)]
pub struct LanForm {
    pub name: String,
    /// The invite being typed or pasted (or a found game's address).
    pub address: String,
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
    /// The map and seats of the last game hosted: the next one opens the same.
    hosted: Option<Setup>,
    /// Join `address` as soon as the page opens (developer hook).
    pub join_now: bool,
    /// Why the game could not be opened.
    host_error: String,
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
    hosted: Option<Setup>,
}

/// A match service everyone uses when they haven't set their own (see
/// tools/matchservice/install.sh). Empty: internet games go peer-to-peer
/// through the public boards, with no relay.
pub const BUILT_IN_SERVICE: &str = "";

/// Longest name the name boxes take.
const NAME_CHARS: usize = 16;

impl LanForm {
    /// The match service to use: the one typed in, else the built-in one.
    pub fn service(&self) -> String {
        let typed = self.directory.trim();
        if typed.is_empty() { BUILT_IN_SERVICE.to_owned() } else { typed.to_owned() }
    }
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
        self.hosted = saved.hosted.filter(Setup::fits);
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
            hosted: self.hosted.clone(),
        };
        if let (Some(p), Ok(s)) = (Self::path(), serde_json::to_string_pretty(&saved)) {
            let _ = career::write_atomic(&p, s.as_bytes());
        }
    }
}

/// The menu's battles, played ahead by `examples/menuscenes.rs`.
const DEMOS: [(&str, &[Faction], &[u8]); 6] = {
    use Faction::*;
    [
        ("crossroads", &[Coalition, Russia, Uk, Korea], include_bytes!("../assets/menu/crossroads.json.gz")),
        ("starfall", &[Coalition, Meridian, Ashfall, Russia, Uk], include_bytes!("../assets/menu/starfall.json.gz")),
        ("whiteout", &[Russia, Coalition, Korea, Uk], include_bytes!("../assets/menu/whiteout.json.gz")),
        ("atoll", &[Meridian, Coalition, Russia, Korea], include_bytes!("../assets/menu/atoll.json.gz")),
        ("slagworks", &[Uk, Russia, Meridian, Coalition], include_bytes!("../assets/menu/slagworks.json.gz")),
        ("sanfrancisco", &[Coalition, Russia, Uk, Meridian, Korea], include_bytes!("../assets/menu/sanfrancisco.json.gz")),
    ]
};

/// One of them, still readable by this version's rules.
fn ahead(gz: &[u8], players: usize) -> Option<faultline_core::Game> {
    let mut json = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(gz), &mut json).ok()?;
    let g: faultline_core::Game = serde_json::from_slice(&json).ok()?;
    let known = g.entities.values().all(|e| e.catalog_id.is_none() || cat::def_of(e).is_some());
    (known && g.players.len() == players).then_some(g)
}

/// A bot battle for the menu backdrop (the browser menu shows one too).
pub fn demo_match() -> Option<Match> {
    let pick = std::env::var("FL_DEMO").ok().and_then(|v| v.parse().ok()).unwrap_or(seed_now() as usize) % DEMOS.len();
    let (map, sides, gz) = DEMOS[pick];
    let mut s = Setup::new(map);
    for (sl, f) in s.slots.iter_mut().zip(sides) {
        sl.kind = SlotKind::Ai(2);
        sl.faction = Some(*f);
    }
    let mut m = crate::start_match(&s, true).ok()?;
    m.spectate = true;
    if let crate::Source::Local(g) = &mut m.src {
        if let Some(ready) = ahead(gz, g.players.len()) {
            **g = ready;
        } else {
            // From before a change to the rules: a short run-up instead.
            for _ in 0..30 * 90 {
                for i in 0..g.players.len() {
                    g.ai_step(i, 2).ok();
                }
                g.step();
            }
            g.drain_events();
        }
    }
    Some(m)
}

/// `.scr` background: radial vignette over the battlefield.
fn scr_bg(p: &egui::Painter, r: Rect, center: Color32, edge: Color32) {
    theme::radial(p, r, 0.0, Vec2::new(0.5, 0.3), center, edge, r.width().max(r.height()) * 0.62);
}

pub(crate) fn block_input(ui: &mut egui::Ui, r: Rect, id: &str) {
    ui.interact(r, ui.scope_id().with(("block", id)), Sense::click_and_drag());
}

/// Typing "france" on a menu screen (anywhere, even in a text box) puts the
/// hidden joke nation on the faction lists for the rest of the session.
pub(crate) fn secret_typing(ctx: &egui::Context) {
    static TYPED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    if cat::france_found() {
        return;
    }
    let typed: String = ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| if let egui::Event::Text(t) = e { Some(t.as_str()) } else { None })
            .collect()
    });
    if typed.is_empty() {
        return;
    }
    let mut buf = TYPED.lock().unwrap_or_else(|e| e.into_inner());
    buf.push_str(&typed.to_lowercase());
    if buf.ends_with("france") {
        cat::find_france();
    }
    let keep = buf.len().saturating_sub(6);
    buf.drain(..keep);
}

pub fn screens(ui: &mut egui::Ui, app: &mut App) {
    let screen = ui.ctx().content_rect();
    secret_typing(ui.ctx());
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
        Screen::Campaign => crate::campaign::screen(ui, &p, app, screen),
        Screen::Record => record_screen(ui, &p, app, screen),
        Screen::Replays => replays_screen(ui, &p, app, screen),
        Screen::Multi => multi_screen(ui, &p, app, screen),
        Screen::Options => {
            let esc = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
            if options_box(ui, &p, screen) || esc {
                app.screen = Screen::Menu;
            } else if keys::asked() {
                app.screen = Screen::Controls;
            }
        }
        Screen::Controls => {
            if keys::screen(ui, screen) {
                app.screen = Screen::Options;
            }
        }
        Screen::Saves => match saves::load_screen(ui, screen, &mut app.save_list, &mut app.save_note, None) {
            saves::Pick::Load(path) => {
                if let Err(e) = app.load_save(&path) {
                    app.save_note = Some(e);
                }
            }
            saves::Pick::Back => app.screen = Screen::Menu,
            saves::Pick::None => {}
        },
        Screen::Match => {}
    }
}

fn main_menu(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    // Dark behind the buttons, open over the battle.
    theme::shade(p, screen, 0.0, 24, |q| {
        let x = (q.x - screen.left()) / screen.width().max(1.0);
        let y = (q.y - screen.top()) / screen.height().max(1.0);
        let left = (1.0 - x / 0.62).clamp(0.0, 1.0);
        let foot = ((y - 0.72) / 0.28).clamp(0.0, 1.0) * 0.5;
        Color32::from_rgba_unmultiplied(6, 9, 13, ((left * 1.5).min(0.9).max(foot) * 255.0) as u8)
    });
    let ctx = ui.ctx().clone();
    let acc = theme::ACC;
    let left = screen.left() + (screen.width() * 0.05).clamp(28.0, 110.0);
    let step = ((screen.height() - 260.0) / 8.0).clamp(42.0, 58.0);
    let h_total = 64.0 + 8.0 + 30.0 + 64.0 + 4.0 * step + 14.0 + 3.0 * (step - 8.0);
    let mut y = (screen.center().y - h_total * 0.54).max(24.0);
    let t1 = txt("FAULT", font(W::Heavy, 64.0), theme::TX).spaced(0.16).paint(p, pos2(left - 3.0, y), Align2::LEFT_TOP);
    txt("LINE", font(W::Heavy, 64.0), acc).spaced(0.16).paint(p, pos2(t1.right() + 10.0, y), Align2::LEFT_TOP);
    y += 64.0 + 8.0;
    txt("2030  ·  the Faultline War", font(W::Regular, 12.0), theme::DIM).spaced(0.34).upper().paint(p, pos2(left, y), Align2::LEFT_TOP);
    y += 30.0;
    // The one sentence the game is built around.
    let cut = cat::PITCH.find(" seeing").unwrap_or(cat::PITCH.len());
    for (k, line) in [&cat::PITCH[..cut], cat::PITCH[cut..].trim()].iter().enumerate() {
        theme::paint_shadowed(p, &txt(line, font(W::Regular, 15.0), theme::TX), pos2(left, y + 20.0 * k as f32), Align2::LEFT_TOP);
    }
    y += 64.0;
    let items = [("Campaign", true), ("Skirmish", false), ("Quick 1v1", false), ("Load game", false), ("Multiplayer", false), ("Replays", false), ("Options", false), ("How to play", false), ("Credits", false), ("Exit game", false)];
    // The four ways to play down the column, the rest in pairs under them.
    const BIG: [usize; 4] = [0, 1, 2, 4];
    const SMALL: [usize; 6] = [3, 5, 6, 7, 8, 9];
    let wide = 340.0;
    for (i, (label, go)) in items.iter().enumerate() {
        let r = if let Some(k) = BIG.iter().position(|b| *b == i) {
            Rect::from_min_size(pos2(left, y + k as f32 * step), Vec2::new(wide, step - 8.0))
        } else {
            let k = SMALL.iter().position(|b| *b == i).unwrap_or(0);
            let w = (wide - 8.0) / 2.0;
            Rect::from_min_size(pos2(left + (k % 2) as f32 * (w + 8.0), y + 4.0 * step + 14.0 + (k / 2) as f32 * (step - 8.0)), Vec2::new(w, step - 16.0))
        };
        if theme::big_button(ui, r, label, *go) {
            match i {
                0 => {
                    app.camp_error = None;
                    app.camp_pick = app.camp_save.next();
                    app.screen = Screen::Campaign;
                }
                1 => {
                    app.screen = Screen::Setup;
                }
                2 => {
                    // A 1v1 against a medium bot on a map from the public pool.
                    let pool = faultline_core::MAP_POOL_1V1;
                    let pm = pool[seed_now() as usize % pool.len()];
                    let mut s = Setup::pool_1v1(pm.id);
                    s.seed = seed_now();
                    app.loading = Some((s, 0));
                }
                3 => {
                    app.save_list = None;
                    app.save_note = None;
                    app.screen = Screen::Saves;
                }
                4 => app.screen = Screen::Multi,
                5 => {
                    app.replay_list = None;
                    app.replay_note = None;
                    app.screen = Screen::Replays;
                }
                6 => app.screen = Screen::Options,
                7 => app.screen = Screen::Help,
                8 => app.screen = Screen::Credits,
                _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }
    // Career card.
    let card = Rect::from_min_size(pos2(screen.right() - 34.0 - 300.0, screen.bottom() - 34.0 - 266.0), Vec2::new(300.0, 266.0));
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

pub(crate) fn xp_bar(p: &egui::Painter, r: Rect, k: f32) {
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
        .selected_text(egui::RichText::new(cur).size(theme::readable(13.0)))
        .width(r.width() - 8.0)
        .truncate()
        .show_ui(&mut child, |ui| {
            for (v, label) in opts {
                if ui.selectable_label(*v == *value, egui::RichText::new(label).size(theme::readable(13.0))).clicked() {
                    *value = v.clone();
                    changed = true;
                }
            }
        });
    changed
}

/// What the AI players of a match earn and build at, next to a person: one
/// line for under the options. Empty without any.
fn ai_terms(levels: impl Iterator<Item = u8>, bonus: bool) -> String {
    let levels: std::collections::BTreeSet<u8> = levels.map(|l| l.min(3)).collect();
    let mut even: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for l in levels {
        let name = cat::difficulty_names()[usize::from(l)].1;
        let (build, earn) = faultline_core::handicap(l, bonus);
        if (build, earn) == (1000, 1000) {
            even.push(name);
            continue;
        }
        let part = |v: i64, up: &str, down: &str| format!("{}% {}", (v - 1000).abs() / 10, if v > 1000 { up } else { down });
        out.push(format!("{name} AI earns {} and builds {} than you.", part(earn, "more", "less"), part(build, "faster", "slower")));
    }
    if !even.is_empty() {
        out.insert(0, format!("{} AI: same income and build speed as you.", even.join(" and ")));
    }
    out.join(" ")
}

/// Who else holds a colour, for the palette: a short label, and whether
/// picking it is refused (another person's colour in a network game).
pub struct Holder {
    /// Shown on hover ("swap with …").
    pub label: String,
    /// Up to three letters drawn on the swatch.
    pub badge: String,
    pub locked: bool,
}

/// Paint a player-colour swatch in `r`.
fn swatch(p: &egui::Painter, r: Rect, c: Color32, hovered: bool) {
    p.rect_filled(r, 3.0, c);
    theme::ring(p, r, 3.0, 2.0, Color32::BLACK);
    theme::outline(p, r, 3.0, 1.0, if hovered { Color32::WHITE } else { theme::LINE });
}

/// The colour palette under a swatch: one click picks a colour. `held[c]`
/// says who else has colour `c` (picking it swaps, unless locked).
/// Returns the colour picked.
pub fn color_palette(resp: &egui::Response, current: usize, held: &[Option<Holder>]) -> Option<usize> {
    let colors = cat::colors();
    let mut picked = None;
    egui::Popup::menu(resp).show(|ui| {
        ui.set_min_width(4.0 * 38.0);
        ui.label(egui::RichText::new("Player color").size(theme::readable(12.0)).color(theme::DIM));
        ui.add_space(2.0);
        let mut hover_text: Option<String> = None;
        for row in colors.chunks(4).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (k, (name, col)) in row.1.iter().enumerate() {
                    let c = row.0 * 4 + k;
                    let holder = held.get(c).and_then(Option::as_ref);
                    let locked = c != current && holder.is_some_and(|h| h.locked);
                    let (r, sr) = ui.allocate_exact_size(Vec2::splat(32.0), if locked { Sense::hover() } else { Sense::click() });
                    let p = ui.painter();
                    let fill = if locked { col.gamma_multiply(0.35) } else { *col };
                    swatch(p, r.shrink(2.0), fill, sr.hovered() && !locked);
                    if c == current {
                        p.rect_stroke(r, 4.0, Stroke::new(2.5, Color32::WHITE), egui::StrokeKind::Inside);
                        txt("✓", font(W::Heavy, 15.0), Color32::WHITE).paint(p, r.center(), Align2::CENTER_CENTER);
                    } else if let Some(h) = holder {
                        let t = if h.locked { "🔒".to_owned() } else { h.badge.chars().take(3).collect() };
                        txt(&t, font(W::Bold, 11.0), Color32::BLACK).paint(p, r.center() + Vec2::new(1.0, 1.0), Align2::CENTER_CENTER);
                        txt(&t, font(W::Bold, 11.0), Color32::WHITE).paint(p, r.center(), Align2::CENTER_CENTER);
                    }
                    if sr.hovered() {
                        hover_text = Some(match holder {
                            _ if c == current => format!("{name} (yours)"),
                            Some(h) if h.locked => format!("{name}: taken by {}", h.label),
                            Some(h) => format!("{name}: swap with {}", h.label),
                            None => name.clone(),
                        });
                    }
                    if sr.clicked() && !locked {
                        picked = Some(c);
                    }
                }
            });
        }
        ui.label(egui::RichText::new(hover_text.unwrap_or_else(|| colors.get(current).map_or(String::new(), |c| c.0.clone()))).size(theme::readable(12.0)).color(theme::TX));
    });
    picked.filter(|c| *c != current)
}

/// The sites on a map that can be captured, by kind.
fn sites_of(l: &faultline_core::data::MapLayout) -> [(ObjectiveKind, &Vec<faultline_core::data::MapPoint>); sites::KINDS.len()] {
    sites::KINDS.map(|k| {
        let pts = match k {
            ObjectiveKind::Derrick => &l.derricks,
            ObjectiveKind::Refinery => &l.refineries,
            ObjectiveKind::Port => &l.ports,
            ObjectiveKind::Landmark => &l.landmarks,
            ObjectiveKind::Depot => &l.depots,
            ObjectiveKind::HeavyGun => &l.heavyguns,
            ObjectiveKind::Pad => &l.pads,
            ObjectiveKind::Airhead => &l.airheads,
            ObjectiveKind::Battery => &l.batteries,
            ObjectiveKind::Radar => &l.radars,
            ObjectiveKind::Hospital => &l.hospitals,
            ObjectiveKind::Armsworks => &l.armsworks,
            ObjectiveKind::Bunker => &l.bunkers,
            ObjectiveKind::Bank => &l.banks,
            ObjectiveKind::Lockhouse => &l.lockhouses,
            ObjectiveKind::Mine => &l.mines,
            ObjectiveKind::Fab => &l.fabs,
        };
        (k, pts)
    })
}

/// Starting cash to choose from.
const CASH: [i32; 5] = [3000, 5000, 8000, 12000, 20000];

/// Every map, smallest first; it scrolls when the window is short. Gives the
/// map clicked.
fn map_list(ui: &mut egui::Ui, list: Rect, current: &str) -> Option<String> {
    let mut picked = None;
    let mut maps = cat::open_maps();
    maps.sort_by_key(|d| d["players"].as_u64());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
    child.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
    child.style_mut().spacing.scroll.bar_width = 6.0;
    egui::ScrollArea::vertical().id_salt("maps").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for d in maps {
            let id = cat::s(d, "id").to_owned();
            let (r, resp) = ui.allocate_exact_size(Vec2::new(250.0, 44.0), Sense::click());
            let p = ui.painter();
            let on = current == id;
            p.rect_filled(r, 0.0, if on { hex(0x1e2c3a) } else { theme::PAN });
            theme::ring(p, r, 0.0, 1.0, if on || resp.hovered() { theme::ACC } else { theme::LINE });
            txt(cat::s(d, "name"), font(W::Bold, 14.0), theme::TX).spaced(0.04).paint(p, pos2(r.left() + 11.0, r.top() + 7.0), Align2::LEFT_TOP);
            let night = if d["night"].as_bool() == Some(true) { " · night" } else { "" };
            txt(&format!("{} players · {}{night}", cat::n(d, "players"), cat::s(d, "biome")), font(W::Regular, 11.0), theme::DIM).paint(p, pos2(r.left() + 11.0, r.top() + 26.0), Align2::LEFT_TOP);
            if faultline_core::pool::pool_map(&id).is_some() {
                txt("1v1 pool", font(W::Bold, 9.5), theme::GOLD).spaced(0.1).upper().paint(p, pos2(r.right() - 9.0, r.top() + 8.0), Align2::RIGHT_TOP);
            }
            // The page opens on the map in use, wherever it is in the list.
            let shown = egui::Id::new("map-shown");
            if on && ui.ctx().data(|d| d.get_temp::<String>(shown)).as_deref() != Some(id.as_str()) {
                resp.scroll_to_me(None);
                ui.ctx().data_mut(|d| d.insert_temp(shown, id.clone()));
            }
            if resp.clicked() && !on {
                picked = Some(id);
            }
        }
    });
    picked
}

/// The map's picture in `pv` with its supplies, sites and numbered starts.
/// `pin` gives a start's colour (`None`: nobody begins there). Returns where
/// each start is drawn.
fn map_view(p: &egui::Painter, art: &mut Art, pv: Rect, map: &str, pin: impl Fn(usize) -> Option<Color32>) -> Vec<Pos2> {
    p.rect_filled(pv, 0.0, Color32::BLACK);
    if let Some(tex) = art.mini(p.ctx(), map) {
        p.image(tex.id(), pv, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    theme::ring(p, pv, 0.0, 1.0, theme::LINE);
    let Some(layout) = cat::cat().map_layout(map) else { return Vec::new() };
    let half = layout.grid_size as f32;
    let to = |x: f64, z: f64| pv.min + Vec2::new((x as f32 + half) / (2.0 * half) * pv.width(), (z as f32 + half) / (2.0 * half) * pv.height());
    for pt in &layout.supply_piles {
        p.rect_filled(Rect::from_center_size(to(pt.x, pt.z), Vec2::splat(4.0)), 0.0, theme::GOLD);
    }
    for (k, pts) in sites_of(&layout) {
        for pt in pts {
            sites::mark(p, k, to(pt.x, pt.z), sites::mark_size(k) * 1.15, hex(0xe4ecf4));
        }
    }
    let at: Vec<Pos2> = layout.starts.iter().map(|st| to(st.x, st.z)).collect();
    for (i, &c) in at.iter().enumerate() {
        p.circle_filled(c, 11.0, pin(i).unwrap_or(hex(0x444444)));
        p.circle_stroke(c, 11.0, Stroke::new(2.0, Color32::BLACK));
        txt(&(i + 1).to_string(), font(W::Bold, 12.0), Color32::WHITE).paint(p, c + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER);
    }
    at
}

/// The map's name, size and story, then what there is to capture. Returns
/// the y below it.
fn map_facts(p: &egui::Painter, map: &str, at: Pos2, width: f32) -> f32 {
    let ctx = p.ctx().clone();
    let Some(d) = cat::map(map) else { return at.y };
    let biome = cat::biome(cat::s(d, "biome")).map_or("", |b| cat::s(b, "name"));
    let mut job = LayoutJob::default();
    let fmt = |c: Color32, w: W| egui::TextFormat { font_id: font(w, 13.0), color: c, ..Default::default() };
    job.append(cat::s(d, "name"), 0.0, fmt(theme::TX, W::Bold));
    let across = (cat::n(d, "N") * 2.0 / 50.0).round() * 50.0;
    let night = if d["night"].as_bool() == Some(true) { " · night" } else { "" };
    job.append(&format!("\n{} players · {biome}{night} · {across} m across\n{}", cat::n(d, "players"), cat::s(d, "desc")), 0.0, fmt(theme::DIM, W::Regular));
    if let Some(pm) = faultline_core::pool::pool_map(map) {
        job.append(&format!("\n1v1 pool map, starts {} and {}. {}", pm.starts[0] + 1, pm.starts[1] + 1, pm.note), 0.0, fmt(theme::GOLD, W::Regular));
    }
    job.wrap.max_width = width;
    let g = ctx.fonts_mut(|f| f.layout_job(job));
    let mut below = at.y + g.size().y + 10.0;
    p.galley(at, g, theme::DIM);
    // What there is to capture and what it is worth, with its mark.
    let layout = cat::cat().map_layout(map);
    for (k, pts) in layout.iter().flat_map(|l| sites_of(l)).filter(|(_, pts)| !pts.is_empty()) {
        let cy = below + 8.0;
        sites::mark(p, k, pos2(at.x + 8.0, cy), sites::mark_size(k), hex(0xe4ecf4));
        let what = if pts.len() == 1 { format!("1 {}", sites::name(k).to_lowercase()) } else { format!("{} {}", pts.len(), sites::names(k)) };
        let a = txt(&what, font(W::Semi, 12.0), theme::TX).paint(p, pos2(at.x + 22.0, cy), Align2::LEFT_CENTER);
        let each = if pts.len() == 1 { "" } else { " each" };
        let own = layout.as_ref().and_then(|l| l.pays.get(k.id()));
        let worth = if let Some(&v) = own { format!("{}{each}", sites::terms(k, i64::from(v) * 30)) } else if sites::does(k).is_empty() { format!("{}{each}", sites::worth(k)) } else { sites::does(k).to_owned() };
        theme::fit_line(txt(&worth, font(W::Regular, 12.0), theme::DIM), (at.x + width) - a.right() - 10.0, &ctx).paint(p, pos2(at.x + width, cy), Align2::RIGHT_CENTER);
        below += 20.0;
    }
    below + 6.0
}

fn setup_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x070b10e6));
    let inner = screen.shrink2(Vec2::new(34.0, 22.0));
    txt("Skirmish setup", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(p, inner.min, Align2::LEFT_TOP);
    let row_top = inner.top() + 24.0 + 14.0;
    let s = &mut app.setup;
    let list = Rect::from_min_max(pos2(inner.left(), row_top), pos2(inner.left() + 262.0, inner.bottom()));
    if let Some(id) = map_list(ui, list, &s.map) {
        s.map = id;
        s.default_slots();
    }
    // Preview.
    let pv = Rect::from_min_size(pos2(inner.left() + 250.0 + 22.0, row_top), Vec2::splat(330.0));
    let colors = cat::colors();
    map_view(p, &mut app.art, pv, &s.map, |i| s.slots.get(i).filter(|sl| sl.kind != SlotKind::Closed).and_then(|sl| colors.get(sl.color)).map(|c| c.1));
    let below = map_facts(p, &s.map, pos2(pv.left(), pv.bottom() + 8.0), pv.width());
    if faultline_core::pool::pool_map(&s.map).is_some() {
        let br = Rect::from_min_size(pos2(pv.left(), below), Vec2::new(200.0, 30.0));
        let resp = ui.interact(br, ui.scope_id().with("pool-1v1"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        p.rect_filled(br, 0.0, if resp.hovered() { hex(0x1e2c3a) } else { theme::PAN });
        theme::ring(p, br, 0.0, 1.0, if resp.hovered() { theme::ACC } else { theme::LINE });
        txt("Set up the pool 1v1", font(W::Bold, 12.0), theme::TX).paint(p, br.center(), Align2::CENTER_CENTER);
        if resp.clicked() {
            s.make_1v1();
        }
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
    for (i, h) in ["", "Player", "Faction", "General", "Team", "Color"].iter().enumerate() {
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
            fo.extend(cat::pickable(sl.faction).into_iter().map(|f| (Some(f), cat::faction_name(f).to_string())));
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
            let sw = Rect::from_min_size(cell(5).left_center() - Vec2::new(0.0, 12.0), Vec2::new(44.0, 24.0));
            let resp = ui.interact(sw, ui.scope_id().with(("sw", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let name = colors.get(sl.color).map_or("", |c| c.0.as_str());
            swatch(p, sw, colors.get(sl.color).map_or(Color32::GRAY, |c| c.1), resp.hovered());
            txt("▾", font(W::Bold, 12.0), Color32::WHITE).paint(p, pos2(sw.right() - 9.0, sw.center().y), Align2::CENTER_CENTER);
            let resp = resp.on_hover_text(format!("{name}: click to change color"));
            let held: Vec<Option<Holder>> = (0..colors.len())
                .map(|c| {
                    s.slots.iter().enumerate().find(|(j, o)| *j != i && o.color == c && o.kind != SlotKind::Closed).map(|(j, o)| {
                        let you = o.kind == SlotKind::You;
                        Holder {
                            label: if you { "you".into() } else { format!("player {}", j + 1) },
                            badge: if you { "You".into() } else { format!("{}", j + 1) },
                            locked: false,
                        }
                    })
                })
                .collect();
            let cur = s.slots[i].color;
            if let Some(c) = color_palette(&resp, cur, &held) {
                s.set_color(i, c);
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
    // Quick line-ups and one difficulty for every AI.
    {
        let (mut x, mut y) = (tl + 5.0, ry + 6.0);
        let mut button = |w: f32, label: &str| {
            if x + w > tl + tw {
                x = tl + 5.0;
                y += 32.0;
                ry += 32.0;
            }
            let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, 26.0));
            x += w + 6.0;
            theme::tb_button(ui, r, label)
        };
        if s.slots.len() > 2 {
            for (label, w, how) in [("1v1", 50.0, LineUp::Duel), ("Free for all", 108.0, LineUp::Free), ("Two teams", 96.0, LineUp::Teams), ("You vs all", 96.0, LineUp::Alone)] {
                if button(w, label) {
                    s.line_up(how);
                }
            }
        }
        for (k, (_, name)) in cat::difficulty_names().iter().enumerate() {
            if button(98.0, &format!("All {name}")) {
                for o in s.slots.iter_mut().filter(|o| matches!(o.kind, SlotKind::Ai(_))) {
                    o.kind = SlotKind::Ai(k as u8);
                }
            }
        }
        ry += 34.0;
    }
    // General description box.
    let gd = Rect::from_min_size(pos2(tl, ry + 10.0), Vec2::new(tw, 64.0f32.max(84.0)));
    let mut job = LayoutJob::default();
    let fmt = |c: Color32, w: W| egui::TextFormat { font_id: font(w, 13.0), color: c, ..Default::default() };
    if let Some(e) = &s.error {
        job.append(e, 0.0, fmt(hex(0xf08070), W::Bold));
    } else {
        match s.slots.iter().find(|o| o.kind == SlotKind::You) {
            None => {
                job.append("Observer mode.", 0.0, fmt(theme::TX, W::Bold));
                job.append(" No seat for you: watch the AI fight it out with the whole map revealed.", 0.0, fmt(theme::DIM, W::Regular));
            }
            Some(you) => match you.faction {
                None => {
                    job.append("Random nation.", 0.0, fmt(theme::TX, W::Bold));
                    job.append(" Pick a nation to choose your general.", 0.0, fmt(theme::DIM, W::Regular));
                }
                Some(f) => {
                    let fd = cat::force_of(f, you.general.as_deref());
                    job.append(&format!("{}.", cat::s(fd, "name")), 0.0, fmt(theme::TX, W::Bold));
                    if !cat::answer(f).is_empty() {
                        job.append(&format!(" {}", cat::answer(f)), 0.0, fmt(theme::TX, W::Bold));
                    }
                    job.append(&format!(" {}", cat::s(fd, "blurb")), 0.0, fmt(theme::DIM, W::Regular));
                    let op = &fd["opening"];
                    if op.is_object() {
                        job.append(&format!("\nOpening: {}", cat::s(op, "win")), 0.0, fmt(theme::TX, W::Bold));
                        job.append(&format!(" {}", cat::s(op, "plan")), 0.0, fmt(theme::DIM, W::Regular));
                    }
                    let (name, rest) = faultline_core::sim::craft::nation(f.key()).split_once(". ").unwrap_or_default();
                    if s.sky && !name.is_empty() {
                        job.append(&format!("\nAt night: {name}."), 0.0, fmt(theme::TX, W::Bold));
                        job.append(&format!(" {rest}"), 0.0, fmt(theme::DIM, W::Regular));
                    }
                    match you.general.as_ref().and_then(|g| cat::general(g)) {
                        Some(g) => {
                            job.append(&format!("\n{}, {}.", cat::s(g, "name"), cat::s(g, "title")), 0.0, fmt(theme::TX, W::Bold));
                            let pw: Vec<&str> = g["powers"]
                                .as_array()
                                .map(|a| a.iter().filter_map(|v| v.as_str()).map(|id| cat::power_of(you.general.as_deref().unwrap_or(""), id).map_or(id, |p| cat::s(p, "name"))).collect())
                                .unwrap_or_default();
                            let own = cat::only(you.general.as_deref().unwrap_or(""));
                            if let Some((u, rest)) = own.split_first() {
                                let mut line = format!(" Only here: {}, {}", cat::s(u, "name"), cat::s(u, "cls").to_lowercase());
                                for (i, u) in rest.iter().enumerate() {
                                    line += &format!("{} {}", if i == 0 { "; also" } else { " and" }, cat::s(u, "name"));
                                }
                                job.append(&format!("{line}."), 0.0, fmt(theme::GOLD, W::Bold));
                            }
                            if let Some((n, d)) = cat::edge(g) {
                                job.append(&format!(" {n}: {d}"), 0.0, fmt(theme::GOLD, W::Bold));
                            }
                            if let Some(gap) = cat::gap_line(g) {
                                job.append(&format!(" {gap}"), 0.0, fmt(theme::TX, W::Bold));
                            }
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
    p.rect_filled(gd, 0.0, theme::PAN);
    theme::ring(p, gd, 0.0, 1.0, theme::LINE);
    p.galley(gd.min + Vec2::new(12.0, 10.0), gal, theme::DIM);
    // Options.
    let oy = gd.bottom() + 10.0;
    let mut ox = tl;
    let step = (tw / 6.0).min(156.0);
    let field = |x: f32| Rect::from_min_size(pos2(x, oy + 17.0), Vec2::new((step - 14.0).min(140.0), 30.0));
    let opt_label = |p: &egui::Painter, x: f32, t: &str| {
        theme::fit_line(txt(t, font(W::Regular, 11.0), theme::DIM).spaced(0.1).upper(), step - 8.0, &ctx).paint(p, pos2(x, oy), Align2::LEFT_TOP);
    };
    opt_label(p, ox, "Starting cash");
    let cash: Vec<(i32, String)> = CASH.iter().map(|c| (*c, format!("${}", theme::thousands(*c as i64)))).collect();
    combo(ui, field(ox), "ocash", &mut s.credits, &cash);
    ox += step;
    let onoff = vec![(true, "On".to_string()), (false, "Off".to_string())];
    opt_label(p, ox, "Fog of war");
    combo(ui, field(ox), "ofog", &mut s.fog, &onoff);
    ox += step;
    opt_label(p, ox, "Supply drops");
    combo(ui, field(ox), "odrop", &mut s.drops, &onoff);
    ox += step;
    opt_label(p, ox, "Strategic victory");
    combo(ui, field(ox), "ovp", &mut s.vp, &onoff);
    ox += step;
    opt_label(p, ox, "Night and weather");
    combo(ui, field(ox), "osky", &mut s.sky, &onoff);
    ui.interact(Rect::from_min_size(pos2(ox, oy), Vec2::new(step - 16.0, 16.0)), ui.scope_id().with("osky-tip"), Sense::hover()).on_hover_text(SKY_TIP);
    ox += step;
    opt_label(p, ox, "AI bonus");
    combo(ui, field(ox), "oaib", &mut s.ai_bonus, &onoff);
    let levels = s.slots.iter().filter_map(|o| if let SlotKind::Ai(l) = o.kind { Some(l) } else { None });
    theme::fit_line(txt(&ai_terms(levels, s.ai_bonus), font(W::Regular, 13.0), theme::TX), tw, &ctx).paint(p, pos2(tl, oy + 55.0), Align2::LEFT_TOP);
    // Buttons.
    let by = oy + 17.0 + 30.0 + 36.0;
    let start = Rect::from_min_size(pos2(tl, by), Vec2::new(220.0, 48.0));
    let back = Rect::from_min_size(pos2(tl + 232.0, by), Vec2::new(220.0, 48.0));
    let below = Rect::from_min_max(pos2(tl, by + 48.0 + 18.0), pos2(inner.right(), inner.bottom()));
    if let Some(you) = s.slots.iter_mut().find(|o| o.kind == SlotKind::You) {
        if let Some(f) = you.faction {
            general_cards(ui, p, &mut app.art, below, f, &mut you.general);
        }
    }
    if theme::big_button(ui, start, "Start battle", true) {
        s.error = None;
        let mut s2 = s.clone();
        s2.seed = seed_now();
        match crate::start_match(&s2, false) {
            Ok(_) => {
                s2.remember();
                app.loading = Some((s2, 0));
            }
            Err(e) => app.setup.error = Some(e),
        }
        return;
    }
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
}

/// Your nation's generals side by side, with pictures of the machines only
/// they command. A click picks one. Shrinks with the room left on the page.
fn general_cards(ui: &mut egui::Ui, p: &egui::Painter, art: &mut Art, area: Rect, f: Faction, pick: &mut Option<String>) {
    let ctx = ui.ctx().clone();
    let gens = Game::generals_of(f);
    if gens.is_empty() || area.height() < 118.0 {
        return;
    }
    let gap = 12.0;
    let w = (area.width() - gap * (gens.len() as f32 - 1.0)) / gens.len() as f32;
    let line = |t: &str, wt: W, size: f32, c: Color32, w: f32| theme::fit_line(txt(t, font(wt, size), c), w, &ctx);
    // The one thing only he can do and what he goes without, then what he does better; the first two alone where it gets tight.
    let perk = |id: &str, all: bool| {
        let g = cat::general(id);
        let mut job = LayoutJob::default();
        let edge = g.and_then(cat::edge);
        if let Some((n, d)) = edge {
            job.append(n, 0.0, egui::TextFormat { font_id: font(W::Bold, 13.0), color: theme::GOLD, ..Default::default() });
            job.append(&format!("\n{d}\n"), 0.0, egui::TextFormat { font_id: font(W::Regular, 12.0), color: theme::TX, ..Default::default() });
        }
        let gap = g.and_then(cat::gap_line);
        if let Some(gap) = &gap {
            job.append(gap, 0.0, egui::TextFormat { font_id: font(W::Semi, 12.0), color: theme::TX, ..Default::default() });
        }
        if all || edge.is_none() {
            let desc = g.map_or("", |g| cat::s(g, "desc"));
            let desc = if gap.is_some() { format!("\n{desc}") } else { desc.to_owned() };
            job.append(&desc, 0.0, egui::TextFormat { font_id: font(W::Regular, 12.0), color: theme::DIM, ..Default::default() });
        }
        job.wrap.max_width = w - 20.0;
        job.wrap.max_rows = if all { 10 } else { 8 };
        ctx.fonts_mut(|f| f.layout_job(job))
    };
    let height = |all: bool| gens.iter().map(|id| perk(id, all).size().y).fold(0.0, f32::max);
    let (tall, short) = (height(true), height(false));
    for (i, id) in gens.iter().enumerate() {
        let Some(g) = cat::general(id) else { continue };
        let own = cat::only(id);
        let x = area.left() + i as f32 * (w + gap);
        // What fits: the signature machine always, then the others, then the perk.
        let (more, room) = (own.len() > 1, area.height() - 34.0);
        let small = if more && room > 190.0 { 84.0 } else { 0.0 };
        let all = room - small > 110.0 + tall + 16.0;
        let text = if all { tall + 16.0 } else if short > 0.0 && room - small > 80.0 + short + 14.0 { short + 14.0 } else { 0.0 };
        let big = (room - small - text).min(w * 0.62);
        let r = Rect::from_min_size(pos2(x, area.top()), Vec2::new(w, 34.0 + big + small + text));
        let resp = ui.interact(r, ui.scope_id().with(("general", id)), Sense::click());
        let on = pick.as_deref() == Some(id.as_str());
        p.rect_filled(r, 0.0, if on { hex(0x1e2c3a) } else { theme::PAN });
        line(cat::s(g, "title"), W::Bold, 14.0, if on { theme::GOLD } else { theme::TX }, w - 20.0).paint(p, pos2(x + 10.0, r.top() + 17.0), Align2::LEFT_CENTER);
        let mut shot = |u: &Value, at: Rect, size: f32| {
            if let Some(t) = art.any(&ctx, cat::s(u, "id")) {
                theme::cover(p, at, 0.0, &t, if on || resp.hovered() { Color32::WHITE } else { hex(0xc8c8c8) });
            }
            let foot = Rect::from_min_max(pos2(at.left(), at.bottom() - size * 2.0), at.max);
            theme::vgrad(p, foot, 0.0, &[(0.0, hexa(0x070b1000)), (0.6, hexa(0x070b10d0)), (1.0, hexa(0x070b10f0))]);
            let name = line(cat::s(u, "name"), W::Bold, size, theme::TX, at.width() - 12.0).paint(p, pos2(at.left() + 7.0, at.bottom() - 5.0), Align2::LEFT_BOTTOM);
            let left = at.right() - name.right() - 16.0;
            let cls = txt(cat::s(u, "cls"), font(W::Regular, size - 2.0), theme::DIM);
            if left > cls.size(&ctx).x {
                cls.paint(p, pos2(name.right() + 8.0, at.bottom() - 6.0), Align2::LEFT_BOTTOM);
            }
        };
        let mut y = r.top() + 34.0;
        if let Some((sig, rest)) = own.split_first() {
            shot(sig, Rect::from_min_size(pos2(x + 1.0, y), Vec2::new(w - 2.0, big)), 14.0);
            y += big;
            if small > 0.0 {
                let sw = (w - 2.0 - (rest.len() as f32 - 1.0) * 2.0) / rest.len() as f32;
                for (k, u) in rest.iter().enumerate() {
                    shot(u, Rect::from_min_size(pos2(x + 1.0 + k as f32 * (sw + 2.0), y + 2.0), Vec2::new(sw, small - 2.0)), 12.0);
                }
                y += small;
            }
        }
        if text > 0.0 {
            p.galley(pos2(x + 10.0, y + if all { 8.0 } else { 6.0 }), perk(id, all), theme::DIM);
        }
        theme::ring(p, r, 0.0, if on { 2.0 } else { 1.0 }, if on { theme::GOLD } else if resp.hovered() { theme::ACC } else { theme::LINE });
        if resp.clicked() {
            *pick = Some(id.clone());
        }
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
    let plain = egui::TextFormat { font_id: font(W::Regular, size), color: theme::TX, line_height: Some(size * 1.55), ..Default::default() };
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

/// What the switch for hour and weather does.
const SKY_TIP: &str = "Day turns to night, and storms, fog or rain come and go. Eyes see less in them; thermal sights and radar matter more, and some armies sneak.";

/// One page of How to play: a `# Title` line and the paragraphs under it.
struct HelpPage {
    title: &'static str,
    paras: Vec<&'static str>,
}
fn help_pages() -> Vec<HelpPage> {
    let mut pages: Vec<HelpPage> = Vec::new();
    for block in include_str!("../assets/help.txt").split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let body = match block.strip_prefix("# ") {
            Some(rest) => {
                let (t, b) = rest.split_once('\n').unwrap_or((rest, ""));
                pages.push(HelpPage { title: t.trim(), paras: Vec::new() });
                b.trim()
            }
            None => block,
        };
        if !body.is_empty() {
            if pages.is_empty() {
                pages.push(HelpPage { title: "How to play", paras: Vec::new() });
            }
            pages.last_mut().unwrap().paras.push(body);
        }
    }
    pages
}

/// How to play: a list of pages on the left, the open page on the right.
/// Lines written `keys :: what they do` are laid out as a two-column table.
/// Returns true when Back is pressed.
pub fn help_box(ui: &mut egui::Ui, p: &egui::Painter, screen: Rect, acc: Color32) -> bool {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let pages = help_pages();
    let id = egui::Id::new("fl-help-page");
    // FL_HELP_PAGE=<n> opens on that page (screenshots).
    let mut open: usize = ctx
        .data(|d| d.get_temp(id))
        .or_else(|| std::env::var("FL_HELP_PAGE").ok()?.parse().ok())
        .unwrap_or(0).min(pages.len().saturating_sub(1));
    let w = 1040.0f32.min(screen.width() - 40.0);
    let h = 720.0f32.min(screen.height() - 40.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "How to play", Align2::LEFT_TOP);
    let top = r.top() + 76.0;
    let back = Rect::from_min_size(pos2(r.left() + 30.0, r.bottom() - 24.0 - 48.0), Vec2::new(210.0, 48.0));
    // Page list.
    let nav_w = 210.0;
    let mut y = top;
    for (i, pg) in pages.iter().enumerate() {
        let row = Rect::from_min_size(pos2(r.left() + 30.0, y), Vec2::new(nav_w, 40.0));
        let resp = ui.interact(row, ui.id().with(("help-nav", i)), Sense::click());
        let on = i == open;
        if on || resp.hovered() {
            p.rect_filled(row, 0.0, if on { theme::PAN2 } else { theme::alpha(theme::PAN2, 0.6) });
        }
        if on {
            p.rect_filled(Rect::from_min_size(row.min, Vec2::new(3.0, row.height())), 0.0, acc);
        }
        if resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        txt(pg.title, font(if on { W::Bold } else { W::Regular }, 15.0), if on || resp.hovered() { theme::TX } else { theme::DIM })
            .paint(p, pos2(row.left() + 16.0, row.center().y), Align2::LEFT_CENTER);
        if resp.clicked() {
            open = i;
            ctx.data_mut(|d| d.insert_temp(id, open));
        }
        y += 44.0;
    }
    // The open page.
    let page_r = Rect::from_min_max(pos2(r.left() + 30.0 + nav_w + 30.0, top), pos2(r.right() - 16.0, r.bottom() - 24.0));
    p.line_segment([pos2(page_r.left() - 15.0, top), pos2(page_r.left() - 15.0, r.bottom() - 24.0)], egui::Stroke::new(1.0, theme::LINE));
    let text_w = page_r.width() - 24.0;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(page_r));
    if let Some(pg) = pages.get(open) {
        egui::ScrollArea::vertical().id_salt(("helpl", open)).show(&mut child, |ui| {
            ui.set_width(text_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(txt(pg.title, font(W::Heavy, 22.0), theme::TX).galley(&ctx));
            ui.add_space(14.0);
            for para in &pg.paras {
                let lines: Vec<&str> = para.lines().collect();
                if lines.iter().all(|l| l.contains(" :: ")) {
                    let key_w = (text_w * 0.3).clamp(170.0, 250.0);
                    for l in lines {
                        let (k, d) = l.split_once(" :: ").unwrap_or((l, ""));
                        let kg = rich(&ctx, &keys::fill(k.trim()), key_w - 12.0, 14.0);
                        let dg = rich(&ctx, &keys::fill(d.trim()), text_w - key_w, 14.0);
                        let row_h = kg.size().y.max(dg.size().y) + 6.0;
                        let (row, _) = ui.allocate_exact_size(Vec2::new(text_w, row_h), Sense::hover());
                        let painter = ui.painter();
                        painter.line_segment([pos2(row.left(), row.bottom()), pos2(row.right(), row.bottom())], egui::Stroke::new(1.0, theme::alpha(theme::LINE, 0.6)));
                        painter.galley(pos2(row.left(), row.top() + 2.0), kg, theme::TX);
                        painter.galley(pos2(row.left() + key_w, row.top() + 2.0), dg, theme::TX);
                    }
                } else {
                    ui.label(rich(&ctx, &keys::fill(para), text_w, 14.0));
                }
                ui.add_space(14.0);
            }
        });
    }
    theme::big_button(ui, back, "Back", false)
}

fn credits_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    let ctx = ui.ctx().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let w = 860.0f32.min(screen.width() - 40.0);
    let h = (screen.height() * 0.46 + 260.0).min(screen.height() - 20.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Credits", Align2::LEFT_TOP);
    let intro = txt(
        "Forces, commanders, places and events in Faultline 2030 are fiction. Unit names are those of the real vehicles; this game is not affiliated with or endorsed by any manufacturer or armed force.",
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
        let head = |ui: &mut egui::Ui, t: &str| {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t.to_uppercase()).size(theme::readable(12.0)).strong().color(theme::ACC));
            ui.add_space(2.0);
        };
        let line = |ui: &mut egui::Ui, what: &str, who: &str| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(egui::RichText::new(what).size(theme::readable(12.5)).color(theme::TX));
                ui.label(egui::RichText::new(format!(" · {who}")).size(theme::readable(12.5)).color(theme::DIM));
            });
        };
        head(ui, "Typefaces");
        line(ui, "Inter", "The Inter Project Authors · SIL Open Font License 1.1");
        line(ui, "Barlow Semi Condensed", "The Barlow Project Authors · SIL Open Font License 1.1");
        line(
            ui,
            "Lettering on the consoles",
            "Saira Stencil One, National Park, Noto Sans SC, Oswald, Do Hyeon and Nanum Pen Script, by their project authors, Adobe and NHN Corporation · SIL Open Font License 1.1",
        );
        line(ui, "JetBrains Mono", "JetBrains s.r.o. · SIL Open Font License 1.1");
        head(ui, "Terrain");
        line(ui, "Ground, rock, road and concrete textures", "Poly Haven (polyhaven.com) · CC0");
        line(ui, "Wake Island shoreline", "traced from ISS033-E-7873, NASA Expedition 33 crew · public domain");
        head(ui, "Photographs");
        ui.label(egui::RichText::new("Unit, building and power portraits are cropped from photographs on Wikimedia Commons, each labeled there as public domain or CC BY. Portraits of Gen. Hegseth's force and 22 other units are alpha placeholders from press pictures and are not covered by this list.").size(theme::readable(12.5)).color(theme::DIM));
        ui.add_space(4.0);
        for [title, page, lic, credit] in crate::art::credits() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.hyperlink_to(egui::RichText::new(&title).size(theme::readable(12.0)).color(theme::ACC), &page);
                let tail = if credit.trim().is_empty() { format!(" · {lic}") } else { format!(" · {lic} · {credit}") };
                ui.label(egui::RichText::new(tail).size(theme::readable(12.0)).color(theme::DIM));
            });
        }
        head(ui, "Sound effects");
        ui.label(egui::RichText::new(crate::soundscape::CREDITS_NOTE).size(theme::readable(12.5)).color(theme::DIM));
        ui.add_space(4.0);
        for [title, by, lic, page] in crate::soundscape::credits() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.hyperlink_to(egui::RichText::new(title).size(theme::readable(12.0)).color(theme::ACC), page);
                ui.label(egui::RichText::new(format!(" · {lic} · {by}")).size(theme::readable(12.0)).color(theme::DIM));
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
    let fr: Vec<String> = cat::pickable(None)
        .iter()
        .filter(|f| **f != Faction::France || c.by_f.contains_key(f.key()))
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
        txt(&b, font(W::Regular, 12.5), theme::TX).paint(p, pos2(r.right() - 30.0, y), Align2::RIGHT_TOP);
        y += 19.0;
    }
    y += 12.0;
    let grid = Rect::from_min_max(pos2(r.left() + 30.0, y), pos2(r.right() - 30.0, r.bottom() - 24.0 - 48.0 - 12.0));
    crate::debrief::record_medals(ui, grid, c);
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    if theme::big_button(ui, back, "Back", false) {
        app.screen = Screen::Menu;
    }
}

/// Saved replays: watch or delete.
fn replays_screen(ui: &mut egui::Ui, p: &egui::Painter, app: &mut App, screen: Rect) {
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let r = Rect::from_center_size(screen.center(), Vec2::new(900.0f32.min(screen.width() - 40.0), 640.0f32.min(screen.height() - 20.0)));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Replays", Align2::LEFT_TOP);
    if app.replay_list.is_none() {
        app.replay_list = Some(crate::replays::list());
    }
    let folder = crate::replays::dir().map_or_else(|| "no replay folder".to_owned(), |d| d.display().to_string());
    let count = app.replay_list.as_ref().map_or(0, Vec::len);
    txt(
        &format!("Every match you play or watch is saved when it ends or you leave it. {count} saved in {folder}"),
        font(W::Regular, 11.5),
        theme::DIM,
    )
    .paint(p, pos2(r.left() + 30.0, r.top() + 60.0), Align2::LEFT_TOP);
    if let Some(note) = &app.replay_note {
        txt(note, font(W::Bold, 12.0), theme::BAD).paint(p, pos2(r.left() + 30.0, r.top() + 80.0), Align2::LEFT_TOP);
    }
    let list_r = Rect::from_min_max(pos2(r.left() + 24.0, r.top() + 104.0), pos2(r.right() - 24.0, r.bottom() - 24.0 - 48.0 - 12.0));
    p.rect_filled(list_r, 0.0, hexa(0x0a0f14cc));
    theme::ring(p, list_r, 0.0, 1.0, theme::LINE);
    let mut watch: Option<std::path::PathBuf> = None;
    let mut delete: Option<usize> = None;
    let confirm_id = egui::Id::new("replay-delete-confirm").with(0);
    let confirm: Option<usize> = ui.ctx().data(|d| d.get_temp(confirm_id));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_r.shrink(8.0)));
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut child, |ui| {
        let list = app.replay_list.as_ref().map_or(&[][..], Vec::as_slice);
        if list.is_empty() {
            ui.add_space(20.0);
            ui.label(egui::RichText::new("No replays yet. Play a skirmish, a Quick 1v1 or a multiplayer game and it will show up here.").color(theme::DIM));
        }
        for (i, e) in list.iter().enumerate() {
            let w = ui.available_width();
            let (row, resp) = ui.allocate_exact_size(Vec2::new(w, 58.0), Sense::click());
            let p = ui.painter();
            p.rect_filled(row, 0.0, if resp.hovered() { hex(0x18222d) } else { theme::PAN });
            theme::ring(p, row, 0.0, 1.0, if resp.hovered() { theme::ACC } else { theme::LINE });
            let map = cat::map(&e.info.map).map_or(e.info.map.as_str(), |d| cat::s(d, "name"));
            let len = crate::replays::clock(e.info.ticks);
            txt(map, font(W::Bold, 14.0), theme::TX).paint(p, pos2(row.left() + 12.0, row.top() + 8.0), Align2::LEFT_TOP);
            let pool = if faultline_core::pool::pool_map(&e.info.map).is_some() { " · 1v1 pool" } else { "" };
            let winner = match e.info.win_team {
                Some(t) => {
                    let names: Vec<&str> = e.info.seats.iter().filter(|s| s.team == t).map(|s| s.name.as_str()).collect();
                    format!(" · won by {}", names.join(" + "))
                }
                None => String::new(),
            };
            txt(
                &format!("{} · {} · {len}{pool}{winner}", crate::replays::date_text(e.info.saved), crate::replays::age_text(e.info.saved)),
                font(W::Regular, 11.0),
                theme::DIM,
            )
            .paint(p, pos2(row.left() + 200.0, row.top() + 10.0), Align2::LEFT_TOP);
            txt(&format!("{}  ·  {}", e.info.kind, crate::replays::matchup(&e.info)), font(W::Regular, 11.5), theme::TX)
                .paint(p, pos2(row.left() + 12.0, row.top() + 33.0), Align2::LEFT_TOP);
            let wb = Rect::from_min_size(pos2(row.right() - 196.0, row.top() + 14.0), Vec2::new(92.0, 30.0));
            let db = Rect::from_min_size(pos2(row.right() - 98.0, row.top() + 14.0), Vec2::new(86.0, 30.0));
            let wr = ui.interact(wb, ui.scope_id().with(("watch", i)), Sense::click());
            let dr = ui.interact(db, ui.scope_id().with(("del", i)), Sense::click());
            let p = ui.painter();
            p.rect_filled(wb, 0.0, if wr.hovered() { theme::ACC } else { hex(0x1e2c3a) });
            txt("Watch", font(W::Bold, 12.0), theme::TX).paint(p, wb.center(), Align2::CENTER_CENTER);
            let asking = confirm == Some(i);
            p.rect_filled(db, 0.0, if dr.hovered() || asking { hex(0x5a2620) } else { theme::PAN });
            theme::ring(p, db, 0.0, 1.0, theme::LINE);
            txt(if asking { "Confirm" } else { "Delete" }, font(W::Bold, 12.0), theme::TX).paint(p, db.center(), Align2::CENTER_CENTER);
            if wr.clicked() || resp.double_clicked() {
                watch = Some(e.path.clone());
            }
            if dr.clicked() {
                if asking {
                    delete = Some(i);
                } else {
                    ui.ctx().data_mut(|d| d.insert_temp(confirm_id, i));
                }
            }
            ui.add_space(6.0);
        }
    });
    if let Some(i) = delete {
        ui.ctx().data_mut(|d| d.remove::<usize>(confirm_id));
        if let Some(e) = app.replay_list.as_ref().and_then(|l| l.get(i)) {
            if let Err(err) = std::fs::remove_file(&e.path) {
                app.replay_note = Some(format!("Could not delete it: {err}"));
            }
        }
        app.replay_list = None;
    }
    if let Some(path) = watch {
        ui.ctx().data_mut(|d| d.remove::<usize>(confirm_id));
        if let Err(e) = app.watch_replay(&path) {
            app.replay_note = Some(e);
        }
        return;
    }
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    if theme::big_button(ui, back, "Back", false) {
        ui.ctx().data_mut(|d| d.remove::<usize>(confirm_id));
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
        "Host a game and send your friends the invite it shows. It works on your network and over the internet, with nothing to set up. To join, paste an invite and press Join, or click a game found on your network.",
        font(W::Regular, 13.0),
        theme::TX,
    )
    .width(840.0)
    .rows(2)
    .paint(p, pos2(r.left() + 30.0, r.top() + 62.0), Align2::LEFT_TOP);
    let f = &mut app.lan;
    f.load_saved();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 108.0), pos2(r.right() - 30.0, r.bottom() - 90.0))));
    child.horizontal(|ui| {
        ui.label(egui::RichText::new("Your name").color(theme::DIM));
        if ui.add(egui::TextEdit::singleline(&mut f.name).desired_width(180.0).char_limit(NAME_CHARS)).lost_focus() {
            f.save();
        }
    });
    // Windows Firewall: only shown when it is in the way.
    if let Some(rx) = &f.firewall_job {
        if let Ok(rule) = rx.try_recv() {
            f.firewall = rule;
            f.firewall_job = None;
        }
    }
    let fw = f.firewall.describe();
    if !fw.is_empty() && f.firewall != crate::firewall::Rule::Allowed {
        child.horizontal(|ui| {
            ui.label(egui::RichText::new(&fw).color(theme::GOLD));
            if f.firewall.can_fix() && f.firewall_job.is_none() && ui.button("Allow in Windows Firewall…").clicked() {
                f.firewall = crate::firewall::Rule::Checking;
                f.firewall_job = Some(crate::firewall::allow_async());
            }
        });
    }
    child.add_space(10.0);
    let col_w = (r.width() - 60.0 - 22.0) / 2.0;
    let mut host_game = false;
    let mut join: Option<String> = None;
    let mut watch = false;
    child.horizontal_top(|ui| {
        ui.allocate_ui(Vec2::new(col_w, 340.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("HOST").size(theme::readable(13.0)).color(theme::ACC).extra_letter_spacing(1.5));
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Opens a lobby with the invite to send. Set the map, the seats and the AIs there.").color(theme::DIM));
                ui.add_space(8.0);
                if ui.add(egui::Button::new(egui::RichText::new("Host a game").size(theme::readable(16.0)).strong()).min_size(Vec2::new(200.0, 40.0))).clicked() {
                    host_game = true;
                }
                if !f.host_error.is_empty() {
                    ui.label(egui::RichText::new(&f.host_error).color(hex(0xf08070)));
                }
                ui.add_space(10.0);
                egui::CollapsingHeader::new("Internet play (optional)").id_salt("mp-net").show(ui, |ui| {
                    ui.label(egui::RichText::new("Internet games need no setup. If a friend's network is too strict to get through, enter a match service (host:20302). It relays the game, and the invite carries it, so only the host needs to set it.").color(theme::DIM));
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Match service").color(theme::DIM));
                        if ui.add(egui::TextEdit::singleline(&mut f.directory).desired_width(190.0).hint_text("host:20302")).lost_focus() {
                            f.save();
                        }
                    });
                    let mut changed = ui.checkbox(&mut f.list_online, "List my games publicly on the match service").changed();
                    changed |= ui.checkbox(&mut f.open_router, "Open the game port on my router (UPnP)").changed();
                    changed |= ui.checkbox(&mut f.show_code, "Players on my network join with one click").changed();
                    if changed {
                        f.save();
                    }
                });
            });
        });
        ui.add_space(22.0);
        ui.allocate_ui(Vec2::new(col_w, 340.0), |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("JOIN").size(theme::readable(13.0)).color(theme::ACC).extra_letter_spacing(1.5));
                ui.add_space(6.0);
                let scanner = f.scanner.get_or_insert_with(|| faultline_core::LanScanner::new(faultline_core::DEFAULT_DISCOVERY_PORT));
                app.discovered = scanner.poll();
                f.last_scan = Some(Instant::now());
                ui.ctx().request_repaint_after(Duration::from_millis(250));
                if app.discovered.is_empty() {
                    ui.label(egui::RichText::new("Looking for games on your network…").color(theme::DIM));
                }
                for a in app.discovered.clone() {
                    let full = a.started || a.players >= a.capacity;
                    let label = format!("Join {} · {} · {}/{}{}", a.name, a.map, a.players, a.capacity, if a.started { " · in progress" } else { "" });
                    if ui.add_enabled(!full && f.joining.is_none(), egui::Button::new(label)).clicked() {
                        if a.code.is_empty() {
                            f.address = format!("{} ", a.address);
                            f.status = "Add the code from the host's invite, then Join.".into();
                        } else {
                            join = Some(format!("{} {}", a.address, a.code));
                        }
                    }
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Invite").color(theme::DIM));
                ui.horizontal(|ui| {
                    let edit = ui.add(egui::TextEdit::singleline(&mut f.address).desired_width(col_w - 90.0).hint_text("paste the host's invite"));
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let can = f.joining.is_none() && !f.address.trim().is_empty();
                    if ui.add_enabled(can, egui::Button::new(if f.joining.is_some() { "Joining…" } else { "Join" })).clicked() || (enter && can) {
                        join = Some(f.address.trim().to_owned());
                    }
                    if ui
                        .add_enabled(can, egui::Button::new("Watch"))
                        .on_hover_text("Watch the match as an observer: no seat, the whole map revealed. You can watch a match that has already started.")
                        .clicked()
                    {
                        join = Some(f.address.trim().to_owned());
                        watch = true;
                    }
                });
                ui.label(egui::RichText::new(&f.status).color(theme::DIM));
                // Public games on the match service, when one is set.
                if !f.service().is_empty() {
                    ui.add_space(8.0);
                    if let Some(rx) = &f.finding {
                        if let Ok(found) = rx.try_recv() {
                            f.finding = None;
                            match found {
                                Ok(list) => {
                                    f.status = if list.is_empty() { "No public games right now.".into() } else { String::new() };
                                    f.online = list;
                                }
                                Err(e) => f.status = format!("Match service: {e}"),
                            }
                        }
                    }
                    if ui.add_enabled(f.finding.is_none(), egui::Button::new(if f.finding.is_some() { "Searching…" } else { "Find public games" })).clicked() {
                        let dir = f.service();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let r = resolve(&dir, faultline_core::DEFAULT_SERVICE_PORT).and_then(|a| LanClient::discover_directory(a, Duration::from_secs(3)).map_err(|e| e.to_string()));
                            let _ = tx.send(r);
                        });
                        f.finding = Some(rx);
                    }
                    for a in f.online.clone() {
                        let label = format!("{} · {} · {}/{}", a.name, a.map, a.players, a.capacity);
                        if ui.add_enabled(f.joining.is_none(), egui::Button::new(label)).clicked() {
                            let room = if a.room.len() == 8 { format!("{}-{}", &a.room[..4], &a.room[4..]) } else { a.address.to_string() };
                            f.address = format!("{room} ");
                            f.status = "Add the code from the host's invite, then Join.".into();
                        }
                    }
                }
            });
        });
    });
    if host_game {
        f.save();
        // The last game hosted, else the map played last with every seat open.
        let mut s = f.hosted.clone().unwrap_or_else(|| Setup::to_host(&app.setup.map));
        if !s.slots.iter().any(|o| o.kind == SlotKind::Guest) {
            if let Some(o) = s.slots.iter_mut().find(|o| o.kind == SlotKind::Closed) {
                o.kind = SlotKind::Guest;
            }
        }
        s.seed = seed_now();
        app.lan.host_error = open_lan(app, s).err().unwrap_or_default();
        return;
    }
    if std::mem::take(&mut f.join_now) {
        join = Some(f.address.clone());
    }
    if let Some(text) = join {
        // Connecting (name lookup and handshake) runs off the UI thread.
        f.save();
        let invite = faultline_core::Invite::parse(&text);
        let inv = Typed::parse(&text);
        let name = f.name.clone();
        let typed_service = f.service();
        let service = inv.service.clone().unwrap_or_else(|| typed_service.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = if let Some(invite) = invite {
                // Every path at once: direct, peer-to-peer through the public
                // boards, and the match service's relay if there is one.
                let svc = invite.service.clone().or_else(|| (!typed_service.is_empty()).then_some(typed_service));
                let svc = svc.and_then(|s| resolve(&s, faultline_core::DEFAULT_SERVICE_PORT).ok());
                if watch {
                    LanClient::watch_route(invite.route(svc), &invite.code, &name, Duration::from_secs(10))
                } else {
                    LanClient::connect_invite(&invite, svc, &name, Duration::from_secs(10))
                }
            } else if inv.code.is_empty() {
                Err("The invite is missing its code: copy the whole invite from the host.".to_owned())
            } else if is_room(&inv.target) {
                // Internet: through the match service, whatever the routers do.
                if service.is_empty() {
                    Err("That room needs the host's match service: paste the whole invite.".to_owned())
                } else {
                    resolve(&service, faultline_core::DEFAULT_SERVICE_PORT)
                        .map_err(|_| "The match service in the invite did not answer.".to_owned())
                        .and_then(|svc| {
                            if watch {
                                LanClient::watch_route(faultline_core::Route::room(svc, &inv.target), &inv.code, &name, Duration::from_secs(10))
                            } else {
                                LanClient::connect_room(svc, &inv.target, &inv.code, &name, Duration::from_secs(10))
                            }
                        })
                }
            } else {
                resolve(&inv.target, faultline_core::DEFAULT_TCP_PORT)
                    .map_err(|_| "That address did not work.".to_owned())
                    .and_then(|addr| {
                        if watch {
                            LanClient::watch_route(faultline_core::Route::direct(addr), &inv.code, &name, Duration::from_secs(4))
                        } else {
                            LanClient::connect(addr, &inv.code, &name, None, Duration::from_secs(4))
                        }
                    })
            };
            let _ = tx.send(r);
        });
        f.joining = Some(rx);
        f.status = if watch { "Connecting to watch…".into() } else { "Joining…".into() };
    }
    if let Some(rx) = &f.joining {
        match rx.try_recv() {
            Ok(Ok(mut c)) => {
                f.joining = None;
                f.status.clear();
                let me = c.player;
                let observer = c.observer;
                let mut s = app.setup.clone();
                s.map = c.map_id.clone();
                s.seed = crate::daylight::seed(&c.game);
                let n = c.game.players.len();
                let ai = c.ai_seats();
                let colors = c.colors().to_vec();
                // Ask for your saved colour if no other person has it.
                let fav = crate::prefs::color();
                let holder = colors.iter().position(|&k| usize::from(k) == fav);
                let person = |j: usize| j == 0 || (!ai.contains(&j) && c.names().contains_key(&j));
                if !observer && holder != Some(me) && !holder.is_some_and(person) && fav < cat::colors().len() {
                    let _ = c.pick_color(fav as u8);
                }
                let seats = (0..n)
                    .map(|i| crate::Seat {
                        name: if i == me && !observer { f.name.clone() } else if ai.contains(&i) { format!("AI {}", i + 1) } else { format!("Player {}", i + 1) },
                        color: colors.get(i).map_or(i, |&k| usize::from(k)),
                        ai: ai.contains(&i).then_some(faultline_core::TAKEOVER_LEVEL),
                    })
                    .collect();
                let path = c.path.label();
                let started = c.game.tick > 0;
                let mut m = Match::new(crate::Source::Client(Box::new(crate::hosting::GuestRun::new(c))), seats, (!observer).then_some(me), s);
                m.status = if observer && started {
                    format!("Watching ({path}). Loading the match…")
                } else {
                    format!("Connected ({path}). Waiting for the host to start the match.")
                };
                app.career.trk = (!observer).then(|| career::Tracker::new(me));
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

/// The older way to write where a game is, still accepted: an address and
/// the code (`192.168.1.20 ABCD2345`, also what LAN game buttons fill in),
/// or a room at a match service (`K7QM-2XPA@play.example:20302 ABCD2345`).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Typed {
    pub target: String,
    pub service: Option<String>,
    pub code: String,
}

impl Typed {
    pub fn parse(text: &str) -> Self {
        let mut words = text.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|w| !w.is_empty());
        let first = words.next().unwrap_or("");
        let code: String = words.collect::<Vec<_>>().join("").to_ascii_uppercase();
        match first.split_once('@') {
            Some((room, svc)) if is_room(room) => Self { target: room.to_ascii_uppercase(), service: Some(svc.to_owned()), code },
            _ if is_room(first) => Self { target: first.to_ascii_uppercase(), service: None, code },
            _ => Self { target: first.to_owned(), service: None, code },
        }
    }
}

/// A match service room code like `K7QM-2XPA` (not a host name or address).
fn is_room(text: &str) -> bool {
    let t = text.trim();
    let parts: Vec<&str> = t.split('-').collect();
    parts.len() == 2 && parts.iter().all(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// "host", "host:port", "1.2.3.4", "[v6]:port" to a socket address (may
/// look the name up, so call it off the UI thread).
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

/// Open a game and go to its lobby: you take seat 0, guest seats wait for
/// people, AI seats play from the start. All of it can change in the lobby.
pub(crate) fn open_lan(app: &mut App, setup: Setup) -> Result<(), String> {
    // Each open row keeps its row number as its map start, wherever its
    // seat lands: the host always plays seat 0, but not always start 1.
    let mut active: Vec<(usize, Slot)> = setup.slots.iter().cloned().enumerate().filter(|(_, s)| s.kind != SlotKind::Closed).collect();
    let Some(you) = active.iter().position(|(_, s)| s.kind == SlotKind::You) else {
        return Err("Take a seat yourself (You) to host.".into());
    };
    let me = active.remove(you);
    active.insert(0, me);
    let teams: Vec<u8> = active.iter().enumerate().map(|(i, (_, s))| if s.team == 0 { faultline_core::NO_TEAM + i as u8 } else { s.team }).collect();
    let seats: Vec<faultline_core::SeatSetup> = active
        .iter()
        .zip(&teams)
        .enumerate()
        .map(|(i, ((row, s), team))| {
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
                start: u8::try_from(*row).ok(),
                color: u8::try_from(s.color).ok(),
            }
        })
        .collect();
    let f = &mut app.lan;
    let mut host = LanHost::open(&setup.map, setup.seed, seats, faultline_core::DEFAULT_TCP_PORT, faultline_core::DEFAULT_DISCOVERY_PORT)
        .map_err(|e| format!("Could not open the game: {e}"))?;
    host.set_rules(faultline_core::MatchRules { fog: setup.fog, drops: setup.drops, vp: setup.vp, sky: setup.sky, ai_bonus: setup.ai_bonus })?;
    host.set_manual_start(true);
    if crate::flyover::on() {
        host.set_opening(crate::flyover::WAIT);
    }
    host.set_host_name(&f.name);
    host.advertise_code = f.show_code;
    host.eases = true;
    let mut note = String::new();
    // Internet guests need no setup: the invite carries everything.
    if f.open_router {
        host.open_router_port();
    }
    host.open_internet();
    let service = f.service();
    if !service.is_empty() {
        // Registered for internet guests always; listed only if asked.
        host.listed = f.list_online;
        host.invite_service = Some(service.clone());
        match resolve(&service, faultline_core::DEFAULT_SERVICE_PORT).map_err(std::io::Error::other).and_then(|a| host.publish_to_directory(a)) {
            Ok(()) => note = format!(" Internet room {}.", host.room()),
            Err(e) => note = format!(" (match service: {e})"),
        }
    }
    let code = host.join_code().to_owned();
    let port = host.tcp_port;
    let seats = active
        .iter()
        .enumerate()
        .map(|(i, (_, s))| crate::Seat {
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
    m.status = format!("Game open on port {port}. Join code {code}.{note}");
    app.career.trk = Some(career::Tracker::new(0));
    app.m = Some(m);
    app.screen = Screen::Match;
    Ok(())
}

/// Your name in the lobby, as a text box. Gives the new name once you press
/// Enter or click elsewhere; Escape or an empty box keeps the old one.
fn name_box(ui: &mut egui::Ui, name: &str, width: f32) -> Option<String> {
    let id = egui::Id::new("lobby-name");
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| name.to_owned());
    // The box keeps focus through Escape, so the match behind it doesn't
    // also act on the key.
    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, ..Default::default() };
    let r = ui
        .add(egui::TextEdit::singleline(&mut text).id(id).desired_width(width).char_limit(NAME_CHARS).event_filter(filter))
        .on_hover_text("Your name: click to change it");
    if r.has_focus() && !ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.data_mut(|d| d.insert_temp(id, text));
        return None;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    if r.has_focus() {
        r.surrender_focus();
        return None;
    }
    let text = text.trim();
    (r.lost_focus() && !text.is_empty() && text != name).then(|| text.to_owned())
}

/// One seat as the lobby shows it.
struct LobbySeat {
    name: String,
    /// The map start it begins at.
    start: Option<usize>,
    color: usize,
    faction: Faction,
    general: String,
    team: u8,
    ai: Option<u8>,
    /// A person is in it.
    person: bool,
    ready: bool,
}

/// What the player changed in the lobby this frame.
enum LobbyEdit {
    Map(String),
    /// A start opened, closed or given to the computer (host).
    Kind(u8, faultline_core::StartKind),
    /// Every open seat filled with this AI, or closed (host).
    Fill(Option<u8>),
    /// Seat, faction, general and team. No faction: roll one.
    Seat(usize, Option<Faction>, Option<String>, u8),
    Start(usize, u8),
    Color(usize, usize),
    Name(String),
    Rules(faultline_core::MatchRules),
    Credits(i32),
    Launch,
    Ready(bool),
}

/// The lobby of a network match before it starts: the map with everyone's
/// start on it, and a row for each start. The host picks the map, opens and
/// closes seats, sets up the AIs and starts the match; guests set up their
/// own seat and press Ready. Observers look on. Your own name can be changed
/// here, and is remembered in `lan`. True when the player chose to leave.
pub fn lobby(ui: &mut egui::Ui, m: &mut Match, lan: &mut LanForm, art: &mut Art) -> bool {
    if !m.in_lobby() {
        return false;
    }
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    secret_typing(&ctx);
    block_input(ui, screen, "lobby");
    let p = ui.painter().clone();
    let p = &p;
    p.rect_filled(screen, 0.0, hexa(0x070b10e6));
    let me = m.me;
    // Seats can move in the lobby: keep the camera on our own base.
    if let Some(e) = m.src.game().entities.values().find(|e| e.owner == me && e.kind == faultline_core::EntityKind::Building) {
        m.cam.x = e.x as f32 / 1000.0;
        m.cam.z = e.z as f32 / 1000.0;
    }

    /* ---------- the lobby as it stands ---------- */
    let mine = |i: usize| !m.spectate && i == me;
    let (host, seats, rules, invite, problem, open, launching) = match &m.src {
        crate::Source::Host(run) => {
            let h = run.lock();
            let (h, ready, who) = (&h.side, h.lobby_ready(), h.names());
            let seats = lobby_seats(m, |i| h.seat_setups().get(i).and_then(|s| s.ai), |i| ready.get(i) == Some(&true), |i| who.contains_key(&i));
            (true, seats, h.rules, Some(h.invite().encode()), h.start_problem(), h.open_seats(), h.is_launching())
        }
        crate::Source::Client(run) => {
            let c = run.lock();
            let seats = lobby_seats(m, |i| c.ai_level(i), |i| c.is_ready(i), |i| c.names().contains_key(&i));
            (false, seats, c.rules(), None, None, 0, false)
        }
        crate::Source::Local(_) | crate::Source::Replay(_) => return false,
    };
    let credits = m.src.game().players.first().map_or(0, |p| p.credits);
    let colors = cat::colors();
    let map = m.map_id.clone();
    let seat_at = |k: usize| seats.iter().position(|s| s.start == Some(k));
    let mut edits: Vec<LobbyEdit> = Vec::new();
    let mut leave = false;

    /* ---------- title and map ---------- */
    let inner = screen.shrink2(Vec2::new(34.0, 22.0));
    let title = txt("Game lobby", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(p, inner.min, Align2::LEFT_TOP);
    let note = m.lobby_note.as_ref().filter(|(_, at)| at.elapsed() < Duration::from_secs(6)).map(|(t, _)| t.clone());
    let (line, col) = note.map_or((m.status.clone(), theme::DIM), |n| (n, hex(0xf08070)));
    theme::fit_line(txt(&line, font(W::Regular, 13.0), col), inner.right() - title.right() - 24.0, &ctx).paint(p, pos2(title.right() + 24.0, title.center().y), Align2::LEFT_CENTER);
    let row_top = inner.top() + 24.0 + 14.0;
    let mut left = inner.left();
    if host {
        let list = Rect::from_min_max(pos2(left, row_top), pos2(left + 262.0, inner.bottom()));
        if let Some(id) = map_list(ui, list, &map) {
            edits.push(LobbyEdit::Map(id));
        }
        left += 272.0;
    }
    // The map takes what the table leaves, within reason.
    let side = (inner.right() - left - 22.0 - 680.0).min(inner.height() - 270.0).clamp(330.0, 560.0);
    let pv = Rect::from_min_size(pos2(left, row_top), Vec2::splat(side));
    let pins = map_view(p, art, pv, &map, |k| seat_at(k).filter(|&i| seats[i].person || seats[i].ai.is_some()).and_then(|i| colors.get(seats[i].color)).map(|c| c.1));
    map_facts(p, &map, pos2(pv.left(), pv.bottom() + 8.0), side);
    for (k, &at) in pins.iter().enumerate() {
        let seat = seat_at(k);
        let taken = seat.is_some_and(|i| seats[i].person);
        let who = seat.map_or("Closed", |i| seats[i].name.as_str());
        if seat.is_some_and(mine) {
            p.circle_stroke(at, 14.0, Stroke::new(2.5, Color32::WHITE));
        }
        // Whose start it is, kept inside the picture. On a small map only
        // people are named: starts can sit close together.
        let named = taken || side > 450.0;
        let tag = theme::fit_line(txt(who, font(W::Bold, 11.0), if taken { Color32::WHITE } else { hex(0xc2ccd6) }), 120.0, &ctx);
        let half = tag.size(&ctx) / 2.0;
        let below = at.y + 17.0 + half.y * 2.0 < pv.bottom();
        let c = pos2(at.x.clamp(pv.left() + half.x + 6.0, pv.right() - half.x - 6.0), if below { at.y + 17.0 + half.y } else { at.y - 17.0 - half.y });
        if named {
            p.rect_filled(Rect::from_center_size(c, half * 2.0 + Vec2::new(8.0, 2.0)), 2.0, hexa(0x070b10c0));
            tag.paint(p, c, Align2::CENTER_CENTER);
        }
        if m.spectate || taken {
            continue;
        }
        let resp = ui.interact(Rect::from_center_size(at, Vec2::splat(30.0)), ui.scope_id().with(("lobby-pin", k)), Sense::click());
        if resp.hovered() {
            p.circle_stroke(at, 14.0, Stroke::new(2.0, theme::ACC));
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("Start {} ({who}): click to begin here", k + 1)).clicked() {
            edits.push(LobbyEdit::Start(me, k as u8));
        }
    }
    // The match cannot wait for the flight over the map, but the lobby can.
    let fly = m.lobby_settled() && !launching && theme::tb_button(ui, Rect::from_min_size(pos2(pv.right() - 104.0, pv.top() + 8.0), Vec2::new(96.0, 26.0)), "Fly over");

    /* ---------- a row for each start ---------- */
    let tl = pv.right() + 22.0;
    let tw = (inner.right() - tl).max(420.0);
    let mut y = row_top;
    if let Some(inv) = &invite {
        // The invite to send, ready to copy.
        let bar = Rect::from_min_size(pos2(tl, y), Vec2::new(tw, 34.0));
        p.rect_filled(bar, 0.0, theme::PAN);
        theme::ring(p, bar, 0.0, 1.0, theme::LINE);
        let copy = Rect::from_min_size(pos2(bar.right() - 84.0, y + 4.0), Vec2::new(80.0, 26.0));
        let a = txt("Invite", font(W::Bold, 12.0), theme::ACC).paint(p, pos2(tl + 10.0, bar.center().y), Align2::LEFT_CENTER);
        theme::fit_line(txt(inv, font(W::Semi, 13.0), theme::TX), copy.left() - a.right() - 20.0, &ctx).paint(p, pos2(a.right() + 10.0, bar.center().y), Align2::LEFT_CENTER);
        let hint = Rect::from_min_max(bar.min, pos2(copy.left() - 4.0, bar.bottom()));
        ui.interact(hint, ui.scope_id().with("lobby-invite"), Sense::hover()).on_hover_text("Send this to everyone joining, on your network or over the internet.");
        if theme::tb_button(ui, copy, "Copy") {
            ctx.copy_text(inv.clone());
        }
        y += 44.0;
    }
    let cols = [0.08, 0.22, 0.21, 0.21, 0.09, 0.08, 0.11];
    let xs: Vec<f32> = cols.iter().scan(tl, |acc, w| {
        let x = *acc;
        *acc += w * tw;
        Some(x)
    }).collect();
    for (i, h) in ["Start", "Player", "Faction", "General", "Team", "Color", ""].iter().enumerate() {
        txt(h, font(W::Regular, 11.0), theme::DIM).spaced(0.1).upper().paint(p, pos2(xs[i] + 5.0, y + 4.0), Align2::LEFT_TOP);
    }
    y += 26.0;
    let title_of = |g: &str| cat::general(g).map_or("—", |v| cat::s(v, "title")).to_owned();
    let kind_name = |ai: Option<u8>| ai.map_or("Open seat".to_owned(), |l| format!("{} AI", cat::difficulty_names()[usize::from(l.min(3))].1));
    for k in 0..pins.len().max(seats.len()) {
        let cell = |c: usize| Rect::from_min_size(pos2(xs[c] + 5.0, y + 2.0), Vec2::new(cols[c] * tw - 10.0, 30.0));
        let say = |c: usize, t: &str, col: Color32| {
            theme::fit_line(txt(t, font(W::Semi, 13.0), col), cell(c).width(), &ctx).paint(p, cell(c).left_center(), Align2::LEFT_CENTER);
        };
        let seat = seat_at(k);
        if seat.is_some_and(mine) {
            p.rect_filled(Rect::from_min_size(pos2(tl - 4.0, y), Vec2::new(tw + 4.0, 33.0)), 0.0, hex(0x15202b));
            p.rect_filled(Rect::from_min_size(pos2(tl - 4.0, y), Vec2::new(3.0, 33.0)), 0.0, theme::ACC);
        }
        // Who: a person's name, or (host) what the seat is.
        let person = seat.is_some_and(|i| seats[i].person);
        if host && !person {
            use faultline_core::StartKind;
            let was = seat.map_or(StartKind::Closed, |i| seats[i].ai.map_or(StartKind::Open, StartKind::Ai));
            let mut kind = was;
            let mut kinds = vec![(StartKind::Open, kind_name(None))];
            kinds.extend((0..4).map(|l| (StartKind::Ai(l), kind_name(Some(l)))));
            kinds.push((StartKind::Closed, "Closed".into()));
            if combo(ui, cell(1), ("lk", k), &mut kind, &kinds) && kind != was {
                edits.push(LobbyEdit::Kind(k as u8, kind));
            }
        }
        let Some(i) = seat else {
            say(0, &(k + 1).to_string(), theme::DIM);
            if !host {
                say(1, "Closed", theme::DIM);
            }
            y += 34.0;
            continue;
        };
        let s = &seats[i];
        // The host moves any seat; a guest moves only their own.
        if host || mine(i) {
            let mut to = k;
            let starts: Vec<(usize, String)> = (0..pins.len()).map(|k| (k, (k + 1).to_string())).collect();
            if combo(ui, cell(0), ("ls", i), &mut to, &starts) && to != k {
                edits.push(LobbyEdit::Start(i, to as u8));
            }
        } else {
            say(0, &(k + 1).to_string(), theme::TX);
        }
        if mine(i) {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell(1)));
            if let Some(name) = name_box(&mut child, &s.name, cell(1).width() - 10.0) {
                edits.push(LobbyEdit::Name(name));
            }
        } else if person {
            say(1, &s.name, theme::TX);
        } else if !host {
            say(1, &kind_name(s.ai), theme::DIM);
        }
        // Your own seat, or (host) the computer seats.
        let set = mine(i) || host && s.ai.is_some();
        if set {
            let mut f = Some(s.faction);
            let mut fo = vec![(None, "Random".to_owned())];
            fo.extend(cat::pickable(f).into_iter().map(|f| (Some(f), cat::faction_name(f).to_owned())));
            if combo(ui, cell(2), ("lf", i), &mut f, &fo) && f != Some(s.faction) {
                edits.push(LobbyEdit::Seat(i, f, None, s.team));
            }
            let mut g = s.general.clone();
            let go: Vec<(String, String)> = Game::generals_of(s.faction).into_iter().map(|g| (g.clone(), title_of(&g))).collect();
            if combo(ui, cell(3), ("lg", i), &mut g, &go) && g != s.general {
                edits.push(LobbyEdit::Seat(i, Some(s.faction), Some(g), s.team));
            }
        } else if person || s.ai.is_some() {
            say(2, cat::faction_name(s.faction), theme::TX);
            say(3, &title_of(&s.general), theme::TX);
        }
        let team_name = |t: u8| if t >= faultline_core::NO_TEAM { "–".to_owned() } else { t.to_string() };
        if host {
            let none = faultline_core::NO_TEAM + i as u8;
            let was = if s.team >= faultline_core::NO_TEAM { none } else { s.team };
            let mut team = was;
            let to: Vec<(u8, String)> = std::iter::once(none).chain(1..=4).map(|t| (t, team_name(t))).collect();
            if combo(ui, cell(4), ("lt", i), &mut team, &to) && team != was {
                edits.push(LobbyEdit::Seat(i, Some(s.faction), Some(s.general.clone()), team));
            }
        } else {
            say(4, &team_name(s.team), theme::TX);
        }
        if person || s.ai.is_some() {
            let sw = Rect::from_min_size(cell(5).left_center() - Vec2::new(0.0, 12.0), Vec2::new(cell(5).width().min(44.0), 24.0));
            // A fixed id keeps the palette open across frames.
            let resp = ui.interact(sw, egui::Id::new(("lobby-color", i)), if set { Sense::click() } else { Sense::hover() });
            swatch(p, sw, colors.get(s.color).map_or(Color32::GRAY, |c| c.1), set && resp.hovered());
            let name = colors.get(s.color).map_or("", |c| c.0.as_str());
            if set {
                txt("▾", font(W::Bold, 12.0), Color32::WHITE).paint(p, pos2(sw.right() - 9.0, sw.center().y), Align2::CENTER_CENTER);
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("{name}: click to change color"));
                let held: Vec<Option<Holder>> = (0..colors.len())
                    .map(|c| {
                        let (j, o) = seats.iter().enumerate().find(|(j, o)| *j != i && o.color == c && (o.person || o.ai.is_some()))?;
                        let label = if mine(j) { "you".to_owned() } else { o.name.clone() };
                        let badge = if o.ai.is_some() { "AI".to_owned() } else { label.chars().take(3).collect() };
                        // A guest can't take another person's colour.
                        Some(Holder { label, badge, locked: !host && o.person })
                    })
                    .collect();
                if let Some(c) = color_palette(&resp, s.color, &held) {
                    edits.push(LobbyEdit::Color(i, c));
                }
            } else {
                resp.on_hover_text(name);
            }
        }
        if person && i == 0 {
            say(6, "Host", theme::DIM);
        } else if person && s.ready {
            say(6, "Ready", hex(0x7fd47f));
        } else if person {
            say(6, "Not ready", theme::GOLD);
        }
        y += 34.0;
    }
    if host && open > 0 {
        let mut x = tl + 5.0;
        y += 6.0;
        for (label, ai) in [("Fill with AI", Some(1)), ("Close open seats", None)] {
            // The last open seat stays when nobody else is in yet.
            if ai.is_none() && seats.len() - open < 2 {
                continue;
            }
            let w = theme::tb_width(&ctx, label).max(110.0);
            if theme::tb_button(ui, Rect::from_min_size(pos2(x, y), Vec2::new(w, 26.0)), label) {
                edits.push(LobbyEdit::Fill(ai));
            }
            x += w + 6.0;
        }
        y += 30.0;
    }

    /* ---------- rules ---------- */
    y += 12.0;
    let step = tw / 6.0;
    let opt = |k: usize| Rect::from_min_size(pos2(tl + step * k as f32, y + 17.0), Vec2::new((step - 14.0).min(150.0), 30.0));
    let names = ["Starting cash", "Fog of war", "Supply drops", "Strategic victory", "Night and weather", "AI bonus"];
    for (k, t) in names.iter().enumerate() {
        theme::fit_line(txt(t, font(W::Regular, 11.0), theme::DIM).spaced(0.06).upper(), step - 8.0, &ctx).paint(p, pos2(opt(k).left(), y), Align2::LEFT_TOP);
    }
    ui.interact(Rect::from_min_size(pos2(opt(4).left(), y), Vec2::new(step - 14.0, 16.0)), ui.scope_id().with("lsky-tip"), Sense::hover()).on_hover_text(SKY_TIP);
    let money = |c: i32| format!("${}", theme::thousands(i64::from(c)));
    let mut new = rules;
    if host {
        let mut cash = credits;
        let choices: Vec<(i32, String)> = CASH.iter().map(|c| (*c, money(*c))).collect();
        if combo(ui, opt(0), "lcash", &mut cash, &choices) && cash != credits {
            edits.push(LobbyEdit::Credits(cash));
        }
        let onoff = [(true, "On".to_owned()), (false, "Off".to_owned())];
        combo(ui, opt(1), "lfog", &mut new.fog, &onoff);
        combo(ui, opt(2), "ldrop", &mut new.drops, &onoff);
        combo(ui, opt(3), "lvp", &mut new.vp, &onoff);
        combo(ui, opt(4), "lsky", &mut new.sky, &onoff);
        combo(ui, opt(5), "laib", &mut new.ai_bonus, &onoff);
        if new != rules {
            edits.push(LobbyEdit::Rules(new));
        }
    } else {
        let on = |b: bool| if b { "On" } else { "Off" }.to_owned();
        for (k, t) in [money(credits), on(rules.fog), on(rules.drops), on(rules.vp), on(rules.sky), on(rules.ai_bonus)].iter().enumerate() {
            txt(t, font(W::Semi, 13.0), theme::TX).paint(p, opt(k).left_center(), Align2::LEFT_CENTER);
        }
    }
    let terms = ai_terms(seats.iter().filter_map(|s| s.ai), rules.ai_bonus);
    if !terms.is_empty() {
        theme::fit_line(txt(&terms, font(W::Regular, 13.0), theme::TX), tw, &ctx).paint(p, pos2(tl, y + 55.0), Align2::LEFT_TOP);
        y += 20.0;
    }
    y += 17.0 + 30.0 + 16.0;

    /* ---------- start, ready, leave ---------- */
    let go = Rect::from_min_size(pos2(tl, y), Vec2::new(220.0, 48.0));
    let out = Rect::from_min_size(pos2(if m.spectate { tl } else { tl + 232.0 }, y), Vec2::new(200.0, 48.0));
    let ready = seats.get(me).is_some_and(|s| s.ready);
    let hint = if m.spectate {
        "You are an observer: you will see the whole map and every player, and give no orders.".to_owned()
    } else if host {
        if launching {
            "Starting…".to_owned()
        } else if let Some(why) = problem {
            why.to_owned()
        } else if open > 0 {
            "Seats still open will be left out.".to_owned()
        } else {
            String::new()
        }
    } else if ready {
        "The host starts the match once everyone is ready.".to_owned()
    } else {
        "Click a start on the map, pick your faction and general, then press Ready.".to_owned()
    };
    if host && (problem.is_some() || launching) {
        p.rect_filled(go, 0.0, theme::PAN);
        theme::ring(p, go, 0.0, 1.0, theme::LINE);
        txt("Start match", font(W::Regular, 15.0), theme::DIM).spaced(0.2).upper().paint(p, go.center(), Align2::CENTER_CENTER);
    } else if host {
        if theme::big_button(ui, go, "Start match", true) {
            edits.push(LobbyEdit::Launch);
        }
    } else if !m.spectate && theme::big_button(ui, go, if ready { "Not ready" } else { "Ready" }, !ready) {
        edits.push(LobbyEdit::Ready(!ready));
    }
    if theme::big_button(ui, out, if host { "Close game" } else { "Leave" }, false) {
        leave = true;
    }
    y += 48.0 + 8.0;
    txt(&hint, font(W::Regular, 13.0), theme::DIM).width(tw).rows(2).paint(p, pos2(tl, y), Align2::LEFT_TOP);
    y += 28.0;
    if let Some(s) = seats.get(me).filter(|_| !m.spectate) {
        let mut pick = Some(s.general.clone());
        general_cards(ui, p, art, Rect::from_min_max(pos2(tl, y), inner.max), s.faction, &mut pick);
        if let Some(g) = pick.filter(|g| *g != s.general) {
            edits.push(LobbyEdit::Seat(me, Some(s.faction), Some(g), s.team));
        }
    }

    if leave {
        if let crate::Source::Host(run) = &m.src {
            lan.hosted = Some(Setup::of_lobby(&run.lock().side));
            lan.save();
        }
    }
    for e in edits {
        if let Err(why) = lobby_edit(m, lan, e) {
            m.lobby_note = Some((why, Instant::now()));
        }
    }
    if fly {
        crate::flyover::again(m);
    }
    leave
}

/// The seats of an online match for the lobby, by seat number.
fn lobby_seats(m: &Match, ai: impl Fn(usize) -> Option<u8>, ready: impl Fn(usize) -> bool, present: impl Fn(usize) -> bool) -> Vec<LobbySeat> {
    let g = m.src.game();
    g.players
        .iter()
        .enumerate()
        .map(|(i, pl)| LobbySeat {
            name: m.seats.get(i).map_or_else(String::new, |s| s.name.clone()),
            start: crate::start_of(g, i),
            color: m.seats.get(i).map_or(i, |s| s.color),
            faction: pl.faction,
            general: pl.general.clone(),
            team: pl.team,
            ai: ai(i),
            person: ai(i).is_none() && (i == 0 || present(i)),
            ready: ready(i),
        })
        .collect()
}

/// Carry out one lobby change: at once for the host, by asking the host for
/// a guest.
fn lobby_edit(m: &mut Match, lan: &mut LanForm, e: LobbyEdit) -> Result<(), String> {
    let me = m.me;
    if let LobbyEdit::Name(name) = &e {
        if let Some(s) = m.seats.get_mut(me) {
            s.name.clone_from(name);
        }
        lan.name.clone_from(name);
        lan.save();
    }
    match &mut m.src {
        crate::Source::Host(run) => {
            let mut h = run.lock();
            let h = &mut h.side;
            match e {
                LobbyEdit::Map(id) => h.set_map(&id),
                LobbyEdit::Kind(k, kind) => h.set_start_kind(k, kind),
                LobbyEdit::Fill(ai) => h.fill_open_seats(ai),
                LobbyEdit::Seat(i, f, g, team) => {
                    let (f, g) = match f {
                        Some(f) => (f, g),
                        None => {
                            let f = cat::PLAYABLE[faultline_core::lan::seat_roll(seed_now(), i, 1, cat::PLAYABLE.len())];
                            let gens = Game::generals_of(f);
                            let g = (!gens.is_empty()).then(|| gens[faultline_core::lan::seat_roll(seed_now(), i, 2, gens.len())].clone());
                            (f, g)
                        }
                    };
                    h.configure_seat(i, f, g, team)
                }
                LobbyEdit::Start(i, k) => h.set_seat_start(i, k, None),
                LobbyEdit::Color(i, c) => {
                    h.set_seat_color(i, c as u8, None)?;
                    if i == me {
                        crate::prefs::set_color(c);
                    }
                    Ok(())
                }
                LobbyEdit::Name(name) => {
                    h.set_host_name(&name);
                    Ok(())
                }
                LobbyEdit::Rules(r) => h.set_rules(r),
                LobbyEdit::Credits(c) => h.set_credits(c),
                LobbyEdit::Launch => {
                    lan.hosted = Some(Setup::of_lobby(h));
                    lan.save();
                    h.start_lobby()
                }
                LobbyEdit::Ready(_) => Ok(()),
            }
        }
        crate::Source::Client(run) => {
            let mut c = run.lock();
            match e {
                LobbyEdit::Seat(_, f, g, _) => c.pick(f, if f.is_none() { Some("random") } else { g.as_deref() }),
                LobbyEdit::Start(_, k) => c.pick_start(k),
                LobbyEdit::Color(_, k) => {
                    c.pick_color(k as u8)?;
                    crate::prefs::set_color(k);
                    Ok(())
                }
                LobbyEdit::Name(name) => c.set_name(&name),
                LobbyEdit::Ready(on) => c.set_ready(on),
                // The host's to change.
                _ => Ok(()),
            }
        }
        crate::Source::Local(_) | crate::Source::Replay(_) => Ok(()),
    }
}


pub enum MatchAct {
    None,
    Quit,
    Restart,
    /// Start campaign mission n (the next one, from the end screen).
    Mission(usize),
    /// Leave the match and close the game.
    Exit,
    /// Save under the name typed (and leave, if that was asked).
    Save,
    Load(std::path::PathBuf),
}

/// Hand the tracker what happened since it last looked: deaths, captures,
/// promotions, crates and the rest. Returns what to announce.
pub fn feed_tracker(m: &mut Match, career: &mut career::CareerFile) -> Vec<career::Announce> {
    let now = m.seconds();
    let mut out = Vec::new();
    for k in std::mem::take(&mut m.kills) {
        out.extend(career.on_kill(k));
    }
    for f in std::mem::take(&mut m.feed) {
        out.extend(career.on_feed(f));
    }
    for o in std::mem::take(&mut m.captures) {
        out.extend(career.on_capture(o, now));
    }
    for v in std::mem::take(&mut m.promos) {
        out.extend(career.on_promo(v, now));
    }
    for _ in std::mem::take(&mut m.crates) {
        out.extend(career.on_crate(now));
    }
    out
}

fn open_save(m: &mut Match) {
    m.save_name = saves::suggest(m);
    m.save_new = true;
    m.overlay = Overlay::Save;
}

/// Pause menu, help from pause, and the after-action report.
pub fn match_overlays(
    ui: &mut egui::Ui,
    m: &mut Match,
    art: &mut Art,
    career: &mut career::CareerFile,
    save_list: &mut Option<Vec<saves::Entry>>,
    save_note: &mut Option<String>,
) -> MatchAct {
    let screen = ui.ctx().content_rect();
    let p = ui.painter().clone();
    for a in feed_tracker(m, career) {
        announce(m, a);
    }
    if let Some(t) = &career.trk {
        m.hud.score = t.score(m.stats.get(m.me).map_or(0, |s| s.earned));
    }
    if let Some(e) = &m.ended {
        if career.last.as_ref().is_none_or(|_| career.trk.is_some()) && !m.spectate {
            let (win, watch) = (e.win, e.can_watch);
            career.finish(m, win && !watch, false);
        }
        if m.overlay == Overlay::None && !(m.ended.as_ref().is_some_and(|e| e.can_watch && m.spectate)) {
            return crate::debrief::end_screen(ui, &p, m, art, career, screen);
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
            } else if keys::asked() {
                m.overlay = Overlay::Controls;
            }
            MatchAct::None
        }
        Overlay::Controls => {
            block_input(ui, screen, "controls");
            if keys::screen(ui, screen) {
                m.overlay = Overlay::Options;
            }
            MatchAct::None
        }
        Overlay::Save => {
            block_input(ui, screen, "save");
            match saves::save_box(ui, screen, m) {
                Some(true) => MatchAct::Save,
                Some(false) => {
                    m.leaving = None;
                    m.overlay = Overlay::Pause;
                    MatchAct::None
                }
                None => MatchAct::None,
            }
        }
        Overlay::Load => {
            block_input(ui, screen, "load");
            match saves::load_screen(ui, screen, save_list, save_note, Some(m)) {
                saves::Pick::Load(p) => MatchAct::Load(p),
                saves::Pick::Back => {
                    m.overlay = Overlay::Pause;
                    MatchAct::None
                }
                saves::Pick::None => MatchAct::None,
            }
        }
        Overlay::Leave => {
            block_input(ui, screen, "leave");
            let exit = m.leaving.unwrap_or(false);
            match saves::leave_box(ui, screen, m) {
                Some(saves::Leave::Save) => {
                    open_save(m);
                    m.leaving = Some(exit);
                    MatchAct::None
                }
                Some(saves::Leave::Drop) => if exit { MatchAct::Exit } else { MatchAct::Quit },
                Some(saves::Leave::Stay) => {
                    m.leaving = None;
                    m.overlay = if std::mem::take(&mut m.hud.closing) { Overlay::None } else { Overlay::Pause };
                    MatchAct::None
                }
                None => MatchAct::None,
            }
        }
        Overlay::Pause => {
            block_input(ui, screen, "pause");
            p.rect_filled(screen, 0.0, hexa(0x05080bd9));
            let online = m.src.online();
            let savable = saves::can_save(m);
            let tour = !online && m.replay.is_none() && m.camp.is_none();
            let n_btn = if online || m.replay.is_some() { 5 } else { 6 } + if savable { 2 } else { 0 } + usize::from(tour);
            let h = 24.0 + 24.0 + 14.0 + n_btn as f32 * 62.0 + if online { 10.0 } else { 46.0 } + if m.camp.is_some() { 24.0 } else { 0.0 };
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
            if savable && item(ui, "Save game", false) {
                open_save(m);
            }
            if savable && item(ui, "Load game", false) {
                *save_list = None;
                *save_note = None;
                m.overlay = Overlay::Load;
            }
            if !online && m.replay.is_none() && item(ui, "Restart", false) {
                act = MatchAct::Restart;
            }
            if tour && item(ui, "Play map intro", false) {
                m.overlay = Overlay::None;
                crate::flyover::again(m);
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
            if savable && !saves::fresh(m) && matches!(act, MatchAct::Quit | MatchAct::Exit) {
                m.leaving = Some(matches!(act, MatchAct::Exit));
                m.hud.closing = false;
                m.overlay = Overlay::Leave;
                act = MatchAct::None;
            }
            if m.camp.is_some() {
                txt(saves::NO_MISSIONS, font(W::Regular, 12.0), theme::DIM).paint(&p, pos2(r.center().x, r.bottom() - 16.0), Align2::CENTER_BOTTOM);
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
    let h = 900.0f32.min(screen.height() - 20.0);
    let r = Rect::from_center_size(screen.center(), Vec2::new(w, h));
    box_frame(p, r);
    h2(p, r.min + Vec2::new(30.0, 24.0), "Options", Align2::LEFT_TOP);
    if !crate::update::steam() && theme::tb_button(ui, Rect::from_min_size(pos2(r.right() - 30.0 - 96.0, r.top() + 23.0), Vec2::new(96.0, 26.0)), "Updates") {
        crate::update::open();
    }
    let body = Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 66.0), pos2(r.right() - 30.0, r.bottom() - 24.0 - 48.0 - 12.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    child.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
    child.style_mut().spacing.scroll.bar_width = 6.0;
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
        career::Announce::Medal(id, grade) => {
            if let Some(md) = career::medal(&id) {
                let what = if md.graded() {
                    let mut g = md.goal(md.tiers[usize::from(grade.clamp(1, 3)) - 1]);
                    if let Some(c) = g.get_mut(0..1) {
                        c.make_ascii_uppercase();
                    }
                    (format!("{}  Medal: {}, {}", md.ic, md.name, md.grade_name(grade)), format!("{g}."))
                } else {
                    (format!("{}  Medal: {}", md.ic, md.name), md.desc.to_owned())
                };
                m.hud.anns.push((what.0, what.1, "medal", now));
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

#[cfg(test)]
mod tests {
    use super::Typed;

    #[test]
    fn invites_parse_in_every_shape_people_paste() {
        let lan = Typed::parse("  192.168.1.20 abcd2345 ");
        assert_eq!(lan, Typed { target: "192.168.1.20".into(), service: None, code: "ABCD2345".into() });
        let port = Typed::parse("192.168.1.20:20311 ABCD2345");
        assert_eq!(port.target, "192.168.1.20:20311");
        let net = Typed::parse("k7qm-2xpa@203.0.113.5 ABCD 2345");
        assert_eq!(net, Typed { target: "K7QM-2XPA".into(), service: Some("203.0.113.5".into()), code: "ABCD2345".into() });
        let room = Typed::parse("K7QM-2XPA,ABCD2345");
        assert_eq!(room, Typed { target: "K7QM-2XPA".into(), service: None, code: "ABCD2345".into() });
        assert!(Typed::parse("192.168.1.20").code.is_empty());
    }
}
