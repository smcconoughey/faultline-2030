//! Speech: each nation's commander, and its units on the field.
//!
//! The clips are `audio/voice/<who>-<when>-<n>.ogg`, where `who` is
//! `<faction>-announcer` or `<faction>-<unit class>` and `n` counts the
//! wordings. The game plays whatever files are there, so a clip can be
//! replaced, added or left out without touching the code; without one the
//! line is not said. The words are in `tools/voices/lines.txt`;
//! `VOICE_CREDITS.md` says how they were made.
//!
//! The commander tells what has no voice on the field or decides the match.
//! These lines wait in a queue: the most urgent goes first, a line that has
//! waited past its time is dropped, and the most urgent cut in on whatever the
//! commander is saying. What the camera is on is not told.
//!
//! Units speak from where they stand, much quieter than the commander and
//! at the same time if need be. In a hard fight they speak up, and effects and
//! music give way a little to one that answers a click. One too far from the
//! view to be heard says nothing, and nobody says it in its place. They answer
//! orders, and tell what happens to them: that only into silence, at most every
//! six seconds, and in a heavy fight only losses and calls for help. News of
//! one kind gets rarer the more there is of it, until it has been quiet for a
//! while.
//!
//! Wordings are dealt from a shuffled pack, so each is heard once before any
//! comes again. The packs last from match to match.
//!
//! What may be said follows the messages on screen: your own news, and of
//! the enemy only what those messages tell. Spectators hear a few neutral
//! lines. `FL_VOICE_LOG=1` prints each line as it is spoken.

use crate::{audio, cat, prefs, soundtrack, theme, Match, MsgKind};
use faultline_core::sim::raid::Beat;
use faultline_core::{Command, Entity, EntityId, EntityKind, Faction, GameEvent, Order, TICKS_PER_SECOND};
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
    /// When some words were last heard, whoever said them.
    heard: HashMap<u32, Instant>,
    seed: u64,
}

/// The same words are not heard twice in this many seconds if there are others.
const FRESH: f32 = 60.0;

static PACKS: Mutex<Option<Packs>> = Mutex::new(None);

/// Something else every time the game runs, and nothing to do with the
/// simulation's own random numbers.
fn with_packs<R>(f: impl FnOnce(&mut Packs) -> R) -> R {
    let mut slot = PACKS.lock().unwrap_or_else(|e| e.into_inner());
    f(slot.get_or_insert_with(|| Packs {
        by_key: HashMap::new(),
        heard: HashMap::new(),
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

    /// Seconds since the words of clip `i` were heard.
    fn age(&self, i: usize) -> f32 {
        self.heard.get(&files::WORDS[i]).map_or(f32::MAX, |t| t.elapsed().as_secs_f32())
    }

    /// The next wording of `key`.
    fn deal(&mut self, key: &str) -> Option<usize> {
        let mut pack = self.by_key.remove(key).unwrap_or_default();
        if !pack.left.iter().any(|i| self.age(*i) > FRESH) {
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
        // None is fresh: the one heard longest ago, unless it is on right now.
        let oldest = || (0..pack.left.len()).max_by(|a, b| self.age(pack.left[*a]).total_cmp(&self.age(pack.left[*b])));
        let at = pack.left.iter().rposition(|i| self.age(*i) > FRESH).or_else(oldest);
        let next = at.map(|at| pack.left.remove(at)).filter(|i| self.age(*i) > 1.5);
        if let Some(i) = next {
            self.heard.insert(files::WORDS[i], Instant::now());
            pack.last = next;
        }
        self.by_key.insert(key.to_owned(), pack);
        next
    }
}

/// Where a unit's wordings for `when` are: its own clips, or for some kind of
/// building those for any.
fn key(who: &str, when: &str) -> Option<String> {
    let plain = if when.starts_with("built_") { "built" } else { when };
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
    /// How far effects and music go down under it.
    dip: (f32, f32),
    /// Level, and its fall per frame once it is cut off.
    level: f32,
    fall: f32,
}

impl Take {
    fn new(pcm: Vec<f32>, step: f32, dip: (f32, f32)) -> Self {
        Self { pcm: pcm.into(), pos: 0.0, step: f64::from(step), dip, level: 1.0, fall: 0.0 }
    }
    fn over(&self) -> bool {
        self.pos as usize + 1 >= self.pcm.len() || self.level <= 0.0
    }
    fn cut(&mut self, rate: f32) {
        self.fall = 1.0 / (0.07 * rate);
    }
    fn next(&mut self) -> f32 {
        let i = self.pos as usize;
        let f = (self.pos - i as f64) as f32;
        let s = (self.pcm[i] + (self.pcm[i + 1] - self.pcm[i]) * f) * self.level;
        self.pos += self.step;
        self.level -= self.fall;
        s
    }
}

/// A unit speaking somewhere on the field.
struct Caller {
    id: EntityId,
    take: Take,
    /// Left and right gain and low-pass, as wanted and as they are.
    want: [f32; 3],
    now: [f32; 3],
    /// The low-pass' memory.
    z: f32,
}

/// What the commander is saying and the line it cut off, and the units: two
/// at once, and one that is being cut off. [`Booth::next`] runs once per
/// output frame inside the mixer.
pub struct Booth {
    on: Option<Take>,
    off: Option<Take>,
    field: [Option<Caller>; 3],
    /// Volume wanted, and as currently ramped.
    pub level: f32,
    cur: f32,
    dip: (f32, f32),
    /// How much of the units is left under the commander.
    way: f32,
}

impl Booth {
    pub const fn new() -> Self {
        Self { on: None, off: None, field: [None, None, None], level: 0.0, cur: 0.0, dip: (1.0, 1.0), way: 1.0 }
    }

    /// Cut off the commander's line and start `next`. Returns the take no
    /// longer needed, to be freed off the audio thread.
    fn put(&mut self, next: Option<Take>, rate: f32) -> Option<Take> {
        let old = self.off.take();
        self.off = self.on.take().map(|mut t| {
            t.cut(rate);
            t
        });
        self.on = next;
        old
    }

    /// Let a unit speak. Returns a take no longer needed, as above.
    fn join(&mut self, c: Caller) -> Option<Caller> {
        let free = self.field.iter().position(|f| f.as_ref().is_none_or(|f| f.take.over()));
        self.field[free.unwrap_or(0)].replace(c)
    }

    /// Where unit `id` is heard from now.
    fn steer(&mut self, id: EntityId, want: [f32; 3]) {
        self.field.iter_mut().flatten().filter(|c| c.id == id).for_each(|c| c.want = want);
    }

    /// Cut off unit `id`, or all of them.
    fn quit(&mut self, id: Option<EntityId>, rate: f32) {
        self.field.iter_mut().flatten().filter(|c| id.is_none_or(|id| c.id == id)).for_each(|c| c.take.cut(rate));
    }

    /// The next frame of speech, left and right, and the gains it leaves
    /// effects and music. The fiercer the fight (`fury`, 0..1), the louder
    /// units have to be.
    pub fn next(&mut self, rate: f32, fury: f32) -> ([f32; 2], f32, f32) {
        self.cur += (self.level - self.cur) / (0.025 * rate);
        let mut out = 0.0;
        let mut field = [0.0; 2];
        let mut want: (f32, f32) = (1.0, 1.0);
        let mut alone = true;
        let mut under = |t: &Take| {
            if t.fall == 0.0 && self.level > 0.0 {
                want = (want.0.min(t.dip.0), want.1.min(t.dip.1));
            }
        };
        for t in [&mut self.on, &mut self.off].into_iter().flatten().filter(|t| !t.over()) {
            out += t.next();
            under(t);
            alone &= t.fall > 0.0;
        }
        for c in self.field.iter_mut().flatten().filter(|c| !c.take.over()) {
            for (now, want) in c.now.iter_mut().zip(c.want) {
                *now += (want - *now) / (0.08 * rate);
            }
            c.z += c.now[2] * (c.take.next() - c.z);
            field[0] += c.z * c.now[0];
            field[1] += c.z * c.now[1];
            under(&c.take);
        }
        let slew = |now: f32, to: f32| now + (to - now) / (if to < now { 0.07 } else { 0.45 } * rate);
        self.dip = (slew(self.dip.0, want.0), slew(self.dip.1, want.1));
        self.way = slew(self.way, if alone { 1.0 } else { 0.5 });
        // Units make way for the commander, more than any other sound out there.
        let field = field.map(|f| f * self.way * (1.0 + SHOUT * fury));
        (field.map(|f| (out + f) * self.cur), self.dip.0, self.dip.1)
    }
}

/* ---------- lines ---------- */

/// How a commander's line is treated.
struct Rule {
    /// 1 news, 2 needs attention, 3 cuts in, 4 last word.
    rank: u8,
    /// Seconds it may wait before it is stale.
    keep: f32,
    /// Shortest time between two of its [`topic`].
    gap: f32,
}

fn rule(when: &str) -> Rule {
    let (rank, keep, gap) = match when {
        "victory" | "defeat" | "over" => (4, 30.0, 0.0),
        "in_missile" | "in_hyper" | "in_bomber" | "in_drones" | "in_airborne" | "in_raid" | "in_guns" => (3, 5.0, 20.0),
        "base_attack" => (3, 6.0, 20.0),
        "super_enemy" => (3, 12.0, 5.0),
        // A night raid: at our own headquarters, then our own raiders.
        "raided" => (3, 6.0, 20.0),
        "raid_taken" => (3, 8.0, 5.0),
        "raid_locked" | "raid_paid" | "raid_got" | "raid_lost" | "raid_back" => (2, 10.0, 5.0),
        "raid_hold" => (2, 4.0, 20.0),
        "raid_home" => (1, 3.0, 5.0),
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
        "points_ours" | "points" => (1, 15.0, 5.0),
        "upkeep" => (1, 12.0, 150.0),
        // "crate", for spectators.
        _ => (1, 8.0, 300.0),
    };
    Rule { rank, keep, gap }
}

/// Whether its gap grows each time it is said.
fn tires(when: &str) -> bool {
    rule(when).rank < 2 || when.starts_with("in_") || matches!(when, "no_funds" | "no_build" | "derrick_lost" | "site_lost")
}

/// Still said with the announcer on "Warnings only".
fn warning(when: &str) -> bool {
    rule(when).rank >= 3
        || matches!(when, "raid_locked" | "raid_lost" | "ally_attack" | "hacked" | "building_lost" | "derrick_lost" | "site_lost" | "low_power" | "points_theirs" | "upkeep")
}

/// Lines about the same thing share a gap and a place in the queue.
fn topic(when: &'static str) -> &'static str {
    match when {
        "derrick_lost" | "site_lost" => "sites",
        w if w.starts_with("built_") && w != "built_super" => "built",
        w => w,
    }
}

/// What units tell unasked: how pressing it is, the shortest time between
/// two from one class, and whether it is told in a heavy fight.
fn told_by_units(when: &str) -> (u8, f32, bool) {
    match when {
        "lost" => (6, 30.0, true),
        "fire" => (5, 40.0, true),
        "charge" => (5, 8.0, true),
        "taken" => (4, 20.0, false),
        "rank" => (2, 60.0, false),
        "ready" => (1, 30.0, false),
        "low" => (0, 60.0, false),
        // "built" and its kinds.
        _ => (3, 20.0, false),
    }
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

impl Told {
    /// It comes up again: whether it has rested for long enough.
    fn due(&mut self, gap: f32, tires: bool) -> bool {
        self.tired = (self.tired - (self.asked.elapsed().as_secs_f32() - QUIET).max(0.0) / CALM).max(0.0);
        self.asked = Instant::now();
        self.said.elapsed().as_secs_f32() >= if tires { gap * GROW.powf(self.tired.min(GROW_MAX)) } else { gap }
    }
}

struct Line {
    when: &'static str,
    rank: u8,
    born: Instant,
    keep: f32,
}

/// What the commander is saying, or said last.
struct Speaking {
    rank: u8,
    until: Instant,
}

/// A unit speaking, and where it is or was last.
struct Talk {
    id: EntityId,
    at: (i32, i32),
    when: &'static str,
    until: Instant,
}

/// What a unit wants to tell.
struct Report {
    id: EntityId,
    class: &'static str,
    when: &'static str,
    key: String,
    born: Instant,
}

/// One match's worth of speech.
struct Desk {
    since: Instant,
    queue: Vec<Line>,
    now: Option<Speaking>,
    talk: Vec<Talk>,
    report: Option<Report>,
    /// By speaker (the announcer or a class of unit) and topic.
    told: HashMap<(&'static str, &'static str), Told>,
    /// When the last answer ends.
    answered: Option<Instant>,
    /// When the units now selected answered to being picked, and the order
    /// they answered last.
    hailed: Option<Instant>,
    obeyed: Option<&'static str>,
    /// When the last unit's line of any kind ends, and the last report began.
    talked: Option<Instant>,
    reported: Option<Instant>,
    sel: Vec<EntityId>,
    /// When a unit was last picked.
    picked: HashMap<EntityId, Instant>,
    /// Derricks our side held.
    held: BTreeSet<u32>,
    /// Allies whose base is being hit, and the tick of the last hit.
    allies: BTreeMap<usize, u64>,
    /// Health of units under fire when it was first noticed, and the tick.
    hurt: HashMap<EntityId, (i32, u64)>,
    super_ready: bool,
    opened: bool,
    closed: bool,
}

const COMMANDER: &str = "announcer";
/// How loud a unit right in front of the camera is next to the commander.
const UNIT: f32 = 0.5;
/// How much louder it gets in the fiercest fight.
const SHOUT: f32 = 1.0;
/// What is left of effects and music under a unit that answers a click, and
/// under one that only reports.
const ANSWER: (f32, f32) = (0.6, 0.65);
const REPORT: (f32, f32) = (1.0, 0.9);
/// A voice that comes over fainter than this, where one right in front of
/// the camera is 1, cannot be made out ([`audio::voice_at`]): it is not said.
const EARSHOT: f32 = 0.08;
/// Seconds between two reports from units, and of quiet before one.
const REPORTS: f32 = 6.0;
const BREATH: f32 = 1.0;
/// A report comes after the chime for the same thing, or soon, or not at all.
const REPORT_WAIT: (f32, f32) = (0.5, 3.0);
/// Seconds after an answer before a selection is answered again, or a further
/// order to the units that gave it.
const REST: f32 = 4.0;
/// The same from one move to the next.
const MARCH: f32 = 15.0;
/// Units that answered to being picked this short a time ago go without a word.
const HAIL: f32 = 3.0;
/// The same units picked again within this time say nothing.
const AGAIN: f32 = 40.0;

static DESK: Mutex<Option<Desk>> = Mutex::new(None);

/// The desk for match `m`, a fresh one if the match is new.
fn desk<R>(m: &Match, f: impl FnOnce(&mut Desk) -> R) -> R {
    let mut slot = DESK.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_none_or(|d| d.since != m.started) {
        *slot = Some(Desk {
            since: m.started,
            queue: Vec::new(),
            now: None,
            talk: Vec::new(),
            report: None,
            told: HashMap::new(),
            answered: None,
            hailed: None,
            obeyed: None,
            talked: None,
            reported: None,
            sel: m.sel.clone(),
            picked: HashMap::new(),
            held: BTreeSet::new(),
            allies: BTreeMap::new(),
            hurt: HashMap::new(),
            super_ready: false,
            opened: false,
            closed: false,
        });
    }
    f(slot.as_mut().unwrap())
}

/// Whose commander speaks: the player's nation's, or nobody's in particular.
/// France has none of its own.
fn announcer(m: &Match) -> String {
    let who = match m.me_player().faction {
        _ if m.spectate => "neutral",
        Faction::France => "coalition",
        f => f.key(),
    };
    format!("{who}-{COMMANDER}")
}

fn age(t: Instant) -> f32 {
    t.elapsed().as_secs_f32()
}

impl Desk {
    /// Something for the commander to say.
    fn say(&mut self, when: &'static str) {
        match prefs::get().announcer {
            _ if self.closed => return,
            0 => {}
            1 if warning(when) => {}
            _ => return,
        }
        let r = rule(when);
        if self.told.get_mut(&(COMMANDER, topic(when))).is_some_and(|t| !t.due(r.gap, tires(when))) {
            return;
        }
        if !self.queue.iter().any(|l| topic(l.when) == topic(when)) {
            self.queue.push(Line { when, rank: r.rank, born: Instant::now(), keep: r.keep });
        }
    }

    /// `who` said something about `when`: the next time it can wait longer.
    fn tell(&mut self, who: &'static str, when: &'static str) {
        let now = Instant::now();
        let t = self.told.entry((who, topic(when))).or_insert(Told { said: now, asked: now, tired: -1.0 });
        t.said = now;
        t.tired = (t.tired + 1.0).min(GROW_MAX);
    }

    /// The commander says the next wording for `when`, if there is any.
    fn speak(&mut self, m: &Match, when: &'static str, rank: u8) {
        let Some((pcm, rate, secs)) = read(m, &format!("{}-{when}", announcer(m)), "") else { return };
        self.now = Some(Speaking { rank, until: Instant::now() + Duration::from_secs_f32(secs) });
        self.tell(COMMANDER, when);
        audio::with_booth(|b, out| b.put(Some(Take::new(pcm, rate / out, (0.7, 0.5))), out));
    }

    /// Unit `id` says the next wording of `key` from where it stands, if it
    /// can be heard from there.
    fn call(&mut self, m: &Match, id: EntityId, key: &str, when: &'static str) -> bool {
        let Some(at) = m.game().entities.get(&id).map(|e| (e.x, e.z)) else { return false };
        let h = heard(m, at);
        if h.gain < EARSHOT {
            return false;
        }
        let Some((pcm, rate, secs)) = read(m, key, &format!("unit {id} at {:.2}", h.gain)) else { return false };
        let until = Instant::now() + Duration::from_secs_f32(secs);
        self.talk.push(Talk { id, at, when, until });
        self.talked = self.talked.max(Some(until));
        audio::with_booth(|b, out| {
            let want = h.mix(UNIT, out);
            b.join(Caller { id, take: Take::new(pcm, rate / out, if replies(when) { ANSWER } else { REPORT }), want, now: want, z: 0.0 })
        });
        true
    }

    fn hush(&mut self) {
        audio::with_booth(|b, out| {
            b.quit(None, out);
            b.put(None, out)
        });
    }

    /// Speak what is due.
    fn run(&mut self, m: &Match) {
        self.queue.retain(|l| age(l.born) < l.keep);
        // Give the chime that comes with most messages its moment.
        let ripe = |l: &Line| matches!(l.when, "no_funds" | "no_build") || age(l.born) > 0.25;
        let next = self
            .queue
            .iter()
            .enumerate()
            .filter(|(_, l)| ripe(l))
            .max_by(|(_, a), (_, b)| a.rank.cmp(&b.rank).then(b.born.cmp(&a.born)))
            .map(|(i, l)| (i, l.rank));
        if let Some((i, rank)) = next {
            let go = match &self.now {
                Some(s) if Instant::now() < s.until => rank >= 3 && rank > s.rank,
                // Between two lines, a breath; before news that can wait, a rest.
                Some(s) => age(s.until) > if rank < 2 { 4.0 } else { 0.3 },
                None => true,
            };
            // Whoever is answering finishes, unless it can't wait.
            let free = rank >= 3 || self.talked.is_none_or(|t| Instant::now() >= t);
            if go && free {
                let l = self.queue.remove(i);
                self.speak(m, l.when, l.rank);
            }
        }
        self.follow(m);
        let Some(r) = self.report.take_if(|r| age(r.born) > REPORT_WAIT.0) else { return };
        let since = |t: Option<Instant>| t.map_or(f32::MAX, age);
        let silent = self.now.as_ref().is_none_or(|s| age(s.until) > 0.0) && since(self.talked) > BREATH;
        if !told_by_units(r.when).2 && soundtrack::fierce(m) {
            // Nobody has time for that now.
        } else if silent && since(self.reported) > REPORTS {
            if self.call(m, r.id, &r.key, r.when) {
                self.reported = Some(Instant::now());
                self.tell(r.class, r.when);
            }
        } else if age(r.born) < REPORT_WAIT.1 {
            self.report = Some(r);
        }
    }

    /// The voices go where the units go, and the view.
    fn follow(&mut self, m: &Match) {
        let now = Instant::now();
        self.talk.retain(|t| now < t.until);
        for t in &mut self.talk {
            if let Some(e) = m.game().entities.get(&t.id) {
                t.at = (e.x, e.z);
            }
            let h = heard(m, t.at);
            audio::with_booth(|b, out| b.steer(t.id, h.mix(UNIT, out)));
        }
    }

    /// One of `ids` answers, and whoever was answering is cut short. The first
    /// order to a selection is answered at once, and the first that is more than
    /// a move; further orders, and the next selection, only after a rest. A move
    /// right after "yes?" needs no second answer.
    /// False if none of them can be heard.
    fn answer(&mut self, m: &Match, ids: &[EntityId], when: &'static str) -> bool {
        if !prefs::get().replies || self.closed {
            return false;
        }
        let Some((id, key)) = spokesman(m, ids, when) else { return false };
        let rest = match (when, self.obeyed) {
            ("move", None) if self.hailed.is_some_and(|t| age(t) < HAIL) => f32::INFINITY,
            ("move", Some("move")) => MARCH,
            ("select", _) | ("move" | "capture", Some(_)) => REST,
            (_, Some(last)) if last == when => REST,
            _ => 0.0,
        };
        if self.answered.is_some_and(|t| age(t) < rest) {
            if when == "move" {
                audio::play(audio::Sfx::Key);
            }
            return true;
        }
        self.talk.retain(|t| {
            let cut = replies(t.when) || t.id == id;
            if cut {
                audio::with_booth(|b, out| b.quit(Some(t.id), out));
            }
            !cut
        });
        if self.call(m, id, &key, when) {
            self.answered = self.talk.last().map(|t| t.until);
            (self.hailed, self.obeyed) = if when == "select" { (Some(Instant::now()), None) } else { (None, Some(when)) };
        }
        true
    }

    /// Unit `e` has something to tell. It does so in the next moment of
    /// quiet, if that comes soon and nothing more pressing does.
    fn report(&mut self, m: &Match, e: &Entity, when: &'static str) {
        if !prefs::get().replies || self.closed || heard(m, (e.x, e.z)).gain < EARSHOT {
            return;
        }
        let Some((class, key)) = lines_of(m, e, when) else { return };
        let (rank, gap, _) = told_by_units(when);
        if self.told.get_mut(&(class, topic(when))).is_some_and(|t| !t.due(gap, true)) {
            return;
        }
        if self.report.as_ref().is_none_or(|r| told_by_units(r.when).0 < rank) {
            self.report = Some(Report { id: e.id, class, when, key, born: Instant::now() });
        }
    }
}

/// Said because of a click.
fn replies(when: &str) -> bool {
    matches!(when, "select" | "move" | "capture" | "attack" | "work")
}

/// How a voice at `at` comes over in the present view.
fn heard(m: &Match, at: (i32, i32)) -> audio::Heard {
    audio::voice_at(at.0 as f32 / 1000.0 - m.cam.x, at.1 as f32 / 1000.0 - m.cam.z, m.cam.dist, m.cam.yaw)
}

/// The next wording of `key`: samples, their rate and seconds.
fn read(m: &Match, key: &str, note: &str) -> Option<(Vec<f32>, f32, f32)> {
    let i = with_packs(|p| p.deal(key))?;
    let (pcm, rate) = decode(i)?;
    let secs = pcm.len() as f32 / rate;
    if log() {
        eprintln!("voice {:7.1}s {:<34} {secs:.1}s {note}", m.seconds(), files::VOICES[i].0);
    }
    Some((pcm, rate, secs))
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
    // These have a voice of their own.
    match cat::s(d, "id") {
        "c_delta" => return "delta",
        "c_seal" => return "seal",
        "c_littlebird" => return "littlebird",
        _ => {}
    }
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

/// One of ours that can speak: not from inside a building or a transport,
/// nor a supply flight passing by.
fn talks(m: &Match, e: &Entity) -> bool {
    e.owner == m.me && e.kind == EntityKind::Unit && e.inside.is_none() && e.cargo_run.is_none()
}

/// The class of `e` and the wordings it has for `when`, if any.
fn lines_of(m: &Match, e: &Entity, when: &str) -> Option<(&'static str, String)> {
    let class = class(cat::def_of(e)?);
    Some((class, key(&format!("{}-{class}", m.me_player().faction.key()), when)?))
}

/// Who answers for `ids`, and from which wordings: of the classes that make
/// up a fair part of them by cost, the unit nearest to the middle of the
/// view. Nobody if that is out of earshot.
fn spokesman(m: &Match, ids: &[EntityId], when: &str) -> Option<(EntityId, String)> {
    let units: Vec<_> = ids
        .iter()
        .filter_map(|id| m.game().entities.get(id))
        .filter(|e| talks(m, e) && (when != "attack" || e.spec.damage > 0))
        .filter_map(|e| {
            let (class, key) = lines_of(m, e, when).or_else(|| lines_of(m, e, "move").filter(|_| when != "select"))?;
            Some((e, class, key))
        })
        .collect();
    let mut sums: HashMap<&str, i64> = HashMap::new();
    for (e, class, _) in &units {
        *sums.entry(class).or_default() += i64::from(e.spec.cost.max(1));
    }
    let most = *sums.values().max()?;
    let (gain, e, key) = units
        .into_iter()
        .filter(|(_, class, _)| sums[class] * 5 >= most)
        .map(|(e, _, key)| (heard(m, (e.x, e.z)).gain, e, key))
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    (gain >= EARSHOT).then_some((e.id, key))
}

/// Our unit nearest to `at`, `reach` metres off at most, that `fits`.
fn nearest<'a>(m: &'a Match, at: (i32, i32), reach: f32, fits: impl Fn(&Entity) -> bool) -> Option<&'a Entity> {
    let far = |e: &Entity| ((e.x - at.0) as f32).hypot((e.z - at.1) as f32) / 1000.0;
    let near = m.game().entities.values().filter(|e| talks(m, e) && far(e) <= reach && fits(e));
    near.min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The reply an order calls for, and from whom.
pub fn ask(c: &Command) -> Option<(&'static str, Vec<EntityId>)> {
    let (when, ids) = match c {
        Command::Queue { cmd } => return ask(cmd),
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
        | Command::Patrol { ids, on: true }
        | Command::Haul { ids, .. }
        | Command::Enter { ids, .. }
        | Command::Mission { ids, .. }
        | Command::Convert { ids, .. }
        | Command::Craft { ids, on: true, .. }
        | Command::Aim { ids, .. } => ("move", ids),
        // Has no wordings of its own: they say what they say to a move.
        Command::Capture { ids, .. } => ("capture", ids),
        _ => return None,
    };
    Some((when, ids.clone()))
}

/// The order went through.
pub fn ordered(m: &Match, asked: Option<(&'static str, Vec<EntityId>)>) {
    if let Some((when, ids)) = asked.filter(|_| !m.quiet && !m.spectate) {
        desk(m, |d| d.answer(m, &ids, when));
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
        "tomahawk" | "dongfeng" | "scudstrike" | "stormshadow" | "stormsalvo" | "iskander" | "kalibr" | "hwasong" | "hwasongsalvo" | "rodong"
        | "brimstone" | "harm" | "dronestrike" | "barracuda" => "in_missile",
        "mop" | "carpet" | "strike" | "paveway" => "in_bomber",
        "shahedwave" | "swarm" | "kamikazes" | "lancets" => "in_drones",
        "paradrop" | "vdvdrop" | "an2drop" | "airdrop" | "arsenal" => "in_airborne",
        "nightraid" => "in_raid",
        "barrage" | "mortars" | "firestorm" | "kn25salvo" | "tot" => "in_guns",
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

/// What an event makes one of our units say: the one it is about, or one near by.
fn field(m: &Match, ev: &GameEvent) {
    let g = m.game();
    let mine = |o: &usize| *o == m.me;
    let class_of = |e: &Entity| cat::def_of(e).map(class);
    let builder = |at: (i32, i32), d: &Value| {
        let (w, h) = cat::halves(d);
        nearest(m, at, w.max(h) + 15.0, |e| class_of(e) == Some("eng"))
    };
    let (e, when) = match ev {
        GameEvent::UnitProduced { owner, building, unit_id } if mine(owner) => {
            // The newest of its kind by the door. One that comes by air is not here yet.
            let Some(door) = g.entities.get(building).map(|b| (b.x, b.z)) else { return };
            let near = |e: &Entity| ((e.x - door.0) as f32).hypot((e.z - door.1) as f32) < 60_000.0;
            let new = g.entities.values().filter(|e| talks(m, e) && e.catalog_id.as_ref() == Some(unit_id) && near(e));
            (new.max_by_key(|e| e.id), "ready")
        }
        GameEvent::Built { owner, catalog_id, at, .. } if mine(owner) => match cat::cat().building(catalog_id) {
            Some(d) if !cat::earthwork(d) && d["role"] != "super" => (builder(*at, d), built(d)),
            _ => return,
        },
        GameEvent::Upgraded { owner, new, .. } if mine(owner) => {
            let Some((b, d)) = g.entities.get(new).and_then(|b| Some((b, cat::def_of(b)?))) else { return };
            (builder((b.x, b.z), d), "built")
        }
        GameEvent::EntityDestroyed { owner, building: false, catalog_id, at, .. } if mine(owner) => {
            // Nobody mourns a drone, and munitions are meant to be spent.
            let dead = catalog_id.as_deref().and_then(|c| cat::cat().unit(c));
            let Some(d) = dead.filter(|d| class(d) != "drone" && !matches!(cat::s(&d["w"], "type"), "kamikaze" | "charge")) else { return };
            let alike = nearest(m, *at, 25.0, |e| class_of(e) == Some(class(d)));
            (alike.or_else(|| nearest(m, *at, 25.0, |_| true)), "lost")
        }
        GameEvent::Promoted { owner, id, vet, .. } if mine(owner) && *vet >= 2 => (g.entities.get(id).filter(|e| talks(m, e)), "rank"),
        GameEvent::ChargeSet { by, .. } => (g.entities.get(by).filter(|e| talks(m, e)), "charge"),
        GameEvent::ObjectiveCaptured { id, owner } if mine(owner) => {
            let Some(o) = g.objectives.iter().find(|o| o.id == *id) else { return };
            let took = |e: &Entity| matches!(e.order, Order::Capture { objective } if objective == *id);
            (nearest(m, (o.x, o.z), o.radius as f32 / 1000.0 + 8.0, took), "taken")
        }
        _ => return,
    };
    if let Some(e) = e {
        desk(m, |d| d.report(m, e, when));
    }
}

/// Speech about an event: from the field, and from the commander on the same
/// terms as the message on screen.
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
    field(m, ev);
    let g = m.game();
    let team = m.team();
    let ally = |o: usize| g.players.get(o).is_some_and(|p| p.team == team);
    let mine = |o: usize| o == me;
    let building = |id: &str| cat::cat().building(id).filter(|d| !cat::earthwork(d) && d["role"] != "civ");
    let when = match ev {
        GameEvent::EntityDestroyed { id, owner, building: true, catalog_id, at, .. } if mine(*owner) => {
            if m.sold == Some(*id) || m.watching(*at) || catalog_id.as_deref().and_then(building).is_none() {
                return;
            }
            "building_lost"
        }
        GameEvent::Built { owner, catalog_id, .. } if building(catalog_id).is_some_and(|d| d["role"] == "super") => {
            if mine(*owner) {
                "built_super"
            } else if ally(*owner) {
                return;
            } else {
                "super_enemy"
            }
        }
        GameEvent::LowPower { owner, active: true } if mine(*owner) => "low_power",
        GameEvent::Strain { owner, .. } if mine(*owner) => "upkeep",
        GameEvent::StrategicPoints { team: t, pct } if *pct >= 80 => {
            if *t == team {
                "points_ours"
            } else {
                "points_theirs"
            }
        }
        GameEvent::Hacking { victim, .. } | GameEvent::Uplinked { victim, .. } if mine(*victim) => "hacked",
        GameEvent::Defeated { owner } if !ally(*owner) => "enemy_out",
        GameEvent::Raid { owner, beat, .. } => match beat {
            Beat::Holding { victim, .. } if mine(*victim) => "raided",
            Beat::Prisoner { victim } if mine(*victim) => "raid_taken",
            Beat::Captive { victim, .. } if mine(*victim) => "raid_locked",
            _ if !mine(*owner) => return,
            Beat::Return { .. } => "raid_back",
            Beat::Holding { .. } => "raid_hold",
            Beat::Prisoner { .. } => "raid_got",
            Beat::Captive { .. } => "raid_paid",
            Beat::Home { .. } => "raid_home",
            Beat::Lost { .. } => "raid_lost",
            _ => return,
        },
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
                let warned = cat::power(id).is_some_and(|p| p.get("dmg").is_some() || p.get("warn").is_some());
                if !warned && !g.sees_point(team, *x, *z) {
                    return;
                }
                kind
            }
        }
        GameEvent::ObjectiveCaptured { id, owner } if !mine(*owner) && !ally(*owner) => {
            if !desk(m, |d| d.held.remove(id)) {
                return;
            }
            let site = g.objectives.iter().find(|o| o.id == *id).map(|o| ((o.x, o.z), o.kind.id()));
            if let Some(((x, z), _)) = site {
                m.alert_ping(x, z, theme::hex(0xff4030));
            }
            let what = match site.map(|s| s.1) {
                Some("refinery") => "your refinery",
                Some("port") => "one of your ports",
                Some("landmark") => "one of your landmarks",
                Some("depot") => "one of your tech campuses",
                Some("heavygun") => "your heavy battery",
                Some("landpad") => "your reinforcement pad",
                Some("airhead") => "your mountain airfield",
                Some("battery") => "one of your fortress guns",
                Some("radar") => "your summit radar",
                Some("hospital") => "your alpine hospital",
                Some("armsworks") => "your tank works",
                Some("bunker") => "your command bunker",
                Some("bank") => "your gold reserve",
                Some("lockhouse") => "one of your lock houses",
                Some("mine") => "your star-metal mine",
                Some("fab") => "your chip plant",
                _ => "one of your oil derricks",
            };
            m.msg(&format!("The enemy took {what}."), MsgKind::Warn, None);
            if site.is_none_or(|s| s.1 == "derrick") {
                "derrick_lost"
            } else {
                if clips(&format!("{}-site_lost", announcer(m))).is_empty() {
                    audio::play(audio::Sfx::Alert);
                }
                "site_lost"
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
        // Heavy fire: a third of its health gone within four seconds. Badly
        // hurt: little left, and nobody has hit it for six.
        let window = 4 * u64::from(TICKS_PER_SECOND);
        let after = 6 * u64::from(TICKS_PER_SECOND);
        d.hurt.retain(|_, (_, t)| tick < *t + window);
        for e in g.entities.values().filter(|e| talks(m, e) && e.hit_at > 0) {
            if hit(e) {
                let (hp, _) = *d.hurt.entry(e.id).or_insert((e.hp, tick));
                if hp - e.hp > e.spec.hp / 3 && e.hp > 0 {
                    d.report(m, e, "fire");
                }
            } else if (e.hit_at + after..e.hit_at + after + EVERY).contains(&tick) && e.hp < e.spec.hp / 3 {
                d.report(m, e, "low");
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
            // Watching on after a defeat.
            Some(e) if m.spectate && e.can_watch => d.closed = false,
            Some(e) if !d.closed => {
                d.queue.clear();
                d.report = None;
                d.say(match e.win {
                    _ if m.spectate => "over",
                    true => "victory",
                    false => "defeat",
                });
                d.closed = true;
            }
            // A replay wound back.
            None => d.closed = false,
            _ => {}
        }
        if d.sel != m.sel {
            let fresh = m.sel.iter().any(|id| !d.sel.contains(id));
            d.sel.clone_from(&m.sel);
            if fresh && !m.spectate {
                (d.hailed, d.obeyed) = (None, None);
                let now = Instant::now();
                d.picked.retain(|_, t| now.duration_since(*t).as_secs_f32() < AGAIN);
                let again = m.sel.iter().filter(|id| d.picked.contains_key(id)).count();
                if again * 2 >= m.sel.len() || d.answer(m, &m.sel, "select") {
                    d.picked.extend(m.sel.iter().map(|id| (*id, now)));
                }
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
        let Some((pcm, rate)) = with_packs(|p| p.deal("coalition-announcer-start")).and_then(decode) else { return };
        audio::with_booth(|b, out| b.put(Some(Take::new(pcm, rate / out, (1.0, 0.5))), out));
    }
}
