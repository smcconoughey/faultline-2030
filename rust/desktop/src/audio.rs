//! Sound effects, ported from `src/audio.js`.
//!
//! The browser builds every effect at play time from Web Audio nodes:
//! filtered noise and swept oscillators with exponential envelopes. Here the
//! same recipes are data ([`recipe`]); each one is rendered once into a mono
//! buffer at the device's sample rate, and a small mixer on the audio thread
//! plays buffers with a per-voice gain and a soft limiter in place of the
//! browser's compressor.
//!
//! Gameplay code only calls [`play`] / [`play_at`] (or [`on_event`] for sim
//! events); everything else is private. If there is no audio device the game
//! runs silent.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

/// Every sound the game makes (`S` in audio.js).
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
}

impl Sfx {
    pub const ALL: [Sfx; 18] = [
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
    ];
    fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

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
        Sfx::Gun => (
            0.05,
            const { &[noise(0.07, 2600.0, 900.0, 0.22, true, 1.2)] },
        ),
        Sfx::Auto => (
            0.06,
            const {
                &[
                    noise(0.1, 1500.0, 400.0, 0.3, true, 1.0),
                    tone(0.0, 0.08, 160.0, 70.0, 0.2, Sine),
                ]
            },
        ),
        Sfx::Cannon => (
            0.08,
            const {
                &[
                    noise(0.45, 900.0, 70.0, 0.7, false, 0.8),
                    tone(0.0, 0.35, 110.0, 38.0, 0.6, Sine),
                ]
            },
        ),
        Sfx::Arty => (
            0.1,
            const {
                &[
                    noise(0.8, 700.0, 50.0, 0.8, false, 0.8),
                    tone(0.0, 0.6, 90.0, 30.0, 0.7, Sine),
                ]
            },
        ),
        Sfx::Missile => (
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
        Sfx::BigBoom => (
            0.12,
            const {
                &[
                    noise(1.5, 900.0, 35.0, 1.0, false, 0.8),
                    tone(0.0, 1.1, 70.0, 24.0, 0.9, Sine),
                ]
            },
        ),
        Sfx::Jet => (0.6, const { &[noise(2.6, 300.0, 1600.0, 0.25, true, 0.7)] }),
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

struct Voice {
    buf: Arc<[f32]>,
    pos: usize,
    gain: f32,
}

struct Mixer {
    voices: Vec<Voice>,
}

struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    bufs: Vec<Arc<[f32]>>,
    state: Mutex<State>,
}

struct State {
    volume: f32,
    muted: bool,
    last: [Option<Instant>; Sfx::ALL.len()],
    /// Listener: camera target and zoom distance, metres.
    listener: (f32, f32, f32),
}

static AUDIO: OnceLock<Option<Audio>> = OnceLock::new();

/// Open the default output device on a thread of its own (the stream must
/// stay on the thread that made it on some platforms) and render every
/// effect for its sample rate. Safe to call more than once.
pub fn init() {
    AUDIO.get_or_init(|| {
        let mixer = Arc::new(Mutex::new(Mixer { voices: Vec::new() }));
        let (tx, rx) = std::sync::mpsc::channel::<Option<f32>>();
        let m2 = mixer.clone();
        let spawned = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
                let Some(stream) = open_stream(m2, &tx) else {
                    let _ = tx.send(None);
                    return;
                };
                if stream.play().is_err() {
                    let _ = tx.send(None);
                    return;
                }
                // Keep the stream alive for the life of the process.
                loop {
                    std::thread::park();
                }
            });
        if spawned.is_err() {
            return None;
        }
        let rate = rx.recv().ok().flatten()?;
        let bufs = Sfx::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| Arc::from(render(recipe(*s).1, rate, 0x9e37_79b9 ^ (i as u32 * 7919))))
            .collect();
        Some(Audio {
            mixer,
            bufs,
            state: Mutex::new(State {
                volume: 0.5,
                muted: false,
                last: [None; Sfx::ALL.len()],
                listener: (0.0, 0.0, 80.0),
            }),
        })
    });
}

fn open_stream(
    mixer: Arc<Mutex<Mixer>>,
    tx: &std::sync::mpsc::Sender<Option<f32>>,
) -> Option<cpal::Stream> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate.0 as f32;
    let err = |e| eprintln!("audio: {e}");
    macro_rules! build {
        ($t:ty) => {{
            let mixer = mixer.clone();
            device
                .build_output_stream(
                    &config,
                    move |data: &mut [$t], _| {
                        let mut tmp = vec![0.0f32; data.len() / channels];
                        mix(&mixer, &mut tmp);
                        for (frame, v) in data.chunks_mut(channels).zip(tmp) {
                            let s = <$t as cpal::FromSample<f32>>::from_sample_(v);
                            frame.fill(s);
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
    let _ = tx.send(Some(rate));
    Some(stream)
}

/// Fill `out` (mono) from the active voices, with a soft limiter.
fn mix(mixer: &Mutex<Mixer>, out: &mut [f32]) {
    let Ok(mut m) = mixer.lock() else { return };
    for v in &mut m.voices {
        let rest = &v.buf[v.pos.min(v.buf.len())..];
        for (o, s) in out.iter_mut().zip(rest) {
            *o += s * v.gain;
        }
        v.pos += out.len();
    }
    m.voices.retain(|v| v.pos < v.buf.len());
    for o in out.iter_mut() {
        // Soft knee: transparent at low levels, never clips.
        *o = *o / (1.0 + o.abs() * 0.6);
    }
}

fn start(s: Sfx, gain: f32) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let Ok(mut st) = a.state.lock() else { return };
    if st.muted || st.volume <= 0.0 {
        return;
    }
    let (gap, _) = recipe(s);
    let now = Instant::now();
    let slot = &mut st.last[s.index()];
    if slot.is_some_and(|t| now.duration_since(t).as_secs_f32() < gap) {
        return;
    }
    *slot = Some(now);
    let g = gain * st.volume;
    drop(st);
    if let Ok(mut m) = a.mixer.lock() {
        // Cap the voice count; drop the oldest.
        if m.voices.len() >= 48 {
            m.voices.remove(0);
        }
        m.voices.push(Voice {
            buf: a.bufs[s.index()].clone(),
            pos: 0,
            gain: g,
        });
    }
}

/// A sound with no position (interface, announcements).
pub fn play(s: Sfx) {
    start(s, 1.0);
}

/// A sound in the world, quieter with distance from the camera like the
/// browser (`g = (1 - d / (2 * zoom + 50))^2`, silent under 3%).
pub fn play_at(s: Sfx, x: f32, z: f32) {
    let Some(Some(a)) = AUDIO.get() else { return };
    let (lx, lz, ld) = a
        .state
        .lock()
        .map(|st| st.listener)
        .unwrap_or((0.0, 0.0, 80.0));
    let d = (x - lx).hypot(z - lz);
    let mut g = (1.0 - d / (ld * 2.0 + 50.0)).max(0.0);
    g *= g;
    if g >= 0.03 {
        start(s, g);
    }
}

pub fn set_listener(x: f32, z: f32, dist: f32) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            st.listener = (x, z, dist);
        }
    }
}

pub fn volume() -> f32 {
    match AUDIO.get() {
        Some(Some(a)) => a.state.lock().map_or(0.5, |s| s.volume),
        _ => 0.5,
    }
}

pub fn set_volume(v: f32) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            st.volume = v.clamp(0.0, 1.0);
        }
    }
}

pub fn set_muted(m: bool) {
    if let Some(Some(a)) = AUDIO.get() {
        if let Ok(mut st) = a.state.lock() {
            st.muted = m;
        }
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
}

/* ---------- game events -> sounds (render.js / ui.js call sites) ---------- */

use faultline_core::{DamageKind, GameEvent};

/// Shot sound by weapon (`shoot()` in render.js).
fn shot(kind: DamageKind) -> Option<Sfx> {
    use DamageKind as D;
    Some(match kind {
        D::Missile | D::Rocket | D::Sam | D::Thermo => Sfx::Missile,
        D::Cannon => Sfx::Cannon,
        D::Arty => Sfx::Arty,
        D::Autocannon => Sfx::Auto,
        D::Bullet | D::None => Sfx::Gun,
        D::Bomb | D::Kamikaze => return None,
        _ => Sfx::Gun,
    })
}

/// Play what an event sounds like. Battle sounds need the spot to be in
/// sight of the player (or a spectator); personal cues need the event to be
/// the player's own.
pub fn on_event(m: &crate::Match, ev: &GameEvent) {
    let g = m.src.game();
    let me = m.me;
    let team = g.players.get(me).map_or(0, |p| p.team);
    let mine = |o: usize| o == me && !m.spectate;
    let seen = |x: i32, z: i32| m.spectate || !g.fog || g.vision.visible(team, x, z);
    let at = |s: Sfx, x: i32, z: i32| {
        if seen(x, z) {
            play_at(s, x as f32 / 1000.0, z as f32 / 1000.0);
        }
    };
    match ev {
        GameEvent::Fired { kind, from, .. } => {
            if let Some(s) = shot(*kind) {
                at(s, from.0, from.1);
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
        GameEvent::RoundDown { at: p, .. } | GameEvent::Blast { at: p, .. } => {
            at(Sfx::Boom, p.0, p.1)
        }
        GameEvent::Intercepted { at: p, .. } => at(Sfx::Boom, p.0, p.1),
        GameEvent::MineBlast { .. } | GameEvent::Microwave { .. } => {}
        GameEvent::EntityDestroyed {
            building, at: p, ..
        } => {
            at(if *building { Sfx::BigBoom } else { Sfx::Boom }, p.0, p.1);
        }
        GameEvent::Sold { owner, .. } => {
            if mine(*owner) {
                play(Sfx::Cash);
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
                "carpet" | "mop" | "airdrop" | "strike" | "gunships" => Some(Sfx::Jet),
                "scudstrike" | "firestorm" | "hgv" | "shahedwave" | "tomahawk" | "dongfeng" => {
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
