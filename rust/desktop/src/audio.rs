//! Sound: the port of `src/audio.js`, recorded effects and the music.
//!
//! Every effect is a recording from the repository's `audio/` folder (the
//! files the browser fetches), embedded in the binary by `build.rs`. At start
//! each one is decoded, cleaned up (DC offset removed, trailing silence
//! trimmed, a short fade at each end so nothing clicks) and levelled with a
//! per-sound trim. Sounds without a recording, or if a file fails to decode,
//! fall back to the browser's original synthesised recipes ([`recipe`]).
//!
//! The mixer runs on the audio thread and is all ours, with no allocation
//! there:
//! - three buses (effects, interface, music) under a master volume, each
//!   with its own slider in Options, smoothed so changes never zip;
//! - battle sounds are placed in stereo from the camera's point of view,
//!   fall off with distance like the browser (`(1 - d / (2 * zoom + 50))^2`)
//!   and lose their highs as they get further away;
//! - every shot plays at a slightly different pitch and level, so a firefight
//!   doesn't sound like one sample on repeat;
//! - each sound has a voice cap; when it is full the quietest voice of that
//!   sound gives way to a louder newcomer (a near shot is never lost to a far
//!   one), and the per-sound repeat gap lets a much louder shot through;
//! - the music bus plays a [`Mix`] of tracks: the 72 s ambient bed loops with
//!   a crossfade (it fades in and out, so a plain loop dips to silence), the
//!   match themes are cut to loop exactly, every track comes in and goes out
//!   over eight seconds, and all of it ducks under big explosions;
//! - a stereo-linked compressor with the browser's settings, then a soft
//!   ceiling, so the mix gets denser, not distorted.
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
}

impl Sfx {
    pub const ALL: [Sfx; 31] = [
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
    /// Recording in `audio/` (without `.wav`).
    file: Option<&'static str>,
    bus: Bus,
    /// Minimum seconds between two plays (audio.js `gap`).
    gap: f32,
    /// Level trim applied once at load, to even the recordings out.
    trim: f32,
    /// Random pitch spread per play, as a fraction (0.06 = ±6%).
    pitch: f32,
    /// Most voices of this sound at once.
    max: usize,
    /// Pushes the music down while it plays (explosions).
    duck: bool,
}

fn spec(s: Sfx) -> Spec {
    use Bus::*;
    let (file, bus, gap, trim, pitch, max, duck) = match s {
        Sfx::Gun => (Some("rifle"), Effects, 0.045, 0.8, 0.07, 8, false),
        Sfx::Auto => (Some("autocannon"), Effects, 0.055, 0.9, 0.05, 6, false),
        Sfx::Cannon => (Some("cannon"), Effects, 0.08, 0.95, 0.05, 5, true),
        Sfx::Arty => (Some("artillery"), Effects, 0.1, 0.95, 0.04, 4, true),
        Sfx::Missile => (Some("missile"), Effects, 0.08, 0.9, 0.05, 5, false),
        Sfx::Boom => (Some("explosion"), Effects, 0.06, 0.95, 0.08, 6, true),
        Sfx::BigBoom => (Some("heavy-explosion"), Effects, 0.12, 1.0, 0.05, 3, true),
        Sfx::Jet => (Some("jet"), Effects, 0.6, 1.0, 0.04, 2, false),
        Sfx::Click => (Some("ui-click"), Interface, 0.025, 1.0, 0.02, 2, false),
        Sfx::Deny => (Some("ui-deny"), Interface, 0.15, 1.0, 0.0, 1, false),
        Sfx::Built => (Some("construction"), Interface, 0.4, 1.3, 0.0, 1, false),
        Sfx::Ready => (Some("ui-ready"), Interface, 0.3, 1.3, 0.0, 1, false),
        Sfx::Place => (Some("placement"), Interface, 0.1, 0.9, 0.04, 2, false),
        Sfx::Cash => (Some("credits"), Interface, 0.12, 2.0, 0.03, 2, false),
        Sfx::Rank => (Some("rank-up"), Interface, 0.5, 1.3, 0.0, 1, false),
        Sfx::Medal => (None, Interface, 0.6, 1.0, 0.0, 1, false),
        Sfx::Multi => (None, Interface, 0.4, 1.0, 0.0, 1, false),
        Sfx::Alert => (Some("alert"), Interface, 2.0, 1.3, 0.0, 1, false),
        // Weapon signatures from tools/sfxgen.py: every class of gun has
        // its own voice, so a fight can be read by ear.
        Sfx::Mg => (Some("mg"), Effects, 0.05, 0.75, 0.06, 8, false),
        Sfx::Sniper => (Some("sniper"), Effects, 0.2, 0.95, 0.03, 3, false),
        Sfx::AaGun => (Some("aa-gun"), Effects, 0.12, 0.8, 0.04, 4, false),
        Sfx::TankGun => (Some("tank-gun"), Effects, 0.1, 1.0, 0.04, 4, true),
        Sfx::Mortar => (Some("mortar"), Effects, 0.1, 0.85, 0.05, 4, false),
        Sfx::Rocket => (Some("rocket"), Effects, 0.06, 0.8, 0.07, 8, false),
        Sfx::Atgm => (Some("atgm"), Effects, 0.1, 0.85, 0.05, 4, false),
        Sfx::Sam => (Some("sam"), Effects, 0.15, 0.85, 0.04, 4, false),
        Sfx::JetPass => (Some("jet-pass"), Effects, 2.5, 0.95, 0.05, 2, false),
        Sfx::Hit => (Some("hit"), Effects, 0.05, 0.55, 0.12, 6, false),
        Sfx::ArmorHit => (Some("armor-hit"), Effects, 0.1, 0.85, 0.06, 4, true),
        Sfx::Incoming => (Some("incoming"), Effects, 0.25, 0.7, 0.06, 3, false),
        Sfx::Kill => (Some("vehicle-kill"), Effects, 0.15, 1.0, 0.05, 4, true),
    };
    Spec {
        file,
        bus,
        gap,
        trim,
        pitch,
        max,
        duck,
    }
}

/// Music level at 100% on the slider (audio.js plays it at 0.24 of master;
/// the default 80% lands there).
const MUSIC_BASE: f32 = 0.38;
/// Seconds a track takes to come all the way in or go all the way out.
const MUSIC_FADE: f32 = 8.0;
/// Seconds the last match's themes take to clear when a new match starts.
const MUSIC_CUT: f32 = 1.5;
/// Most music passes at once: one or two a track, and those cut loose.
const MAX_PASSES: usize = 10;
const MAX_VOICES: usize = 64;

/// The music there is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    /// The ambient bed: menus and lobbies.
    Ambient,
    /// A match, from its first second.
    EarlyGame,
    /// Comes in as a defeat gets closer, and stays for its report.
    Losing,
    /// Comes in as a victory gets closer, and stays for its report.
    Winning,
}

impl Track {
    pub const ALL: [Track; 4] = [
        Track::Ambient,
        Track::EarlyGame,
        Track::Losing,
        Track::Winning,
    ];
    const N: usize = Self::ALL.len();
    fn index(self) -> usize {
        self as usize
    }
}

/// How much of each track the music bus plays, 0..1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mix([f32; Track::N]);

impl Mix {
    pub fn only(t: Track) -> Self {
        let mut m = [0.0; Track::N];
        m[t.index()] = 1.0;
        Self(m)
    }
    /// `x` of the way from `a` to `b`, at even loudness.
    pub fn blend(a: Track, b: Track, x: f32) -> Self {
        let (sin, cos) = (x.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin_cos();
        let mut m = [0.0; Track::N];
        m[a.index()] = cos.max(0.0);
        m[b.index()] = sin;
        Self(m)
    }
}

/// How one track is played.
struct Score {
    /// File in `audio/` without its extension: a `.wav` or an `.ogg`.
    file: &'static str,
    /// Level trim. The bed sits at -22 LUFS, the early game theme is
    /// mastered 3 dB above it and the other two 3 dB above that, so one
    /// trim puts the first at the bed's level and keeps the step up.
    gain: f32,
    /// Seconds the faded end of one pass overlaps the start of the next,
    /// or `None` for a file cut to loop exactly.
    overlap: Option<f32>,
}

fn score(t: Track) -> Score {
    const THEME: f32 = 0.7;
    let (file, gain, overlap) = match t {
        Track::Ambient => ("faultline-ambient", 1.0, Some(2.6)),
        Track::EarlyGame => ("faultline-early-game", THEME, None),
        Track::Losing => ("faultline-losing", THEME, None),
        Track::Winning => ("faultline-winning", THEME, None),
    };
    Score {
        file,
        gain,
        overlap,
    }
}

/* ---------- decoding ---------- */

/// Decoded audio: `ch` interleaved channels at `rate`.
struct Clip {
    data: Box<[f32]>,
    ch: usize,
    rate: f32,
}

impl Clip {
    fn frames(&self) -> usize {
        self.data.len() / self.ch
    }
    #[cfg(test)]
    fn seconds(&self) -> f32 {
        self.frames() as f32 / self.rate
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

/// Make a one-shot effect behave: fold to mono, remove DC offset, trim the
/// silent tail, fade the first half millisecond in and the last 8 ms out
/// (several recordings start or stop mid-wave, which clicks), apply `trim`.
fn clean(c: Clip, trim: f32) -> Clip {
    let mut m: Vec<f32> = c
        .data
        .chunks(c.ch)
        .map(|f| f.iter().sum::<f32>() / c.ch as f32)
        .collect();
    let dc = m.iter().sum::<f32>() / m.len().max(1) as f32;
    m.iter_mut().for_each(|v| *v -= dc);
    let last = m.iter().rposition(|v| v.abs() > 0.0015).unwrap_or(0);
    m.truncate((last + (0.02 * c.rate) as usize).min(m.len()).max(1));
    let n = m.len();
    let fade_in = ((0.0005 * c.rate) as usize).clamp(1, n);
    for (i, v) in m.iter_mut().take(fade_in).enumerate() {
        *v *= i as f32 / fade_in as f32;
    }
    let fade_out = ((0.008 * c.rate) as usize).clamp(1, n);
    for i in 0..fade_out {
        let k = i as f32 / fade_out as f32; // 0 at the very end
        m[n - 1 - i] *= 0.5 - 0.5 * (k * std::f32::consts::PI).cos();
    }
    m.iter_mut().for_each(|v| *v *= trim);
    Clip {
        data: m.into_boxed_slice(),
        ch: 1,
        rate: c.rate,
    }
}

fn file(name: &str) -> Option<&'static [u8]> {
    files::SOUNDS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, b)| *b)
}

/// One clip per [`Sfx`]: the cleaned recording, else the synth recipe.
fn load_bank() -> Vec<Arc<Clip>> {
    Sfx::ALL
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let sp = spec(*s);
            let rec = sp
                .file
                .and_then(file)
                .and_then(parse_wav)
                .map(|c| clean(c, sp.trim));
            Arc::new(rec.unwrap_or_else(|| synth(*s, i)))
        })
        .collect()
}

fn synth(s: Sfx, i: usize) -> Clip {
    const RATE: f32 = 48_000.0;
    Clip {
        data: render(recipe(s).1, RATE, 0x9e37_79b9 ^ (i as u32 * 7919)).into_boxed_slice(),
        ch: 1,
        rate: RATE,
    }
}

/// Decoded music. Kept as 16-bit samples: a three-minute theme is 30 MB
/// this way and twice that as floats.
struct Tune {
    pcm: Box<[i16]>,
    ch: usize,
    rate: f32,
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

fn wav_tune(b: &[u8]) -> Option<Tune> {
    let c = parse_wav(b)?;
    Some(Tune {
        pcm: c
            .data
            .iter()
            .map(|v| (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16)
            .collect(),
        ch: c.ch,
        rate: c.rate,
    })
}

/// Ogg Vorbis, whole or not at all: a theme that came out short would
/// click every time it looped.
fn ogg_tune(b: &[u8]) -> Option<Tune> {
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(b)).ok()?;
    let ch = usize::from(r.ident_hdr.audio_channels);
    let rate = r.ident_hdr.audio_sample_rate as f32;
    let mut pcm: Vec<i16> = Vec::new();
    while let Some(packet) = r.read_dec_packet_itl().ok()? {
        pcm.extend_from_slice(&packet);
    }
    if ch == 0 || pcm.len() < ch || !(4000.0..=384_000.0).contains(&rate) {
        return None;
    }
    pcm.truncate(pcm.len() / ch * ch);
    Some(Tune {
        pcm: pcm.into_boxed_slice(),
        ch,
        rate,
    })
}

/// A track's file: the bed is a `.wav` among the effects, the themes are
/// `.ogg`.
fn load_tune(t: Track) -> Option<Arc<Tune>> {
    let name = score(t).file;
    let tune = match file(name) {
        Some(wav) => wav_tune(wav),
        None => files::MUSIC
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, b)| ogg_tune(b)),
    };
    tune.map(Arc::new)
}

/* ---------- the browser's synth recipes (fallback) ---------- */

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Saw,
}

#[derive(Clone, Copy)]
enum Src {
    /// White noise through a low-pass (`band: false`) or band-pass filter.
    Noise {
        band: bool,
        q: f32,
    },
    Tone(Wave),
}

/// One voice of a recipe: starts `at` seconds in, lasts `dur`, sweeps its
/// frequency from `f0` to `f1` and its gain from `gain` down to silence,
/// both exponentially (Web Audio's `exponentialRampToValueAtTime`).
#[derive(Clone, Copy)]
struct Layer {
    at: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    gain: f32,
    src: Src,
}

const fn noise(dur: f32, f0: f32, f1: f32, gain: f32, band: bool, q: f32) -> Layer {
    Layer {
        at: 0.0,
        dur,
        f0,
        f1,
        gain,
        src: Src::Noise { band, q },
    }
}
const fn tone(at: f32, dur: f32, f0: f32, f1: f32, gain: f32, w: Wave) -> Layer {
    Layer {
        at,
        dur,
        f0,
        f1,
        gain,
        src: Src::Tone(w),
    }
}

use Wave::*;

/// (minimum seconds between two plays, layers), straight from audio.js.
fn recipe(s: Sfx) -> (f32, &'static [Layer]) {
    match s {
        Sfx::Gun | Sfx::Mg | Sfx::Sniper | Sfx::Hit => (
            0.05,
            const { &[noise(0.07, 2600.0, 900.0, 0.22, true, 1.2)] },
        ),
        Sfx::Auto | Sfx::AaGun => (
            0.06,
            const {
                &[
                    noise(0.1, 1500.0, 400.0, 0.3, true, 1.0),
                    tone(0.0, 0.08, 160.0, 70.0, 0.2, Sine),
                ]
            },
        ),
        Sfx::Cannon | Sfx::TankGun | Sfx::ArmorHit => (
            0.08,
            const {
                &[
                    noise(0.45, 900.0, 70.0, 0.7, false, 0.8),
                    tone(0.0, 0.35, 110.0, 38.0, 0.6, Sine),
                ]
            },
        ),
        Sfx::Arty | Sfx::Mortar => (
            0.1,
            const {
                &[
                    noise(0.8, 700.0, 50.0, 0.8, false, 0.8),
                    tone(0.0, 0.6, 90.0, 30.0, 0.7, Sine),
                ]
            },
        ),
        Sfx::Missile | Sfx::Rocket | Sfx::Atgm | Sfx::Sam | Sfx::Incoming => (
            0.08,
            const { &[noise(0.7, 500.0, 2600.0, 0.22, true, 1.5)] },
        ),
        Sfx::Boom => (
            0.06,
            const {
                &[
                    noise(0.6, 1100.0, 50.0, 0.7, false, 0.8),
                    tone(0.0, 0.45, 90.0, 32.0, 0.6, Sine),
                ]
            },
        ),
        Sfx::BigBoom | Sfx::Kill => (
            0.12,
            const {
                &[
                    noise(1.5, 900.0, 35.0, 1.0, false, 0.8),
                    tone(0.0, 1.1, 70.0, 24.0, 0.9, Sine),
                ]
            },
        ),
        Sfx::Jet | Sfx::JetPass => (0.6, const { &[noise(2.6, 300.0, 1600.0, 0.25, true, 0.7)] }),
        Sfx::Click => (
            0.03,
            const { &[tone(0.0, 0.05, 900.0, 700.0, 0.12, Square)] },
        ),
        Sfx::Deny => (
            0.15,
            const {
                &[
                    tone(0.0, 0.09, 200.0, 180.0, 0.16, Square),
                    tone(0.11, 0.12, 150.0, 130.0, 0.16, Square),
                ]
            },
        ),
        Sfx::Built => (
            0.4,
            const {
                &[
                    tone(0.0, 0.16, 660.0, 660.0, 0.14, Triangle),
                    tone(0.14, 0.3, 880.0, 880.0, 0.14, Triangle),
                ]
            },
        ),
        Sfx::Ready => (
            0.3,
            const { &[tone(0.0, 0.16, 520.0, 780.0, 0.12, Triangle)] },
        ),
        Sfx::Place => (0.1, const { &[noise(0.2, 500.0, 80.0, 0.4, false, 0.8)] }),
        Sfx::Cash => (
            0.12,
            const { &[tone(0.0, 0.1, 1300.0, 1700.0, 0.05, Triangle)] },
        ),
        Sfx::Rank => (
            0.5,
            const {
                &[
                    tone(0.0, 0.12, 660.0, 660.0, 0.1, Triangle),
                    tone(0.1, 0.12, 830.0, 830.0, 0.1, Triangle),
                    tone(0.2, 0.25, 990.0, 990.0, 0.1, Triangle),
                ]
            },
        ),
        Sfx::Medal => (
            0.6,
            const {
                &[
                    tone(0.0, 0.14, 523.0, 523.0, 0.11, Triangle),
                    tone(0.12, 0.14, 659.0, 659.0, 0.11, Triangle),
                    tone(0.24, 0.14, 784.0, 784.0, 0.11, Triangle),
                    tone(0.36, 0.5, 1047.0, 1047.0, 0.13, Triangle),
                    tone(0.36, 0.5, 523.0, 523.0, 0.06, Sine),
                ]
            },
        ),
        Sfx::Multi => (
            0.4,
            const {
                &[
                    noise(0.25, 3000.0, 400.0, 0.25, true, 1.5),
                    tone(0.0, 0.3, 220.0, 110.0, 0.18, Saw),
                    tone(0.05, 0.35, 330.0, 165.0, 0.12, Square),
                ]
            },
        ),
        Sfx::Alert => (
            2.0,
            const {
                &[
                    tone(0.0, 0.18, 440.0, 440.0, 0.14, Saw),
                    tone(0.22, 0.18, 440.0, 440.0, 0.14, Saw),
                ]
            },
        ),
    }
}

/// RBJ biquad (low-pass or band-pass, constant 0 dB peak).
#[derive(Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    fn set(&mut self, band: bool, f: f32, q: f32, rate: f32) {
        let w = std::f32::consts::TAU * (f / rate).min(0.49);
        let (s, c) = w.sin_cos();
        let alpha = s / (2.0 * q.max(0.05));
        let a0 = 1.0 + alpha;
        if band {
            self.b0 = alpha / a0;
            self.b1 = 0.0;
            self.b2 = -alpha / a0;
        } else {
            self.b0 = (1.0 - c) / 2.0 / a0;
            self.b1 = (1.0 - c) / a0;
            self.b2 = self.b0;
        }
        self.a1 = -2.0 * c / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Render one recipe to mono samples.
fn render(layers: &[Layer], rate: f32, seed: u32) -> Vec<f32> {
    let len = layers
        .iter()
        .map(|l| l.at + l.dur + 0.02)
        .fold(0.0, f32::max);
    let mut out = vec![0.0f32; (len * rate) as usize + 1];
    let mut rng = seed | 1;
    for l in layers {
        let start = (l.at * rate) as usize;
        let n = (l.dur * rate) as usize;
        let mut phase = 0.0f32;
        let mut bq = Biquad::default();
        for i in 0..n {
            let k = i as f32 / n as f32;
            let f = l.f0 * (l.f1.max(20.0) / l.f0).powf(k);
            let g = l.gain * (0.001 / l.gain).powf(k);
            let v = match l.src {
                Src::Noise { band, q } => {
                    if i % 16 == 0 {
                        bq.set(band, f.max(30.0), q, rate);
                    }
                    rng ^= rng << 13;
                    rng ^= rng >> 17;
                    rng ^= rng << 5;
                    bq.run((rng as f32 / u32::MAX as f32) * 2.0 - 1.0)
                }
                Src::Tone(w) => {
                    phase = (phase + f / rate).fract();
                    match w {
                        Sine => (phase * std::f32::consts::TAU).sin(),
                        Square => {
                            if phase < 0.5 {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                        Saw => 2.0 * phase - 1.0,
                    }
                }
            };
            // 2 ms attack so tones don't click.
            let attack = (i as f32 / (0.002 * rate)).min(1.0);
            if let Some(o) = out.get_mut(start + i) {
                *o += v * g * attack;
            }
        }
    }
    out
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
    clip: Arc<Clip>,
    /// Read position in source frames, and how far it moves per output
    /// frame (source rate / device rate × pitch).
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
        let left = 1.0 - (self.pos as f32 / self.clip.frames().max(1) as f32);
        self.gain * self.gl.max(self.gr) * left.max(0.0)
    }
    fn done(&self) -> bool {
        self.pos >= self.clip.frames() as f64
    }
    /// Catmull-Rom (cubic Hermite) read of channel `c` at the position.
    fn read(&self, c: usize) -> f32 {
        let d = &self.clip.data;
        let ch = self.clip.ch;
        let n = self.clip.frames() as isize;
        let i = self.pos.floor() as isize;
        let t = (self.pos - i as f64) as f32;
        let at = |k: isize| {
            if (0..n).contains(&k) {
                d[k as usize * ch + c]
            } else {
                0.0
            }
        };
        cubic(at(i - 1), at(i), at(i + 1), at(i + 2), t)
    }
}

struct Mixer {
    rate: f32,
    voices: Vec<Voice>,
    /// Per output frame, per bus, stereo; sized once.
    scratch: Vec<[[f32; 2]; 3]>,
    /// Bus gains wanted (master × bus × focus) and as currently ramped.
    target: [f32; 3],
    cur: [f32; 3],
    /// Music duck amount, 0..1.
    duck: f32,
    /// Compressor gain reduction, dB.
    env: f32,
    /// Decoded music by track; a theme is `None` until it has decoded.
    tunes: [Option<Arc<Tune>>; Track::N],
    /// How much of each track is wanted, and how much of it is on.
    want: [f32; Track::N],
    level: [f32; Track::N],
    /// The bus is just back on: what starts now starts at its level.
    resumed: bool,
    passes: Vec<Pass>,
    /// Speech, over all of it.
    booth: crate::voice::Booth,
}

impl Mixer {
    fn new(rate: f32, bed: Option<Arc<Tune>>) -> Self {
        let mut tunes: [Option<Arc<Tune>>; Track::N] = Default::default();
        tunes[Track::Ambient.index()] = bed;
        Self {
            rate,
            voices: Vec::with_capacity(MAX_VOICES + 4),
            scratch: vec![[[0.0; 2]; 3]; 4096],
            target: [0.0; 3],
            cur: [0.0; 3],
            duck: 0.0,
            env: 0.0,
            tunes,
            want: Mix::only(Track::Ambient).0,
            level: [0.0; Track::N],
            resumed: false,
            passes: Vec::with_capacity(MAX_PASSES + 1),
            booth: crate::voice::Booth::new(),
        }
    }

    /// Keep the music going. A track that is wanted starts from its top and
    /// comes in over [`MUSIC_FADE`]; one that no longer is goes out as slowly
    /// and then stops. A new pass of the bed starts while the last one
    /// fades, and a theme wraps round by itself. It all stops when the bus
    /// is off, and starts from the top when it comes back.
    fn tend_music(&mut self) {
        let m = Bus::Music as usize;
        if self.target[m] <= 1e-4 {
            if self.cur[m] <= 1e-4 {
                self.passes.clear();
                self.level = [0.0; Track::N];
                self.resumed = true;
            }
            return;
        }
        for t in Track::ALL {
            let i = t.index();
            let live = |p: &Pass| p.track == t && p.loose.is_none();
            if self.want[i] <= 0.0 {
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
                self.level[i] = if self.resumed { self.want[i] } else { 0.0 };
            }
            self.start_pass(t, tune);
        }
        self.resumed = false;
    }

    fn start_pass(&mut self, track: Track, tune: Arc<Tune>) {
        if self.passes.len() >= MAX_PASSES {
            // Only when matches start several times a second.
            let Some(i) = self.passes.iter().position(|p| p.loose.is_some()) else {
                return;
            };
            self.passes.swap_remove(i);
        }
        let s = score(track);
        self.passes.push(Pass {
            step: f64::from(tune.rate) / f64::from(self.rate),
            tune,
            track,
            pos: 0.0,
            gain: s.gain,
            wrap: s.overlap.is_none(),
            loose: None,
        });
    }

    /// A new match: the themes of the last one clear quickly, and what this
    /// one wants comes in from the top.
    fn cut_music(&mut self) {
        let fall = 1.0 / (MUSIC_CUT * self.rate);
        for p in &mut self.passes {
            if p.track != Track::Ambient && p.loose.is_none() {
                p.loose = Some((self.level[p.track.index()], fall));
            }
        }
        for t in Track::ALL {
            if t != Track::Ambient {
                self.level[t.index()] = 0.0;
            }
        }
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

    /// Mix `frames` stereo frames into `out` (interleaved L, R).
    fn process(&mut self, out: &mut [[f32; 2]]) {
        self.tend_music();
        let n = out.len();
        if self.scratch.len() < n {
            // Only if the device asks for a bigger block than we planned for.
            self.scratch.resize(n, [[0.0; 2]; 3]);
        }
        let buf = &mut self.scratch[..n];
        buf.fill([[0.0; 2]; 3]);
        for v in &mut self.voices {
            let b = v.bus as usize;
            for f in buf.iter_mut() {
                if v.done() {
                    break;
                }
                let (l, r) = if v.clip.ch == 1 {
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
        let music = Bus::Music as usize;
        let (from, want) = (self.level, self.want);
        let slew = 1.0 / (MUSIC_FADE * self.rate);
        // A track's level `k` frames into this block.
        let level_at = |i: usize, k: usize| {
            let d = slew * k as f32;
            if want[i] > from[i] {
                (from[i] + d).min(want[i])
            } else {
                (from[i] - d).max(want[i])
            }
        };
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
                    None => level_at(i, k),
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
        for (o, f) in out.iter_mut().zip(buf.iter()) {
            for b in 0..3 {
                self.cur[b] += k_vol * (self.target[b] - self.cur[b]);
            }
            self.duck *= k_duck;
            let (say, under, music) = self.booth.next(self.rate);
            let music = self.cur[2] * music * (1.0 - 0.5 * self.duck.min(1.0));
            let l = (f[0][0] * self.cur[0] + f[1][0] * self.cur[1]) * under + f[2][0] * music;
            let r = (f[0][1] * self.cur[0] + f[1][1] * self.cur[1]) * under + f[2][1] * music;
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
            let g = 10f32.powf((MAKEUP - self.env) / 20.0);
            *o = [ceiling(l * g + say), ceiling(r * g + say)];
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

/* ---------- control side ---------- */

struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    bank: Vec<Arc<Clip>>,
    rate: f32,
    state: Mutex<State>,
    /// The mix last asked for, and the match it was last asked for
    /// ([`set_music`]).
    scene: Mutex<(Mix, Option<Instant>)>,
}

struct State {
    /// Last play of each sound: when and how loud.
    last: [(Option<Instant>, f32); Sfx::N],
    /// Listener: camera target, zoom distance (metres) and yaw.
    listener: (f32, f32, f32, f32),
    levels: Levels,
    focused: bool,
    rng: u32,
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
        let spawned = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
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
        let state = State {
            last: [(None, 0.0); Sfx::N],
            listener: (0.0, 0.0, 80.0, 0.0),
            levels,
            focused: true,
            rng: 0x2545_f491,
        };
        let bank = load_bank();
        let bed = load_tune(Track::Ambient);
        if let Ok(mut m) = mixer.lock() {
            m.tunes[Track::Ambient.index()] = bed;
            m.target = state.targets();
            m.booth.level = state.voice();
        }
        // The themes take a moment to decode: off the main thread, the one
        // every match opens with first.
        let themes = mixer.clone();
        let _ = std::thread::Builder::new()
            .name("music".into())
            .spawn(move || {
                for t in Track::ALL.into_iter().filter(|t| *t != Track::Ambient) {
                    let tune = load_tune(t);
                    if let Ok(mut m) = themes.lock() {
                        m.tunes[t.index()] = tune;
                    }
                }
            });
        Some(Audio {
            mixer,
            bank,
            rate,
            state: Mutex::new(state),
            scene: Mutex::new((Mix::only(Track::Ambient), None)),
        })
    });
}

fn open_stream() -> Option<(cpal::Stream, f32, Arc<Mutex<Mixer>>)> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate.0 as f32;
    let mixer = Arc::new(Mutex::new(Mixer::new(rate, None)));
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

/// Start a sound: `gain` from distance, `pan` -1..1, `far` 0..1 (how much
/// air to filter through).
fn start(s: Sfx, gain: f32, pan: f32, far: f32) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let sp = spec(s);
    let Ok(mut st) = a.state.lock() else { return };
    if st.targets()[sp.bus as usize] <= 0.0 {
        return;
    }
    let now = Instant::now();
    let (t0, g0) = st.last[s.index()];
    // Within the repeat gap only a clearly louder (nearer) play gets through.
    if t0.is_some_and(|t| now.duration_since(t).as_secs_f32() < sp.gap) && gain < g0 * 1.6 {
        return;
    }
    st.last[s.index()] = (Some(now), gain);
    let pitch = 1.0 + (st.rand() * 2.0 - 1.0) * sp.pitch;
    let jitter = if sp.pitch > 0.0 {
        1.0 - st.rand() * 0.18
    } else {
        1.0
    };
    drop(st);
    let clip = a.bank[s.index()].clone();
    let th = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    let sqrt2 = std::f32::consts::SQRT_2;
    // Air absorption: 18 kHz up close down to about 1.8 kHz at the edge.
    let cutoff = 18_000.0 * 0.1f32.powf(far.clamp(0.0, 1.0));
    let lp = if far <= 0.0 {
        1.0
    } else {
        1.0 - (-std::f32::consts::TAU * cutoff / a.rate).exp()
    };
    let v = Voice {
        step: (clip.rate / a.rate * pitch) as f64,
        clip,
        pos: 0.0,
        gain: gain * jitter,
        gl: th.cos() * sqrt2,
        gr: th.sin() * sqrt2,
        lp,
        z: [0.0; 2],
        sfx: s.index() as u8,
        bus: sp.bus,
    };
    if let Ok(mut m) = a.mixer.lock() {
        if sp.duck {
            m.duck = m.duck.max(gain);
        }
        m.add(v, sp.max);
    }
}

/// A sound with no position (interface, announcements).
pub fn play(s: Sfx) {
    start(s, 1.0, 0.0, 0.0);
}

/// A sound in the world: quieter with distance from the camera like the
/// browser (`g = (1 - d / (2 * zoom + 50))^2`, silent under 2.5%), panned
/// by where it is on screen and duller the further away it is.
pub fn play_at(s: Sfx, x: f32, z: f32) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let (lx, lz, ld, yaw) = a
        .state
        .lock()
        .map(|st| st.listener)
        .unwrap_or((0.0, 0.0, 80.0, 0.0));
    let (gain, pan, far) = place(x - lx, z - lz, ld, yaw);
    if gain >= 0.025 {
        start(s, gain, pan, far);
    }
}

/// Gain, pan and distance factor for a sound `(dx, dz)` from the camera
/// target, with the camera `dist` out and turned `yaw`.
fn place(dx: f32, dz: f32, dist: f32, yaw: f32) -> (f32, f32, f32) {
    let reach = dist * 2.0 + 50.0;
    let far = (dx.hypot(dz) / reach).min(1.0);
    let g = (1.0 - far).powi(2);
    // Screen right on the ground is (cos yaw, -sin yaw) for the orbit camera.
    let side = dx * yaw.cos() - dz * yaw.sin();
    let pan = (side / (dist * 0.8 + 25.0)).clamp(-1.0, 1.0) * 0.7;
    (g, pan, far)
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

/// Choose what the music bus plays. `since` is the start of the match on
/// screen, if there is one: a new match starts its themes from the top.
/// Cheap enough to call every frame.
pub fn set_music(mix: Mix, since: Option<Instant>) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let Ok(mut scene) = a.scene.lock() else {
        return;
    };
    let new_match = since.is_some() && since != scene.1;
    if !new_match && scene.0 == mix {
        return;
    }
    scene.0 = mix;
    if new_match {
        scene.1 = since;
    }
    if let Ok(mut m) = a.mixer.lock() {
        if new_match {
            m.cut_music();
        }
        m.want = mix.0;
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
    fn every_recipe_renders_audible_and_bounded() {
        for s in Sfx::ALL {
            let buf = render(recipe(s).1, 48_000.0, 7);
            let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.01, "{s:?} is silent");
            assert!(peak < 4.0, "{s:?} peak {peak}");
            assert!(buf.iter().all(|v| v.is_finite()), "{s:?}");
        }
    }

    #[test]
    fn every_recording_is_embedded_and_decodes() {
        for s in Sfx::ALL {
            let Some(name) = spec(s).file else { continue };
            let raw = file(name).unwrap_or_else(|| panic!("audio/{name}.wav not embedded"));
            let c = clean(parse_wav(raw).expect(name), 1.0);
            assert!(c.seconds() > 0.03, "{name} too short");
            assert!(c.data.iter().all(|v| v.is_finite()));
            // Ends at silence: no click when the voice stops.
            assert!(
                c.data.last().unwrap().abs() < 1e-3,
                "{name} ends at {}",
                c.data.last().unwrap()
            );
            assert!(c.data[0].abs() < 1e-3, "{name} starts at {}", c.data[0]);
        }
    }

    #[test]
    fn every_track_is_embedded_and_decodes() {
        for t in Track::ALL {
            let name = score(t).file;
            let tune = load_tune(t).unwrap_or_else(|| panic!("audio/{name} did not decode"));
            assert_eq!(tune.ch, 2, "{name}");
            assert!(tune.seconds() > 30.0, "{name}");
        }
    }

    #[test]
    fn bank_has_every_sound() {
        let bank = load_bank();
        assert_eq!(bank.len(), Sfx::N);
        for (s, c) in Sfx::ALL.iter().zip(&bank) {
            assert!(c.frames() > 100, "{s:?}");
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

    fn voice(c: &Arc<Clip>, gain: f32, sfx: u8) -> Voice {
        Voice {
            clip: c.clone(),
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
        let bank = load_bank();
        let mut m = Mixer::new(48_000.0, None);
        m.target = [1.0, 1.0, 0.0];
        m.cur = m.target;
        for (i, c) in bank.iter().enumerate() {
            for _ in 0..6 {
                m.add(voice(c, 1.0, i as u8), 99);
            }
        }
        let mut out = vec![[0.0f32; 2]; 48_000];
        m.process(&mut out);
        let peak = out.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(peak <= 1.0 && peak > 0.3, "peak {peak}");
        assert!(out.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn full_voice_cap_keeps_the_loudest() {
        let c = Arc::new(Clip {
            data: vec![0.1; 1000].into_boxed_slice(),
            ch: 1,
            rate: 48_000.0,
        });
        let mut m = Mixer::new(48_000.0, None);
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
        });
        let mut m = Mixer::new(48_000.0, Some(bed));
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
    /// writes 20 s of the mixer playing a skirmish over the music, through
    /// the same placement, pitch spread, caps and compressor as the game.
    #[test]
    #[ignore]
    fn mix_demo() {
        let rate = 48_000.0;
        let bank = load_bank();
        let mut m = Mixer::new(rate, load_tune(Track::Ambient));
        let st = State {
            last: [(None, 0.0); Sfx::N],
            listener: (0.0, 0.0, 80.0, 0.0),
            levels: Levels::default(),
            focused: true,
            rng: 99,
        };
        m.target = st.targets();
        let mut rng = 7u32;
        let mut rnd = || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            rng as f32 / u32::MAX as f32
        };
        let mut pcm: Vec<i16> = Vec::new();
        let block = 480;
        let mut out = vec![[0.0f32; 2]; block];
        for b in 0..(20.0 * rate) as usize / block {
            let t = b as f32 * block as f32 / rate;
            if t > 4.0 && t < 17.0 {
                // A firefight drifting across the screen, guns mostly.
                let fx = -120.0 + (t - 4.0) * 18.0;
                // Each frame-block has this chance of each sound starting.
                const MIX: [(Sfx, f32); 15] = [
                    (Sfx::Gun, 0.03),
                    (Sfx::Mg, 0.012),
                    (Sfx::Sniper, 0.0012),
                    (Sfx::Auto, 0.007),
                    (Sfx::AaGun, 0.002),
                    (Sfx::TankGun, 0.003),
                    (Sfx::Cannon, 0.002),
                    (Sfx::Mortar, 0.0015),
                    (Sfx::Rocket, 0.003),
                    (Sfx::Atgm, 0.0012),
                    (Sfx::Hit, 0.006),
                    (Sfx::ArmorHit, 0.0015),
                    (Sfx::Boom, 0.0025),
                    (Sfx::Kill, 0.0006),
                    (Sfx::JetPass, 0.0002),
                ];
                let mut pick = rnd();
                let mut s = Sfx::Click;
                for (k, p) in MIX {
                    if pick < p {
                        s = k;
                        break;
                    }
                    pick -= p;
                }
                if s != Sfx::Click {
                    let (g, pan, far) =
                        place(fx + rnd() * 80.0 - 40.0, rnd() * 160.0 - 80.0, 80.0, 0.0);
                    if g > 0.025 {
                        let sp = spec(s);
                        let th = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
                        let c = bank[s.index()].clone();
                        let pitch = 1.0 + (rnd() * 2.0 - 1.0) * sp.pitch;
                        if sp.duck {
                            m.duck = m.duck.max(g);
                        }
                        m.add(
                            Voice {
                                step: (c.rate / rate * pitch) as f64,
                                clip: c,
                                pos: 0.0,
                                gain: g,
                                gl: th.cos() * std::f32::consts::SQRT_2,
                                gr: th.sin() * std::f32::consts::SQRT_2,
                                lp: 1.0
                                    - (-std::f32::consts::TAU * 18_000.0 * 0.1f32.powf(far) / rate)
                                        .exp(),
                                z: [0.0; 2],
                                sfx: s.index() as u8,
                                bus: Bus::Effects,
                            },
                            sp.max,
                        );
                    }
                }
            }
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
    }

    #[test]
    fn placement_pans_with_the_camera() {
        let (g, pan, far) = place(0.0, 0.0, 80.0, 0.0);
        assert_eq!((g, pan, far), (1.0, 0.0, 0.0));
        // East of the target is screen-right with yaw 0 ...
        assert!(place(40.0, 0.0, 80.0, 0.0).1 > 0.3);
        // ... and screen-left once the camera has turned half way round.
        assert!(place(40.0, 0.0, 80.0, std::f32::consts::PI).1 < -0.3);
        let (g, _, far) = place(150.0, 0.0, 80.0, 0.0);
        assert!(g < 0.5 && far > 0.5);
        assert_eq!(place(1000.0, 0.0, 80.0, 0.0).0, 0.0);
    }

    #[test]
    fn sliders_follow_a_square_law_and_focus_mute() {
        let mut st = State {
            last: [(None, 0.0); Sfx::N],
            listener: (0.0, 0.0, 80.0, 0.0),
            levels: Levels::default(),
            focused: true,
            rng: 1,
        };
        let t = st.targets();
        assert!((t[0] - 0.49).abs() < 1e-3);
        // Music at the default lands where audio.js plays it (0.24 of the
        // master level).
        assert!((t[2] / t[0] - 0.243).abs() < 0.01, "{t:?}");
        st.focused = false;
        assert!(st.targets()[0] > 0.0);
        st.levels.mute_unfocused = true;
        assert_eq!(st.targets(), [0.0; 3]);
    }
}

/* ---------- game events -> sounds (render.js / ui.js call sites) ---------- */

use faultline_core::{DamageKind, GameEvent};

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
            if wn("dmg") >= 60.0 {
                Sfx::Sniper
            } else if mk == "inf" || mk.is_empty() {
                Sfx::Gun
            } else {
                Sfx::Mg
            }
        }
        // Air defence guns (fast, proximity-fused) rip; IFV cannons thud.
        D::Autocannon => {
            if wn("prox") > 0.0 || (wn("reload") > 0.0 && wn("reload") <= 0.2) {
                Sfx::AaGun
            } else {
                Sfx::Auto
            }
        }
        D::Cannon => {
            if mk == "tank" {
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
            if mk == "inf" {
                Sfx::Atgm
            } else {
                Sfx::Rocket
            }
        }
        D::Missile => {
            if ws("proj") == "rocket" {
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
            }
            // A jet making its attack run roars over the spot.
            if shooter.is_some_and(|d| crate::cat::s(d, "mk") == "jet") {
                at(Sfx::JetPass, from.0, from.1);
            }
            let (tx, tz) = (to.0 as f32 / 1000.0, to.1 as f32 / 1000.0);
            let d = ((to.0 - from.0) as f32).hypot((to.1 - from.1) as f32) / 1000.0;
            if *flight > 0 {
                // Shells and rockets in the air: the whistle comes down
                // with them where the player can see the impact point.
                let secs = *flight as f32 / 30.0;
                if secs > 1.4 && seen(to.0, to.1) {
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
        GameEvent::BridgeDown { at: p, .. } | GameEvent::CivRuined { at: p, .. } => at(Sfx::BigBoom, p.0, p.1),
        GameEvent::RoundDown { at: p, .. } | GameEvent::Blast { at: p, .. } => {
            at(Sfx::Boom, p.0, p.1)
        }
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
            // Soldiers fall without an explosion; vehicles and aircraft go
            // up, buildings come down hard.
            let infantry = !*building
                && catalog_id
                    .as_deref()
                    .and_then(|id| crate::cat::cat().unit(id))
                    .is_some_and(|d| crate::cat::s(d, "armor") == "inf");
            if !infantry {
                at(if *building { Sfx::BigBoom } else { Sfx::Kill }, p.0, p.1);
            }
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
        GameEvent::Uplinked { owner, victim, stolen, .. } => {
            if mine(*owner) && *stolen > 0 {
                play(Sfx::Cash);
            } else if mine(*victim) {
                play(Sfx::Alert);
            }
        }
        GameEvent::Salvaged { owner, .. } | GameEvent::Siphoned { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Cash);
            }
        }
        GameEvent::Promoted { owner, .. }
        | GameEvent::RankUp { owner, .. }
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
                play(Sfx::Ready);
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
        GameEvent::PowerActivated { id, x, z, .. } => {
            let s = match id.as_str() {
                "carpet" | "mop" | "airdrop" | "strike" | "paveway" | "gunships" | "brimstone" | "paradrop"
                | "vdvdrop" | "an2drop" => Some(Sfx::Jet),
                "scudstrike" | "firestorm" | "hgv" | "shahedwave" | "tomahawk" | "dongfeng"
                | "stormshadow" | "stormsalvo" | "iskander" | "kalibr" | "oreshnik" | "hwasong"
                | "hwasongsalvo" | "kn25salvo" | "lancets" | "kamikazes" => {
                    Some(Sfx::Missile)
                }
                _ => None,
            };
            if let Some(s) = s {
                play_at(s, *x as f32 / 1000.0, *z as f32 / 1000.0);
            }
        }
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
