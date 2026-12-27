"""What stands in front of the guitars: the one sound every nation has to
itself. It is synthesised here, or made of the drums of players.py and of the
footsteps the game itself uses (CC0, see AUDIO_CREDITS.md)."""
import glob
import os

import numpy as np
import soundfile as sf
from scipy.signal import butter, iirpeak, lfilter, sosfilt

import band
import engine as E
import players as P
from engine import BEAT, SR, db, hash_, hz


def _slow(n, rng, rate=3.0):
    """A wander between about -1 and 1."""
    k = int(n * rate / SR) + 4
    return np.interp(np.linspace(0, k - 1, n), np.arange(k), rng.standard_normal(k) * 0.6)


# Where a deep voice is loud, by vowel: Hz, dB, width in Hz.
VOWELS = {"u": ((320, 0, 70), (680, -11, 90), (2250, -25, 160), (2800, -27, 200)),
          "o": ((430, 0, 80), (790, -5, 100), (2350, -19, 160), (2800, -20, 200)),
          "a": ((640, 0, 90), (1060, -3, 110), (2450, -14, 170), (2900, -15, 220))}


def voices(m, dur, vowel="o", to="a", men=12, v=0.8, drive=2.2, seed=0, r=0.14, breath=0.10):
    """A row of machines that hum like men on one low note, `dur` in beats:
    buzzing sources, each a little out and a little late, through the
    formants of `vowel`, which open to those of `to`. No words."""
    rng = np.random.default_rng(hash_(("voices", m, seed)))
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    t = np.arange(n) / SR
    out = np.zeros((n, 2), np.float32)
    for i in range(men):
        c = 13 * rng.standard_normal() + 11 * _slow(n, rng) - 60 * np.exp(-t / 0.05)
        c = c + 9 * np.clip((t - 0.3) / 0.5, 0, 1) * np.sin(2 * np.pi * rng.uniform(4.2, 5.4) * t + 6 * rng.random())
        x = band._osc(hz(m) * 2 ** (c / 1200), 0.0) + breath * (0.4 + 0.6 * np.exp(-t / 0.05)) * rng.standard_normal(n)
        late = rng.uniform(0.0, 0.028)
        x = x * np.clip((t - late) / 0.03, 0, 1) * np.clip((s + r * rng.uniform(0.5, 1) - t) / r, 0, 1) ** 1.5
        a = rng.uniform(0.1, 0.9) * np.pi / 2
        out += np.stack([x * np.cos(a), x * np.sin(a)], 1).astype(np.float32)

    def mouth(k):
        y = 0.05 * sosfilt(butter(1, 500, fs=SR, output="sos"), out, axis=0)
        for f, g, w in VOWELS[k]:
            y = y + lfilter(*iirpeak(f, f / w, fs=SR), out, axis=0) * db(g)
        return y
    u = np.clip(t / max(0.12, 0.45 * s), 0, 1)[:, None] if to != vowel else 0
    y = mouth(vowel) * (1 - u) + (mouth(to) * u if to != vowel else 0)
    y = y / (np.percentile(np.abs(y), 99) + 1e-9)
    return (np.tanh(drive * y) / np.tanh(drive) * 0.35 * v).astype(np.float32)


def horn(m, dur, v=0.9, notes=(0, 12), drive=3.0, seed=0, scoop=0.9, last=0.05):
    """A blast from a row of klaxons, `dur` in beats: saws that are pushed up
    to the note, a filter that bursts open, then a horn of tin."""
    rng = np.random.default_rng(hash_(("horn", m, seed)))
    s = dur * BEAT / SR
    n = int((s + last) * SR)
    t = np.arange(n) / SR
    out = np.zeros((n, 2), np.float32)
    for i, k in enumerate(notes):
        for c in (-8, 1, 7):
            f = hz(m + k) * 2 ** ((c + 2 * rng.standard_normal() - 100 * scoop * np.exp(-t / 0.022)) / 1200)
            x = band._osc(f, 0.0) * (1 if i == 0 else 0.7)
            a = (0.5 + 0.055 * c) * np.pi / 2
            out += np.stack([x * np.cos(a), x * np.sin(a)], 1).astype(np.float32)
    cut = 260 + 3600 * v * (1 - np.exp(-t / 0.010)) * (0.42 + 0.58 * np.exp(-t / 0.11))
    y = E._ladder(out * 0.4, cut, 0.9, 1.4)
    y = np.tanh(drive * y)
    y = y + 0.9 * lfilter(*iirpeak(1150, 2.2, fs=SR), y, axis=0) + 0.4 * lfilter(*iirpeak(560, 2.0, fs=SR), y, axis=0)
    return (y * E.env(n, 0.003, 0.3, 0.75, s, last)[:, None] * 0.3 * v).astype(np.float32)


def massed(xs, men=26, spread=0.007, tune=0.05, seed=1, secs=0.5, drive=1.5):
    """One stroke of a whole row of drummers: `xs` struck by `men`, no two at
    the same moment, 30 ms in."""
    rng = np.random.default_rng(hash_(("massed", seed)))
    n = int(secs * SR)
    out = np.zeros((n, 2))
    for i in range(men):
        x = xs[int(rng.integers(len(xs)))].mean(1)
        k = 1 + tune * rng.standard_normal()
        x = np.interp(np.arange(int(min(len(x) / k, n - 1))) * k, np.arange(len(x)), x)
        x = x / (np.abs(x).max() + 1e-9) * rng.uniform(0.6, 1.0)
        at = int(SR * np.clip(0.03 + spread * rng.standard_normal(), 0, 0.06))
        x = x[:n - at]
        a = (i + 0.5) / men * np.pi / 2
        out[at:at + len(x), 0] += x * np.cos(a)
        out[at:at + len(x), 1] += x * np.sin(a)
    t = np.arange(n) / SR
    return (band.hot(out / np.abs(out).max(), drive) * np.clip((secs - t) / 0.08, 0, 1)[:, None]).astype(np.float32)


def steps(name):
    """The recorded footsteps of the game: "stone" or "snow" on gravel."""
    out = []
    for p in sorted(glob.glob(os.path.join(os.path.dirname(__file__), f"../../audio/fx/step-{name}_*.ogg"))):
        x, r = sf.read(p, dtype="float32", always_2d=True)
        x = np.stack([np.interp(np.arange(int(len(x) * SR / r)) * r / SR, np.arange(len(x)), x[:, c]) for c in (0, -1)], 1)
        k = int(np.argmax(np.abs(x).max(1) > 0.25 * np.abs(x).max()))
        out.append(x[max(0, k - 60):])
    return out


def column(men=44, spread=0.016, low=0.78, gravel=0.5, heel=0.5, foot=0, seed=1):
    """One step of a column on a hard road: that many recorded steps, tuned
    down until they weigh what boots weigh, with grit under them. 30 ms in."""
    rng = np.random.default_rng(hash_(("column", seed, foot)))
    down = lambda xs, k: [np.stack([np.interp(np.arange(int(len(x) / k)) * k, np.arange(len(x)), x[:, c]) for c in (0, 1)], 1) for x in xs]
    k = low * (1.0 if foot else 1.07)
    a = massed(down(steps("stone"), k), men, spread, 0.09, int(rng.integers(1 << 30)), 0.42, 1.8)
    b = massed(down(steps("snow"), k), men // 2, 1.6 * spread, 0.09, int(rng.integers(1 << 30)), 0.42, 1.3)
    c = E.eq(band.boots(men, spread, 0.6, foot, seed + 300, 0.0), "lp:260:1")[int(0.03 * SR):]
    return band.lay((a, 1.0, 0), (b, gravel, 6), (c, heel, 0)).astype(np.float32)


P.DRUMS.update({
    # A column on the road, with nothing between it and the listener.
    "platoon left": lambda: P.Made(*[column(foot=0, seed=i) for i in range(6)], lead=0.03),
    "platoon right": lambda: P.Made(*[column(foot=1, seed=i) for i in range(6)], lead=0.03),
})


def skin(kind="low", f=84, seed=1, drive=1.7):
    """A big drum played with the hand: "low" the flat of it in the middle,
    "rim" the fingers at the edge, "slap" both held down."""
    rng = np.random.default_rng(hash_(("skin", kind, seed)))
    n = int(0.6 * SR)
    t = np.arange(n) / SR
    f = f * (1 + 0.015 * rng.standard_normal())
    # Partials of a round head, how loud and how long, for each stroke.
    parts, dec, flesh, bend = {
        "low": (((1, 0.9), (1.59, 0.55), (2.14, 0.4), (2.65, 0.28), (3.5, 0.18)), 0.105, ((180, 900, 0.022, 5.0), (900, 4500, 0.006, 6.0)), 0.30),
        "rim": (((1.59, 0.10), (3.5, 0.6), (4.06, 0.7), (4.83, 0.65), (5.98, 0.5), (7.6, 0.3)), 0.065, ((1400, 6500, 0.006, 1.9), (2600, 8500, 0.022, 0.35)), 0.04),
        "slap": (((1, 0.25), (2.14, 0.6), (3.16, 0.6), (4.4, 0.5), (6.1, 0.35)), 0.036, ((700, 3800, 0.011, 2.4), (2200, 7500, 0.004, 1.0)), 0.10)}[kind]
    x = np.zeros(n)
    for q, g in parts:
        w = f * q * (1 + bend * np.exp(-t / 0.018)) * (1 + 0.008 * rng.standard_normal())
        x += g * np.sin(2 * np.pi * np.cumsum(w) / SR + rng.random()) * np.exp(-t * (0.6 + 0.4 * q) / dec)
    x = np.stack([x, x], 1)
    for lo, hi, d, g in flesh:
        x += band.bandnoise(n, lo, hi, rng) * (np.exp(-t / d) * g)[:, None]
    return (band.hot(x * 0.7, drive) * (np.minimum(t / 0.0009, 1) * np.clip((0.6 - t) / 0.1, 0, 1))[:, None]).astype(np.float32)


def course(take, notes, v=0.9, per=3, drone=None):
    """A line on a short-necked, fretless instrument: strings in pairs, dry,
    so a note only lasts by being struck again, `per` times a beat and twice
    that at the end of a long one. '/' slides there from the note before."""
    rng, last = take.rng, None
    for at, d, m, marks in notes:
        k = max(1, int(round(d * per)))
        times = [(i / per, 1 / per) for i in range(k)]
        if k > 4:
            times = times[:-2] + [((k - 2) / per + i / per / 2, 0.5 / per) for i in range(4)]
        for i, (q, long) in enumerate(times):
            u = v * (1.0 if i == 0 else 0.70 if i % 2 == 0 else 0.56) * rng.uniform(0.93, 1.05)
            if long < 1 / per:
                u *= 0.7 + 0.12 * (i - len(times) + 4)
            bend = None
            if i == 0 and last is not None:
                step = np.clip(last - m, -5, 5) if "/" in marks else 1.0 if d >= 0.66 else 0
                w = 0.16 if "/" in marks else 0.05
                bend = [(0, step), (w * 0.4, step), (w, 0)] if step else None
            hold = long * (1.4 if i + 1 < len(times) else 0.95)
            for s, c in ((0, 0.0), (1, 0.09)):
                b = [(0, c), (9, c)] if bend is None else [(x, y + c) for x, y in bend]
                take.string(m, at + q, hold, u * (1 - 0.1 * s), 1.1, b, s, off=0.0035 * s, fade=0.02)
            if drone is not None and i == 0:
                take.string(drone(at), at, min(d, 1.0), u * 0.6, 1.0, None, 3)
        last = m


def through(hits, most=2.0):
    """The chords of a riff left to ring until the next is struck: what is
    chugged between them goes."""
    out = []
    for h in sorted(hits, key=lambda h: h.at):
        if not h.mute:
            out.append(band.Hit(h.at, h.dur, h.root, False, h.marks))
        elif out and h.at - (out[-1].at + out[-1].dur) < 0.3:
            out[-1].dur = min(most, h.at + h.dur - out[-1].at)
    return out


def aside(t, gain, lo=1500, hi=4000):
    """The part makes room between `lo` and `hi` Hz, where `gain` says so."""
    b = E.eq(t.buf, f"hp:{lo}:2 lp:{hi}:2")
    t.buf -= b * (1 - gain)[:, None]


def chop(song, on=0.58, per=4, floor=-34.0, ms=2.5):
    """The gain of a gate that a sequencer opens `per` times a beat."""
    x = np.arange(song.n) * per / BEAT % 1
    e = ms / 1000 * SR * per / BEAT
    g = np.clip(x / e, 0, 1) * np.clip((on - x) / e, 0, 1)
    lo = db(floor)
    return (lo + (1 - lo) * g).astype(np.float32)
