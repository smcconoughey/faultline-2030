"""Salvage, for the Ashfall Front: drums, engines and noises made of scrap,
none of them hit twice alike, and a guitar played with a bottleneck. The
kit joins the other drums in players.DRUMS under names of its own."""
import numpy as np
from scipy.signal import butter, resample_poly, sosfilt

import band
import engine as E
import front
import players as P
import samples
from engine import BEAT, SR, eq, hash_, hz, midi


def _partials(n, f, a, d, rng, wob=0.0):
    """Ringing steel: partials at `f` Hz with levels `a` and decays `d`.
    A hard blow stretches the metal: it starts `wob` sharp and settles."""
    t = np.arange(n) / SR
    out = np.zeros(n)
    for f_, a_, d_ in zip(f, a, d):
        if f_ < 13000:
            m = min(n, int(d_ * 8 * SR) + 1)
            u = t[:m]
            p = f_ * (u + wob * 0.022 * (1 - np.exp(-u / 0.022)))
            out[:m] += a_ * np.sin(2 * np.pi * p + rng.random() * 6.28) * np.exp(-u / d_)
    return out


def _end(x, secs=0.05):
    m = int(secs * SR)
    x[-m:] *= np.linspace(1, 0, m)[:, None] if x.ndim == 2 else np.linspace(1, 0, m)
    return x


# The lid of an oil drum: a thin plate on a rim.
LID = (1.0, 1.61, 2.07, 2.33, 2.74, 3.02, 3.41, 3.72, 4.19, 4.77, 5.32, 6.1, 6.9, 7.8, 8.9)


def barrel(f=92, dec=0.15, air=0.7, hard=0.6, buzz=0.5, seed=1, drive=2.4, secs=0.6):
    """An oil drum hit on the lid: the lid's partials, the air inside, the
    loose rim that buzzes along, and the hammer."""
    n = int(secs * SR)
    t = np.arange(n) / SR
    side = []
    for s in (0, 1):
        # The low partials are the same on both sides, the rest is not.
        rng = np.random.default_rng(hash_(("barrel", seed)))
        lo = [_partials(n, [f * LID[k] * (1 + 0.008 * rng.standard_normal())], [1 / (1 + 0.45 * k)], [dec / (1 + 0.35 * k)], rng, 0.09) for k in range(3)]
        rng = np.random.default_rng(hash_(("barrel", seed, s)))
        q = np.array(LID[3:]) * (1 + 0.02 * rng.standard_normal(len(LID) - 3))
        k = np.arange(3, len(LID))
        x = sum(lo) + _partials(n, f * q, 0.9 * hard * rng.uniform(0.5, 1.2, len(k)) / (1 + 0.16 * k), dec / (1 + 0.24 * k), rng, 0.05)
        w = 0.62 * f + 55 * np.exp(-t / 0.012)
        x += air * np.sin(2 * np.pi * np.cumsum(w) / SR) * np.exp(-t / (dec * 0.8))
        z = rng.standard_normal(n)
        x += buzz * 1.6 * sosfilt(butter(1, [1300, 4600], "bandpass", fs=SR, output="sos"), z) * np.maximum(sum(lo), 0) ** 1.5
        x += hard * 1.3 * sosfilt(butter(1, [900, 5200], "bandpass", fs=SR, output="sos"), z) * np.exp(-t / 0.0035)
        side.append(x)
    x = np.stack(side, 1)
    return _end(band.hot(x / np.abs(x).max(), drive) * np.minimum(t / 0.0006, 1)[:, None]).astype(np.float32)


def sheet(lo=210, dec=0.12, much=60, crack=0.7, wob=0.03, seed=1, drive=2.2, secs=0.5, gap=88):
    """Sheet metal: a car door, a hatch, a corrugated roof. Its partials lie
    all over the place, about one every `gap` Hz from `lo` up."""
    n = int(secs * SR)
    t = np.arange(n) / SR
    side = []
    for s in (0, 1):
        rng = np.random.default_rng(hash_(("sheet", seed, s)))
        f = lo + gap * np.cumsum(rng.uniform(0.35, 1.65, much))
        f[0] = lo
        x = _partials(n, f, rng.uniform(0.3, 1.0, much) * (lo / f) ** 0.35, dec * (lo * 2.5 / f) ** 0.45 * rng.uniform(0.6, 1.4, much), rng, wob * rng.choice([-0.5, 1.0]))
        z = sosfilt(butter(1, [700, 7000], "bandpass", fs=SR, output="sos"), rng.standard_normal(n))
        x = x / np.abs(x).max() + crack * z * (np.exp(-t / 0.0025) + 0.35 * np.exp(-t / 0.03))
        side.append(x)
    x = np.stack(side, 1)
    return _end(band.hot(x / np.abs(x).max(), drive) * np.minimum(t / 0.0005, 1)[:, None]).astype(np.float32)


def recorded(match, step=1.0, fx="", secs=0.6):
    """Hammered brake drums, softest first."""
    z = sorted((q for q in samples.index(P.I + "Brake Drum") if match in q["name"]), key=lambda q: q["rms"])
    out = []
    for q in z:
        x = np.load(samples.CACHE + "/" + q["file"])[max(0, int((q["rise"] - 0.002) * SR)):]
        x = resample_poly(x, 100, int(round(100 * step)), axis=0)[:int(secs * SR)].astype(np.float32)
        x = eq(x, fx) if fx else x
        out.append(_end(x / np.abs(x).max()))
    return out


def door(n=6, tone=196, room=0.6, secs=0.20, drive=2.6, bang=0.8, rim=0.55, iron=0.4, seed=3):
    """What this kit has for a snare: a car door kicked shut on a real rim
    shot, a brake drum behind it, and a room with a gate."""
    top = band.shot("snare_14/rimshot/top", "sn_rims_vl[3-6]_", 0.45)
    drum = recorded("Hammer_", 1.35, "hp:200:2 lp:6500:1")
    out = []
    for i in range(n):
        k = 0.6 + 0.4 * i / max(1, n - 1)
        m = int(0.4 * SR)
        t = np.arange(m) / SR
        w = tone * (1 + 0.6 * np.exp(-t / 0.009))
        s = np.sin(2 * np.pi * np.cumsum(w) / SR) * np.exp(-t / 0.042)
        a = eq(top[int(i * (len(top) - 1) / max(1, n - 1))].astype(np.float32), "hp:160:2 peak:215:-8:1 shelf:2500:5")
        b = sheet(235 + 9 * (i % 3), 0.075, 54, 0.9, 0.03, seed * 10 + i, 2.0, 0.4)
        b = 0.72 * b + 0.28 * b[:, ::-1]
        d = band.lay((b, bang, 0.4), (a, rim, 0), (drum[i % len(drum)], iron, 0.8), (s, 0.5, 0))
        d = band.hot(d, drive * k)
        d = d * np.exp(-np.arange(len(d)) / (0.12 * SR))[:, None]
        r = band.gated_room(d, secs, hash_(("door", seed, i)), 260, 6500, slope=0.6)
        r = band.hot(r / np.sqrt((r ** 2).mean()) * 0.5, 1.5)
        out.append(band.shut(band.hot(band.lay((d, 1.0, 0), (r / np.abs(r).max(), room * 0.5, 0)), 1.3), 0.03 + secs, 0.02))
    return out


def can(dec=0.10, long=0.26, lid=0.42, n=6, **k):
    """The kick: the band's own, inside an oil drum."""
    out = []
    for i, x in enumerate(band.kicks(55, dec, 1.7, 2.4, n=n, long=long, **k)):
        b = eq(barrel(110 + 1.5 * (i % 3), 0.055, 0.0, 0.7, 0.7, 40 + i, 2.0, 0.3), "hp:150:2 lp:4200:1")
        out.append(band.shut(band.hot(band.lay((x, 1.0, 0), (b, lid * (0.6 + 0.4 * i / (n - 1)), 1.0)), 1.15), long, 0.03))
    return out


def links(dur=0.07, many=26, lo=2200, hi=7500, seed=1, shape="shake"):
    """A handful of chain: shaken once, or dragged and let go."""
    rng = np.random.default_rng(hash_(("links", seed, shape)))
    n = int((dur + 0.12) * SR)
    out = np.zeros((n, 2))
    u = rng.beta(1.6, 2.6, many) if shape == "shake" else np.sort(rng.random(many)) ** 0.8
    for a in u:
        m = int(0.06 * SR)
        f = rng.uniform(lo, hi) * np.array([1, 1.52, 2.17])
        x = _partials(m, f, (1, 0.6, 0.4), rng.uniform(0.004, 0.013, 3), rng) * rng.uniform(0.25, 1.0)
        i = int(a * dur * SR)
        p = rng.uniform(0.2, 0.8)
        out[i:i + m] += x[:, None] * np.array([np.cos(p * np.pi / 2), np.sin(p * np.pi / 2)])
    return _end(band.hot(out / np.abs(out).max(), 1.6), 0.02).astype(np.float32)


# ---------- the engine ----------

def fire(v=1.0, seed=1):
    """One stroke of an old one-cylinder engine: the bang in the pipe, the
    tank it stands on, the loose valve gear after it."""
    rng = np.random.default_rng(hash_(("fire", seed)))
    n = int(0.24 * SR)
    t = np.arange(n) / SR
    w = 73.4 + 60 * np.exp(-t / 0.014)
    x = np.sin(2 * np.pi * np.cumsum(w) / SR) * np.exp(-t / 0.040)
    z = rng.standard_normal(n)
    e = np.exp(-t / 0.022) * np.minimum(t / 0.002, 1)
    for f, q, g in ((165, 50, 1.6), (410, 110, 1.1), (880, 260, 0.5)):
        x += g * sosfilt(butter(1, [f - q, f + q], "bandpass", fs=SR, output="sos"), z) * e * (1.6 if f < 300 else 1)
    for at, g in ((0.052 + 0.004 * rng.random(), 0.16), (0.081 + 0.006 * rng.random(), 0.11)):
        i = int(at * SR)
        k = _partials(int(0.05 * SR), rng.uniform(1500, 3800, 4), (1, 0.7, 0.5, 0.4), (0.007, 0.006, 0.004, 0.003), rng)
        x[i:i + len(k)] += g * k
    x = np.tanh(2.0 * v * x) / np.tanh(2.0)
    return _end(np.stack([x, x], 1), 0.03).astype(np.float32)


def miss(seed=1):
    """The stroke that does not fire: only air and valves."""
    rng = np.random.default_rng(hash_(("miss", seed)))
    n = int(0.16 * SR)
    t = np.arange(n) / SR
    x = sosfilt(butter(1, [240, 900], "bandpass", fs=SR, output="sos"), rng.standard_normal(n)) * np.exp(-((t - 0.03) / 0.022) ** 2)
    k = _partials(int(0.05 * SR), rng.uniform(900, 2600, 4), (1, 0.7, 0.5, 0.4), (0.008, 0.006, 0.004, 0.003), rng)
    x[int(0.07 * SR):int(0.07 * SR) + len(k)] += 0.35 * k
    x = x / np.abs(x).max() * 0.8
    return _end(np.stack([x, x], 1), 0.03).astype(np.float32)


def _pipes(x, at=((130, 45, 1.0), (290, 80, 0.9), (620, 170, 0.6), (1500, 500, 0.25))):
    """An open exhaust."""
    return sum(g * sosfilt(butter(1, [f - q, f + q], "bandpass", fs=SR, output="sos"), x) for f, q, g in at)


def rev(beats, lo=16, hi=74, power=1.4, seed=1, drive=3.0, hold_=0.15):
    """A truck engine without a silencer, floored: it picks up from `lo` to
    `hi` firings a second and is cut dead."""
    rng = np.random.default_rng(hash_(("rev", seed)))
    n = int(beats * BEAT)
    u = np.linspace(0, 1, n)
    r = lo + (hi - lo) * np.minimum(u / (1 - hold_), 1) ** power
    r = r * (1 + 0.02 * sosfilt(butter(1, 9, fs=SR, output="sos"), rng.standard_normal(n)) * 30)
    p = np.cumsum(r) / SR
    x = np.zeros(n)
    # Four cylinders on two banks, none of them quite where it should be.
    for c, (off, g) in enumerate(((0.0, 1.0), (0.29, 0.7), (0.47, 0.9), (0.80, 0.6))):
        q = (p / 2 + off) % 1
        x += g * np.exp(-q * 26) * (1 - np.exp(-q * 400))
    z = rng.standard_normal(n)
    y = _pipes(x * (1 + 0.5 * z) - x.mean()) + 0.25 * sosfilt(butter(1, 900, "highpass", fs=SR, output="sos"), z) * x * (0.3 + u)
    y = np.tanh(drive * y / (np.sqrt((y ** 2).mean()) * 2.5))
    e = np.minimum(u / 0.04, 1) * (0.35 + 0.65 * u ** 1.3) * np.clip((1 - u) * n / (0.012 * SR), 0, 1)
    d = int(0.004 * SR)
    return (np.stack([y, 0.8 * y + 0.35 * np.roll(y, d)], 1) * e[:, None]).astype(np.float32)


def crank(beats, per=3, f=118, seed=1, tired=0.12):
    """The starter motor: `per` compressions a beat drag it down, one after
    the other, and it tires a little."""
    rng = np.random.default_rng(hash_(("crank", seed)))
    n = int(beats * BEAT)
    t = np.arange(n) / BEAT
    c = (0.5 - 0.5 * np.cos(2 * np.pi * per * t)) ** 1.6
    w = f * (1 - 0.30 * c) * (1 - tired * t / beats)
    p = np.cumsum(w) / SR
    x = band._osc(w, 0.4).astype(np.float64)
    x += 0.5 * np.sin(2 * np.pi * p * 11.0) * (0.4 + c) + 0.3 * np.sin(2 * np.pi * p * 17.2)
    x += 0.5 * sosfilt(butter(1, [500, 3000], "bandpass", fs=SR, output="sos"), rng.standard_normal(n)) * (0.3 + c)
    x = np.tanh(2.2 * sosfilt(butter(1, [110, 2400], "bandpass", fs=SR, output="sos"), x)) * (0.35 + 0.65 * c)
    x *= np.minimum(t / 0.05, 1) * np.clip((beats - t) / 0.04, 0, 1)
    return np.stack([x, x], 1).astype(np.float32)


def grinder(beats, f=310, seed=1, press=(0.15, 0.8)):
    """An angle grinder: it whines, bites from `press[0]` to `press[1]` of
    its time, slows down and throws sparks."""
    rng = np.random.default_rng(hash_(("grinder", seed)))
    n = int(beats * BEAT)
    u = np.linspace(0, 1, n)
    b = np.clip((u - press[0]) / 0.05, 0, 1) * np.clip((press[1] - u) / 0.05, 0, 1)
    b = b * (0.8 + 0.2 * np.sin(2 * np.pi * 9 * u + 1))
    w = f * np.minimum(u / 0.10, 1) ** 0.5 * (1 - 0.18 * b) * (1 - 0.7 * np.clip((u - 0.92) / 0.08, 0, 1))
    p = np.cumsum(w) / SR
    z = rng.standard_normal((n, 2))
    x = np.zeros((n, 2))
    for c in (0, 1):
        s = sum(np.sin(2 * np.pi * p * k * (1 + 0.0007 * c) + k) / k ** 0.5 for k in (1, 2, 3, 5, 8))
        g = sosfilt(butter(1, [1500, 6500], "bandpass", fs=SR, output="sos"), z[:, c]) * (0.08 + 1.5 * b) * (1 + 0.6 * np.sin(2 * np.pi * p * 2))
        x[:, c] = np.tanh(0.8 * s * (0.35 + 0.3 * b) + 1.4 * g)
    x *= (np.minimum(u / 0.05, 1) * np.clip((1 - u) / 0.05, 0, 1))[:, None]
    return x.astype(np.float32)


# ---------- the kit ----------

class Thrown(P.Made):
    """Made drums played by people who do not count: each stroke `ms` off."""

    def __init__(self, *xs, lead=0.0, ms=6.0):
        super().__init__(*xs, lead=lead)
        self.ms = ms

    def play(self, track, beat, v, pan=0.0, step=1.0, choke=None):
        i = int(np.clip(round(v * (len(self.xs) - 1) + track.rng.uniform(-1.4, 1.4)), 0, len(self.xs) - 1))
        v = v * (1 + 0.10 * track.rng.standard_normal())
        track.hit(self.xs[i], beat, 0.1 * max(v, 0.05) ** 1.6 / self.rms[i], step, pan, self.ms / 1000, choke, lead=self.lead)


P.DRUMS.update({
    "palm": lambda: P.Made(*[front.skin("low", 86, i + 1, 1.5 + 0.15 * i) for i in range(5)]),
    "slap": lambda: P.Made(*[front.skin("slap", 92, i + 11, 1.8 + 0.15 * i) for i in range(5)]),
    "fingers": lambda: P.Made(*[front.skin("rim", 92, i + 21, 1.4) for i in range(6)]),
    # Same pitch and fall for both kicks, so that they add up.
    "can": lambda: P.Stack(("can dry", 1.0, 1.0), heavy=0.8),
    # Short enough to leave the holes between the riff's notes open.
    "can dry": lambda: P.Made(*can(0.065, 0.16, 0.5)),
    "can big": lambda: P.Stack(("can short", 1.0, 1.0), heavy=1.0),
    "can short": lambda: P.Made(*can(0.10, 0.20, 0.5, real=0.7)),
    "can deep": lambda: P.Stack(("can long", 1.0, 1.0), heavy=1.0),
    "can long": lambda: P.Made(*can(0.17, 0.34, 0.5, real=0.75)),
    "door": lambda: P.Made(*door()),
    "door dry": lambda: P.Made(*door(5, 210, 0.15, 0.09, 2.0, 0.9, 0.5, 0.3, 5)),
    "barrel high": lambda: Thrown(*[barrel(146.8, 0.10, 0.6, 0.35 + 0.1 * i, 0.5, i) for i in range(5)]),
    "barrel": lambda: Thrown(*[barrel(110, 0.13, 0.7, 0.35 + 0.1 * i, 0.5, i + 10) for i in range(5)]),
    "barrel low": lambda: Thrown(*[barrel(73.4, 0.19, 0.8, 0.35 + 0.1 * i, 0.6, i + 20, secs=0.8) for i in range(5)], ms=4.0),
    "barrel far": lambda: Thrown(*[eq(barrel(73.4, 0.24, 0.9, 0.2, 0.2, i + 30, secs=0.9), "lp:1100:1") for i in range(4)], ms=9.0),
    "roof": lambda: Thrown(*[sheet(128, 0.42, 110, 0.6, 0.05, i, 2.0, 1.6, 62) for i in range(4)]),
    "hatch": lambda: Thrown(*[sheet(262, 0.09, 44, 0.8, 0.02, i + 9, 2.4, 0.45) for i in range(5)]),
    "links": lambda: Thrown(*[links(0.05 + 0.008 * i, 16 + 5 * i, seed=i) for i in range(6)], ms=5.0),
    "links far": lambda: Thrown(*[links(0.5, 60, 1400, 4200, i, "drag") for i in range(4)], ms=12.0),
    "fire": lambda: Thrown(*[fire(0.7 + 0.1 * i, i) for i in range(6)], ms=3.5),
    "miss": lambda: Thrown(*[miss(i) for i in range(6)], ms=6.0),
    "boots loose": lambda: Thrown(*[band.boots(22, 0.026, 0.8, i % 2, i + 60, 1.4) for i in range(6)], lead=0.06, ms=5.0),
    "boots yard": lambda: Thrown(*[band.boots(30, 0.034, 0.16, i % 2, i + 80, 1.0) for i in range(6)], lead=0.06, ms=7.0),
    "drum iron": lambda: Thrown(*recorded("Hammer", 1.0, "hp:180"), ms=6.0),
})


# ---------- the bottleneck ----------

def tune(text, bar=0, up=0):
    """A line in the twelve eighths of a bar: 'D4:2 A4:4/ r:1'. '/' is
    reached along the string from the note before, without a new stroke;
    '~' shakes, '\\' falls off at the end."""
    out = []
    at = 0
    for tok in text.replace("|", " ").split():
        n, d = tok.split(":")
        k = d.lstrip("0123456789")
        d = int(d[:len(d) - len(k)])
        if n != "r":
            out.append((bar * 4 + at / 3, d / 3, midi(n) + up, k))
        at += d
    assert at % 12 == 0, (at, text)
    return out


def bottleneck(take, notes, v=0.85, scoop=1.3, wide=0.32, move=0.19, other=()):
    """A line played with a piece of pipe on the finger: one stroke carries
    several notes, every stroke is scooped up to, long notes shake. `other`
    are strings that go along under the pipe, in semitones."""
    runs = []
    for q in notes:
        if "/" in q[3] and runs and abs(runs[-1][-1][0] + runs[-1][-1][1] - q[0]) < 0.01:
            runs[-1].append(q)
        else:
            runs.append([q])
    rng = take.rng
    for r in runs:
        at, d = r[0][0], r[-1][0] + r[-1][1] - r[0][0]
        t = np.arange(0, d + 0.1, 0.02)
        c = -scoop * rng.uniform(0.7, 1.3) * np.clip(1 - t / 0.12, 0, 1) ** 1.4
        for a, b in zip(r, r[1:]):
            # The slide begins before the beat and is there just after it.
            x = np.clip((t - (b[0] - at) + 0.6 * move) / move, 0, 1)
            c = c + (b[2] - a[2]) * x * x * (3 - 2 * x)
        for q in r:
            if "~" in q[3] or q[1] > 0.99:
                u = t - (q[0] - at) - 0.30
                w = wide * np.clip(u / 0.45, 0, 1) * (u < q[1] - 0.30)
                c = c + w * np.sin(2 * np.pi * (2.7 + 0.1 * rng.standard_normal()) * u)
        if "\\" in r[-1][3]:
            c = c - 5 * np.clip((t - (d - 0.36)) / 0.36, 0, 1) ** 1.6
        take.string(r[0][2], at, d * 0.98, v * rng.uniform(0.93, 1.07), 0.0, list(zip(t, c)), 0, fade=0.035)
        for i, k in enumerate(other):
            take.string(r[0][2] + k, at, d * 0.98, v * 0.75, 0.0, list(zip(t, c)), i + 1, off=0.004, fade=0.035)


def drag(take, hits, v=0.9, mute=2.4, slide=0.17, **k):
    """A riff on slack strings: a single-string note marked '/' is dragged
    up to from wherever the hand was, the rest is Take.play."""
    last = None
    for h in hits:
        if "'" in h.marks and "/" in h.marks and not h.mute:
            a = np.clip((last if last is not None else h.root - 3) - h.root, -5, 5) or -3
            t = np.arange(0, h.dur + 0.1, 0.02)
            c = a * np.clip(1 - (t - 0.03) / slide, 0, 1) ** 1.2
            c = c + 0.24 * np.clip((t - 0.3) / 0.3, 0, 1) * np.sin(2 * np.pi * 2.6 * t)
            u = min(1.0, v * (1.18 if "!" in h.marks else 1.0))
            take.string(h.root, h.at, h.dur - 0.03, u, 0.0, list(zip(t, c)), 0)
            take.string(h.root + 12, h.at, h.dur - 0.03, u * 0.45, 0.0, list(zip(t, c)), 1, off=0.003)
        else:
            take.play([h], v, mute, **k)
        last = h.root
