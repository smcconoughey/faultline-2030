//! Sound: recorded effects, loops and the music.
//!
//! Every effect is a set of takes from the repository's `audio/fx/` folder,
//! built by `tools/sfxbuild.py` from the recordings in `AUDIO_CREDITS.md`
//! and embedded by `build.rs`. Their level in the mix is baked into the
//! files. They decode on threads of their own at start, the interface first.
//!
//! The mixer runs on the audio thread and is all ours, with no allocation
//! there:
//! - three buses (effects, interface, music) under a master volume, each
//!   with its own slider in Options, smoothed so changes never zip;
//! - battle sounds are placed in stereo from the camera's point of view,
//!   fall off with distance (`(1 - d / (2 * zoom + 50))^2`) and lose their
//!   highs as they get further away;
//! - weapons and blasts have a near and a distant set of takes, crossfaded
//!   by how far off they are and how high the camera is: near ones crack,
//!   and past where they fade out the far ones still rumble;
//! - no take plays twice in a row, and each play has its own slight pitch
//!   and level, so a firefight doesn't sound like one sample on repeat;
//! - each sound has a voice cap; when it is full the quietest voice of that
//!   sound gives way to a louder newcomer (a near shot is never lost to a far
//!   one), and the per-sound repeat gap lets a much louder shot through;
//! - loops (engines, wind, surf) have one voice a kind, which
//!   `soundscape.rs` steers;
//! - the music bus plays a [`Mix`] of tracks. All but the ambient bed are cut
//!   to loop exactly, in whole bars ([`grid`]), so changes wait for a bar line
//!   and the three states of a faction's score run in step. It ducks under
//!   big explosions, gets more bass and drums the harder the fighting
//!   ([`Fight`]), and goes quiet for the stinger at the end of a match;
//! - a stereo-linked compressor with the browser's settings, then a soft
//!   ceiling, so the mix gets denser, not distorted;
//! - music and speech (`voice.rs`) join between the two, the commander in the
//!   middle and units from where they stand ([`voice_at`]).
//!
//! Gameplay code calls [`play`] / [`play_at`] (or [`on_event`] for sim
//! events); [`apply`] takes the volume settings and [`set_music`] the mix
//! (`soundtrack.rs` decides what a match wants). With no audio device the
//! game runs silent.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

mod files {
    include!(concat!(env!("OUT_DIR"), "/sounds.rs"));
}

/// Every sound the game makes (`manifest` in audio.js).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Gun,
    Auto,
    Cannon,
    Arty,
    Missile,
    Boom,
    BigBoom,
    Jet,
    Click,
    Deny,
    Built,
    Ready,
    Place,
    Cash,
    Rank,
    Medal,
    Multi,
    Alert,
    Mg,
    Sniper,
    AaGun,
    TankGun,
    Mortar,
    Rocket,
    Atgm,
    Sam,
    JetPass,
    Hit,
    ArmorHit,
    Incoming,
    Kill,
    /// A building coming down, and what falls after a blast.
    Collapse,
    Debris,
    /// A soldier hitting the ground.
    Fallen,
    /// The breech of a big gun after its shot.
    Reload,
    // The big strikes (`soundscape.rs` says which power has which).
    LaunchBallistic,
    LaunchCruise,
    CruisePass,
    BombFall,
    DroneWave,
    ImpactCruise,
    ImpactBallistic,
    ImpactHyper,
    ImpactKinetic,
    ImpactBunker,
    ImpactFire,
    // Boots on earth, rock and snow.
    StepSoft,
    StepStone,
    StepSnow,
    /// The bridge across the Golden Gate.
    Foghorn,
    /// The weight behind a heavy battery's shot; the crack is a howitzer's.
    BigGun,
    /// A radio keyed: an order taken without a word.
    Key,
    // Special operations.
    Suppressed,
    /// The barrels running out after a burst (the burst is `Loop::Minigun`).
    MinigunDown,
    RocketPod,
    ChargeBeep,
    /// What star metal and chips buy.
    RailCharge,
    RailGun,
    HeavyGun,
    Brimstone,
    RobotGun,
    RobotLock,
    ChargeBlast,
    /// One man down a rope, whirr and boots.
    Rope,
    /// A big rotor braking into a hover.
    RotorFlare,
    PowerDown,
    PowerUp,
    NightBomb,
    NightJet,
    /// A commander taken: a door falls shut.
    Locked,
    // The flight over the map before a match: a swell into the title, a tick
    // and a note for each card, and the ground splitting.
    IntroSwell,
    IntroCard1,
    IntroCard2,
    IntroCard3,
    IntroCard4,
    IntroCrack,
    /// Far off, a while after the light of it.
    Thunder,
}

impl Sfx {
    pub const ALL: [Sfx; 77] = [
        Sfx::Gun,
        Sfx::Auto,
        Sfx::Cannon,
        Sfx::Arty,
        Sfx::Missile,
        Sfx::Boom,
        Sfx::BigBoom,
        Sfx::Jet,
        Sfx::Click,
        Sfx::Deny,
        Sfx::Built,
        Sfx::Ready,
        Sfx::Place,
        Sfx::Cash,
        Sfx::Rank,
        Sfx::Medal,
        Sfx::Multi,
        Sfx::Alert,
        Sfx::Mg,
        Sfx::Sniper,
        Sfx::AaGun,
        Sfx::TankGun,
        Sfx::Mortar,
        Sfx::Rocket,
        Sfx::Atgm,
        Sfx::Sam,
        Sfx::JetPass,
        Sfx::Hit,
        Sfx::ArmorHit,
        Sfx::Incoming,
        Sfx::Kill,
        Sfx::Collapse,
        Sfx::Debris,
        Sfx::Fallen,
        Sfx::Reload,
        Sfx::LaunchBallistic,
        Sfx::LaunchCruise,
        Sfx::CruisePass,
        Sfx::BombFall,
        Sfx::DroneWave,
        Sfx::ImpactCruise,
        Sfx::ImpactBallistic,
        Sfx::ImpactHyper,
        Sfx::ImpactKinetic,
        Sfx::ImpactBunker,
        Sfx::ImpactFire,
        Sfx::StepSoft,
        Sfx::StepStone,
        Sfx::StepSnow,
        Sfx::Foghorn,
        Sfx::BigGun,
        Sfx::Key,
        Sfx::Suppressed,
        Sfx::MinigunDown,
        Sfx::RocketPod,
        Sfx::ChargeBeep,
        Sfx::RailCharge,
        Sfx::RailGun,
        Sfx::HeavyGun,
        Sfx::Brimstone,
        Sfx::RobotGun,
        Sfx::RobotLock,
        Sfx::ChargeBlast,
        Sfx::Rope,
        Sfx::RotorFlare,
        Sfx::PowerDown,
        Sfx::PowerUp,
        Sfx::NightBomb,
        Sfx::NightJet,
        Sfx::Locked,
        Sfx::IntroSwell,
        Sfx::IntroCard1,
        Sfx::IntroCard2,
        Sfx::IntroCard3,
        Sfx::IntroCard4,
        Sfx::IntroCrack,
        Sfx::Thunder,
    ];
    const N: usize = Self::ALL.len();
    fn index(self) -> usize {
        self as usize
    }
}

/// Mixer buses; each has its own volume.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bus {
    Effects = 0,
    Interface = 1,
    Music = 2,
}

/// How one sound is played.
struct Spec {
    /// Its takes are `audio/fx/<file>_<n>.ogg`.
    file: &'static str,
    /// The takes for when it is a long way off, if it has any.
    far: Option<&'static str>,
    bus: Bus,
    /// Minimum seconds between two plays.
    gap: f32,
    /// Random pitch spread per play, as a fraction (0.06 = ±6%).
    pitch: f32,
    /// Most voices of this sound at once.
    max: usize,
    /// How far it carries, next to an ordinary battle sound.
    carry: f32,
    /// Pushes the music and the loops down while it plays (explosions).
    duck: bool,
}

fn spec(s: Sfx) -> Spec {
    use Bus::*;
    const SMALL: Option<&str> = Some("far-small-arms");
    const GUNS: Option<&str> = Some("far-cannon");
    const BOOM: Option<&str> = Some("far-boom");
    const HEAVY: Option<&str> = Some("far-heavy");
    const ROCKET: Option<&str> = Some("far-rocket");
    let (file, far, gap, pitch, max, carry, duck) = match s {
        // Every class of gun has its own voice, so a fight can be read by
        // ear.
        Sfx::Gun => ("rifle", SMALL, 0.045, 0.06, 8, 1.0, false),
        Sfx::Mg => ("mg", Some("far-mg"), 0.05, 0.05, 7, 1.0, false),
        Sfx::Sniper => ("sniper", SMALL, 0.2, 0.03, 3, 1.1, false),
        Sfx::Auto => ("autocannon", Some("far-auto"), 0.055, 0.05, 6, 1.0, false),
        Sfx::AaGun => ("aa-gun", Some("far-auto"), 0.12, 0.04, 4, 1.0, false),
        Sfx::TankGun => ("tank-gun", GUNS, 0.1, 0.04, 4, 1.15, true),
        Sfx::Cannon => ("cannon", GUNS, 0.08, 0.05, 4, 1.05, true),
        Sfx::Arty => ("artillery", Some("far-artillery"), 0.1, 0.04, 4, 1.25, true),
        Sfx::Mortar => ("mortar", SMALL, 0.1, 0.05, 4, 1.0, false),
        Sfx::Rocket => ("rocket", ROCKET, 0.07, 0.06, 6, 1.1, false),
        Sfx::Atgm => ("atgm", ROCKET, 0.1, 0.05, 4, 1.0, false),
        Sfx::Sam => ("sam", ROCKET, 0.15, 0.04, 4, 1.15, false),
        Sfx::Missile => ("missile", ROCKET, 0.1, 0.05, 4, 1.2, false),
        Sfx::Boom => ("explosion", BOOM, 0.06, 0.08, 6, 1.1, true),
        Sfx::BigBoom => ("heavy-explosion", HEAVY, 0.12, 0.05, 3, 1.3, true),
        Sfx::Kill => ("vehicle-kill", BOOM, 0.15, 0.05, 4, 1.15, true),
        Sfx::Collapse => ("building-collapse", HEAVY, 0.2, 0.05, 3, 1.2, true),
        Sfx::Hit => ("hit", None, 0.05, 0.1, 5, 0.6, false),
        Sfx::ArmorHit => ("armor-hit", None, 0.1, 0.06, 4, 0.9, true),
        Sfx::Incoming => ("incoming", None, 1.0, 0.06, 3, 0.8, false),
        Sfx::Debris => ("debris", None, 0.3, 0.1, 3, 0.6, false),
        Sfx::Fallen => ("fallen", None, 0.15, 0.08, 3, 0.35, false),
        Sfx::Reload => ("reload", None, 0.25, 0.06, 2, 0.35, false),
        Sfx::Jet => ("jet", None, 0.6, 0.04, 2, 1.4, false),
        Sfx::JetPass => ("jet-pass", None, 2.5, 0.05, 2, 1.3, false),
        Sfx::LaunchBallistic => ("launch-ballistic", ROCKET, 0.4, 0.04, 2, 1.6, true),
        Sfx::LaunchCruise => ("launch-cruise", ROCKET, 0.25, 0.05, 3, 1.4, false),
        Sfx::CruisePass => ("cruise-pass", None, 0.2, 0.06, 4, 1.0, false),
        Sfx::BombFall => ("bomb-fall", None, 0.5, 0.05, 2, 1.0, false),
        Sfx::DroneWave => ("drone-wave", None, 1.0, 0.04, 2, 1.1, false),
        Sfx::ImpactCruise => ("impact-cruise", HEAVY, 0.1, 0.05, 4, 1.4, true),
        Sfx::ImpactBallistic => ("impact-ballistic", HEAVY, 0.15, 0.04, 3, 1.7, true),
        Sfx::ImpactHyper => ("impact-hyper", HEAVY, 0.15, 0.04, 4, 1.6, true),
        Sfx::ImpactKinetic => ("impact-kinetic", HEAVY, 0.15, 0.06, 4, 1.6, true),
        Sfx::ImpactBunker => ("impact-bunker", HEAVY, 0.2, 0.04, 3, 1.7, true),
        Sfx::ImpactFire => ("impact-fire", BOOM, 0.3, 0.05, 3, 1.4, true),
        Sfx::BigGun => ("heavy-explosion", HEAVY, 0.3, 0.03, 4, 2.4, true),
        Sfx::Foghorn => ("foghorn", None, 5.0, 0.03, 1, 1.5, false),
        Sfx::StepSoft => ("step-soft", None, 0.07, 0.08, 4, 0.3, false),
        Sfx::StepStone => ("step-stone", None, 0.07, 0.08, 4, 0.3, false),
        Sfx::StepSnow => ("step-snow", None, 0.07, 0.08, 4, 0.3, false),
        Sfx::Suppressed => ("suppressed", None, 0.05, 0.07, 6, 0.45, false),
        Sfx::MinigunDown => ("minigun-down", None, 0.7, 0.05, 3, 0.8, false),
        Sfx::RocketPod => ("rocket-pod", ROCKET, 0.07, 0.14, 5, 1.0, false),
        Sfx::ChargeBeep => ("charge-beep", None, 0.04, 0.0, 4, 0.4, false),
        Sfx::RailCharge => ("rail-charge", None, 0.25, 0.02, 3, 1.1, false),
        Sfx::RailGun => ("rail-gun", Some("far-rail"), 0.1, 0.03, 3, 1.9, true),
        Sfx::HeavyGun => ("tank-heavy", GUNS, 0.1, 0.04, 3, 1.4, true),
        Sfx::Brimstone => ("brimstone", ROCKET, 0.05, 0.05, 6, 1.1, false),
        Sfx::RobotGun => ("robot-gun", Some("far-auto"), 0.055, 0.05, 6, 1.0, false),
        Sfx::RobotLock => ("robot-lock", None, 1.2, 0.05, 2, 0.8, false),
        Sfx::ChargeBlast => ("charge-blast", HEAVY, 0.1, 0.04, 3, 1.4, true),
        Sfx::Rope => ("rope", None, 0.08, 0.08, 6, 0.45, false),
        Sfx::RotorFlare => ("rotor-flare", None, 2.0, 0.03, 2, 1.5, false),
        Sfx::PowerDown => ("power-down", None, 1.0, 0.03, 2, 1.3, true),
        Sfx::PowerUp => ("power-up", None, 1.0, 0.03, 2, 1.0, false),
        Sfx::NightBomb => ("night-bomb", HEAVY, 0.1, 0.05, 3, 1.6, true),
        Sfx::NightJet => ("night-jet", None, 2.0, 0.05, 2, 1.8, false),
        Sfx::Thunder => ("thunder", None, 1.5, 0.08, 3, 1.8, false),
        Sfx::Locked => ("locked", None, 2.0, 0.0, 1, 0.0, true),
        Sfx::IntroSwell => ("intro-swell", None, 1.0, 0.0, 1, 0.0, true),
        Sfx::IntroCard1 => ("intro-card1", None, 0.2, 0.0, 2, 0.0, false),
        Sfx::IntroCard2 => ("intro-card2", None, 0.2, 0.0, 2, 0.0, false),
        Sfx::IntroCard3 => ("intro-card3", None, 0.2, 0.0, 2, 0.0, false),
        Sfx::IntroCard4 => ("intro-card4", None, 0.2, 0.0, 2, 0.0, false),
        Sfx::IntroCrack => ("intro-crack", None, 1.0, 0.0, 1, 0.0, true),
        Sfx::Click => ("ui-click", None, 0.025, 0.02, 2, 0.0, false),
        Sfx::Key => ("ui-click", None, 0.3, 0.04, 1, 0.0, false),
        Sfx::Deny => ("ui-deny", None, 0.15, 0.0, 1, 0.0, false),
        Sfx::Built => ("construction", None, 3.0, 0.03, 1, 0.0, false),
        Sfx::Ready => ("ui-ready", None, 8.0, 0.03, 1, 0.0, false),
        Sfx::Place => ("placement", None, 0.1, 0.04, 2, 0.0, false),
        Sfx::Cash => ("credits", None, 0.12, 0.02, 2, 0.0, false),
        Sfx::Rank => ("rank-up", None, 5.0, 0.03, 1, 0.0, false),
        Sfx::Medal => ("medal", None, 0.6, 0.0, 1, 0.0, false),
        Sfx::Multi => ("multi", None, 0.4, 0.0, 1, 0.0, false),
        Sfx::Alert => ("alert", None, 2.0, 0.02, 1, 0.0, false),
    };
    Spec {
        file,
        far,
        bus: if carry > 0.0 { Effects } else { Interface },
        gap,
        pitch,
        max,
        carry,
        duck,
    }
}

/// The far sets, for their own voice caps and repeat gaps.
const FAR: [&str; 9] = [
    "far-rail",
    "far-small-arms",
    "far-mg",
    "far-auto",
    "far-cannon",
    "far-artillery",
    "far-rocket",
    "far-boom",
    "far-heavy",
];
const FAR_MAX: usize = 4;
const FAR_GAP: f32 = 0.11;

/// Sounds that go on for as long as there is a reason for them. One voice
/// each: twenty tanks are one louder, thicker engine.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loop {
    Tank,
    Tracks,
    Wheeled,
    Heli,
    /// Six short blades, four long ones, and two rotors in each other's air.
    LittleBird,
    BlackHawk,
    Chinook,
    /// The transports of the reinforcement pads.
    Heavy,
    Minigun,
    Jet,
    Drone,
    Ship,
    Fire,
    Works,
    Base,
    // Beds, by country and weather.
    Forest,
    Steppe,
    Desert,
    Winter,
    Tropic,
    Surf,
    Town,
    // What a front brings: a storm wind, rain, and rain on steel.
    Gale,
    Rain,
    Hull,
}

impl Loop {
    pub const ALL: [Loop; 25] = [
        Loop::Tank,
        Loop::Tracks,
        Loop::Wheeled,
        Loop::Heli,
        Loop::LittleBird,
        Loop::BlackHawk,
        Loop::Chinook,
        Loop::Heavy,
        Loop::Minigun,
        Loop::Jet,
        Loop::Drone,
        Loop::Ship,
        Loop::Fire,
        Loop::Works,
        Loop::Base,
        Loop::Forest,
        Loop::Steppe,
        Loop::Desert,
        Loop::Winter,
        Loop::Tropic,
        Loop::Surf,
        Loop::Town,
        Loop::Gale,
        Loop::Rain,
        Loop::Hull,
    ];
    pub const N: usize = Self::ALL.len();
    fn file(self) -> &'static str {
        match self {
            Loop::Tank => "loop-tank",
            Loop::Tracks => "loop-tracks",
            Loop::Wheeled => "loop-wheeled",
            Loop::Heli | Loop::Heavy => "loop-heli",
            Loop::LittleBird => "loop-littlebird",
            Loop::BlackHawk => "loop-blackhawk",
            Loop::Chinook => "loop-chinook",
            Loop::Minigun => "loop-minigun",
            Loop::Jet => "loop-jet",
            Loop::Drone => "loop-drone",
            Loop::Ship => "loop-ship",
            Loop::Fire => "loop-fire",
            Loop::Works => "loop-works",
            Loop::Base => "loop-base",
            Loop::Forest => "bed-forest",
            Loop::Steppe => "bed-steppe",
            Loop::Desert => "bed-desert",
            Loop::Winter => "bed-winter",
            Loop::Tropic => "bed-tropic",
            Loop::Surf => "bed-surf",
            Loop::Town => "bed-town",
            Loop::Gale => "bed-gale",
            Loop::Rain => "bed-rain",
            Loop::Hull => "loop-hull",
        }
    }
}

/// What one loop should be doing.
#[derive(Clone, Copy, Debug)]
pub struct Steer {
    pub gain: f32,
    /// -1..1.
    pub pan: f32,
    pub pitch: f32,
    /// How much air it comes through, 0..1.
    pub far: f32,
    /// How many are running together, 0 (one) to 1 (a crowd).
    pub crowd: f32,
}

impl Default for Steer {
    fn default() -> Self {
        Self { gain: 0.0, pan: 0.0, pitch: 1.0, far: 0.0, crowd: 0.0 }
    }
}

/// Music level at 100% on the slider (audio.js plays it at 0.24 of master;
/// the default 80% lands there).
const MUSIC_BASE: f32 = 0.38;
/// Seconds the music that was on takes to clear when a match starts or is left.
const MUSIC_CUT: f32 = 2.0;
/// Bars in a phrase: the music only calms down where one ends.
const PHRASE: i64 = 4;
/// Seconds one state of a faction's music takes to give way to the next:
/// at once on the way up, slowly on the way down.
const DROP: f32 = 0.05;
const EASE: f32 = 3.0;
/// Seconds the end of a section rings into the next when the order changes.
const RING: f32 = 0.06;
/// Seconds the music takes to make way for a stinger, and how long before
/// the stinger's end it starts to come back.
const HUSH: f32 = 0.6;
const STING_TAIL: f64 = 3.5;
/// Most music passes at once: one or two a track, and those cut loose.
const MAX_PASSES: usize = 10;
const MAX_VOICES: usize = 72;
/// Share of the effects' sub-bass taken out. A dozen blasts at once are
/// mostly that, and it would push everything else down.
const SUB: f32 = 0.6;

/// Effects as loud as this (dB) leave the music alone, and as loud as that
/// bring out all of its bass, drums and grit ([`Fight`]).
const CALM: f32 = -26.0;
const FIERCE: f32 = -13.0;
const BASS: f32 = 0.9;
const DRUMS: f32 = 1.4;
const GRIT: f32 = 0.4;
/// Share of the effects that make way in the fiercest fight.
const ROOM: f32 = 0.2;

/// The music there is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    /// The menu theme.
    Menu,
    /// The ambient bed: lobbies, and after a match that was only watched.
    Ambient,
    /// The faction's music for each state of a match. All three keep step, so
    /// one can take over from another in the middle of a phrase.
    Calm,
    Tension,
    Battle,
    /// Stingers: played once by [`sting`], never part of a [`Mix`].
    Victory,
    Defeat,
}

impl Track {
    pub const ALL: [Track; 7] = [
        Track::Menu,
        Track::Ambient,
        Track::Calm,
        Track::Tension,
        Track::Battle,
        Track::Victory,
        Track::Defeat,
    ];
    const N: usize = Self::ALL.len();
    fn index(self) -> usize {
        self as usize
    }
    fn state(self) -> bool {
        matches!(self, Track::Calm | Track::Tension | Track::Battle)
    }
}

/// How much of each track the music bus plays, 0..1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mix([f32; Track::N]);

impl Mix {
    pub fn only(t: Track) -> Self {
        Self::of(&[(t, 1.0)])
    }
    pub fn of(parts: &[(Track, f32)]) -> Self {
        let mut m = [0.0; Track::N];
        for (t, level) in parts {
            m[t.index()] = *level;
        }
        Self(m)
    }
}

/// How strong the music of a match is in a mix: 0 calm, 1 tension, 2 battle.
/// A track well under its full level does not count.
fn heat(mix: &[f32; Track::N]) -> usize {
    let on = |t: Track| mix[t.index()] > 0.7;
    if on(Track::Battle) { 2 } else { usize::from(on(Track::Tension)) }
}

/// Source frames in a bar of a piece, and the bars where a section starts
/// with everything playing: a fight comes in at one of them, and once they
/// have all been heard they follow each other in any order.
fn grid(name: &str) -> (f64, &'static [i64]) {
    match name.split('-').next() {
        Some("us") => (98_000.0, &[0, 4, 12, 32, 40, 56]),
        Some("china") => (88_200.0, &[0, 8, 28, 36, 52]),
        Some("nkorea") => (98_000.0, &[0, 8, 16, 28]),
        Some("ashfall") => (98_000.0, &[0, 8, 16, 22, 32]),
        Some("uk") => (84_000.0, &[0, 16, 36, 44, 60]),
        Some("russia") => (115_200.0, &[0, 8, 26, 34, 44]),
        _ => (98_000.0, &[0]),
    }
}

/// How one track is played.
struct Score {
    /// Level trim: the bed sits at -22 LUFS, a full battle well above it;
    /// one trim for the three states of a match keeps the steps between them.
    gain: f32,
    /// Seconds to come all the way in, and to go all the way out. The states
    /// of a match go by [`DROP`] and [`EASE`] instead.
    rise: f32,
    fall: f32,
    /// Seconds the faded end of one pass overlaps the start of the next,
    /// or `None` for a file cut to loop exactly.
    overlap: Option<f32>,
}

fn score(t: Track) -> Score {
    let (gain, rise, fall, overlap) = match t {
        Track::Menu => (0.7, 4.0, 4.0, None),
        Track::Ambient => (1.0, 8.0, 8.0, Some(2.6)),
        Track::Calm | Track::Tension | Track::Battle => (0.78, EASE, EASE, None),
        Track::Victory | Track::Defeat => (0.99, 0.0, 0.0, None),
    };
    Score {
        gain,
        rise,
        fall,
        overlap,
    }
}

/// A track's file in `audio/` or `audio/music/`, without its extension.
/// `house` is the faction whose music to play (`us`, `china`...).
fn tune_file(t: Track, house: &str) -> &'static str {
    let state = match t {
        Track::Menu => return "menu",
        Track::Ambient => return "faultline-ambient",
        Track::Victory => return "victory",
        Track::Defeat => return "defeat",
        Track::Calm => "calm",
        Track::Tension => "tension",
        Track::Battle => "battle",
    };
    let name = format!("{house}-{state}");
    files::MUSIC
        .iter()
        .find(|(n, _)| *n == name)
        .map_or("", |(n, _)| n)
}

/* ---------- decoding ---------- */

/// Decoded audio: `ch` interleaved channels at `rate`.
struct Clip {
    data: Box<[f32]>,
    ch: usize,
    rate: f32,
}

#[cfg(test)]
impl Clip {
    fn frames(&self) -> usize {
        self.data.len() / self.ch
    }
}

/// PCM WAV (8/16/24-bit integer or 32-bit float, any rate and channel count).
fn parse_wav(b: &[u8]) -> Option<Clip> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |s: &[u8], i: usize| u16::from_le_bytes([s[i], s[i + 1]]);
    let u32_at = |s: &[u8], i: usize| u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]]);
    let (mut fmt, mut data) = (None, None);
    let mut i = 12;
    while i + 8 <= b.len() {
        let n = u32_at(b, i + 4) as usize;
        let body = &b[i + 8..(i + 8).saturating_add(n).min(b.len())];
        match &b[i..i + 4] {
            b"fmt " => fmt = Some(body),
            b"data" => data = Some(body),
            _ => {}
        }
        i = i.saturating_add(8 + n + (n & 1));
    }
    let (f, d) = (fmt?, data?);
    if f.len() < 16 {
        return None;
    }
    let mut tag = u16_at(f, 0);
    let ch = usize::from(u16_at(f, 2)).max(1);
    let rate = u32_at(f, 4) as f32;
    let bits = u16_at(f, 14);
    if tag == 0xfffe && f.len() >= 26 {
        tag = u16_at(f, 24); // WAVE_FORMAT_EXTENSIBLE: sub-format
    }
    let samples: Vec<f32> = match (tag, bits) {
        (1, 8) => d.iter().map(|&v| (v as f32 - 128.0) / 128.0).collect(),
        (1, 16) => d
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect(),
        (1, 24) => d
            .chunks_exact(3)
            .map(|c| (i32::from_le_bytes([0, c[0], c[1], c[2]]) >> 8) as f32 / 8_388_608.0)
            .collect(),
        (3, 32) => d
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        _ => return None,
    };
    if samples.len() < ch || !(4000.0..=384_000.0).contains(&rate) {
        return None;
    }
    let whole = samples.len() / ch * ch;
    let mut data = samples;
    data.truncate(whole);
    Some(Clip {
        data: data.into_boxed_slice(),
        ch,
        rate,
    })
}

/// A decoded effect. 16-bit, like the music, to keep the bank small.
struct Take {
    pcm: Box<[i16]>,
    ch: usize,
    rate: f32,
}

impl Take {
    fn frames(&self) -> usize {
        self.pcm.len() / self.ch
    }
}

/// The takes called `<name>_<n>`, as a range of [`files::EFFECTS`].
fn takes(name: &str) -> std::ops::Range<usize> {
    let is = |(n, _): &&(&str, &[u8])| n.rsplit_once('_').is_some_and(|(a, _)| a == name);
    let first = files::EFFECTS.iter().position(|e| is(&e)).unwrap_or(0);
    first..first + files::EFFECTS.iter().filter(is).count()
}

/// Every effect, filled in as they decode.
struct Bank {
    takes: Vec<OnceLock<Arc<Take>>>,
    near: Vec<std::ops::Range<usize>>,
    far: Vec<std::ops::Range<usize>>,
    loops: Vec<usize>,
}

impl Bank {
    fn new() -> Self {
        Self {
            takes: files::EFFECTS.iter().map(|_| OnceLock::new()).collect(),
            near: Sfx::ALL.iter().map(|s| takes(spec(*s).file)).collect(),
            far: FAR.iter().map(|f| takes(f)).collect(),
            loops: Loop::ALL.iter().map(|l| takes(l.file()).start).collect(),
        }
    }
    /// Decode take `i` if nobody has.
    fn load(&self, i: usize) {
        if self.takes[i].get().is_none() {
            let (name, b) = files::EFFECTS[i];
            if let Some(t) = ogg_tune("", crate::tour::asset(&format!("fx/{name}.ogg"), b)) {
                let _ = self.takes[i].set(Arc::new(Take { pcm: t.pcm, ch: t.ch, rate: t.rate }));
            }
        }
    }
    /// The order to decode in: the interface, the guns, then the rest.
    fn order(&self) -> Vec<usize> {
        let ui = Sfx::ALL.iter().filter(|s| spec(**s).bus == Bus::Interface);
        let mut v: Vec<usize> = ui.flat_map(|s| self.near[s.index()].clone()).collect();
        for r in self.near.iter().chain(&self.far) {
            v.extend(r.clone().filter(|i| !v.contains(i)).collect::<Vec<_>>());
        }
        v.extend((0..self.takes.len()).filter(|i| !v.contains(i)).collect::<Vec<_>>());
        v
    }
    /// A random one of `set`, other than the last it gave.
    fn pick(&self, set: &std::ops::Range<usize>, last: &mut u8, r: f32) -> Option<&Arc<Take>> {
        let n = set.len();
        let mut k = ((r * n as f32) as usize).min(n.checked_sub(1)?);
        if n > 1 && k + 1 == usize::from(*last) {
            k = (k + 1) % n;
        }
        *last = k as u8 + 1;
        self.takes[set.start + k].get()
    }
}

/// Decoded music. Kept as 16-bit samples: a three-minute theme is 30 MB
/// this way and twice that as floats.
struct Tune {
    pcm: Box<[i16]>,
    ch: usize,
    rate: f32,
    /// See [`grid`].
    bar: f64,
    cues: &'static [i64],
}

impl Tune {
    fn frames(&self) -> usize {
        self.pcm.len() / self.ch
    }
    #[cfg(test)]
    fn seconds(&self) -> f32 {
        self.frames() as f32 / self.rate
    }
    /// Channel `c` of frame `i`. Past either end a looping tune wraps
    /// round; any other is silent there.
    fn at(&self, i: isize, c: usize, wrap: bool) -> f32 {
        let n = self.frames() as isize;
        let i = if wrap {
            i.rem_euclid(n)
        } else if (0..n).contains(&i) {
            i
        } else {
            return 0.0;
        };
        f32::from(self.pcm[i as usize * self.ch + c.min(self.ch - 1)]) / 32768.0
    }
}

/// Ogg Vorbis, whole or not at all: a theme that came out short would
/// click every time it looped.
fn ogg_tune(name: &str, b: &[u8]) -> Option<Tune> {
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(b)).ok()?;
    let ch = usize::from(r.ident_hdr.audio_channels);
    let rate = r.ident_hdr.audio_sample_rate as f32;
    let mut pcm: Vec<i16> = Vec::new();
    while let Some(packet) = r.read_dec_packet_itl().ok()? {
        pcm.extend_from_slice(&packet);
    }
    // The last page says how many frames there are; the decoder can leave
    // the padding of the last packet on, which would put a loop out of step.
    let page = b.windows(4).rposition(|w| w == b"OggS")?;
    let frames = u64::from_le_bytes(b.get(page + 6..page + 14)?.try_into().ok()?);
    pcm.truncate(usize::try_from(frames).ok()?.saturating_mul(ch));
    if ch == 0 || pcm.len() < ch || !(4000.0..=384_000.0).contains(&rate) {
        return None;
    }
    pcm.truncate(pcm.len() / ch * ch);
    let (bar, cues) = grid(name);
    Some(Tune {
        pcm: pcm.into_boxed_slice(),
        ch,
        rate,
        bar,
        cues,
    })
}

fn load_tune(name: &str) -> Option<Arc<Tune>> {
    let (_, b) = files::MUSIC.iter().find(|(n, _)| *n == name)?;
    ogg_tune(name, crate::tour::asset(&format!("{name}.ogg"), b)).map(Arc::new)
}

/// Decodes what the mixer has been told to have ready, on a thread of its
/// own, and frees what it no longer needs: a theme is 15 to 30 MB decoded,
/// so only the current scene's music is in memory. It holds on to a tune
/// until the last pass of it is over, so the audio thread never frees one.
fn librarian(mixer: Arc<Mutex<Mixer>>, orders: std::sync::mpsc::Receiver<[&'static str; Track::N]>) {
    use std::sync::mpsc::RecvTimeoutError;
    let mut want = [""; Track::N];
    let mut have: [Option<(&'static str, Arc<Tune>)>; Track::N] = Default::default();
    let mut old: Vec<Arc<Tune>> = Vec::new();
    loop {
        // While there is something to decode only look; otherwise wait.
        let next = Track::ALL.map(Track::index).into_iter().find(|&i| {
            !want[i].is_empty() && have[i].as_ref().is_none_or(|(n, _)| *n != want[i])
        });
        let wait = if next.is_some() { 0 } else if old.is_empty() { 3_600_000 } else { 1000 };
        match orders.recv_timeout(std::time::Duration::from_millis(wait)) {
            Ok(w) => {
                want = w;
                for (h, w) in have.iter_mut().zip(want) {
                    if h.as_ref().is_some_and(|(n, _)| *n != w) {
                        old.extend(h.take().map(|(_, t)| t));
                    }
                }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        old.retain(|t| Arc::strong_count(t) > 1);
        let Some(i) = next else { continue };
        let Some(tune) = load_tune(want[i]) else {
            want[i] = "";
            continue;
        };
        if let Ok(mut m) = mixer.lock() {
            if m.names[i] == want[i] {
                m.tunes[i] = Some(tune.clone());
            }
        }
        have[i] = Some((want[i], tune));
    }
}

/* ---------- mixer (audio thread) ---------- */

/// Catmull-Rom (cubic Hermite) between `y1` and `y2`, `t` of the way.
fn cubic(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let a = -0.5 * y0 + 1.5 * y1 - 1.5 * y2 + 0.5 * y3;
    let b = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c = -0.5 * y0 + 0.5 * y2;
    ((a * t + b) * t + c) * t + y1
}

/// One pass of a track on the music bus.
#[derive(Clone)]
struct Pass {
    tune: Arc<Tune>,
    track: Track,
    /// Read position in source frames, and its move per output frame.
    pos: f64,
    step: f64,
    gain: f32,
    /// A tune cut to loop wraps at its end instead of stopping.
    wrap: bool,
    /// A pass plays at its track's level until it is cut loose. Then this
    /// is its own level, and that level's fall per output frame.
    loose: Option<(f32, f32)>,
}

impl Pass {
    fn done(&self) -> bool {
        self.loose.is_some_and(|(level, _)| level <= 0.0)
            || (!self.wrap && self.pos >= self.tune.frames() as f64)
    }
    fn read(&self, c: usize) -> f32 {
        let i = self.pos.floor() as isize;
        let t = (self.pos - i as f64) as f32;
        let at = |k: isize| self.tune.at(k, c, self.wrap);
        cubic(at(i - 1), at(i), at(i + 1), at(i + 2), t)
    }
}

struct Voice {
    take: Arc<Take>,
    /// Read position in source frames, and how far it moves per output
    /// frame (source rate / device rate × pitch). Below 0 it is yet to start.
    pos: f64,
    step: f64,
    gain: f32,
    /// Left and right gains (equal-power pan; 1, 1 in the centre).
    gl: f32,
    gr: f32,
    /// One-pole low-pass coefficient (1 = open) and its state.
    lp: f32,
    z: [f32; 2],
    sfx: u8,
    bus: Bus,
}

impl Voice {
    /// What is left of it, for voice stealing.
    fn loudness(&self) -> f32 {
        let left = 1.0 - (self.pos as f32 / self.take.frames().max(1) as f32);
        self.gain * self.gl.max(self.gr) * left.max(0.0)
    }
    fn done(&self) -> bool {
        self.pos >= self.take.frames() as f64
    }
    /// Catmull-Rom (cubic Hermite) read of channel `c` at the position.
    fn read(&self, c: usize) -> f32 {
        let d = &self.take.pcm;
        let ch = self.take.ch;
        let n = self.take.frames() as isize;
        let i = self.pos.floor() as isize;
        let t = (self.pos - i as f64) as f32;
        let at = |k: isize| {
            if (0..n).contains(&k) {
                f32::from(d[k as usize * ch + c]) / 32768.0
            } else {
                0.0
            }
        };
        cubic(at(i - 1), at(i), at(i + 1), at(i + 2), t)
    }
}

/// One [`Loop`]: glides to what it was last told, and wraps round. The
/// files are cut to loop exactly.
#[derive(Default)]
struct Drone {
    take: Option<Arc<Take>>,
    want: Steer,
    pos: f64,
    /// How far the second head has fallen behind half a turn.
    lag: f64,
    pitch: f32,
    /// Left and right gain, and the second head's (see `crowd`).
    g: [f32; 2],
    twin: f32,
    lp: f32,
    z: [f32; 2],
}

impl Drone {
    fn read(t: &Take, pos: f64, c: usize) -> f32 {
        let n = t.frames();
        let i = pos as usize;
        let at = |k: usize| f32::from(t.pcm[(k % n) * t.ch + c.min(t.ch - 1)]) / 32768.0;
        cubic(at(i + n - 1), at(i), at(i + 1), at(i + 2), (pos - i as f64) as f32)
    }
    fn mix(&mut self, buf: &mut [[[f32; 2]; 3]], rate: f32, awake: bool, duck: f32) {
        let Some(t) = &self.take else { return };
        let w = self.want;
        let gain = if awake { w.gain * (1.0 - 0.45 * duck.min(1.0)) } else { 0.0 };
        let still = self.g[0].max(self.g[1]) < 1e-4;
        if gain < 1e-4 && still {
            return;
        }
        let secs = buf.len() as f32 / rate;
        let near = |tau: f32| 1.0 - (-secs / tau).exp();
        let cutoff = 1.0 - (-std::f32::consts::TAU * air(w.far) / rate).exp();
        if still {
            (self.pitch, self.lp, self.twin) = (w.pitch, cutoff, w.crowd);
        }
        self.pitch += (w.pitch - self.pitch) * near(0.35);
        self.lp += (cutoff - self.lp) * near(0.2);
        self.twin += (w.crowd - self.twin) * near(0.5);
        let (l, r) = sides(w.pan);
        let k = 1.0 - (-1.0 / (0.18 * rate)).exp();
        let n = t.frames() as f64;
        let step = f64::from(t.rate / rate * self.pitch);
        let level = 1.0 / (1.0 + self.twin * self.twin).sqrt();
        for f in buf.iter_mut() {
            self.g[0] += k * (gain * l - self.g[0]);
            self.g[1] += k * (gain * r - self.g[1]);
            for c in 0..2 {
                let mut v = Self::read(t, self.pos, c);
                if self.twin > 0.02 {
                    // The rest of the crowd: the same loop half way round,
                    // sides swapped, and a little slower, so the two do not
                    // make one short pattern.
                    v = (v + self.twin * Self::read(t, (self.pos + n * 1.5 - self.lag) % n, 1 - c)) * level;
                }
                self.z[c] += self.lp * (v - self.z[c]);
                f[Bus::Effects as usize][c] += self.z[c] * self.g[c];
            }
            self.pos = (self.pos + step) % n;
            self.lag = (self.lag + step * 0.04) % n;
        }
    }
}

/// How hard the fighting sounds, and what it does to the music: the harder,
/// the more bass and drums it gets, so it is still there under forty guns.
/// The tune in the middle, where voices and shots are, stays as it is.
#[derive(Default)]
struct Fight {
    /// Loudness of the effects of late (mean square), and 0 calm to 1 fierce.
    power: f32,
    fury: f32,
    /// Two low-pass stages for the bass, two for what its grit is freed of.
    low: [[f32; 2]; 2],
    soft: [[f32; 2]; 2],
    /// The band above the bass, followed quickly and slowly.
    fast: f32,
    slow: f32,
}

impl Fight {
    fn hear(&mut self, fx: [f32; 2], rate: f32) {
        self.power += ((fx[0] * fx[0] + fx[1] * fx[1]) / 2.0 - self.power) / (0.3 * rate);
        let want = ((10.0 * (self.power + 1e-9).log10() - CALM) / (FIERCE - CALM)).clamp(0.0, 1.0);
        self.fury += (want - self.fury) / (if want > self.fury { 1.2 } else { 4.0 } * rate);
    }

    /// The music for this frame; `duck` is how far loud blasts push it down,
    /// and `k` the low-passes' coefficients.
    fn score(&mut self, m: [f32; 2], duck: f32, [kl, ks]: [f32; 2], rate: f32) -> [f32; 2] {
        for c in 0..2 {
            self.low[0][c] += kl * (m[c] - self.low[0][c]);
            self.low[1][c] += kl * (self.low[0][c] - self.low[1][c]);
        }
        let low = self.low[1];
        let top = [m[0] - low[0], m[1] - low[1]];
        let e = top[0].abs() + top[1].abs();
        self.fast += (e - self.fast) / (if e > self.fast { 0.0015 } else { 0.05 } * rate);
        self.slow += (e - self.slow) / (0.12 * rate);
        let hit = (self.fast / (self.slow + 1e-4) - 1.2).clamp(0.0, 1.0);
        let f = self.fury;
        let duck = 1.0 - 0.5 * duck.min(1.0) * (1.0 - 0.8 * f);
        [0, 1].map(|c| {
            // Overtones, for speakers too small for the bass itself.
            let d = (4.0 * low[c] + 0.3).tanh() - 0.291_3;
            self.soft[0][c] += ks * (d - self.soft[0][c]);
            self.soft[1][c] += ks * (self.soft[0][c] - self.soft[1][c]);
            let grit = d - self.soft[1][c];
            top[c] * duck * (1.0 + DRUMS * f * hit) + low[c] * (1.0 + BASS * f) + grit * GRIT * f
        })
    }
}

struct Mixer {
    rate: f32,
    voices: Vec<Voice>,
    loops: [Drone; Loop::N],
    /// Seconds since anyone last steered the loops: they fade out when the
    /// match goes away.
    idle: f32,
    /// Per output frame, per bus, stereo; sized once.
    scratch: Vec<[[f32; 2]; 3]>,
    /// Bus gains wanted (master × bus × focus) and as currently ramped.
    target: [f32; 3],
    cur: [f32; 3],
    /// Music duck amount, 0..1.
    duck: f32,
    /// The effects bus' sub-bass, which is held back (see [`SUB`]).
    sub: [f32; 2],
    fight: Fight,
    /// Compressor gain reduction, dB.
    env: f32,
    /// The files the scene needs, and their music once it has decoded.
    names: [&'static str; Track::N],
    tunes: [Option<Arc<Tune>>; Track::N],
    /// How much of each track is wanted, how much it is headed for (what was
    /// wanted at the last bar line), and how much of it is on.
    want: [f32; Track::N],
    aim: [f32; Track::N],
    /// Seconds the states of a match take to change places.
    turn: f32,
    /// The bar the section playing starts at, how many there have been, and
    /// the dice for the order.
    cue: i64,
    sections: usize,
    rng: u32,
    level: [f32; Track::N],
    /// The bus is just back on: what starts now starts at its level.
    resumed: bool,
    passes: Vec<Pass>,
    /// The bar the music is in; a new scene does not wait for the next.
    bar: Option<i64>,
    /// The stinger playing, and how open the rest of the music is under it.
    sting: Option<Pass>,
    open: f32,
    /// Speech, over all of it.
    booth: crate::voice::Booth,
}

impl Mixer {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            voices: Vec::with_capacity(MAX_VOICES + 4),
            loops: Default::default(),
            idle: 1e9,
            scratch: vec![[[0.0; 2]; 3]; 4096],
            target: [0.0; 3],
            cur: [0.0; 3],
            duck: 0.0,
            sub: [0.0; 2],
            fight: Fight::default(),
            env: 0.0,
            names: [""; Track::N],
            tunes: Default::default(),
            want: [0.0; Track::N],
            aim: [0.0; Track::N],
            turn: EASE,
            cue: -1,
            sections: 0,
            rng: 0x2545_f491,
            level: [0.0; Track::N],
            resumed: false,
            passes: Vec::with_capacity(MAX_PASSES + 1),
            bar: None,
            sting: None,
            open: 1.0,
            booth: crate::voice::Booth::new(),
        }
    }

    /// The pass the bar lines are read from: a faction's music first, then
    /// any other track on the grid.
    fn lead(&self) -> Option<&Pass> {
        let on = |p: &&Pass| p.loose.is_none() && p.wrap;
        let mut grid = self.passes.iter().filter(on);
        let first = grid.next()?;
        Some(if first.track.state() { first } else { grid.find(|p| p.track.state()).unwrap_or(first) })
    }

    /// Keep the music going. A change in what is wanted takes effect at the
    /// next bar line, or at the end of the phrase if it is for less. A track
    /// then comes in, the states of a match in step with each other and
    /// anything else from its top, and one that is no longer wanted goes out
    /// and stops. A fight cuts in at the start of a section. A new pass of
    /// the bed starts while the last one fades; the rest wrap round by
    /// themselves. It all stops when the bus is off, and starts from the top
    /// when it comes back.
    fn tend_music(&mut self) {
        let m = Bus::Music as usize;
        if self.target[m] <= 1e-4 {
            if self.cur[m] <= 1e-4 {
                self.passes.clear();
                self.sting = None;
                self.open = 1.0;
                self.level = [0.0; Track::N];
                self.resumed = true;
            }
            return;
        }
        // Under a stinger the rest falls silent, then starts over.
        if let Some(s) = &self.sting {
            if self.open <= 0.0 {
                self.passes.clear();
                self.level = [0.0; Track::N];
            }
            let left = (s.tune.frames() as f64 - s.pos) / f64::from(s.tune.rate);
            if left > STING_TAIL {
                return;
            }
        }
        if self.passes.is_empty() {
            self.open = 1.0;
        }
        let bar = self.lead().map(|p| (p.pos / p.tune.bar) as i64);
        let loaded = (0..Track::N).all(|i| self.want[i] <= 0.0 || self.tunes[i].is_some());
        if bar.is_none() {
            self.aim = self.want;
            self.turn = EASE;
            (self.cue, self.sections) = (-1, 0);
        } else if bar != self.bar && loaded && self.aim != self.want {
            let up = heat(&self.want) > heat(&self.aim);
            if up || bar.is_some_and(|b| b % PHRASE == 0) {
                self.aim = self.want;
                self.turn = if up { DROP } else { EASE };
            }
        }
        let new = bar.filter(|_| bar != self.bar);
        self.bar = bar;
        if let Some(b) = new {
            self.wander(b);
        }
        for t in Track::ALL {
            let i = t.index();
            let live = |p: &Pass| p.track == t && p.loose.is_none();
            if self.aim[i] <= 0.0 {
                if self.level[i] <= 0.0 {
                    self.passes.retain(|p| !live(p));
                }
                continue;
            }
            let on = self.passes.iter().any(live);
            let fresh = match score(t).overlap {
                Some(secs) => self.passes.iter().any(|p| {
                    live(p) && p.tune.frames() as f64 - p.pos > f64::from(secs * p.tune.rate)
                }),
                None => on,
            };
            if fresh {
                continue;
            }
            // A theme still decoding: what else is on carries on meanwhile.
            let Some(tune) = self.tunes[i].clone() else {
                continue;
            };
            if !on {
                let at_once = self.resumed || t.state() && self.turn == DROP;
                self.level[i] = if at_once { self.aim[i] } else { 0.0 };
            }
            self.start_pass(t, tune);
        }
        self.resumed = false;
    }

    /// The section to go to at bar `b`: the next one, or any but the last
    /// once they have all been played.
    fn section(&mut self, tune: &Tune, b: i64) -> i64 {
        let c = tune.cues;
        let next = c.iter().position(|c| *c >= b).unwrap_or(0);
        let i = if self.sections < c.len() {
            next
        } else {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            (next + self.rng as usize % (c.len() - 1).max(1)) % c.len()
        };
        self.sections += 1;
        self.cue = c[i];
        c[i]
    }

    /// Where a section ends another may follow than the one written there.
    fn wander(&mut self, b: i64) {
        let on = |p: &Pass| p.track.state() && p.loose.is_none();
        let Some(i) = self.passes.iter().position(on) else {
            return;
        };
        let (tune, t) = (self.passes[i].tune.clone(), self.passes[i].track.index());
        let steady = self.aim[t] == self.level[t] && self.passes.iter().filter(|p| on(p)).count() == 1;
        if !steady || b == self.cue || !tune.cues.contains(&b) {
            return;
        }
        let to = self.section(&tune, b);
        if to != b && self.passes.len() < MAX_PASSES {
            let mut end = self.passes[i].clone();
            end.loose = Some((self.level[t] * self.open, 1.0 / (RING * self.rate)));
            self.passes.push(end);
            self.passes[i].pos = to as f64 * tune.bar;
            self.bar = Some(to);
        }
    }

    fn start_pass(&mut self, track: Track, tune: Arc<Tune>) {
        let s = score(track);
        let pos = match self.lead().map(|p| p.pos) {
            Some(p) if track.state() && self.turn == DROP => {
                let b = (p / tune.bar) as i64;
                self.section(&tune, b) as f64 * tune.bar
            }
            Some(p) if s.overlap.is_none() => {
                if track.state() { p % tune.frames() as f64 } else { p % tune.bar }
            }
            _ => 0.0,
        };
        if self.passes.len() >= MAX_PASSES {
            // Only when matches start several times a second.
            let Some(i) = self.passes.iter().position(|p| p.loose.is_some()) else {
                return;
            };
            self.passes.swap_remove(i);
        }
        self.passes.push(Pass {
            step: f64::from(tune.rate) / f64::from(self.rate),
            tune,
            track,
            pos,
            gain: s.gain,
            wrap: s.overlap.is_none(),
            loose: None,
        });
    }

    /// A new scene: what is on clears quickly, and what is wanted now comes
    /// in from the top.
    fn cut_music(&mut self) {
        let fall = 1.0 / (MUSIC_CUT * self.rate);
        for p in &mut self.passes {
            if p.loose.is_none() {
                p.loose = Some((self.level[p.track.index()] * self.open, fall));
            }
        }
        if let Some(mut p) = self.sting.take() {
            p.loose = Some((1.0, fall));
            self.passes.push(p);
        }
        self.level = [0.0; Track::N];
        self.open = 1.0;
        self.bar = None;
    }

    /// Whether the music is making way for a stinger.
    fn hushing(&self) -> bool {
        self.sting.as_ref().is_some_and(|s| {
            s.tune.frames() as f64 - s.pos > STING_TAIL * f64::from(s.tune.rate)
        })
    }

    /// Play a stinger over the music, which makes way for it.
    fn sting(&mut self, track: Track) {
        let Some(tune) = self.tunes[track.index()].clone() else {
            return;
        };
        self.sting = Some(Pass {
            step: f64::from(tune.rate) / f64::from(self.rate),
            tune,
            track,
            pos: 0.0,
            gain: score(track).gain,
            wrap: false,
            loose: None,
        });
    }

    fn add(&mut self, v: Voice, max_same: usize) {
        let same = self.voices.iter().filter(|o| o.sfx == v.sfx).count();
        let full = same >= max_same || self.voices.len() >= MAX_VOICES;
        if full {
            let pool = |o: &&Voice| same < max_same || o.sfx == v.sfx;
            let quietest = self
                .voices
                .iter()
                .enumerate()
                .filter(|(_, o)| pool(o))
                .min_by(|a, b| a.1.loudness().total_cmp(&b.1.loudness()))
                .map(|(i, o)| (i, o.loudness()));
            match quietest {
                Some((i, l)) if l < v.loudness() => self.voices[i] = v,
                _ => {}
            }
        } else {
            self.voices.push(v);
        }
    }

    /// Mix the next stereo frames into `out`, in blocks that end at the bar
    /// lines of the music: what starts on one is on time.
    fn process(&mut self, mut out: &mut [[f32; 2]]) {
        while !out.is_empty() {
            let line = self.lead().map_or(out.len(), |p| ((p.tune.bar - p.pos % p.tune.bar) / p.step).ceil() as usize);
            let (block, rest) = out.split_at_mut(line.clamp(1, out.len()));
            self.block(block);
            out = rest;
        }
    }

    fn block(&mut self, out: &mut [[f32; 2]]) {
        self.tend_music();
        let n = out.len();
        if self.scratch.len() < n {
            // Only if the device asks for a bigger block than we planned for.
            self.scratch.resize(n, [[0.0; 2]; 3]);
        }
        let hushing = self.hushing();
        let buf = &mut self.scratch[..n];
        buf.fill([[0.0; 2]; 3]);
        for v in &mut self.voices {
            let b = v.bus as usize;
            for f in buf.iter_mut() {
                if v.done() {
                    break;
                }
                let (l, r) = if v.take.ch == 1 {
                    let s = v.read(0) * v.gain;
                    (s * v.gl, s * v.gr)
                } else {
                    (v.read(0) * v.gain * v.gl, v.read(1) * v.gain * v.gr)
                };
                let (l, r) = if v.lp < 1.0 {
                    v.z[0] += v.lp * (l - v.z[0]);
                    v.z[1] += v.lp * (r - v.z[1]);
                    (v.z[0], v.z[1])
                } else {
                    (l, r)
                };
                f[b][0] += l;
                f[b][1] += r;
                v.pos += v.step;
            }
        }
        self.voices.retain(|v| !v.done());
        self.idle += n as f32 / self.rate;
        let awake = self.idle < 0.5;
        for l in &mut self.loops {
            l.mix(buf, self.rate, awake, self.duck);
        }
        let music = Bus::Music as usize;
        let (from, aim, rate, turn) = (self.level, self.aim, self.rate, self.turn);
        // A track's level `k` frames into this block.
        let slew = Track::ALL.map(|t| {
            let s = score(t);
            let (rise, fall) = if t.state() { (turn, turn) } else { (s.rise.max(0.01), s.fall.max(0.01)) };
            (1.0 / (rise * rate), 1.0 / (fall * rate))
        });
        let level_at = |i: usize, k: usize| {
            if aim[i] > from[i] {
                (from[i] + slew[i].0 * k as f32).min(aim[i])
            } else {
                (from[i] - slew[i].1 * k as f32).max(aim[i])
            }
        };
        // How far a stinger still lets the rest through.
        let shut = if hushing { 1.0 / (HUSH * rate) } else { 0.0 };
        let open = self.open;
        let mut live = [false; Track::N];
        for p in &mut self.passes {
            let i = p.track.index();
            live[i] |= p.loose.is_none();
            let len = p.tune.frames() as f64;
            for (k, f) in buf.iter_mut().enumerate() {
                if p.done() {
                    break;
                }
                let level = match &mut p.loose {
                    Some((level, fall)) => {
                        *level -= *fall;
                        level.max(0.0)
                    }
                    None => level_at(i, k) * (open - shut * k as f32).max(0.0),
                };
                let g = p.gain * level;
                let l = p.read(0) * g;
                let r = if p.tune.ch > 1 { p.read(1) * g } else { l };
                f[music][0] += l;
                f[music][1] += r;
                p.pos += p.step;
                if p.wrap && p.pos >= len {
                    p.pos -= len;
                }
            }
        }
        for (i, on) in live.into_iter().enumerate() {
            if on {
                self.level[i] = level_at(i, n);
            }
        }
        self.passes.retain(|p| !p.done());
        self.open = (open - shut * n as f32).max(0.0);
        if let Some(p) = &mut self.sting {
            for f in buf.iter_mut() {
                if p.done() {
                    break;
                }
                f[music][0] += p.read(0) * p.gain;
                f[music][1] += p.read(1) * p.gain;
                p.pos += p.step;
            }
            if p.done() {
                self.sting = None;
            }
        }

        // Per-sample smoothing: 25 ms for volume moves, ducking releases
        // over 1.4 s, compressor with audio.js' settings (-18 dB threshold,
        // 12 dB knee, 3:1, 12 ms attack, 240 ms release).
        let k_vol = 1.0 - (-1.0 / (0.025 * self.rate)).exp();
        let k_duck = (-1.0 / (1.4 * self.rate)).exp();
        let k_att = (-1.0 / (0.012 * self.rate)).exp();
        let k_rel = (-1.0 / (0.24 * self.rate)).exp();
        const THR: f32 = -18.0;
        const KNEE: f32 = 12.0;
        const SLOPE: f32 = 1.0 - 1.0 / 3.0;
        const MAKEUP: f32 = 6.0;
        let low = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / self.rate).exp();
        let (k_sub, k_music) = (low(90.0), [low(150.0), low(230.0)]);
        for (o, f) in out.iter_mut().zip(buf.iter_mut()) {
            for c in 0..2 {
                self.sub[c] += k_sub * (f[0][c] - self.sub[c]);
                f[0][c] -= SUB * self.sub[c];
            }
            for b in 0..3 {
                self.cur[b] += k_vol * (self.target[b] - self.cur[b]);
            }
            self.duck *= k_duck;
            self.fight.hear(if self.cur[0] > 0.001 { f[0] } else { [0.0; 2] }, self.rate);
            let ([say_l, say_r], under, music) = self.booth.next(self.rate, self.fight.fury);
            let score = self.fight.score(f[2], self.duck, k_music, self.rate).map(|v| v * self.cur[2] * music);
            let room = self.cur[0] * (1.0 - ROOM * self.fight.fury);
            let l = (f[0][0] * room + f[1][0] * self.cur[1]) * under;
            let r = (f[0][1] * room + f[1][1] * self.cur[1]) * under;
            let peak = l.abs().max(r.abs());
            let over = 20.0 * (peak + 1e-9).log10() - THR;
            let want = if over <= -KNEE / 2.0 {
                0.0
            } else if over >= KNEE / 2.0 {
                over * SLOPE
            } else {
                SLOPE * (over + KNEE / 2.0).powi(2) / (2.0 * KNEE)
            };
            let k = if want > self.env { k_att } else { k_rel };
            self.env = want + k * (self.env - want);
            // The music gets only a share of what the shots push down.
            let gain = |cut: f32| 10f32.powf((MAKEUP - cut) / 20.0);
            let (g, m) = (gain(self.env), gain(self.env * 0.35));
            *o = [ceiling(l * g + score[0] * m + say_l), ceiling(r * g + score[1] * m + say_r)];
        }
    }
}

/// Transparent below 0.8, then bends smoothly to never pass 1.0.
fn ceiling(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh())
    }
}

/// Air absorption: the cutoff in Hz, 18 kHz up close down to about 1.8 kHz
/// at the edge of hearing.
fn air(far: f32) -> f32 {
    18_000.0 * 0.1f32.powf(far.clamp(0.0, 1.0))
}

/// Equal-power left and right gains (1, 1 in the centre).
fn sides(pan: f32) -> (f32, f32) {
    let th = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (th.cos() * std::f32::consts::SQRT_2, th.sin() * std::f32::consts::SQRT_2)
}

/* ---------- control side ---------- */

struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    bank: Arc<Bank>,
    rate: f32,
    state: Mutex<State>,
    /// The music last asked for ([`set_music`]).
    scene: Mutex<Option<Scene>>,
    orders: std::sync::mpsc::Sender<[&'static str; Track::N]>,
}

struct State {
    /// Last play of each sound: when and how loud.
    last: [(Option<Instant>, f32); Sfx::N],
    last_far: [(Option<Instant>, f32); FAR.len()],
    /// Which take each near and far set gave last, from 1.
    took: [u8; Sfx::N],
    took_far: [u8; FAR.len()],
    /// Listener: camera target, zoom distance (metres) and yaw.
    listener: (f32, f32, f32, f32),
    levels: Levels,
    focused: bool,
    rng: u32,
    /// How used the ear is to rocket pods.
    salvos: f32,
}

/// Volume settings, 0..1 each, as on the sliders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Levels {
    pub master: f32,
    pub effects: f32,
    pub interface: f32,
    pub music: f32,
    pub voice: f32,
    /// Fade everything out while the window is in the background.
    pub mute_unfocused: bool,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            master: 0.7,
            effects: 1.0,
            interface: 1.0,
            music: 0.8,
            voice: 0.9,
            mute_unfocused: false,
        }
    }
}

impl State {
    fn new(levels: Levels) -> Self {
        Self {
            last: [(None, 0.0); Sfx::N],
            last_far: [(None, 0.0); FAR.len()],
            took: [0; Sfx::N],
            took_far: [0; FAR.len()],
            listener: (0.0, 0.0, 80.0, 0.0),
            levels,
            focused: true,
            rng: 0x2545_f491,
            salvos: 0.0,
        }
    }
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }
    /// Bus gains: sliders map through a square law, which tracks loudness
    /// far better than a straight line (50% sounds about half as loud).
    fn targets(&self) -> [f32; 3] {
        let l = &self.levels;
        let on = if self.focused || !l.mute_unfocused {
            1.0
        } else {
            0.0
        };
        let sq = |v: f32| v.clamp(0.0, 1.0).powi(2);
        let m = sq(l.master) * on;
        [
            m * sq(l.effects),
            m * sq(l.interface),
            m * sq(l.music) * MUSIC_BASE,
        ]
    }
}

impl State {
    /// Gain of the voice bus, which joins after the compressor.
    fn voice(&self) -> f32 {
        let l = &self.levels;
        let on = self.focused || !l.mute_unfocused;
        VOICE_BASE * (l.master.clamp(0.0, 1.0) * l.voice.clamp(0.0, 1.0)).powi(2) * f32::from(on)
    }
}

/// Speech level at 100% on the sliders.
const VOICE_BASE: f32 = 2.0;

/// Put something on the voice bus: `f` gets it and the output rate.
pub fn with_booth<R: Send>(f: impl FnOnce(&mut crate::voice::Booth, f32) -> R) {
    if let Some(Some(a)) = AUDIO.get() {
        // What it returns is dropped here, once the mixer is free again.
        let _done = a.mixer.lock().ok().map(|mut m| f(&mut m.booth, a.rate));
    }
}

static AUDIO: OnceLock<Option<Audio>> = OnceLock::new();

/// Open the default output device on a thread of its own (the stream must
/// stay on the thread that made it on some platforms), load every sound and
/// start the music. Safe to call more than once.
pub fn init(levels: Levels) {
    AUDIO.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Option<(f32, Arc<Mutex<Mixer>>)>>();
        let file = std::env::var("FL_MIX_OUT").ok();
        let spawned = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
                if let Some(path) = file {
                    return record(&path, &tx);
                }
                let Some((stream, rate, mixer)) = open_stream() else {
                    let _ = tx.send(None);
                    return;
                };
                if stream.play().is_err() {
                    let _ = tx.send(None);
                    return;
                }
                let _ = tx.send(Some((rate, mixer)));
                // Keep the stream alive for the life of the process.
                loop {
                    std::thread::park();
                }
            });
        if spawned.is_err() {
            return None;
        }
        let (rate, mixer) = rx.recv().ok().flatten()?;
        let state = State::new(levels);
        let bank = Arc::new(Bank::new());
        load_effects(&bank, &mixer);
        if let Ok(mut m) = mixer.lock() {
            m.target = state.targets();
            m.booth.level = state.voice();
        }
        let (orders, inbox) = std::sync::mpsc::channel();
        let shelf = mixer.clone();
        let _ = std::thread::Builder::new()
            .name("music".into())
            .spawn(move || librarian(shelf, inbox));
        Some(Audio {
            mixer,
            bank,
            rate,
            state: Mutex::new(state),
            scene: Mutex::new(None),
            orders,
        })
    });
}

/// Developer hook for machines without a sound card: FL_MIX_OUT=<file.wav>
/// writes down what the speakers would play, by the clock on the wall.
fn record(path: &str, tx: &std::sync::mpsc::Sender<Option<(f32, Arc<Mutex<Mixer>>)>>) {
    use std::io::Write;
    const RATE: u32 = 48_000;
    let mixer = Arc::new(Mutex::new(Mixer::new(RATE as f32)));
    let Ok(mut f) = std::fs::File::create(path) else {
        let _ = tx.send(None);
        return;
    };
    let _ = tx.send(Some((RATE as f32, mixer.clone())));
    // The length is left open: the game is simply stopped at some point.
    let mut w = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x02\0".to_vec();
    w.extend(RATE.to_le_bytes());
    w.extend((RATE * 4).to_le_bytes());
    w.extend(b"\x04\0\x10\0data\xff\xff\xff\xff");
    let start = Instant::now();
    let mut out = [[0.0f32; 2]; 480];
    for block in 1u32.. {
        if f.write_all(&w).is_err() {
            return;
        }
        w.clear();
        if let Ok(mut m) = mixer.lock() {
            m.process(&mut out);
        }
        w.extend(out.iter().flatten().flat_map(|v| ((v * 32767.0) as i16).to_le_bytes()));
        let due = std::time::Duration::from_millis(10) * block;
        std::thread::sleep(due.saturating_sub(start.elapsed()));
    }
}

/// Decode the effects on two threads, and hand each loop to the mixer.
fn load_effects(bank: &Arc<Bank>, mixer: &Arc<Mutex<Mixer>>) {
    let order = Arc::new(bank.order());
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for _ in 0..2 {
        let (bank, order, next, mixer) = (bank.clone(), order.clone(), next.clone(), mixer.clone());
        let _ = std::thread::Builder::new().name("effects".into()).spawn(move || {
            while let Some(&i) = order.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                bank.load(i);
                for (l, k) in bank.loops.iter().enumerate() {
                    if *k == i {
                        if let Ok(mut m) = mixer.lock() {
                            m.loops[l].take = bank.takes[i].get().cloned();
                        }
                    }
                }
            }
        });
    }
}

fn open_stream() -> Option<(cpal::Stream, f32, Arc<Mutex<Mixer>>)> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate.0 as f32;
    let mixer = Arc::new(Mutex::new(Mixer::new(rate)));
    let err = |e| eprintln!("audio: {e}");
    macro_rules! build {
        ($t:ty) => {{
            let mixer = mixer.clone();
            let mut tmp: Vec<[f32; 2]> = Vec::with_capacity(4096);
            device
                .build_output_stream(
                    &config,
                    move |data: &mut [$t], _| {
                        let frames = data.len() / channels;
                        tmp.clear();
                        tmp.resize(frames, [0.0; 2]);
                        if let Ok(mut m) = mixer.lock() {
                            m.process(&mut tmp);
                        }
                        for (frame, [l, r]) in data.chunks_mut(channels).zip(tmp.iter().copied()) {
                            let put = |v: f32| <$t as cpal::FromSample<f32>>::from_sample_(v);
                            match frame.len() {
                                1 => frame[0] = put((l + r) * 0.5),
                                _ => {
                                    frame.fill(put(0.0));
                                    frame[0] = put(l);
                                    frame[1] = put(r);
                                }
                            }
                        }
                    },
                    err,
                    None,
                )
                .ok()?
        }};
    }
    let stream = match format {
        cpal::SampleFormat::F32 => build!(f32),
        cpal::SampleFormat::I16 => build!(i16),
        cpal::SampleFormat::U16 => build!(u16),
        cpal::SampleFormat::I32 => build!(i32),
        _ => return None,
    };
    Some((stream, rate, mixer))
}

/// Where a sound is, from the camera's point of view.
#[derive(Clone, Copy)]
struct Spot {
    /// Metres along the ground from the camera target.
    d: f32,
    /// Metres from the ear: the camera is up in the air.
    ear: f32,
    pan: f32,
    /// Where an ordinary battle sound dies out, metres.
    reach: f32,
    /// How well small sounds carry up to the camera, 0..1.
    low: f32,
    /// Everything is a little quieter from high up.
    high: f32,
}

/// Cast a sound as voices: the near take and the distant one, each with its
/// share. Nothing if it is too soon after the last, or too far to hear.
fn cast(s: Sfx, at: Option<Spot>, st: &mut State, bank: &Bank, rate: f32, now: Instant) -> [Option<Voice>; 2] {
    let sp = spec(s);
    let i = s.index();
    let voice = |take: &Arc<Take>, gain: f32, far: f32, pan: f32, pitch: f32, late: f32, id: usize| {
        let (gl, gr) = sides(pan);
        Voice {
            step: f64::from(take.rate / rate * pitch),
            take: take.clone(),
            pos: -f64::from(late * take.rate),
            gain,
            gl,
            gr,
            lp: if far <= 0.0 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * air(far) / rate).exp() },
            z: [0.0; 2],
            sfx: id as u8,
            bus: sp.bus,
        }
    };
    // Within the repeat gap only a clearly louder (nearer) play gets through.
    let soon = |last: (Option<Instant>, f32), gap: f32, gain: f32| {
        last.0.is_some_and(|t| now.duration_since(t).as_secs_f32() < gap) && gain < last.1 * 1.6
    };
    let (mut near, mut far, mut pan, mut dull) = (if s == Sfx::Key { 0.08 } else { 1.0 }, 0.0, 0.0, 0.0);
    if let Some(p) = at {
        dull = (p.d / (p.reach * sp.carry)).min(1.0);
        near = (1.0 - dull).powi(2) * p.high * if sp.carry < 0.7 { p.low } else { 1.0 };
        pan = p.pan;
        if sp.far.is_some() {
            // How much of it is the distant take, at even power.
            let x = ((p.ear - 55.0) / 170.0).clamp(0.0, 1.0);
            let x = x * x * (3.0 - 2.0 * x) * std::f32::consts::FRAC_PI_2;
            near *= x.cos();
            far = (1.0 - p.d / (p.reach * sp.carry * 1.9)).max(0.0).powf(1.5) * x.sin() * p.high;
        }
    }
    let pitch = (1.0 + (st.rand() * 2.0 - 1.0) * sp.pitch) * match s {
        Sfx::BigGun => 0.8,
        Sfx::Key => 0.7,
        _ => 1.0,
    };
    let mut jitter = if sp.pitch > 0.0 { 1.0 - st.rand() * 0.18 } else { 1.0 };
    let mut late = 0.0;
    if s == Sfx::RocketPod {
        // Pods fire like clockwork: some start later, and the longer it goes
        // on the further back it goes.
        let rest = st.last[i].0.map_or(60.0, |t| now.duration_since(t).as_secs_f32());
        st.salvos = (st.salvos * (-rest / 14.0).exp() + 0.22).min(1.2);
        jitter = (0.55 + 0.45 * st.rand()) * (1.1 - 0.4 * st.salvos);
        late = st.rand().powi(2) * 0.45 * (0.3 + st.salvos).min(1.0);
    }
    let mut out = [None, None];
    if near >= 0.025 && !soon(st.last[i], sp.gap, near) {
        st.last[i] = (Some(now), near);
        let r = st.rand();
        out[0] = bank.pick(&bank.near[i], &mut st.took[i], r).map(|t| voice(t, near * jitter, dull, pan, pitch, late, i));
    }
    let k = sp.far.and_then(|f| FAR.iter().position(|n| *n == f));
    if let Some(k) = k.filter(|k| far >= 0.025 && !soon(st.last_far[*k], FAR_GAP, far)) {
        st.last_far[k] = (Some(now), far);
        let r = st.rand();
        out[1] = bank
            .pick(&bank.far[k], &mut st.took_far[k], r)
            .map(|t| voice(t, far * jitter, 0.0, pan * 0.8, pitch, late, Sfx::N + k));
    }
    out
}

impl Mixer {
    /// Put what [`cast`] made on.
    fn put(&mut self, s: Sfx, voices: [Option<Voice>; 2]) {
        let sp = spec(s);
        let [near, far] = voices;
        if sp.duck {
            let g = near.as_ref().map_or(0.0, |v| v.gain) + 0.4 * far.as_ref().map_or(0.0, |v| v.gain);
            self.duck = self.duck.max(g.min(1.0));
        }
        if let Some(v) = near {
            self.add(v, sp.max);
        }
        if let Some(v) = far {
            self.add(v, FAR_MAX);
        }
    }
}

fn start(s: Sfx, at: Option<Spot>) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let Ok(mut st) = a.state.lock() else { return };
    if st.targets()[spec(s).bus as usize] <= 0.0 {
        return;
    }
    let voices = cast(s, at, &mut st, &a.bank, a.rate, Instant::now());
    drop(st);
    if voices.iter().all(Option::is_none) {
        return;
    }
    if logged() {
        eprintln!("SFX {s:?} {:?}", voices.iter().flatten().map(|v| (v.gain * 100.0) as i32).collect::<Vec<_>>());
    }
    if let Ok(mut m) = a.mixer.lock() {
        m.put(s, voices);
    }
}

/// A sound with no position (interface, announcements).
pub fn play(s: Sfx) {
    start(s, None);
}

/// A sound in the world: quieter with distance from the camera (silent
/// under 2.5%), panned by where it is on screen and duller the further away
/// it is.
pub fn play_at(s: Sfx, x: f32, z: f32) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let (lx, lz, ld, yaw) = a
        .state
        .lock()
        .map(|st| st.listener)
        .unwrap_or((0.0, 0.0, 80.0, 0.0));
    start(s, Some(place(x - lx, z - lz, ld, yaw)));
}

/// A sound `(dx, dz)` from the camera target, with the camera `dist` out and
/// turned `yaw`.
fn place(dx: f32, dz: f32, dist: f32, yaw: f32) -> Spot {
    let (d, pan) = bearing(dx, dz, dist, yaw);
    Spot {
        d,
        ear: d.hypot(dist * 0.6),
        pan,
        reach: dist * 2.0 + 50.0,
        low: (1.35 - dist / 110.0).clamp(0.0, 1.0),
        high: (80.0 / dist.max(80.0)).sqrt(),
    }
}

/// How far off that is along the ground, and its pan.
pub fn bearing(dx: f32, dz: f32, dist: f32, yaw: f32) -> (f32, f32) {
    // Screen right on the ground is (cos yaw, -sin yaw) for the orbit camera.
    let side = dx * yaw.cos() - dz * yaw.sin();
    (dx.hypot(dz), (side / (dist * 0.8 + 25.0)).clamp(-1.0, 1.0) * 0.7)
}

/// How a voice out in the world comes over.
pub struct Heard {
    /// 1 right in front of a low camera.
    pub gain: f32,
    pan: f32,
    /// How dull the way has made it, 0..1.
    dull: f32,
}

impl Heard {
    /// Left and right gain at `level`, and the low-pass coefficient.
    pub fn mix(&self, level: f32, rate: f32) -> [f32; 3] {
        let (l, r) = sides(self.pan);
        let g = self.gain * level;
        [l * g, r * g, 1.0 - (-std::f32::consts::TAU * air(self.dull) / rate).exp()]
    }
}

/// A voice `(dx, dz)` from the camera target: it fades like a battle sound,
/// but carries less far, and less of it gets up to a high camera.
pub fn voice_at(dx: f32, dz: f32, dist: f32, yaw: f32) -> Heard {
    const CARRY: f32 = 0.75;
    let p = place(dx, dz, dist, yaw);
    let dull = (p.d / (p.reach * CARRY)).min(1.0);
    Heard { gain: (1.0 - dull).powi(2) * p.high * (0.3 + 0.7 * p.low), pan: p.pan, dull }
}

/// Developer hook: FL_SFX_LOG=1 prints what is played, and how loud.
fn logged() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FL_SFX_LOG").is_some())
}

/// Steer every loop, in [`Loop::ALL`] order. Left alone for half a second
/// they all fade out.
pub fn set_loops(want: &[Steer; Loop::N]) {
    let Some(Some(a)) = AUDIO.get() else { return };
    if logged() {
        let on: Vec<String> = Loop::ALL.iter().zip(want).filter(|(_, w)| w.gain > 0.01).map(|(l, w)| format!("{l:?} {:.2} x{:.2}", w.gain, w.pitch)).collect();
        eprintln!("LOOPS {}", on.join(", "));
    }
    if let Ok(mut m) = a.mixer.lock() {
        m.idle = 0.0;
        for (l, w) in m.loops.iter_mut().zip(want) {
            l.want = *w;
        }
    }
}

/// Where the camera is looking: ground target, zoom distance and yaw.
pub fn set_listener(x: f32, z: f32, dist: f32, yaw: f32) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            st.listener = (x, z, dist, yaw);
        }
    }
    play_due();
}

fn push_targets(a: &Audio, st: &State) {
    let t = st.targets();
    if let Ok(mut m) = a.mixer.lock() {
        m.target = t;
        m.booth.level = st.voice();
    }
}

/// Take new volume settings.
pub fn apply(levels: Levels) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            if st.levels != levels {
                st.levels = levels;
                push_targets(a, &st);
            }
        }
    }
}

/// Whether the window has focus (for "mute in background").
pub fn set_focused(f: bool) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            if st.focused != f {
                st.focused = f;
                push_targets(a, &st);
            }
        }
    }
}

/// What the music bus is to play.
#[derive(Clone, PartialEq)]
pub struct Scene {
    pub mix: Mix,
    /// The start of the match on screen, if there is one: when it changes,
    /// what was on clears and the new music starts from the top.
    pub since: Option<Instant>,
    /// Whose [`Track::Calm`] and the others are.
    pub house: &'static str,
    /// Tracks to have ready besides those in the mix.
    pub ready: Vec<Track>,
}

/// Choose what the music bus plays. Cheap enough to call every frame.
pub fn set_music(next: Scene) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let Ok(mut scene) = a.scene.lock() else {
        return;
    };
    if scene.as_ref() != Some(&next) {
        if std::env::var_os("FL_MIX_OUT").is_some() {
            static START: OnceLock<Instant> = OnceLock::new();
            eprintln!("music at {:.1} s: {} {:?}", START.get_or_init(Instant::now).elapsed().as_secs_f32(), next.house, next.mix);
        }
        let names = stage(&a.mixer, scene.as_ref(), &next);
        let _ = a.orders.send(names);
        *scene = Some(next);
    }
}

/// Tell the mixer about a new scene; returns the files it needs.
fn stage(mixer: &Mutex<Mixer>, last: Option<&Scene>, next: &Scene) -> [&'static str; Track::N] {
    let names = Track::ALL.map(|t| {
        if next.mix.0[t.index()] > 0.0 || next.ready.contains(&t) {
            tune_file(t, next.house)
        } else {
            ""
        }
    });
    if let Ok(mut m) = mixer.lock() {
        if last.is_some_and(|s| s.since != next.since) {
            m.cut_music();
        }
        m.want = next.mix.0;
        for i in 0..Track::N {
            // The librarian still holds the tune, so nothing is freed here.
            if m.names[i] != names[i] {
                m.tunes[i] = None;
            }
        }
        m.names = names;
    }
    names
}

/// Play the stinger for a match won or lost over the music.
pub fn sting(win: bool) {
    let Some(Some(a)) = AUDIO.get() else { return };
    if let Ok(mut m) = a.mixer.lock() {
        m.sting(if win { Track::Victory } else { Track::Defeat });
    }
}

/// Whether an output device opened.
pub fn available() -> bool {
    matches!(AUDIO.get(), Some(Some(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_effect_is_embedded_and_decodes() {
        let bank = Bank::new();
        for (what, set) in Sfx::ALL
            .iter()
            .map(|s| spec(*s).file)
            .chain(FAR)
            .chain(Loop::ALL.iter().map(|l| l.file()))
            .map(|n| (n, takes(n)))
        {
            assert!(!set.is_empty(), "audio/fx/{what}_1.ogg not embedded");
            for i in set {
                bank.load(i);
                let t = bank.takes[i].get().expect(what);
                assert!(t.frames() as f32 / t.rate > 0.03, "{what} too short");
            }
        }
    }

    #[test]
    fn every_track_is_embedded_and_decodes() {
        for house in crate::soundtrack::HOUSES {
            for t in Track::ALL {
                if !t.state() && house != crate::soundtrack::HOUSES[0] {
                    continue;
                }
                let name = tune_file(t, house);
                let tune = load_tune(name).unwrap_or_else(|| panic!("{house} {t:?} did not decode"));
                assert_eq!(tune.ch, 2, "{name}");
                assert!(tune.seconds() > 5.0, "{name}");
                if score(t).overlap.is_none() && score(t).rise > 0.0 {
                    assert_eq!(tune.frames() as f64 % tune.bar, 0.0, "{name} is not whole bars");
                }
            }
        }
    }

    #[test]
    fn wav_parser_handles_formats_and_rejects_junk() {
        fn wav(tag: u16, ch: u16, bits: u16, data: &[u8]) -> Vec<u8> {
            let mut b = b"RIFF\0\0\0\0WAVE".to_vec();
            b.extend(b"LIST");
            b.extend(3u32.to_le_bytes());
            b.extend([1, 2, 3, 0]); // odd chunk, padded
            b.extend(b"fmt ");
            b.extend(16u32.to_le_bytes());
            b.extend(tag.to_le_bytes());
            b.extend(ch.to_le_bytes());
            b.extend(22_050u32.to_le_bytes());
            b.extend(0u32.to_le_bytes());
            b.extend(0u16.to_le_bytes());
            b.extend(bits.to_le_bytes());
            b.extend(b"data");
            b.extend((data.len() as u32).to_le_bytes());
            b.extend(data);
            b
        }
        let c = parse_wav(&wav(1, 1, 16, &[0, 0x40, 0, 0xc0])).unwrap();
        assert_eq!(&*c.data, &[0.5, -0.5]);
        let c = parse_wav(&wav(3, 2, 32, &[0, 0, 0x80, 0x3f, 0, 0, 0, 0])).unwrap();
        assert_eq!((c.ch, c.frames()), (2, 1));
        assert!(parse_wav(&wav(2, 1, 4, &[1, 2])).is_none());
        assert!(parse_wav(b"RIFF").is_none());
        assert!(parse_wav(&[0; 64]).is_none());
    }

    fn full_bank() -> Bank {
        let bank = Bank::new();
        (0..bank.takes.len()).for_each(|i| bank.load(i));
        bank
    }

    fn voice(c: &Arc<Take>, gain: f32, sfx: u8) -> Voice {
        Voice {
            take: c.clone(),
            pos: 0.0,
            step: 1.0,
            gain,
            gl: 1.0,
            gr: 1.0,
            lp: 1.0,
            z: [0.0; 2],
            sfx,
            bus: Bus::Effects,
        }
    }

    #[test]
    fn mixer_stays_bounded_under_a_barrage() {
        let bank = full_bank();
        let mut m = Mixer::new(48_000.0);
        m.target = [1.0, 1.0, 0.0];
        m.cur = m.target;
        for (i, set) in bank.near.iter().enumerate() {
            m.add(voice(bank.takes[set.start].get().unwrap(), 1.0, i as u8), 99);
        }
        let mut out = vec![[0.0f32; 2]; 48_000];
        m.process(&mut out);
        let peak = out.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(peak <= 1.0 && peak > 0.3, "peak {peak}");
        assert!(out.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn full_voice_cap_keeps_the_loudest() {
        let c = Arc::new(Take {
            pcm: vec![3000; 1000].into_boxed_slice(),
            ch: 1,
            rate: 48_000.0,
        });
        let mut m = Mixer::new(48_000.0);
        m.add(voice(&c, 0.2, 0), 2);
        m.add(voice(&c, 0.5, 0), 2);
        m.add(voice(&c, 0.1, 0), 2); // quieter than both: dropped
        m.add(voice(&c, 0.9, 0), 2); // replaces the 0.2
        let mut g: Vec<f32> = m.voices.iter().map(|v| v.gain).collect();
        g.sort_by(f32::total_cmp);
        assert_eq!(g, vec![0.5, 0.9]);
    }

    #[test]
    fn music_loops_with_a_crossfade_and_stops_when_off() {
        let bed = Arc::new(Tune {
            pcm: vec![3000; 2 * 48_000 * 8].into_boxed_slice(),
            ch: 2,
            rate: 48_000.0,
            bar: 98_000.0,
            cues: &[0],
        });
        let mut m = Mixer::new(48_000.0);
        m.tunes[Track::Ambient.index()] = Some(bed);
        m.want = Mix::only(Track::Ambient).0;
        m.target = [0.0, 0.0, 1.0];
        let mut out = vec![[0.0f32; 2]; 4800];
        let mut most = 0;
        for _ in 0..200 {
            m.process(&mut out);
            most = most.max(m.passes.len());
            assert!(m.voices.is_empty());
            assert!(!m.passes.is_empty());
        }
        assert_eq!(most, 2, "next pass overlaps the end of the last");
        m.target = [0.0; 3];
        for _ in 0..20 {
            m.process(&mut out);
        }
        assert!(m.passes.is_empty());
    }

    /// `FL_MIX_OUT=demo.wav cargo test --release mix_demo -- --ignored`
    /// writes 32 s of a 200-unit fight over the music, cast and mixed as in
    /// the game: near from 2 s, off to the side from 12 s, from high up at
    /// 18 s, then a quiet field and one ballistic strike.
    #[test]
    #[ignore]
    fn mix_demo() {
        let rate = 48_000.0;
        let bank = full_bank();
        let mut m = Mixer::new(rate);
        m.tunes[Track::Ambient.index()] = load_tune("faultline-ambient");
        m.want = Mix::only(Track::Ambient).0;
        for (l, i) in m.loops.iter_mut().zip(&bank.loops) {
            l.take = bank.takes[*i].get().cloned();
        }
        let mut st = State::new(Levels::default());
        m.target = st.targets();
        let t0 = Instant::now();
        let mut rng = 7u32;
        let mut rnd = || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            rng as f32 / u32::MAX as f32
        };
        // Shots a second from 100 rifles, 30 machine guns, 20 tanks...
        const MIX: [(Sfx, f32); 15] = [
            (Sfx::Gun, 200.0),
            (Sfx::Mg, 90.0),
            (Sfx::Sniper, 1.0),
            (Sfx::Auto, 30.0),
            (Sfx::AaGun, 4.0),
            (Sfx::TankGun, 7.0),
            (Sfx::Cannon, 3.0),
            (Sfx::Arty, 0.7),
            (Sfx::Mortar, 1.5),
            (Sfx::Rocket, 3.0),
            (Sfx::Atgm, 1.0),
            (Sfx::Hit, 40.0),
            (Sfx::ArmorHit, 5.0),
            (Sfx::Boom, 4.0),
            (Sfx::Kill, 0.5),
        ];
        let mut pcm: Vec<i16> = Vec::new();
        let block = 480;
        let mut out = vec![[0.0f32; 2]; block];
        let mut busiest = 0;
        for b in 0..(32.0 * rate) as usize / block {
            let t = b as f32 * block as f32 / rate;
            let now = t0 + std::time::Duration::from_secs_f32(t);
            m.idle = 0.0;
            for (l, g) in [(Loop::Steppe, 0.8), (Loop::Tank, if t < 18.0 { 0.7 } else { 0.0 }), (Loop::Tracks, if t < 18.0 { 0.5 } else { 0.0 })] {
                m.loops[l as usize].want = Steer { gain: g, crowd: 0.6, ..Default::default() };
            }
            let (cx, zoom) = if t < 12.0 {
                (0.0, 80.0)
            } else if t < 18.0 {
                (230.0, 80.0)
            } else {
                (0.0, 185.0)
            };
            if t > 2.0 && t < 24.0 {
                for (s, rate) in MIX {
                    let mut n = rate * 0.01;
                    while n > rnd() {
                        n -= 1.0;
                        let p = place(rnd() * 140.0 - 70.0 - cx, rnd() * 140.0 - 70.0, zoom, 0.0);
                        let v = cast(s, Some(p), &mut st, &bank, 48_000.0, now);
                        m.put(s, v);
                    }
                }
            }
            for (at, s) in [(26.0, Sfx::LaunchBallistic), (29.0, Sfx::ImpactBallistic)] {
                if (t - at).abs() < 0.004 {
                    let v = cast(s, Some(place(20.0, 0.0, 80.0, 0.0)), &mut st, &bank, rate, now);
                    m.put(s, v);
                }
            }
            busiest = busiest.max(m.voices.len());
            m.process(&mut out);
            for [l, r] in &out {
                pcm.push((l * 32767.0) as i16);
                pcm.push((r * 32767.0) as i16);
            }
        }
        let path = std::env::var("FL_MIX_OUT").unwrap_or_else(|_| "mix-demo.wav".into());
        let mut w = b"RIFF".to_vec();
        w.extend((36 + pcm.len() as u32 * 2).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(2u16.to_le_bytes());
        w.extend(48_000u32.to_le_bytes());
        w.extend((48_000u32 * 4).to_le_bytes());
        w.extend(4u16.to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"data");
        w.extend((pcm.len() as u32 * 2).to_le_bytes());
        for v in pcm {
            w.extend(v.to_le_bytes());
        }
        std::fs::write(path, w).unwrap();
        println!("most voices at once: {busiest}");
    }
}

/* ---------- game events -> sounds (render.js / ui.js call sites) ---------- */

use faultline_core::{DamageKind, Entity, GameEvent};

/// Shot sound by weapon, and by who carries it: a rifleman, a gun truck's
/// machine gun and a marksman all fire `Bullet`, but they must not sound
/// alike, nor a tank's main gun like a light cannon, nor a mortar like a
/// howitzer.
fn shot(kind: DamageKind, shooter: Option<&serde_json::Value>) -> Option<Sfx> {
    use DamageKind as D;
    let mk = shooter.map_or("", |d| crate::cat::s(d, "mk"));
    let w = shooter.map(|d| &d["w"]);
    let wn = |k: &str| w.and_then(|w| w[k].as_f64()).unwrap_or(0.0);
    let ws = |k: &str| w.and_then(|w| w[k].as_str()).unwrap_or("");
    Some(match kind {
        D::Bullet | D::None => {
            if minigun(shooter) {
                return None;
            } else if wn("dmg") >= 60.0 {
                Sfx::Sniper
            } else if shooter.is_some_and(|d| matches!(d["mo"]["kit"].as_str(), Some("delta" | "seal" | "spetsnaz"))) {
                Sfx::Suppressed
            } else if mk == "inf" || mk.is_empty() {
                Sfx::Gun
            } else {
                Sfx::Mg
            }
        }
        // Air defence guns (fast, proximity-fused) rip; IFV cannons thud.
        D::Autocannon => {
            if wn("prox") > 0.0 || (mk != "heli" && wn("reload") > 0.0 && wn("reload") <= 0.2) {
                Sfx::AaGun
            } else if shooter.is_some_and(|d| d["mat"] == "chips") {
                Sfx::RobotGun
            } else {
                Sfx::Auto
            }
        }
        D::Cannon => {
            if ws("proj") == "slug" {
                Sfx::RailGun
            } else if mk == "tank" && wn("dmg") >= 200.0 {
                Sfx::HeavyGun
            } else if mk == "tank" {
                Sfx::TankGun
            } else {
                Sfx::Cannon
            }
        }
        D::Arty => match (mk, ws("proj")) {
            ("inf", _) => Sfx::Mortar,
            (_, "scud") => Sfx::Sam,
            ("plane", _) => Sfx::Cannon,
            _ => Sfx::Arty,
        },
        D::Rocket => {
            if shooter.is_some_and(|d| d["cold"] == 1) {
                return Some(Sfx::RailGun);
            }
            match mk {
                "inf" => Sfx::Atgm,
                "heli" => Sfx::RocketPod,
                _ => Sfx::Rocket,
            }
        }
        D::Missile => {
            if shooter.is_some_and(|d| d["mat"] == "chips") {
                Sfx::Brimstone
            } else if ws("proj") == "rocket" {
                Sfx::Rocket
            } else if matches!(mk, "inf" | "heli" | "drone" | "ifv" | "car") {
                Sfx::Atgm
            } else {
                Sfx::Missile
            }
        }
        D::Sam => Sfx::Sam,
        D::Thermo => Sfx::Rocket,
        D::Bomb | D::Kamikaze => return None,
        _ => Sfx::Gun,
    })
}

/// Fires too fast for one sound a shot: its own weapon, or its crew's.
fn minigun(shooter: Option<&serde_json::Value>) -> bool {
    shooter.is_some_and(|d| d["crew"].is_object() || crate::cat::s(d, "mk") == "heli" && d["w"]["reload"].as_f64().is_some_and(|r| r <= 0.12))
}

/// What a hit sounds like on what it struck: bullets ping off armour, a
/// shell or missile rings the whole hull. Soldiers and buildings have no
/// hit sound of their own (the impact's blast covers them).
fn hit(kind: DamageKind, target: Option<&serde_json::Value>) -> Option<Sfx> {
    use DamageKind as D;
    let armor = target.map_or("", |d| crate::cat::s(d, "armor"));
    if !matches!(armor, "light" | "medium" | "heavy" | "armor" | "naval") {
        return None;
    }
    match kind {
        D::Bullet | D::None | D::Autocannon => Some(Sfx::Hit),
        D::Cannon | D::Missile | D::Rocket | D::Thermo => Some(Sfx::ArmorHit),
        _ => None,
    }
}

/// Seconds between the flash of a night raid's bomb and its sound.
const NIGHT_LAG: f32 = 0.35;

/// Sounds waiting for their moment: a hit when the shot gets there, the
/// whistle just before a shell comes down.
static LATER: Mutex<Vec<(Instant, Sfx, f32, f32)>> = Mutex::new(Vec::new());

/// [`play_at`] after `delay` seconds (played from [`set_listener`], which
/// runs every frame).
pub fn play_at_later(s: Sfx, x: f32, z: f32, delay: f32) {
    if delay <= 0.0 {
        play_at(s, x, z);
        return;
    }
    if let Ok(mut l) = LATER.lock() {
        if l.len() < 256 {
            l.push((Instant::now() + std::time::Duration::from_secs_f32(delay), s, x, z));
        }
    }
}

fn play_due() {
    let now = Instant::now();
    let due: Vec<(Sfx, f32, f32)> = match LATER.lock() {
        Ok(mut l) if !l.is_empty() => {
            let mut d = Vec::new();
            l.retain(|&(t, s, x, z)| {
                if t <= now {
                    d.push((s, x, z));
                    false
                } else {
                    true
                }
            });
            d
        }
        _ => return,
    };
    for (s, x, z) in due {
        play_at(s, x, z);
    }
}

/// Play what an event sounds like. Battle sounds need the spot to be in
/// sight of the player (or a spectator); personal cues need the event to be
/// the player's own.
pub fn on_event(m: &crate::Match, ev: &GameEvent) {
    let g = m.src.game();
    let me = m.me;
    let team = g.players.get(me).map_or(0, |p| p.team);
    let mine = |o: usize| o == me && !m.spectate;
    let seen = |x: i32, z: i32| m.sees_all() || !g.fog || g.vision.visible(team, x, z);
    let at = |s: Sfx, x: i32, z: i32| {
        if seen(x, z) {
            play_at(s, x as f32 / 1000.0, z as f32 / 1000.0);
        }
    };
    match ev {
        GameEvent::Fired {
            by,
            target,
            kind,
            from,
            to,
            flight,
            ..
        } => {
            let shooter = g.entities.get(by).and_then(crate::cat::def_of);
            if let Some(s) = shot(*kind, shooter) {
                at(s, from.0, from.1);
                if matches!(s, Sfx::TankGun | Sfx::HeavyGun | Sfx::Arty) && seen(from.0, from.1) {
                    play_at_later(Sfx::Reload, from.0 as f32 / 1000.0, from.1 as f32 / 1000.0, 0.9);
                }
            } else if *kind == DamageKind::Bullet && seen(from.0, from.1) {
                crate::soundscape::burst(*by, from.0 as f32 / 1000.0, from.1 as f32 / 1000.0);
            }
            // A jet making its attack run roars over the spot.
            if shooter.is_some_and(|d| crate::cat::s(d, "mk") == "jet") {
                at(Sfx::JetPass, from.0, from.1);
            }
            let (tx, tz) = (to.0 as f32 / 1000.0, to.1 as f32 / 1000.0);
            let d = ((to.0 - from.0) as f32).hypot((to.1 - from.1) as f32) / 1000.0;
            if *flight > 0 {
                // Shells and rockets in the air: the whistle comes down
                // with them where the player can see the impact point. Not
                // for those of our own side.
                let secs = *flight as f32 / 30.0;
                let ours = !m.spectate && g.entities.get(by).is_some_and(|e| g.players.get(e.owner).is_some_and(|p| p.team == team));
                if secs > 1.4 && !ours && seen(to.0, to.1) {
                    play_at_later(Sfx::Incoming, tx, tz, secs - 1.15);
                }
            } else if seen(to.0, to.1) {
                let struck = g.entities.get(target).and_then(crate::cat::def_of);
                if let Some(s) = hit(*kind, struck) {
                    // About when the shot arrives (fx.rs flies it at a
                    // few hundred metres a second).
                    let speed = if matches!(kind, DamageKind::Missile | DamageKind::Rocket) { 90.0 } else { 600.0 };
                    play_at_later(s, tx, tz, d / speed);
                }
            }
        }
        GameEvent::BatteryFired { owner, from, to, flight, .. } => {
            at(Sfx::BigGun, from.0, from.1);
            at(Sfx::Arty, from.0, from.1);
            if seen(from.0, from.1) {
                play_at_later(Sfx::Reload, from.0 as f32 / 1000.0, from.1 as f32 / 1000.0, 1.5);
            }
            let secs = *flight as f32 / 30.0;
            let ours = !m.spectate && g.players.get(*owner).is_some_and(|p| p.team == team);
            if secs > 1.4 && !ours && seen(to.0, to.1) {
                play_at_later(Sfx::Incoming, to.0 as f32 / 1000.0, to.1 as f32 / 1000.0, secs - 1.15);
            }
        }
        GameEvent::RoundLanded {
            at: p,
            splash_milli,
            ..
        } => {
            at(
                if *splash_milli > 6000 {
                    Sfx::BigBoom
                } else {
                    Sfx::Boom
                },
                p.0,
                p.1,
            );
        }
        GameEvent::BridgeDown { at: p, .. } | GameEvent::CivRuined { at: p, .. } => at(Sfx::Collapse, p.0, p.1),
        GameEvent::Blast { at: p, .. } => {
            let s = crate::soundscape::impact(g.tick, p.0, p.1).unwrap_or(Sfx::Boom);
            if s == Sfx::NightBomb {
                return;
            }
            at(s, p.0, p.1);
            if s != Sfx::Boom && seen(p.0, p.1) {
                play_at_later(Sfx::Debris, p.0 as f32 / 1000.0, p.1 as f32 / 1000.0, 1.1);
            }
        }
        GameEvent::Bombed { at: p, building, .. } => {
            at(if *building { Sfx::ImpactFire } else { Sfx::BigBoom }, p.0, p.1);
            if seen(p.0, p.1) {
                let (x, z) = (p.0 as f32 / 1000.0, p.1 as f32 / 1000.0);
                play_at_later(if *building { Sfx::Collapse } else { Sfx::Debris }, x, z, 0.5);
            }
        }
        GameEvent::Crushed { at: p, what, .. } if *what > 0 => at(if *what == 1 { Sfx::ArmorHit } else { Sfx::Debris }, p.0, p.1),
        GameEvent::RoundDown { at: p, .. } => at(Sfx::Boom, p.0, p.1),
        GameEvent::Intercepted { at: p, .. } => at(Sfx::Boom, p.0, p.1),
        GameEvent::MineBlast {
            at: p,
            splash_milli,
            ..
        } => at(
            if *splash_milli > 6000 {
                Sfx::BigBoom
            } else {
                Sfx::Boom
            },
            p.0,
            p.1,
        ),
        GameEvent::PointDefense { at: p, .. } => at(Sfx::Auto, p.0, p.1),
        GameEvent::Microwave { .. } => {}
        GameEvent::EntityDestroyed {
            building,
            at: p,
            catalog_id,
            ..
        } => {
            // A soldier just falls; vehicles and aircraft go up, buildings
            // come down hard. Drones and field works make less of it.
            let c = crate::cat::cat();
            let d = catalog_id.as_deref().and_then(|id| if *building { c.building(id) } else { c.unit(id) });
            let small = d.is_some_and(|d| crate::cat::s(d, "mk") == "drone" || !d["field"].is_null() || !d["mine"].is_null());
            let s = if d.is_some_and(|d| crate::cat::s(d, "armor") == "inf") {
                Sfx::Fallen
            } else if small {
                Sfx::Boom
            } else if *building {
                Sfx::Collapse
            } else {
                Sfx::Kill
            };
            if crate::soundscape::impact(g.tick, p.0, p.1) == Some(Sfx::NightBomb) && seen(p.0, p.1) {
                play_at_later(s, p.0 as f32 / 1000.0, p.1 as f32 / 1000.0, NIGHT_LAG + 0.2);
                return;
            }
            at(s, p.0, p.1);
        }
        GameEvent::CargoDropped { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Cash);
            }
        }
        GameEvent::Revived { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Ready);
            }
        }
        GameEvent::Fallen { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Alert);
            }
        }
        GameEvent::Sold { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Cash);
            }
        }
        GameEvent::Uplinked { owner, stolen, .. } => {
            if mine(*owner) && *stolen > 0 {
                play(Sfx::Cash);
            }
        }
        GameEvent::Salvaged { owner, .. } | GameEvent::Siphoned { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Cash);
            }
        }
        GameEvent::Promoted { owner, vet, .. } => {
            if mine(*owner) && *vet >= 2 {
                play(Sfx::Rank);
            }
        }
        GameEvent::RankUp { owner, .. }
        | GameEvent::Researched { owner, .. }
        | GameEvent::SatLaunch { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Rank);
            }
        }
        GameEvent::Upgraded { owner, .. } | GameEvent::PowerMarked { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Rank);
            }
        }
        GameEvent::Defected { to, from, .. } | GameEvent::Boarded { to, from, .. } => {
            // A hatch falls shut.
            if let GameEvent::Boarded { at: p, .. } = ev {
                at(Sfx::Locked, p.0, p.1);
            }
            if mine(*to) {
                play(Sfx::Rank);
            } else if mine(*from) {
                play(Sfx::Alert);
            }
        }
        GameEvent::CrateOpened { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Rank);
            }
        }
        GameEvent::CrateDropped { x, z, .. } => {
            if !m.spectate {
                play_at(Sfx::Jet, *x as f32 / 1000.0, *z as f32 / 1000.0);
            }
        }
        GameEvent::UnitProduced { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Ready);
            }
        }
        GameEvent::ObjectiveCaptured { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Built);
            }
        }
        GameEvent::ChargeSet { at: p, ticks, .. } if seen(p.0, p.1) => crate::soundscape::charge(g.tick, *ticks, p.0, p.1),
        GameEvent::Exited { id, carrier } => {
            let roped = |c: &Entity| faultline_core::airborne(c) && crate::cat::def_of(c).is_some_and(|d| d["ropes"].as_i64().unwrap_or(0) > 0);
            let down = g.entities.get(id).filter(|_| g.entities.get(carrier).is_some_and(roped));
            if let Some(e) = down {
                at(Sfx::Rope, e.x, e.z);
            }
        }
        GameEvent::Raid { owner, at: p, beat } => {
            use faultline_core::sim::raid::Beat;
            let (x, z) = (p.0 as f32 / 1000.0, p.1 as f32 / 1000.0);
            // Who called it knows; anybody else has to see the place.
            let known = mine(*owner) || seen(p.0, p.1);
            match beat {
                Beat::Dark { .. } if known => play_at(Sfx::PowerDown, x, z),
                Beat::Light if known => play_at(Sfx::PowerUp, x, z),
                Beat::Jet { ticks, .. } => crate::soundscape::night_bomb(g.tick, *ticks, p.0, p.1),
                // The flash is there at once, the sound has a way to go.
                Beat::Struck { .. } if known => {
                    let late = NIGHT_LAG + (p.0.unsigned_abs() % 7) as f32 * 0.04;
                    play_at_later(Sfx::NightBomb, x, z, late);
                    play_at_later(Sfx::NightJet, x, z, late + 0.9);
                }
                Beat::Ropes { .. } | Beat::Boarding { .. } => at(Sfx::RotorFlare, p.0, p.1),
                Beat::Aboard { .. } => at(Sfx::StepStone, p.0, p.1),
                Beat::Captive { victim, .. } => {
                    if mine(*victim) {
                        play(Sfx::Locked);
                    } else if mine(*owner) {
                        play(Sfx::Medal);
                    }
                }
                _ => {}
            }
        }
        GameEvent::PowerActivated { id, x, z, .. } => crate::soundscape::strike(id, g.tick, *x, *z, m.speed as f32),
        GameEvent::Airlanding { at: p, .. } => crate::soundscape::strike("airdrop", g.tick, p.0, p.1, m.speed as f32),
        GameEvent::BuildingTurned { to, from, .. } => {
            if mine(*to) {
                play(Sfx::Rank);
            } else if mine(*from) {
                play(Sfx::Alert);
            }
        }
        GameEvent::LowPower {
            owner,
            active: true,
        } => {
            if mine(*owner) {
                play(Sfx::Deny);
            }
        }
        _ => {}
    }
}
