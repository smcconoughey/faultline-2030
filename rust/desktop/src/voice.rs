//! Speech: each nation's announcer, and the replies of the units you
//! select and order.
//!
//! The clips are `audio/voice/<who>-<when>-<n>.ogg`, where `who` is
//! `<faction>-announcer` or `<faction>-<unit class>` and `n` counts the
//! wordings. The game plays whatever files are there, so a clip can be
//! replaced, added or left out without touching the code. The words are in
//! `tools/voices/lines.txt`; `VOICE_CREDITS.md` says how they were made.
//!
//! One voice speaks at a time. Announcer lines wait in a queue: the most
//! urgent goes first, a line that has waited past its time is dropped, and
//! the most urgent cut in on whatever is being said. Routine news is told
//! only when it is news to the player: not what the camera is on, several of
//! a kind as one line, and less often each time until it has been quiet. Unit
//! replies are not queued: they are spoken at once or not at all, the first
//! order after a pause always, then about one in six seconds.
//!
//! Wordings are dealt from a shuffled pack, so each is heard once before any
//! comes again. The packs last from match to match.
//!
//! What may be said follows the messages on screen: your own news, and of
//! the enemy only what those messages tell. Spectators hear a few neutral
//! lines. `FL_VOICE_LOG=1` prints each line as it is spoken.

use crate::{audio, cat, prefs, theme, Match, MsgKind};
use faultline_core::{Command, Entity, EntityId, EntityKind, Game, GameEvent, TICKS_PER_SECOND};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

mod files {
    include!(concat!(env!("OUT_DIR"), "/voices.rs"));
}

/* ---------- clips ---------- */

/// Clips by `<who>-<when>`, in the order of their numbers.
fn clips(key: &str) -> &'static [usize] {
    static INDEX: OnceLock<HashMap<&'static str, Vec<usize>>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let mut m: HashMap<&'static str, Vec<usize>> = HashMap::new();
            for (i, (name, ..)) in files::VOICES.iter().enumerate() {
                if let Some((key, _)) = name.rsplit_once('-') {
                    m.entry(key).or_default().push(i);
                }
            }
            m
        })
        .get(key)
        .map_or(&[], Vec::as_slice)
}

/// The wordings of one key not heard since it was last shuffled, and the one
/// heard last.
#[derive(Default)]
struct Pack {
    left: Vec<usize>,
    last: Option<usize>,
}

struct Packs {
    by_key: HashMap<String, Pack>,
    seed: u64,
}

static PACKS: Mutex<Option<Packs>> = Mutex::new(None);

/// Something else every time the game runs, and nothing to do with the
/// simulation's own random numbers.
fn with_packs<R>(f: impl FnOnce(&mut Packs) -> R) -> R {
    let mut slot = PACKS.lock().unwrap_or_else(|e| e.into_inner());
    f(slot.get_or_insert_with(|| Packs {
        by_key: HashMap::new(),
        seed: SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64),
    }))
}

impl Packs {
    /// A random number below `n` (splitmix64).
    fn below(&mut self, n: usize) -> usize {
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }

    /// The next wording of `key`.
    fn deal(&mut self, key: &str) -> Option<usize> {
        let mut pack = self.by_key.remove(key).unwrap_or_default();
        if pack.left.is_empty() {
            pack.left = clips(key).to_vec();
            let n = pack.left.len();
            for i in (1..n).rev() {
                let j = self.below(i + 1);
                pack.left.swap(i, j);
            }
            // Dealt from the end: not the one just heard first.
            if n > 1 && pack.left.last() == pack.last.as_ref() {
                let j = self.below(n - 1);
                pack.left.swap(n - 1, j);
            }
        }
        let next = pack.left.pop();
        pack.last = next.or(pack.last);
        self.by_key.insert(key.to_owned(), pack);
        next
    }
}

/// Where the wordings for `when` are: its own clips, or those of the plainer
/// line it is a case of ("built_power", then "built").
fn key(who: &str, when: &str) -> Option<String> {
    let plain = when.split_once('_').map_or(when, |w| w.0);
    [when, plain].iter().map(|w| format!("{who}-{w}")).find(|k| !clips(k).is_empty())
}

/// Decode a clip to mono samples and their rate.
fn decode(i: usize) -> Option<(Vec<f32>, f32)> {
    let (_, head, at, n) = files::VOICES[i];
    let (h, k) = files::HEADS[head];
    let ogg = [&files::BLOB[h..h + k], &files::BLOB[at..at + n]].concat();
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(ogg)).ok()?;
    let ch = usize::from(r.ident_hdr.audio_channels).max(1);
    let rate = r.ident_hdr.audio_sample_rate as f32;
    let mut pcm = Vec::new();
    while let Some(p) = r.read_dec_packet_itl().ok()? {
        pcm.extend(p.chunks(ch).map(|f| f.iter().map(|s| f32::from(*s)).sum::<f32>() / (ch as f32 * 32768.0)));
    }
    (!pcm.is_empty()).then_some((pcm, rate))
}

/* ---------- the voice bus (audio thread) ---------- */

struct Take {
    pcm: Arc<[f32]>,
    pos: f64,
    step: f64,
    gain: f32,
    /// How far effects and music go down under it.
    dip: (f32, f32),
    /// Level, and its fall per frame once it is cut off.
    level: f32,
    fall: f32,
}

/// What is being said, and the one it cut off. [`Booth::next`] runs once
/// per output frame inside the mixer.
pub struct Booth {
    on: Option<Take>,
    off: Option<Take>,
    /// Volume wanted, and as currently ramped.
    pub level: f32,
    cur: f32,
    dip: (f32, f32),
}

impl Booth {
    pub const fn new() -> Self {
        Self { on: None, off: None, level: 0.0, cur: 0.0, dip: (1.0, 1.0) }
    }

    /// Cut off what is on and start `next`. Returns takes no longer needed,
    /// to be freed off the audio thread.
    fn put(&mut self, next: Option<Take>, rate: f32) -> Option<Take> {
        let old = self.off.take();
        self.off = self.on.take().map(|mut t| {
            t.fall = 1.0 / (0.07 * rate);
            t
        });
        self.on = next;
        old
    }

    /// The next frame of speech, and the gains it leaves effects and music.
    pub fn next(&mut self, rate: f32) -> (f32, f32, f32) {
        self.cur += (self.level - self.cur) / (0.025 * rate);
        let mut out = 0.0;
        let mut want = (1.0, 1.0);
        for t in [&mut self.on, &mut self.off].into_iter().flatten() {
            let i = t.pos as usize;
            if i + 1 >= t.pcm.len() || t.level <= 0.0 {
                continue;
            }
            let f = (t.pos - i as f64) as f32;
            out += (t.pcm[i] + (t.pcm[i + 1] - t.pcm[i]) * f) * t.gain * t.level;
            t.pos += t.step;
            if t.fall > 0.0 {
                t.level -= t.fall;
            } else if self.level > 0.0 {
                want = t.dip;
            }
        }
        let slew = |now: f32, to: f32| now + (to - now) / (if to < now { 0.05 } else { 0.35 } * rate);
        self.dip = (slew(self.dip.0, want.0), slew(self.dip.1, want.1));
        (out * self.cur, self.dip.0, self.dip.1)
    }
}

/* ---------- lines ---------- */

/// How an announcer line is treated.
struct Rule {
    /// 0 routine, 1 news, 2 needs attention, 3 cuts in, 4 last word.
    rank: u8,
    /// Seconds it may wait before it is stale.
    keep: f32,
    /// Shortest time between two of its [`topic`].
    gap: f32,
}

fn rule(when: &str) -> Rule {
    let (rank, keep, gap) = match when {
        "victory" | "defeat" | "over" => (4, 30.0, 0.0),
        "in_missile" | "in_hyper" | "in_bomber" | "in_drones" | "in_airborne" | "in_guns" => (3, 5.0, 20.0),
        "base_attack" => (3, 6.0, 20.0),
        "super_enemy" => (3, 12.0, 5.0),
        "ally_attack" => (2, 6.0, 30.0),
        "super_ready" | "built_super" => (2, 15.0, 5.0),
        "points_theirs" => (2, 15.0, 5.0),
        "hacked" => (2, 8.0, 60.0),
        "building_lost" => (2, 7.0, 45.0),
        "derrick_lost" | "site_lost" => (2, 8.0, 45.0),
        "low_power" => (2, 8.0, 75.0),
        "launch" => (2, 3.0, 4.0),
        "start" => (2, 8.0, 0.0),
        // Answers to a click: at once, or not at all.
        "no_funds" | "no_build" => (2, 1.2, 90.0),
        "enemy_out" | "player_out" => (2, 15.0, 1.0),
        "unit_lost" => (1, 4.0, 90.0),
        "derrick_taken" | "site_taken" => (1, 8.0, 45.0),
        "points_ours" | "points" => (1, 15.0, 5.0),
        "upkeep" => (1, 12.0, 150.0),
        "research" => (1, 9.0, 45.0),
        "promotion" => (1, 5.0, 120.0),
        "crate" => (1, 8.0, 300.0),
        w if w.starts_with("built") => (0, 6.0, 40.0),
        _ => (0, 5.0, 75.0),
    };
    Rule { rank, keep, gap }
}

/// Whether its gap grows each time it is said.
fn tires(when: &str) -> bool {
    let r = rule(when).rank;
    r < 2 || when.starts_with("in_") || matches!(when, "no_funds" | "no_build" | "derrick_lost" | "site_lost")
}

/// Still said with the announcer on "Warnings only".
fn warning(when: &str) -> bool {
    rule(when).rank >= 3
        || matches!(when, "ally_attack" | "hacked" | "building_lost" | "derrick_lost" | "site_lost" | "low_power" | "points_theirs" | "upkeep")
}

/// Lines about the same thing share a gap and a place in the queue.
fn topic(when: &'static str) -> &'static str {
    match when {
        "built_super" => when,
        // A well that keeps changing hands is one story, not two.
        "derrick_taken" | "site_taken" | "derrick_lost" | "site_lost" => "sites",
        w if w.starts_with("built") => "built",
        w if w.starts_with("ready_") => "ready",
        w => w,
    }
}

/// Of several about the same thing the last in this list is told.
const WORTH: [&str; 15] = [
    "built_guard",
    "built_power",
    "built_depot",
    "built_barracks",
    "built_factory",
    "built_airfield",
    "built_tech",
    "ready_inf",
    "ready_veh",
    "ready_air",
    "ready_ship",
    "derrick_taken",
    "site_taken",
    "derrick_lost",
    "site_lost",
];

fn worth(when: &str) -> usize {
    WORTH.iter().position(|w| *w == when).map_or(0, |i| i + 1)
}

/// How much longer the gap gets each time, and at most how often that adds up.
const GROW: f32 = 1.5;
const GROW_MAX: f32 = 4.0;
/// Seconds without such news before the gap shrinks, and for each step back.
const QUIET: f32 = 80.0;
const CALM: f32 = 60.0;

/// When a topic was last told and last came up, and how tired it is.
struct Told {
    said: Instant,
    asked: Instant,
    tired: f32,
}

struct Line {
    when: &'static str,
    rank: u8,
    born: Instant,
    keep: f32,
}

/// What is being said now.
struct Speaking {
    /// Rank of an announcer line; `None` for a unit's reply.
    rank: Option<u8>,
    when: &'static str,
    until: Instant,
}

struct Reply {
    who: String,
    when: &'static str,
    born: Instant,
    /// Seconds it may wait for the announcer to finish.
    keep: f32,
}

/// One match's worth of speech.
struct Desk {
    since: Instant,
    queue: Vec<Line>,
    now: Option<Speaking>,
    reply: Option<Reply>,
    told: HashMap<&'static str, Told>,
    /// When the announcer last finished a line.
    aired: Option<Instant>,
    /// Who answered last and when, how many in a row, and the rest due.
    answered: Option<(String, Instant)>,
    row: u8,
    rest: f32,
    ordered: Option<Instant>,
    called: Option<Instant>,
    sel: Vec<EntityId>,
    /// When a unit was last picked.
    picked: HashMap<EntityId, Instant>,
    /// Derricks our side held.
    held: BTreeSet<u32>,
    /// Units lost out of sight a moment ago.
    losses: Vec<Instant>,
    /// Allies whose base is being hit, and the tick of the last hit.
    allies: BTreeMap<usize, u64>,
    /// Health of units under fire when it was first noticed, and the tick.
    hurt: HashMap<EntityId, (i32, u64)>,
    super_ready: bool,
    opened: bool,
    closed: bool,
}

/// Seconds between two replies while the player keeps clicking: after the
/// first, for each more in a row, and give or take.
const REST: (f32, f32, f32) = (4.5, 0.4, 0.8);
/// A selection is answered only after this much more quiet than an order.
const REST_PICK: f32 = 1.6;
/// The first order after this long is always answered.
const PAUSE: f32 = 8.0;
/// The same units picked again within this time say nothing.
const AGAIN: f32 = 40.0;
/// Losses out of sight that make a line, within so many seconds, and what a
/// unit costs that is one by itself.
const LOSSES: (usize, f32) = (4, 20.0);
const DEAR: f64 = 1500.0;

static DESK: Mutex<Option<Desk>> = Mutex::new(None);

/// The desk for match `m`, a fresh one if the match is new.
fn desk<R>(m: &Match, f: impl FnOnce(&mut Desk) -> R) -> R {
    let mut slot = DESK.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_none_or(|d| d.since != m.started) {
        *slot = Some(Desk {
            since: m.started,
            queue: Vec::new(),
            now: None,
            reply: None,
            told: HashMap::new(),
            aired: None,
            answered: None,
            row: 0,
            rest: REST.0,
            ordered: None,
            called: None,
            sel: m.sel.clone(),
            picked: HashMap::new(),
            held: BTreeSet::new(),
            losses: Vec::new(),
            allies: BTreeMap::new(),
            hurt: HashMap::new(),
            super_ready: false,
            opened: false,
            closed: false,
        });
    }
    f(slot.as_mut().unwrap())
}

/// Whose announcer speaks: the player's nation, or nobody's in particular.
fn announcer(m: &Match) -> String {
    let own = format!("{}-announcer", m.me_player().faction.key());
    if m.spectate {
        "neutral-announcer".into()
    } else if clips(&format!("{own}-built")).is_empty() {
        "coalition-announcer".into()
    } else {
        own
    }
}

impl Desk {
    fn say(&mut self, when: &'static str) {
        match prefs::get().announcer {
            _ if self.closed => return,
            0 => {}
            1 if warning(when) => {}
            _ => return,
        }
        let r = rule(when);
        let now = Instant::now();
        if let Some(t) = self.told.get_mut(topic(when)) {
            let since = |t: Instant| now.duration_since(t).as_secs_f32();
            t.tired = (t.tired - (since(t.asked) - QUIET).max(0.0) / CALM).max(0.0);
            t.asked = now;
            let gap = if tires(when) { r.gap * GROW.powf(t.tired.min(GROW_MAX)) } else { r.gap };
            if since(t.said) < gap {
                return;
            }
        }
        if let Some(l) = self.queue.iter_mut().find(|l| topic(l.when) == topic(when)) {
            if worth(when) > worth(l.when) {
                (l.when, l.rank) = (when, r.rank);
            }
            return;
        }
        self.queue.push(Line { when, rank: r.rank, born: now, keep: r.keep });
    }

    /// Say `key`'s next wording; false when there is none.
    fn speak(&mut self, m: &Match, key: &str, when: &'static str, rank: Option<u8>) -> bool {
        let Some(i) = with_packs(|p| p.deal(key)) else { return false };
        let Some((pcm, rate)) = decode(i) else { return false };
        let now = Instant::now();
        let secs = pcm.len() as f32 / rate;
        if log() {
            eprintln!("voice {:7.1}s {:<34} {secs:.1}s", m.seconds(), files::VOICES[i].0);
        }
        let until = now + Duration::from_secs_f32(secs);
        self.now = Some(Speaking { rank, when, until });
        let (gain, dip) = if rank.is_some() { (1.0, (0.7, 0.5)) } else { (0.75, (0.85, 0.75)) };
        audio::with_booth(|b, out| b.put(Some(Take { pcm: pcm.into(), pos: 0.0, step: f64::from(rate / out), gain, dip, level: 1.0, fall: 0.0 }), out));
        true
    }

    fn hush(&mut self) {
        self.now = None;
        audio::with_booth(|b, out| b.put(None, out));
    }

    /// Speak what is due.
    fn run(&mut self, m: &Match) {
        let now = Instant::now();
        let age = |t: Instant| now.duration_since(t).as_secs_f32();
        self.queue.retain(|l| age(l.born) < l.keep);
        // Give the chime that comes with most messages its moment, and
        // routine news time to add up.
        let ripe = |l: &Line| match l.when {
            "no_funds" | "no_build" => true,
            _ => age(l.born) > if l.rank == 0 { 1.2 } else { 0.25 },
        };
        // Between two lines, a breath; before news that can wait, a rest.
        let rested = |rank: u8| self.aired.is_none_or(|t| age(t) > [10.0, 4.0, 0.3, 0.3, 0.3][usize::from(rank.min(4))]);
        let next = self
            .queue
            .iter()
            .enumerate()
            .filter(|(_, l)| ripe(l))
            .max_by(|(_, a), (_, b)| a.rank.cmp(&b.rank).then(b.born.cmp(&a.born)))
            .map(|(i, l)| (i, l.rank));
        if let Some((i, rank)) = next {
            let go = match &self.now {
                Some(s) if now < s.until => match s.rank {
                    Some(r) => rank >= 3 && rank > r,
                    None => rank >= 2,
                },
                Some(s) => rested(rank) && (rank > 0 || age(s.until) > 1.6),
                None => rested(rank),
            };
            if go {
                let l = self.queue.remove(i);
                let said = key(&announcer(m), l.when).is_some_and(|k| self.speak(m, &k, l.when, Some(l.rank)));
                if said {
                    self.aired = self.now.as_ref().map(|s| s.until);
                    let t = self.told.entry(topic(l.when)).or_insert(Told { said: now, asked: now, tired: -1.0 });
                    t.said = now;
                    t.tired = (t.tired + 1.0).min(GROW_MAX);
                    self.reply = None;
                }
                return;
            }
        }
        if let Some(r) = self.reply.take() {
            let go = match &self.now {
                Some(s) if now < s.until => s.rank.is_none() && s.when == "select" && r.when != "select",
                _ => true,
            };
            if go {
                if self.speak(m, &format!("{}-{}", r.who, r.when), r.when, None) {
                    self.answered = Some((r.who, now));
                    let give = with_packs(|p| p.below(1000)) as f32 / 500.0 - 1.0;
                    self.rest = REST.0 + REST.1 * f32::from(self.row) + REST.2 * give;
                    self.row = (self.row + 1).min(4);
                }
            } else if age(r.born) < r.keep {
                self.reply = Some(r);
            }
        }
    }

    /// Ask one of the voices in `who`, the likeliest first, to answer. Orders
    /// interrupt "yes?", nothing else.
    fn answer(&mut self, who: &[String], when: &'static str) {
        let now = Instant::now();
        let age = |t: Instant| now.duration_since(t).as_secs_f32();
        let order = !matches!(when, "select" | "fire");
        let mut keep = 0.6;
        if order {
            let paused = self.ordered.is_none_or(|t| age(t) > PAUSE);
            self.ordered = Some(now);
            if paused {
                (self.row, self.rest, keep) = (0, 0.0, 1.5);
            }
        }
        let rest = if when == "select" { self.rest * REST_PICK } else { self.rest };
        if self.answered.as_ref().is_some_and(|a| age(a.1) < rest) {
            return;
        }
        // Not the class just heard, if there is another.
        let heard = self.answered.as_ref().filter(|a| age(a.1) < 30.0).map(|a| &a.0);
        let Some(who) = who.iter().find(|w| Some(*w) != heard).or(who.first()) else { return };
        let when = if order && clips(&format!("{who}-{when}")).is_empty() { "move" } else { when };
        self.reply = Some(Reply { who: who.clone(), when, born: now, keep });
    }
}

fn log() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FL_VOICE_LOG").is_some())
}

/* ---------- who answers ---------- */

fn has(d: &Value, list: &str, tag: &str) -> bool {
    d[list].as_array().is_some_and(|a| a.iter().any(|v| v == tag))
}

/// The class of voice a unit has.
fn class(d: &Value) -> &'static str {
    let mk = cat::s(d, "mk");
    let w = &d["w"];
    let kind = cat::s(w, "type");
    if has(d, "tags", "naval") {
        "ship"
    } else if cat::s(d, "role") == "builder" || d["eng"] == true || d["eng"] == 1 {
        "eng"
    } else if d["auton"].is_array() || mk == "drone" {
        "drone"
    } else if matches!(mk, "heli" | "blimp") {
        "heli"
    } else if matches!(mk, "jet" | "plane") {
        "jet"
    } else if mk == "tank" {
        "tank"
    } else if matches!(kind, "arty" | "rocket" | "thermo") {
        "arty"
    } else if mk == "inf" {
        if kind == "bullet" && cat::n(w, "dmg") >= 60.0 {
            "sniper"
        } else {
            "inf"
        }
    } else {
        "veh"
    }
}

/// Who can speak for `ids`: the classes that make up a fair part of them, the
/// one most of the money is in first.
fn spokesmen(g: &Game, me: usize, ids: &[EntityId], armed: bool) -> Vec<String> {
    let mut sums: Vec<(&'static str, i64)> = Vec::new();
    for e in ids.iter().filter_map(|id| g.entities.get(id)) {
        if e.owner != me || e.kind != EntityKind::Unit || (armed && e.spec.damage <= 0) {
            continue;
        }
        let Some(d) = cat::def_of(e) else { continue };
        let (c, cost) = (class(d), i64::from(e.spec.cost.max(1)));
        match sums.iter_mut().find(|s| s.0 == c) {
            Some(s) => s.1 += cost,
            None => sums.push((c, cost)),
        }
    }
    sums.sort_by_key(|s| std::cmp::Reverse(s.1));
    let most = sums.first().map_or(0, |s| s.1);
    let Some(f) = g.players.get(me).map(|p| p.faction.key()) else { return Vec::new() };
    let who = |f: &str, c: &str| Some(format!("{f}-{c}")).filter(|w| !clips(&format!("{w}-select")).is_empty());
    sums.iter().filter(|s| s.1 * 5 >= most).filter_map(|(c, _)| who(f, c).or_else(|| who(f, "veh")).or_else(|| who("coalition", c))).collect()
}

/// The reply an order calls for, and who gives it.
pub fn ask(g: &Game, me: usize, c: &Command) -> Option<(&'static str, Vec<String>)> {
    let (when, ids) = match c {
        Command::Queue { cmd } => return ask(g, me, cmd),
        Command::Attack { ids, .. }
        | Command::FireAt { ids, .. }
        | Command::Sabotage { ids, .. }
        | Command::Bridge { ids, repair: false, .. } => ("attack", ids),
        Command::Work { builders: ids, .. }
        | Command::Construct { builders: ids, .. }
        | Command::QueueBuild { builders: ids, .. }
        | Command::Bridge { ids, repair: true, .. }
        | Command::Clear { ids, .. }
        | Command::Sweep { ids, .. } => ("work", ids),
        Command::Move { ids, .. }
        | Command::AttackMove { ids, .. }
        | Command::Guard { ids, .. }
        | Command::Capture { ids, .. }
        | Command::Haul { ids, .. }
        | Command::Enter { ids, .. }
        | Command::Mission { ids, .. }
        | Command::Convert { ids, .. }
        | Command::Aim { ids, .. } => ("move", ids),
        _ => return None,
    };
    Some((when, spokesmen(g, me, ids, when == "attack")))
}

/// The order went through.
pub fn ordered(m: &Match, asked: Option<(&'static str, Vec<String>)>) {
    if let Some((when, who)) = asked.filter(|_| !m.quiet && prefs::get().replies) {
        desk(m, |d| d.answer(&who, when));
    }
}

/// An order was refused for want of cash (`broke`) or a bad building site.
pub fn refused(m: &Match, broke: bool) {
    if !m.quiet && !m.spectate {
        desk(m, |d| d.say(if broke { "no_funds" } else { "no_build" }));
    }
}

/* ---------- news ---------- */

/// The enemy strike a power is called out as.
fn strike(id: &str) -> Option<&'static str> {
    Some(match id {
        "hgv" | "oreshnik" => "in_hyper",
        "tomahawk" | "dongfeng" | "scudstrike" | "stormshadow" | "stormsalvo" | "iskander" | "kalibr" | "hwasong" | "hwasongsalvo"
        | "brimstone" | "harm" | "dronestrike" | "barracuda" => "in_missile",
        "mop" | "carpet" | "strike" | "paveway" => "in_bomber",
        "shahedwave" | "swarm" | "kamikazes" | "lancets" => "in_drones",
        "paradrop" | "vdvdrop" | "an2drop" | "airdrop" | "arsenal" => "in_airborne",
        "barrage" | "mortars" | "firestorm" | "kn25salvo" => "in_guns",
        _ => return None,
    })
}

/// The line for a finished building.
fn built(d: &Value) -> &'static str {
    match cat::s(d, "role") {
        "power" => "built_power",
        "depot" => "built_depot",
        "barracks" => "built_barracks",
        "factory" => "built_factory",
        "airfield" => "built_airfield",
        "tech" => "built_tech",
        "super" => "built_super",
        _ if cat::guard(d) => "built_guard",
        _ => "built",
    }
}

/// Announce an event, on the same terms as the message on screen.
pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let me = m.me;
    if m.spectate {
        let when = match ev {
            GameEvent::CrateDropped { .. } => "crate",
            GameEvent::Defeated { .. } => "player_out",
            GameEvent::StrategicPoints { pct, .. } if *pct >= 80 => "points",
            _ => return,
        };
        desk(m, |d| d.say(when));
        return;
    }
    let g = m.game();
    let team = m.team();
    let ally = |o: usize| g.players.get(o).is_some_and(|p| p.team == team);
    let mine = |o: usize| o == me;
    let building = |id: &str| cat::cat().building(id).filter(|d| !cat::earthwork(d) && d["role"] != "civ");
    let place = |id: &EntityId| g.entities.get(id).map(|e| (e.x, e.z));
    let when = match ev {
        GameEvent::EntityDestroyed { id, owner, building: true, catalog_id, at, .. } if mine(*owner) => {
            if m.sold == Some(*id) || m.watching(*at) || catalog_id.as_deref().and_then(building).is_none() {
                return;
            }
            "building_lost"
        }
        GameEvent::EntityDestroyed { owner, building: false, catalog_id, at, .. } if mine(*owner) => {
            // Munitions are meant to be spent.
            let Some(d) = catalog_id.as_deref().and_then(|c| cat::cat().unit(c)) else { return };
            if m.watching(*at) || matches!(cat::s(&d["w"], "type"), "kamikaze" | "charge") {
                return;
            }
            let many = desk(m, |k| {
                k.losses.retain(|t| t.elapsed().as_secs_f32() < LOSSES.1);
                k.losses.push(Instant::now());
                k.losses.len() >= LOSSES.0
            });
            if !many && cat::n(d, "cost") < DEAR {
                return;
            }
            desk(m, |k| k.losses.clear());
            "unit_lost"
        }
        GameEvent::UnitProduced { owner, unit_id, building } if mine(*owner) => {
            let Some(d) = cat::cat().unit(unit_id) else { return };
            if m.sel.contains(building) || place(building).is_some_and(|p| m.watching(p)) {
                return;
            }
            match class(d) {
                "ship" => "ready_ship",
                "heli" | "jet" => "ready_air",
                "drone" if cat::s(d, "armor") == "air" => "ready_air",
                _ if cat::s(d, "mk") == "inf" => "ready_inf",
                _ => "ready_veh",
            }
        }
        GameEvent::Built { owner, catalog_id, at, .. } => match building(catalog_id) {
            Some(d) if mine(*owner) && (d["role"] == "super" || !m.watching(*at)) => built(d),
            Some(d) if !ally(*owner) && d["role"] == "super" => "super_enemy",
            _ => return,
        },
        GameEvent::Upgraded { owner, new, .. } if mine(*owner) && !place(new).is_some_and(|p| m.watching(p)) => "built",
        GameEvent::LowPower { owner, active: true } if mine(*owner) => "low_power",
        GameEvent::Researched { owner, .. } if mine(*owner) => "research",
        GameEvent::Promoted { owner, vet, at, .. } if mine(*owner) && *vet >= 2 && !m.watching(*at) => "promotion",
        GameEvent::Strain { owner, .. } if mine(*owner) => "upkeep",
        GameEvent::StrategicPoints { team: t, pct } if *pct >= 80 => {
            if *t == team {
                "points_ours"
            } else {
                "points_theirs"
            }
        }
        GameEvent::Hacking { victim, .. } | GameEvent::Uplinked { victim, .. } if mine(*victim) => "hacked",
        GameEvent::CrateDropped { x, z, .. } if !m.watching((*x, *z)) => "crate",
        GameEvent::Defeated { owner } if !ally(*owner) => "enemy_out",
        GameEvent::PowerActivated { owner, id, x, z } => {
            let Some(kind) = strike(id) else { return };
            if mine(*owner) {
                // Your own click, and it can be heard; only the big one is news.
                if cat::power(id).is_none_or(|p| p["gate"] != "super") {
                    return;
                }
                "launch"
            } else if ally(*owner) {
                return;
            } else {
                // What has no warning on screen is called out only if seen.
                let warned = cat::power(id).is_some_and(|p| p.get("dmg").is_some());
                if !warned && !g.sees_point(team, *x, *z) {
                    return;
                }
                kind
            }
        }
        GameEvent::ObjectiveCaptured { id, owner } => {
            let site = g.objectives.iter().find(|o| o.id == *id).map(|o| ((o.x, o.z), o.kind.id()));
            let well = site.is_none_or(|s| s.1 == "derrick");
            if mine(*owner) {
                if site.is_some_and(|s| m.watching(s.0)) {
                    return;
                }
                if well { "derrick_taken" } else { "site_taken" }
            } else if !ally(*owner) && desk(m, |d| d.held.remove(id)) {
                if let Some(((x, z), _)) = site {
                    m.alert_ping(x, z, theme::hex(0xff4030));
                }
                let what = match site.map(|s| s.1) {
                    Some("refinery") => "your refinery",
                    Some("port") => "one of your ports",
                    Some("landmark") => "one of your landmarks",
                    Some("depot") => "one of your tech campuses",
                    _ => "one of your oil derricks",
                };
                m.msg(&format!("The enemy took {what}."), MsgKind::Warn, None);
                if key(&announcer(m), "site_lost").is_none() && !well {
                    audio::play(audio::Sfx::Alert);
                }
                if well { "derrick_lost" } else { "site_lost" }
            } else {
                return;
            }
        }
        _ => return,
    };
    desk(m, |d| d.say(when));
}

/// A new attack on our own base.
pub fn base_attack(m: &Match) {
    desk(m, |d| d.say("base_attack"));
}

/// After every tick: what no event tells. An ally's base under attack, the
/// superweapon charged, our units in trouble.
pub fn watch(m: &mut Match) {
    const EVERY: u64 = 10;
    let g = m.src.game();
    let tick = g.tick;
    if m.spectate || m.ended.is_some() || tick % EVERY != 0 || tick == 0 {
        return;
    }
    let (me, team) = (m.me, m.team());
    let hit = |e: &Entity| e.hit_at > 0 && tick < e.hit_at + EVERY;
    let allies: BTreeMap<usize, (i32, i32)> = g
        .entities
        .values()
        .filter(|e| e.owner != me && e.kind == EntityKind::Building && hit(e) && g.players.get(e.owner).is_some_and(|p| p.team == team))
        .filter(|e| !cat::def_of(e).is_some_and(|d| cat::earthwork(d) || d["role"] == "civ"))
        .map(|e| (e.owner, (e.x, e.z)))
        .collect();
    // The superweapon's power, once its building stands and it has charged.
    let charged = m.me_player().powers.iter().find(|s| {
        s.left == 0 && cat::power(&s.id).is_some_and(|p| p["gate"] == "super") && !g.power_locked(me, s)
    });
    let charged = charged.map(|s| cat::power(&s.id).map_or("", |p| cat::s(p, "name")).to_owned());
    let ours: BTreeSet<u32> = g.objectives.iter().filter(|o| o.owner == Some(me)).map(|o| o.id).collect();
    let near = |e: &Entity| {
        m.sel.contains(&e.id) || (e.x as f32 / 1000.0 - m.cam.x).hypot(e.z as f32 / 1000.0 - m.cam.z) < m.cam.dist * 0.9
    };
    let replies = prefs::get().replies;
    let (ally_news, super_news) = desk(m, |d| {
        d.held = ours;
        // One alarm for one attack: news only after the last has died down.
        let mut ally_news = None;
        for (o, at) in allies {
            let over = d.allies.insert(o, tick).is_none_or(|t| tick > t + 40 * u64::from(TICKS_PER_SECOND));
            if over && !m.watching(at) {
                ally_news = Some((o, at.0, at.1));
                d.say("ally_attack");
            }
        }
        let super_news = charged.filter(|_| !d.super_ready);
        d.super_ready = super_news.is_some() || (d.super_ready && m.me_player().powers.iter().any(|s| s.left == 0 && cat::power(&s.id).is_some_and(|p| p["gate"] == "super")));
        if super_news.is_some() {
            d.say("super_ready");
        }
        // Heavy fire: a third of its health gone within four seconds.
        let window = 4 * u64::from(TICKS_PER_SECOND);
        d.hurt.retain(|_, (_, t)| tick < *t + window);
        for e in g.entities.values().filter(|e| e.owner == me && e.kind == EntityKind::Unit && e.inside.is_none() && hit(e)) {
            let (hp, _) = *d.hurt.entry(e.id).or_insert((e.hp, tick));
            let bad = hp - e.hp > e.spec.hp / 3 && e.hp > 0;
            if bad && replies && near(e) && d.called.is_none_or(|t| t.elapsed().as_secs_f32() > 40.0) {
                d.called = Some(Instant::now());
                d.answer(&spokesmen(g, me, &[e.id], false), "fire");
            }
        }
        (ally_news, super_news)
    });
    if let Some((owner, x, z)) = ally_news {
        let who = m.seats.get(owner).map_or_else(|| "Your ally".to_owned(), |s| s.name.clone());
        m.msg(&format!("{who} is under attack."), MsgKind::Warn, Some("ally"));
        m.alert_ping(x, z, theme::hex(0xff9944));
    }
    if let Some(name) = super_news {
        m.msg(&format!("{name} is charged: choose a target."), MsgKind::Good, None);
    }
}

/// Once a frame: answer a new selection and speak what is due.
pub fn tend(m: Option<&Match>) {
    let Some(m) = m else {
        let mut slot = DESK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut d) = slot.take() {
            d.hush();
        }
        return;
    };
    if m.quiet {
        return;
    }
    // Still in the lobby.
    let tick = m.game().tick;
    if tick == 0 {
        return;
    }
    desk(m, |d| {
        if !d.opened {
            d.opened = true;
            if tick < 10 * u64::from(TICKS_PER_SECOND) {
                d.say("start");
            }
        }
        match &m.ended {
            Some(e) if !d.closed => {
                d.queue.clear();
                d.reply = None;
                d.say(match e.win {
                    _ if m.spectate => "over",
                    true => "victory",
                    false => "defeat",
                });
                d.closed = true;
            }
            // Watching on after a defeat, or a replay wound back.
            None => d.closed = false,
            _ => {}
        }
        if d.sel != m.sel {
            let fresh = m.sel.iter().any(|id| !d.sel.contains(id));
            d.sel.clone_from(&m.sel);
            if fresh && !m.spectate && m.ended.is_none() && prefs::get().replies {
                let now = Instant::now();
                d.picked.retain(|_, t| now.duration_since(*t).as_secs_f32() < AGAIN);
                let again = m.sel.iter().filter(|id| d.picked.contains_key(id)).count();
                if again * 2 < m.sel.len() {
                    d.answer(&spokesmen(m.game(), m.me, &m.sel, false), "select");
                }
                d.picked.extend(m.sel.iter().map(|id| (*id, now)));
            }
        }
        d.run(m);
    });
}

/// A sample for the volume slider.
pub fn preview() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if l.is_none_or(|t| t.elapsed().as_secs_f32() > 1.8) {
        *l = Some(Instant::now());
        let Some((pcm, rate)) = with_packs(|p| p.deal("coalition-announcer-built")).and_then(decode) else { return };
        audio::with_booth(|b, out| b.put(Some(Take { pcm: pcm.into(), pos: 0.0, step: f64::from(rate / out), gain: 1.0, dip: (1.0, 0.5), level: 1.0, fall: 0.0 }), out));
    }
}
