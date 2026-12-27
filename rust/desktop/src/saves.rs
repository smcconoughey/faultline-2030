//! Saved games (`*.flsave`) for skirmishes: the whole simulation state, the
//! replay recorded so far, and what the player had set up around it (camera,
//! groups, statistics). Campaign missions can't be saved: their scripts keep
//! state of their own.
//!
//! The state itself is stored rather than the orders: reading it takes
//! milliseconds, where playing a 40-minute match again takes minutes.
//!
//! A file is `MAGIC`, the length of a JSON header, the header (enough for the
//! list, readable by any version), then the rest as gzipped JSON.

use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{career, cat, menu, App, Cam, Match, MsgKind, Overlay, Screen, Seat, Source, Stats};
use eframe::egui::{self, pos2, Align2, Rect, Sense, Vec2};
use faultline_core::{EntityId, Game, Recorder, TICKS_PER_SECOND};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const EXT: &str = "flsave";
const MAGIC: &[u8; 8] = b"FLSAVE1\n";
/// Bumped when the body changes shape.
const FORMAT: u32 = 1;
/// The simulation's sources and data, hashed by build.rs.
const RULES: &str = env!("FL_RULES");
/// Game time between autosaves, and how many are kept.
const AUTO_TICKS: u64 = 3 * 60 * TICKS_PER_SECOND as u64;
const AUTO_KEEP: usize = 3;
/// A save this fresh means nothing is lost by leaving.
const FRESH_TICKS: u64 = 5 * TICKS_PER_SECOND as u64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kind {
    Named,
    Quick,
    Auto,
}

/// What the Load screen shows.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Head {
    pub format: u32,
    pub build: String,
    pub rules: String,
    pub name: String,
    pub kind: Kind,
    pub map: String,
    /// Your faction's key, or empty when observing.
    pub side: String,
    pub foes: Vec<String>,
    pub ticks: u64,
    /// Seconds since 1970.
    pub saved: u64,
    /// The match, the same in every save of it.
    pub id: u64,
    /// Fingerprint of the simulation, checked after loading.
    pub print: u64,
}

impl Head {
    /// Why this build can't open it, if it can't.
    pub fn refusal(&self) -> Option<String> {
        if self.format == FORMAT && self.build == crate::update::BUILD && self.rules == RULES {
            return None;
        }
        let b: String = self.build.chars().take(7).collect();
        let b = if b.is_empty() { String::new() } else { format!(" (build {b})") };
        Some(format!("\"{}\" was saved by another version of the game{b} and can't be opened by this one.", self.name))
    }
}

/// Everything after the header.
#[derive(Serialize, Deserialize)]
struct Body {
    game: Game,
    rec: Option<Recorder>,
    seats: Vec<Seat>,
    me: usize,
    spectate: bool,
    see_all: bool,
    setup: menu::Setup,
    cam: Cam,
    sel: Vec<EntityId>,
    groups: [Vec<EntityId>; 10],
    stats: Vec<Stats>,
    speed: f32,
    alert_at: Option<(f32, f32)>,
    warned: Option<u64>,
    opening_said: bool,
    replay_file: Option<PathBuf>,
    tracker: Option<career::Tracker>,
    contracts: Vec<career::Contract>,
}

/// The saves folder (`FL_SAVE_DIR` overrides it).
pub fn dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("FL_SAVE_DIR") {
        return Some(PathBuf::from(d));
    }
    career::data_dir().map(|d| d.join("saves"))
}

/// Shown in place of saving in a campaign mission.
pub const NO_MISSIONS: &str = "Campaign missions can't be saved.";

/// Whether this match can be saved: a skirmish still being played.
pub fn can_save(m: &Match) -> bool {
    matches!(m.src, Source::Local(_)) && m.camp.is_none() && !m.quiet && m.ended.is_none() && !m.game().over
}

/// Whether the last named or quick save is recent enough to leave on.
pub fn fresh(m: &Match) -> bool {
    m.saved_at.is_some_and(|t| m.game().tick < t + FRESH_TICKS)
}

fn file_name(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '-' }).take(60).collect();
    format!("save_{}.{EXT}", s.trim())
}

fn write(path: &Path, head: &Head, body: &Body) -> Result<(), String> {
    let json = serde_json::to_vec(body).map_err(|e| e.to_string())?;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&json).map_err(|e| e.to_string())?;
    let body = gz.finish().map_err(|e| e.to_string())?;
    let head = serde_json::to_vec(head).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(body.len() + head.len() + 12);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(&body);
    career::write_atomic(path, &out).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(path.with_extension("bak"));
    Ok(())
}

/// The header and where the body starts.
fn read_head(r: &mut impl Read) -> Result<Head, String> {
    let bad = |_| "This is not a saved game, or it is damaged.".to_owned();
    let mut start = [0u8; 12];
    r.read_exact(&mut start).map_err(bad)?;
    let n = u32::from_le_bytes([start[8], start[9], start[10], start[11]]);
    if &start[..8] != MAGIC || n > 1 << 20 {
        return Err("This is not a saved game, or it is damaged.".into());
    }
    let mut head = vec![0u8; n as usize];
    r.read_exact(&mut head).map_err(bad)?;
    serde_json::from_slice(&head).map_err(|_| "This saved game is damaged.".into())
}

fn read(path: &Path, any_build: bool) -> Result<(Head, Body), String> {
    let mut f = std::io::BufReader::new(std::fs::File::open(path).map_err(|e| format!("Could not open the saved game: {e}"))?);
    let head = read_head(&mut f)?;
    if let Some(why) = head.refusal().filter(|_| !any_build) {
        return Err(why);
    }
    let hurt = || format!("\"{}\" is damaged and can't be opened.", head.name);
    let mut json = Vec::new();
    flate2::read::GzDecoder::new(f).read_to_end(&mut json).map_err(|_| hurt())?;
    let body: Body = serde_json::from_slice(&json).map_err(|_| hurt())?;
    if body.game.fingerprint() != head.print || body.game.players.is_empty() || body.me >= body.game.players.len() {
        return Err(hurt());
    }
    Ok((head, body))
}

pub struct Entry {
    pub path: PathBuf,
    pub head: Head,
}

/// Saved games, newest first.
pub fn list() -> Vec<Entry> {
    let Some(rd) = dir().and_then(|d| std::fs::read_dir(d).ok()) else { return Vec::new() };
    let mut out: Vec<Entry> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == EXT))
        .filter_map(|path| {
            let head = read_head(&mut std::fs::File::open(&path).ok()?).ok()?;
            Some(Entry { path, head })
        })
        .collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.head.saved));
    out
}

/* ---------- writing ---------- */

type Done = (Kind, String, Result<(), String>);
/// The save being written, off the frame.
static JOB: Mutex<Option<std::thread::JoinHandle<Done>>> = Mutex::new(None);

/// Wait for a save still being written.
pub fn flush() -> Option<Done> {
    let job = JOB.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    job.join().ok()
}

/// What a save of this match holds.
fn parts(m: &Match, career: &career::CareerFile, kind: Kind, name: &str) -> (Head, Body) {
    let game = m.game().clone();
    let tick = game.tick;
    let saved = crate::replays::now_secs();
    let key = |i: usize| game.players[i].faction.key().to_owned();
    let team = game.players[m.me].team;
    let head = Head {
        format: FORMAT,
        build: crate::update::BUILD.into(),
        rules: RULES.into(),
        name: name.trim().to_owned(),
        kind,
        map: m.map_id.clone(),
        side: if m.spectate { String::new() } else { key(m.me) },
        foes: (0..game.players.len()).filter(|&i| m.spectate || game.players[i].team != team).map(key).collect(),
        ticks: tick,
        saved,
        id: m.id,
        print: game.fingerprint(),
    };
    let body = Body {
        rec: m.rec.clone(),
        seats: m.seats.clone(),
        me: m.me,
        spectate: m.spectate,
        see_all: m.see_all,
        setup: m.setup.clone(),
        cam: m.cam,
        sel: m.sel.clone(),
        groups: m.groups.clone(),
        stats: m.stats.clone(),
        speed: m.speed,
        alert_at: m.alert_at,
        warned: m.warned,
        opening_said: m.hud.opening_said,
        replay_file: m.replay_file.clone(),
        tracker: career.trk.clone(),
        contracts: career.progress(),
        game,
    };
    (head, body)
}

/// Save the match. The state is copied here and written on another thread.
pub fn save(m: &mut Match, career: &career::CareerFile, kind: Kind, name: &str) -> Result<(), String> {
    if !can_save(m) {
        return Err(if m.camp.is_some() { NO_MISSIONS } else { "This match can't be saved." }.into());
    }
    let folder = dir().ok_or("There is no folder to save in.")?;
    if let Some(d) = flush() {
        told(m, d);
    }
    let (head, body) = parts(m, career, kind, name);
    let (tick, saved) = (head.ticks, head.saved);
    let path = folder.join(match kind {
        Kind::Named => file_name(name),
        Kind::Quick => format!("quick.{EXT}"),
        Kind::Auto => format!("auto_{saved}.{EXT}"),
    });
    let job = std::thread::spawn(move || {
        let r = write(&path, &head, &body);
        if kind == Kind::Auto && r.is_ok() {
            for e in list().into_iter().filter(|e| e.head.kind == Kind::Auto).skip(AUTO_KEEP) {
                let _ = std::fs::remove_file(e.path);
            }
        }
        (kind, head.name, r)
    });
    *JOB.lock().unwrap_or_else(|e| e.into_inner()) = Some(job);
    m.auto_at = tick;
    if kind != Kind::Auto {
        m.saved_at = Some(tick);
    }
    Ok(())
}

fn told(m: &mut Match, (kind, name, r): Done) {
    match (r, kind) {
        (Ok(()), Kind::Auto) => m.msg("Autosaved.", MsgKind::Info, Some("save")),
        (Ok(()), _) => m.msg(&format!("Saved: {name}."), MsgKind::Good, None),
        (Err(e), _) => {
            m.saved_at = None;
            m.msg(&format!("The game could not be saved: {e}"), MsgKind::Warn, None);
        }
    }
}

/// Each frame of a match: say when a save is done, and start an autosave.
pub fn tend(m: &mut Match, career: &career::CareerFile) {
    let ready = JOB.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|j| j.is_finished());
    if ready {
        if let Some(d) = flush() {
            told(m, d);
        }
    }
    let tick = m.game().tick;
    if !m.spectate && tick >= m.auto_at + AUTO_TICKS && m.overlay == Overlay::None && can_save(m) {
        m.auto_at = tick;
        if let Err(e) = save(m, career, Kind::Auto, "Autosave") {
            m.msg(&e, MsgKind::Warn, Some("save"));
        }
    }
}

/* ---------- loading ---------- */

fn build(head: &Head, b: Body) -> (Match, Option<career::Tracker>, Vec<career::Contract>) {
    let me = (!b.spectate).then_some(b.me);
    b.game.chart();
    let mut m = Match::new(Source::Local(Box::new(b.game)), b.seats, me, b.setup);
    m.id = head.id;
    m.me = b.me;
    m.see_all = b.see_all;
    m.cam = b.cam;
    m.sel = b.sel;
    m.groups = b.groups;
    if b.stats.len() == m.stats.len() {
        m.stats = b.stats;
    }
    m.speed = b.speed;
    m.alert_at = b.alert_at;
    m.warned = b.warned;
    m.rec = b.rec;
    m.replay_file = b.replay_file;
    m.hud.opening_said = b.opening_said;
    m.hud.shown_cash = m.me_player().credits as f32;
    m.brief = None;
    m.msgs.clear();
    m.auto_at = head.ticks;
    m.saved_at = (head.kind != Kind::Auto).then_some(head.ticks);
    (m, b.tracker, b.contracts)
}

/// FL_STAGE=<folder>: where a match filmed with the FL_ hooks is kept once FL_SKIP has
/// run, so the next film of that scene starts there. Any build with the same rules opens it.
pub fn stage(setup: &menu::Setup, play: bool, secs: u32) -> Option<PathBuf> {
    let folder = std::env::var_os("FL_STAGE").filter(|_| secs > 0)?;
    let sides: Vec<String> = setup.slots.iter().map(|s| format!("{:?}{:?}{}", s.kind, s.faction, s.general.as_deref().unwrap_or(""))).collect();
    let sky = ["FL_SKY", "FL_HOUR"].map(|k| std::env::var(k).unwrap_or_default());
    let scene = format!("{}-{play}-{}-{secs}-{FORMAT}-{RULES}-{}", sides.join("-"), setup.fog, sky.join("-"));
    let id = scene.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    Some(Path::new(&folder).join(format!("{}-{secs}-{id:016x}.{EXT}", setup.map)))
}

pub fn keep_stage(m: &Match, career: &career::CareerFile, path: &Path) {
    let (head, body) = parts(m, career, Kind::Named, "stage");
    if let Err(e) = write(path, &head, &body) {
        eprintln!("FL_STAGE: {e}");
    }
}

impl App {
    pub fn open_stage(&mut self, path: &Path) -> bool {
        let Ok((head, body)) = read(path, true) else { return false };
        let (m, trk, _) = build(&head, body);
        self.career.trk = trk;
        self.demo = None;
        self.m = Some(m);
        self.screen = Screen::Match;
        true
    }
    /// Open a saved game in place of whatever is running.
    pub fn load_save(&mut self, path: &Path) -> Result<(), String> {
        let _ = flush();
        let (head, body) = read(path, false)?;
        let (mut m, trk, contracts) = build(&head, body);
        // Leaving another match for this one ends it, as Restart does.
        if self.m.as_ref().is_some_and(|old| old.id != head.id) {
            self.leave();
        }
        let counted = self.career.counted(head.id);
        self.career.resume(trk.filter(|_| !counted), &contracts);
        m.msg(&format!("Loaded: {}, {}.", head.name, crate::replays::clock(head.ticks)), MsgKind::Good, None);
        if counted && !m.spectate {
            m.msg("This match is already in your record, so it will not count again.", MsgKind::Info, None);
        }
        self.demo = None;
        self.save_note = None;
        self.m = Some(m);
        self.screen = Screen::Match;
        Ok(())
    }
    pub fn quick_save(&mut self) {
        let Some(m) = &mut self.m else { return };
        if let Err(e) = save(m, &self.career, Kind::Quick, "Quick save") {
            m.msg(&e, MsgKind::Warn, Some("save"));
        }
    }
    pub fn quick_load(&mut self) {
        if let Some(m) = self.m.as_mut().filter(|m| m.camp.is_some()) {
            m.msg(NO_MISSIONS, MsgKind::Warn, Some("load"));
            return;
        }
        let _ = flush();
        let path = dir().map(|d| d.join(format!("quick.{EXT}"))).filter(|p| p.exists());
        let r = match path {
            Some(p) => self.load_save(&p),
            None => Err("There is no quick save yet.".into()),
        };
        if let (Err(e), Some(m)) = (r, &mut self.m) {
            m.msg(&e, MsgKind::Warn, Some("load"));
        }
    }
    /// Finish with the match on screen: keep its replay, and count it as a
    /// loss if it was given up. A match just saved carries on another day.
    pub fn leave(&mut self) {
        let Some(m) = &mut self.m else { return };
        if m.ended.is_none() && fresh(m) {
            self.career.suspend();
            return;
        }
        m.save_replay();
        if m.ended.is_none() && !m.spectate {
            self.career.finish(m, false, true);
        }
    }
}

/* ---------- screens ---------- */

fn map_name(id: &str) -> String {
    cat::map(id).map_or_else(|| id.to_owned(), |d| cat::s(d, "name").to_owned())
}
fn side_name(key: &str) -> String {
    faultline_core::Faction::from_key(key).map_or_else(|| key.to_owned(), |f| cat::faction_name(f).to_owned())
}

/// The name offered for a new save.
pub fn suggest(m: &Match) -> String {
    format!("{} {}", map_name(&m.map_id), crate::replays::clock(m.game().tick)).replace(':', "-")
}

fn button(ui: &mut egui::Ui, r: Rect, label: &str, hot: bool, bad: bool, id: impl std::hash::Hash + std::fmt::Debug) -> bool {
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click());
    let p = ui.painter();
    let on = resp.hovered() || hot;
    p.rect_filled(r, 0.0, if bad && on { hex(0x5a2620) } else if on { hex(0x2a3b4c) } else { hex(0x1e2c3a) });
    theme::ring(p, r, 0.0, 1.0, if on { theme::ACC } else { theme::LINE });
    txt(label, font(W::Bold, 12.0), theme::TX).paint(p, r.center(), Align2::CENTER_CENTER);
    resp.clicked()
}

pub enum Pick {
    None,
    Back,
    Load(PathBuf),
}

/// The Load screen. `now` is the match it was opened from, if any.
pub fn load_screen(ui: &mut egui::Ui, screen: Rect, entries: &mut Option<Vec<Entry>>, note: &mut Option<String>, now: Option<&Match>) -> Pick {
    let p = ui.painter().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let r = Rect::from_center_size(screen.center(), Vec2::new(980.0f32.min(screen.width() - 40.0), 680.0f32.min(screen.height() - 20.0)));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::ACC);
    txt("Load game", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(&p, r.min + Vec2::new(30.0, 24.0), Align2::LEFT_TOP);
    if entries.is_none() {
        let _ = flush();
        *entries = Some(list());
    }
    let count = entries.as_ref().map_or(0, Vec::len);
    let line = match (&note, now) {
        (Some(n), _) => txt(n, font(W::Bold, 12.5), theme::bad()),
        (None, Some(m)) if m.ended.is_none() && !fresh(m) => txt("Loading leaves the match you are in. Anything since its last save is lost.", font(W::Regular, 12.5), theme::GOLD),
        _ => txt(&format!("{count} saved. The game also saves by itself every 3 minutes and keeps the last {AUTO_KEEP}. Dates are UTC."), font(W::Regular, 12.5), theme::DIM),
    };
    line.width(r.width() - 60.0).rows(2).paint(&p, pos2(r.left() + 30.0, r.top() + 60.0), Align2::LEFT_TOP);

    let list_r = Rect::from_min_max(pos2(r.left() + 24.0, r.top() + 98.0), pos2(r.right() - 24.0, r.bottom() - 24.0 - 48.0 - 14.0));
    p.rect_filled(list_r, 0.0, hexa(0x0a0f14cc));
    theme::ring(&p, list_r, 0.0, 1.0, theme::LINE);
    let sure_id = egui::Id::unique("fl-save-sure");
    // (row, deleting): asked once, waiting for the second click.
    let mut sure: Option<(usize, bool)> = ui.ctx().data(|d| d.get_temp(sure_id)).unwrap_or_default();
    let mut out = Pick::None;
    let mut delete = None;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_r.shrink(8.0)));
    egui::ScrollArea::vertical().id_salt("saves").auto_shrink([false, false]).show(&mut child, |ui| {
        let rows = entries.as_deref().unwrap_or(&[]);
        if rows.is_empty() {
            ui.add_space(20.0);
            ui.label(egui::RichText::new("No saved games yet. Save from the menu during a skirmish.").color(theme::DIM));
        }
        for (i, e) in rows.iter().enumerate() {
            let h = &e.head;
            let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::click());
            let p = ui.painter().clone();
            let old = h.refusal();
            p.rect_filled(row, 0.0, if resp.hovered() { hex(0x18222d) } else { theme::PAN });
            theme::ring(&p, row, 0.0, 1.0, if resp.hovered() { theme::ACC } else { theme::LINE });
            let clip = p.with_clip_rect(Rect::from_min_max(row.min, pos2(row.right() - 200.0, row.bottom())));
            let tc = if old.is_some() { theme::DIM } else { theme::TX };
            let nr = txt(&h.name, font(W::Bold, 14.5), tc).paint(&clip, pos2(row.left() + 12.0, row.top() + 9.0), Align2::LEFT_TOP);
            if old.is_some() {
                txt("Another version", font(W::Bold, 10.0), theme::bad()).spaced(0.12).upper().paint(&clip, pos2(nr.right() + 12.0, nr.center().y), Align2::LEFT_CENTER);
            }
            let foes = h.foes.iter().map(|f| side_name(f)).collect::<Vec<_>>().join(", ");
            let who = if h.side.is_empty() { format!("Observing {foes}") } else { format!("{} vs {foes}", side_name(&h.side)) };
            let place = map_name(&h.map);
            txt(&format!("{place}  ·  {who}"), font(W::Regular, 12.0), tc).paint(&clip, pos2(row.left() + 12.0, row.top() + 35.0), Align2::LEFT_TOP);
            // Time and date in their own columns.
            let cx = row.right() - 206.0;
            let back = Rect::from_min_max(pos2(cx - 200.0, row.top() + 2.0), pos2(cx + 2.0, row.bottom() - 2.0));
            p.rect_filled(back, 0.0, if resp.hovered() { hex(0x18222d) } else { theme::PAN });
            txt(&crate::replays::clock(h.ticks), font(W::Bold, 14.5), tc).paint(&p, pos2(cx - 8.0, row.top() + 9.0), Align2::RIGHT_TOP);
            txt(&format!("{}  ·  {}", crate::replays::date_text(h.saved), crate::replays::age_text(h.saved)), font(W::Regular, 11.0), theme::DIM)
                .paint(&p, pos2(cx - 8.0, row.top() + 36.0), Align2::RIGHT_TOP);
            let lb = Rect::from_min_size(pos2(row.right() - 198.0, row.top() + 16.0), Vec2::new(92.0, 30.0));
            let db = Rect::from_min_size(pos2(row.right() - 98.0, row.top() + 16.0), Vec2::new(86.0, 30.0));
            let ask = now.is_some_and(|m| m.ended.is_none() && !fresh(m));
            let loading = sure == Some((i, false));
            if button(ui, lb, if loading { "Confirm" } else { "Load" }, loading, false, ("load", i)) || resp.double_clicked() {
                if let Some(why) = old {
                    *note = Some(why);
                } else if ask && !loading {
                    sure = Some((i, false));
                } else {
                    out = Pick::Load(e.path.clone());
                }
            }
            let deleting = sure == Some((i, true));
            if button(ui, db, if deleting { "Confirm" } else { "Delete" }, deleting, true, ("del", i)) {
                if deleting {
                    delete = Some(e.path.clone());
                } else {
                    sure = Some((i, true));
                }
            }
            ui.add_space(6.0);
        }
    });
    if let Some(path) = delete {
        *note = std::fs::remove_file(&path).err().map(|e| format!("Could not delete it: {e}"));
        *entries = None;
        sure = None;
    }
    let back = Rect::from_min_size(pos2(r.center().x - 150.0, r.bottom() - 24.0 - 48.0), Vec2::new(300.0, 48.0));
    let esc = now.is_none() && ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
    if theme::big_button(ui, back, "Back", false) || esc {
        out = Pick::Back;
    }
    if !matches!(out, Pick::None) {
        sure = None;
        *note = None;
    }
    ui.ctx().data_mut(|d| d.insert_temp(sure_id, sure));
    out
}

/// The Save box: a name to save under. `Some(true)` saves as `m.save_name`,
/// `Some(false)` goes back.
pub fn save_box(ui: &mut egui::Ui, screen: Rect, m: &mut Match) -> Option<bool> {
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let leaving = m.leaving.is_some();
    let r = Rect::from_center_size(screen.center(), Vec2::new(560.0, 270.0));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::ACC);
    txt("Save game", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(&p, r.min + Vec2::new(30.0, 24.0), Align2::LEFT_TOP);
    let id = egui::Id::unique("fl-save-name");
    let er = Rect::from_min_size(pos2(r.left() + 30.0, r.top() + 82.0), Vec2::new(r.width() - 60.0, 36.0));
    let edit = ui.put(er, egui::TextEdit::singleline(&mut m.save_name).id(id).char_limit(48).margin(Vec2::new(10.0, 8.0)).font(font(W::Regular, 15.0)));
    if m.save_new {
        m.save_new = false;
        edit.request_focus();
        // Selected, so typing replaces the suggestion.
        let mut st = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(m.save_name.chars().count()));
        st.cursor.set_char_range(Some(all));
        st.store(ui.ctx(), id);
    }
    let empty = m.save_name.trim().is_empty();
    let taken = !empty && dir().is_some_and(|d| d.join(file_name(&m.save_name)).exists());
    let line = if empty {
        "Give it a name."
    } else if taken {
        "There is a save with this name. Saving replaces it."
    } else {
        "Saves are listed under Load game, on the main menu and in this one."
    };
    txt(line, font(W::Regular, 12.5), if taken { theme::GOLD } else { theme::DIM }).paint(&p, pos2(er.left(), er.bottom() + 12.0), Align2::LEFT_TOP);
    let bw = Vec2::new(240.0, 48.0);
    let by = r.bottom() - 24.0 - bw.y;
    let label = match (taken, leaving) {
        (true, _) => "Replace",
        (_, true) => "Save and leave",
        _ => "Save",
    };
    let enter = edit.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let go = theme::big_button(ui, Rect::from_min_size(pos2(r.right() - 30.0 - bw.x, by), bw), label, true);
    if (go || (enter && !taken)) && !empty {
        return Some(true);
    }
    theme::big_button(ui, Rect::from_min_size(pos2(r.left() + 30.0, by), bw), "Back", false).then_some(false)
}

/// Asked when leaving a match with unsaved progress.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    Save,
    Drop,
    Stay,
}
pub fn leave_box(ui: &mut egui::Ui, screen: Rect, m: &Match) -> Option<Leave> {
    let p = ui.painter().clone();
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let (savable, exit) = (can_save(m), m.leaving == Some(true));
    let r = Rect::from_center_size(screen.center(), Vec2::new(460.0, if savable { 330.0 } else { 268.0 }));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::ACC);
    txt(if exit { "Close the game" } else { "Leave the match" }, font(W::Heavy, 22.0), theme::TX).spaced(0.14).upper().paint(&p, pos2(r.center().x, r.top() + 24.0), Align2::CENTER_TOP);
    let what = if savable && fresh(m) {
        "The match is saved."
    } else if m.camp.is_some() {
        NO_MISSIONS
    } else if m.spectate {
        "The match has progress that is not saved."
    } else if !savable {
        "Leaving now counts as a loss."
    } else {
        "Leaving without saving counts as a loss."
    };
    txt(what, font(W::Regular, 13.0), theme::DIM).paint(&p, pos2(r.center().x, r.top() + 64.0), Align2::CENTER_TOP);
    let mut out = None;
    let drop = match (savable && !fresh(m), exit) {
        (true, _) => "Leave without saving",
        (_, true) => "Close",
        _ => "Leave",
    };
    let all = [("Save and leave", Leave::Save), (drop, Leave::Drop), ("Stay", Leave::Stay)];
    for (i, (label, l)) in all.into_iter().skip(usize::from(!savable)).enumerate() {
        let b = Rect::from_min_size(pos2(r.center().x - 160.0, r.top() + 104.0 + i as f32 * 62.0), Vec2::new(320.0, 48.0));
        if theme::big_button(ui, b, label, i == 0) {
            out = Some(l);
        }
    }
    out
}

