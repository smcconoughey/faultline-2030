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
//! urgent goes first, a line that has waited past its time is dropped, each
//! kind has a shortest gap between two, and the most urgent cut in on
//! whatever is being said. Unit replies are not queued: they are spoken at
//! once or not at all, and quick clicking soon runs out of them.
//!
//! What may be said follows the messages on screen: your own news, and of
//! the enemy only what those messages tell. Spectators hear a few neutral
//! lines. `FL_VOICE_LOG=1` prints each line as it is spoken.

use crate::{audio, cat, prefs, theme, Match, MsgKind};
use faultline_core::{Command, Entity, EntityId, EntityKind, Game, GameEvent, TICKS_PER_SECOND};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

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
    /// Shortest time between two of its kind.
    gap: f32,
}

fn rule(when: &str) -> Rule {
    let (rank, keep, gap) = match when {
        "victory" | "defeat" | "over" => (4, 30.0, 0.0),
        "in_missile" | "in_hyper" | "in_bomber" | "in_drones" | "in_airborne" | "in_guns" => (3, 5.0, 8.0),
        "base_attack" => (3, 6.0, 24.0),
        "super_enemy" => (3, 12.0, 5.0),
        "ally_attack" => (2, 6.0, 45.0),
        "super_ready" => (2, 15.0, 5.0),
        "points_theirs" => (2, 15.0, 5.0),
        "hacked" => (2, 8.0, 25.0),
        "building_lost" => (2, 7.0, 18.0),
        "derrick_lost" => (2, 8.0, 12.0),
        "low_power" => (2, 8.0, 40.0),
        "launch" => (2, 3.0, 4.0),
        "start" => (2, 8.0, 0.0),
        // Answers to a click: at once, or not at all.
        "no_funds" | "no_build" => (2, 1.2, 9.0),
        "enemy_out" | "player_out" => (2, 15.0, 1.0),
        "unit_lost" => (1, 4.0, 25.0),
        "derrick_taken" => (1, 8.0, 10.0),
        "points_ours" | "points" => (1, 15.0, 5.0),
        "upkeep" => (1, 12.0, 75.0),
        "research" => (1, 9.0, 8.0),
        "promotion" => (1, 5.0, 35.0),
        "crate" => (1, 8.0, 30.0),
        "built" => (0, 6.0, 9.0),
        _ => (0, 4.0, 14.0),
    };
    Rule { rank, keep, gap }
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
}

/// One match's worth of speech.
struct Desk {
    since: Instant,
    queue: Vec<Line>,
    now: Option<Speaking>,
    reply: Option<Reply>,
    last: HashMap<&'static str, Instant>,
    /// The latest wordings used, newest last, by `<who>-<when>`.
    used: HashMap<String, Vec<usize>>,
    /// Replies left before the crew stops answering every click.
    breath: f32,
    breath_at: Instant,
    called: Option<Instant>,
    sel: Vec<EntityId>,
    /// Derricks our side held.
    held: BTreeSet<u32>,
    /// Health of units under fire when it was first noticed, and the tick.
    hurt: HashMap<EntityId, (i32, u64)>,
    super_ready: bool,
    sold: Option<EntityId>,
    opened: bool,
    closed: bool,
    rng: u32,
}

/// Replies a rested army has in it, and seconds to get one back.
const BREATH: f32 = 4.0;
const BREATH_BACK: f32 = 1.9;
/// What a click costs that got no answer, so that hammering the mouse
/// brings silence sooner.
const NAG: f32 = 0.4;

static DESK: Mutex<Option<Desk>> = Mutex::new(None);

/// The desk for match `m`, a fresh one if the match is new.
fn desk<R>(m: &Match, f: impl FnOnce(&mut Desk) -> R) -> R {
    let mut slot = DESK.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_none_or(|d| d.since != m.started) {
        let now = Instant::now();
        *slot = Some(Desk {
            since: m.started,
            queue: Vec::new(),
            now: None,
            reply: None,
            last: HashMap::new(),
            used: HashMap::new(),
            breath: BREATH,
            breath_at: now,
            called: None,
            sel: m.sel.clone(),
            held: BTreeSet::new(),
            hurt: HashMap::new(),
            super_ready: false,
            sold: None,
            opened: false,
            closed: false,
            rng: 0x9e37_79b9,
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
        if self.closed {
            return;
        }
        let r = rule(when);
        let now = Instant::now();
        if self.last.get(when).is_some_and(|t| now.duration_since(*t).as_secs_f32() < r.gap) {
            return;
        }
        if self.queue.iter().any(|l| l.when == when) {
            return;
        }
        self.queue.push(Line { when, rank: r.rank, born: now, keep: r.keep });
    }

    /// A wording that was not among the latest ones.
    fn pick(&mut self, key: &str) -> Option<usize> {
        let all = clips(key);
        let used = self.used.entry(key.to_owned()).or_default();
        let rest = match all.len() {
            0 | 1 => 0,
            2 | 3 => 1,
            _ => 2,
        };
        while used.len() > rest {
            used.remove(0);
        }
        let fresh: Vec<usize> = all.iter().copied().filter(|i| !used.contains(i)).collect();
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let i = *fresh.get(self.rng as usize % fresh.len().max(1))?;
        used.push(i);
        Some(i)
    }

    fn speak(&mut self, m: &Match, key: &str, when: &'static str, rank: Option<u8>) {
        let Some(i) = self.pick(key) else { return };
        let Some((pcm, rate)) = decode(i) else { return };
        let now = Instant::now();
        let secs = pcm.len() as f32 / rate;
        if log() {
            eprintln!("voice {:7.1}s {:<34} {secs:.1}s", m.seconds(), files::VOICES[i].0);
        }
        self.now = Some(Speaking { rank, when, until: now + Duration::from_secs_f32(secs) });
        let (gain, dip) = if rank.is_some() { (1.0, (0.7, 0.5)) } else { (0.75, (0.85, 0.75)) };
        audio::with_booth(|b, out| b.put(Some(Take { pcm: pcm.into(), pos: 0.0, step: f64::from(rate / out), gain, dip, level: 1.0, fall: 0.0 }), out));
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
        // Give the chime that comes with most messages its moment.
        let next = self
            .queue
            .iter()
            .enumerate()
            .filter(|(_, l)| age(l.born) > 0.25 || matches!(l.when, "no_funds" | "no_build"))
            .max_by(|(_, a), (_, b)| a.rank.cmp(&b.rank).then(b.born.cmp(&a.born)))
            .map(|(i, l)| (i, l.rank));
        if let Some((i, rank)) = next {
            let go = match &self.now {
                Some(s) if now < s.until => match s.rank {
                    Some(r) => rank >= 3 && rank > r,
                    None => rank >= 2,
                },
                // Between two lines, a breath; before routine ones, a rest.
                Some(s) => age(s.until) > if rank == 0 { 1.6 } else { 0.3 },
                None => true,
            };
            if go {
                let l = self.queue.remove(i);
                self.last.insert(l.when, now);
                self.speak(m, &format!("{}-{}", announcer(m), l.when), l.when, Some(l.rank));
                self.reply = None;
                return;
            }
        }
        if let Some(r) = self.reply.take() {
            let go = match &self.now {
                Some(s) if now < s.until => s.rank.is_none() && s.when == "select" && r.when != "select",
                _ => true,
            };
            if go {
                self.breath -= 1.0;
                self.speak(m, &format!("{}-{}", r.who, r.when), r.when, None);
            } else if age(r.born) < 0.6 {
                self.reply = Some(r);
            }
        }
    }

    /// Ask unit `who` to answer. Orders interrupt "yes?", nothing else.
    fn answer(&mut self, who: String, when: &'static str) {
        let now = Instant::now();
        self.breath = (self.breath + now.duration_since(self.breath_at).as_secs_f32() / BREATH_BACK).min(BREATH);
        self.breath_at = now;
        if self.breath < 1.0 {
            self.breath = (self.breath - NAG).max(-1.0);
            return;
        }
        if let Some(s) = self.now.as_ref().filter(|s| s.rank.is_none() && now < s.until + Duration::from_millis(400)) {
            if s.when == when || when == "select" {
                self.breath -= NAG;
                return;
            }
        }
        self.reply = Some(Reply { who, when, born: now });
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

/// Who speaks for `ids`: the class most of the money is in.
fn spokesman(g: &Game, me: usize, ids: &[EntityId], armed: bool) -> Option<String> {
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
    let (c, _) = sums.into_iter().max_by_key(|s| s.1)?;
    let f = g.players.get(me)?.faction.key();
    let who = |f: &str, c: &str| Some(format!("{f}-{c}")).filter(|w| !clips(&format!("{w}-select")).is_empty());
    who(f, c).or_else(|| who(f, "veh")).or_else(|| who("coalition", c))
}

/// The reply an order calls for, and who gives it.
pub fn ask(g: &Game, me: usize, c: &Command) -> Option<(&'static str, String)> {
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
    let who = spokesman(g, me, ids, when == "attack")?;
    let when = if clips(&format!("{who}-{when}")).is_empty() { "move" } else { when };
    Some((when, who))
}

/// The order went through.
pub fn ordered(m: &Match, asked: Option<(&'static str, String)>) {
    if let Some((when, who)) = asked.filter(|_| !m.quiet && prefs::get().replies) {
        desk(m, |d| d.answer(who, when));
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
    let building = |id: &str| cat::cat().building(id).filter(|d| d["field"].is_null() && d["mine"].is_null());
    let when = match ev {
        GameEvent::EntityDestroyed { id, owner, building: true, catalog_id, .. } if mine(*owner) => {
            let sold = desk(m, |d| d.sold == Some(*id));
            if sold || catalog_id.as_deref().and_then(building).is_none() {
                return;
            }
            "building_lost"
        }
        GameEvent::EntityDestroyed { owner, building: false, catalog_id, .. } if mine(*owner) => {
            // Munitions are meant to be spent.
            let d = catalog_id.as_deref().and_then(|c| cat::cat().unit(c));
            if d.is_none_or(|d| matches!(cat::s(&d["w"], "type"), "kamikaze" | "charge")) {
                return;
            }
            "unit_lost"
        }
        GameEvent::Sold { id, owner, .. } => {
            if mine(*owner) {
                desk(m, |d| d.sold = Some(*id));
            }
            return;
        }
        GameEvent::UnitProduced { owner, unit_id, .. } if mine(*owner) => {
            let Some(d) = cat::cat().unit(unit_id) else { return };
            match class(d) {
                "ship" => "ready_ship",
                "heli" | "jet" => "ready_air",
                "drone" if cat::s(d, "armor") == "air" => "ready_air",
                _ if cat::s(d, "mk") == "inf" => "ready_inf",
                _ => "ready_veh",
            }
        }
        GameEvent::Built { owner, catalog_id, .. } => match building(catalog_id) {
            Some(_) if mine(*owner) => "built",
            Some(d) if !ally(*owner) && d["role"] == "super" => "super_enemy",
            _ => return,
        },
        GameEvent::Upgraded { owner, .. } if mine(*owner) => "built",
        GameEvent::LowPower { owner, active: true } if mine(*owner) => "low_power",
        GameEvent::Researched { owner, .. } if mine(*owner) => "research",
        GameEvent::Promoted { owner, .. } if mine(*owner) => "promotion",
        GameEvent::Strain { owner, .. } if mine(*owner) => "upkeep",
        GameEvent::StrategicPoints { team: t, pct } if *pct >= 80 => {
            if *t == team {
                "points_ours"
            } else {
                "points_theirs"
            }
        }
        GameEvent::Hacking { victim, .. } | GameEvent::Uplinked { victim, .. } if mine(*victim) => "hacked",
        GameEvent::CrateDropped { .. } => "crate",
        GameEvent::Defeated { owner } if !ally(*owner) => "enemy_out",
        GameEvent::PowerActivated { owner, id, x, z } => {
            let Some(kind) = strike(id) else { return };
            if mine(*owner) {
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
            if mine(*owner) {
                "derrick_taken"
            } else if !ally(*owner) && desk(m, |d| d.held.remove(id)) {
                let site = g.objectives.iter().find(|o| o.id == *id).map(|o| (o.x, o.z, o.kind.id()));
                if let Some((x, z, _)) = site {
                    m.alert_ping(x, z, theme::hex(0xff4030));
                }
                let what = match site.map(|s| s.2) {
                    Some("refinery") => "your refinery",
                    Some("port") => "one of your ports",
                    Some("landmark") => "one of your landmarks",
                    Some("depot") => "one of your tech campuses",
                    _ => "one of your oil derricks",
                };
                m.msg(&format!("The enemy took {what}."), MsgKind::Warn, None);
                "derrick_lost"
            } else {
                return;
            }
        }
        _ => return,
    };
    desk(m, |d| d.say(when));
}

/// "Under attack!" went up for our own base or support units.
pub fn base_attack(m: &Match, building: bool) {
    if building {
        desk(m, |d| d.say("base_attack"));
    }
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
    let ally = g
        .entities
        .values()
        .find(|e| e.owner != me && e.kind == EntityKind::Building && hit(e) && g.players.get(e.owner).is_some_and(|p| p.team == team))
        .map(|e| (e.owner, e.x, e.z));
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
        let ally_news = ally.filter(|_| d.last.get("ally_attack").is_none_or(|t| t.elapsed().as_secs_f32() > rule("ally_attack").gap));
        if ally_news.is_some() {
            d.say("ally_attack");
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
            if bad && replies && near(e) && d.called.is_none_or(|t| t.elapsed().as_secs_f32() > 22.0) {
                if let Some(who) = spokesman(g, me, &[e.id], false) {
                    d.called = Some(Instant::now());
                    d.answer(who, "fire");
                }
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
        m.msg(&format!("{name} is ready."), MsgKind::Good, None);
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
            let fresh: Vec<EntityId> = m.sel.iter().copied().filter(|id| !d.sel.contains(id)).collect();
            d.sel.clone_from(&m.sel);
            if !fresh.is_empty() && !m.spectate && m.ended.is_none() && prefs::get().replies {
                if let Some(who) = spokesman(m.game(), m.me, &m.sel, false) {
                    d.answer(who, "select");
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
        let Some((pcm, rate)) = clips("coalition-announcer-built").first().and_then(|i| decode(*i)) else { return };
        audio::with_booth(|b, out| b.put(Some(Take { pcm: pcm.into(), pos: 0.0, step: f64::from(rate / out), gain: 1.0, dip: (1.0, 0.5), level: 1.0, fall: 0.0 }), out));
    }
}
