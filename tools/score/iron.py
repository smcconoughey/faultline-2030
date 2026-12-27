"""Heavier and stricter tools for the band: chords dragged along the neck, a
tank engine and its tracks, steel under load, a drop hammer, a great snare
and great boots."""
import numpy as np
from scipy.signal import butter, sosfilt

import band
import engine as E
import front
import players as P
from band import Hit
from engine import BEAT, SR, eq, hash_, hz


# ---------- strings ----------

def drag(tk, root, at, dur, path, v=0.9, chord=None, fade=0.02):
    """One stroke on a chord that then slides: `path` is [(beats after the
    stroke, semitones from `root`)]."""
    for i, k in enumerate(tk.chord if chord is None else chord):
        tk.string(root + k, at, dur, v * (1, 0.92, 0.7)[min(i, 2)], 0.0, path, i, off=0.0022 * i, fade=fade)


def pump(hits, every=0.5, up=0):
    """The same riff under the palm: an accent where a chord begins, then
    chugs `every` so many beats for as long as it would ring."""
    out = []
    for h in hits:
        if h.mute:
            out.append(Hit(h.at, h.dur, h.root + up, True, h.marks))
            continue
        k = 0
        while k * every < h.dur - 0.01:
            out.append(Hit(h.at + k * every, min(every, h.dur - k * every), h.root + up, True, "!" if k == 0 else ""))
            k += 1
    return out


def growler(t, hits, v=0.85, up=0, length=0.9, **k):
    """The riff on E.growl, the saturated bass that moves."""
    for h in hits:
        u = min(1.0, v * (1.15 if "!" in h.marks else 0.6 if "," in h.marks else 1.0))
        t.add(E.growl(h.root + up, h.dur * length, at=h.at, v=u, **k) * np.float32(u ** 1.6), h.at)


def place(t, x, at, g=1.0):
    """`x` with its loudest 50 ms at `g`."""
    p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
    t.add((x / p * 0.1 * g).astype(np.float32), at)


def pulse(roots, low="E2", home="E", bar=0):
    """Two even eighths for every beat, whatever happens: 'E E Bb E' is a
    bar. The home note is muted; the others are let ring to the next stroke."""
    out = []
    for i, r in enumerate(roots.replace("|", " ").split()):
        m = r == home
        k = r.lower() if m else r
        out += [f"{k}! . {k} ." if m else f"{k}! = {k} ="]
    return band.tab(" | ".join(" ".join(out[i:i + 4]) for i in range(0, len(out), 4)), bar, low)


# ---------- machines ----------

def diesel(rev, m=35, seed=1, rough=0.35):
    """Twelve cylinders, one ring long: `rev` is a curve of semitones over
    the firing note `m`. No two cylinders fire alike, which is the lope."""
    n = len(rev)
    rng = np.random.default_rng(hash_(("diesel", seed)))
    p = np.cumsum(hz(m) * 2.0 ** (np.asarray(rev, np.float64) / 12)) / SR
    p *= max(1, round(p[-1] / 12)) * 12 / p[-1]
    k = np.minimum(p.astype(np.int64), int(round(p[-1])) - 1)
    u = p - k
    a = (1 + rough * rng.standard_normal(12))[k % 12] * (1 + 0.10 * rng.standard_normal(k[-1] + 1))[k]
    x = a * (np.exp(-6 * u) - np.exp(-34 * u))
    z = E.ring(rng.standard_normal(n).astype(np.float32), lambda h: 1 / (1 + (180 / h) ** 4) / (1 + (h / 1500) ** 4))
    x = (x - x.mean() + 0.8 * z * a * np.exp(-4 * u)).astype(np.float32)
    x = eq(x, "hp:40 peak:95:5:1.6 peak:215:6:2 peak:480:5:2.5 lp:1700:1")
    return np.tanh(1.6 * x / (np.sqrt((x ** 2).mean()) * 2)).astype(np.float32)


def groan(beats, m=40, path=((0, 0), (1, 0)), seed=1):
    """Steel under load: it sticks, slips and slides. `path` is [(0..1 of
    the way, semitones from `m`)]."""
    n = int(beats * BEAT)
    t = np.linspace(0, 1, n)
    out = np.zeros((n, 2))
    for side in (0, 1):
        rng = np.random.default_rng(hash_(("groan", seed, side)))
        w = sosfilt(butter(1, 9, fs=SR, output="sos"), rng.standard_normal(n))
        w = w / (np.abs(w).max() + 1e-9)
        f = hz(m) * 2 ** ((np.interp(t, [p[0] for p in path], [p[1] for p in path]) + 0.45 * w) / 12)
        x = band._osc(f, 0.0).astype(np.float64) * (0.45 + 0.55 * np.clip(0.5 + 1.6 * np.roll(w, 3000), 0, 1))
        y = 0.25 * sosfilt(butter(2, 260, fs=SR, output="sos"), x)
        for q, g in ((1.0, 1.0), (1.47, 0.8), (2.09, 0.7), (3.39, 0.45), (5.17, 0.25)):
            c = 205 * q * (1 + 0.015 * rng.standard_normal())
            y += g * sosfilt(butter(1, [c * 0.95, c * 1.05], "bandpass", fs=SR, output="sos"), x)
        out[:, side] = y
    return (out / np.abs(out).max() * (np.minimum(t / 0.18, 1) ** 1.5 * np.minimum((1 - t) / 0.10, 1))[:, None]).astype(np.float32)


def howl(beats, m=76, seed=1):
    """An empty loudspeaker on a mast, left open: hum, hiss, and the feedback
    that creeps up and is turned down again."""
    n = int(beats * BEAT)
    t = np.arange(n) / SR
    u = t / t[-1]
    rng = np.random.default_rng(hash_(("howl", seed)))
    f = hz(m) * (1 + 0.004 * np.sin(2 * np.pi * 0.7 * t) + 0.012 * u)
    p = 2 * np.pi * np.cumsum(f) / SR
    x = (np.sin(p) + 0.25 * np.sin(2 * p + 1)) * np.sin(np.pi * u) ** 3 * 0.6
    x += 0.5 * np.sin(2 * np.pi * 100 * t) ** 5 + 0.10 * rng.standard_normal(n)
    x = sosfilt(butter(2, [380, 2600], "bandpass", fs=SR, output="sos"), np.tanh(1.5 * x))
    x = x * np.minimum(np.minimum(t / 0.03, 1), (t[-1] - t) / 0.05)
    return np.stack([x, x], 1).astype(np.float32)


# ---------- drums ----------

P.DRUMS.update({
    # The anvil of a drop forge, with a rail that goes on ringing under it.
    "great anvil": lambda: P.Stack(("anvil", 1.0, 0.72), ("great rail", 0.55, 1.0), ("brake drum", 0.35, 0.5)),
    "great rail": lambda: P.Made(*[band.steel(246.9, 0.75, 0.55 + 0.1 * i, i + 30, 2.4) for i in range(3)]),
    # On F sharp, the fifth under a riff in B.
    "deep kick": lambda: P.Stack(("deep kick dry", 1.0, 1.0), heavy=0.9),
    "deep kick dry": lambda: P.Made(*band.kicks(46.25, 0.11, 2.6, 2.4, 190, real=0.65, long=0.23)),
    "deep kick big": lambda: P.Stack(("deep kick long", 1.0, 1.0), ("thump", 0.45, 1.0), heavy=1.0),
    "deep kick long": lambda: P.Made(*band.kicks(46.25, 0.24, 2.0, 3.0, 190, real=0.85, long=0.46)),
    "great snare": lambda: P.Made(*band.snares(tune=0.74, body=132, crack=1.0, room=1.0, secs=0.42, drive=2.6, rattle=0.45, seed=7)),
    "great snare dry": lambda: P.Made(*band.snares(tune=0.80, body=140, crack=0.95, room=0.22, secs=0.15, drive=2.0, rattle=0.6, seed=8)),
    "great left": lambda: P.Made(*[eq(band.boots(60, 0.015, 0.7, 0, i + 40, 0.6), "low:95:5") for i in range(5)], lead=0.06),
    "great right": lambda: P.Made(*[eq(band.boots(60, 0.015, 0.7, 1, i + 40, 0.6), "low:95:5") for i in range(5)], lead=0.06),
    "link": lambda: P.Made(*[E.clank(f, 0.045, 2.2, 0.9, i) for i, f in enumerate((410, 455, 380, 432))]),
    # Drill: eighty heels within a few milliseconds, and as many hands.
    "drill left": lambda: P.Made(*[band.boots(80, 0.0055, 1.0, 0, i + 60, 0.35) for i in range(5)], lead=0.06),
    "drill right": lambda: P.Made(*[band.boots(80, 0.0055, 1.0, 1, i + 60, 0.35) for i in range(5)], lead=0.06),
    "drill far": lambda: P.Made(*[band.boots(80, 0.011, 0.15, i % 2, i + 70) for i in range(6)], lead=0.06),
    # Two dozen of the low drums and as many of the high ones, one stroke.
    "corps low": lambda: P.Made(*[front.massed([eq(np.asarray(x, np.float32), "peak:65:4:1 peak:380:3:0.8 peak:2800:8:0.7") for x in band.toms("tom_22", 0.95)[-3:] + band.toms("tom_18", 0.88)[-3:]], 24, 0.006, seed=i, secs=0.5, drive=1.6 + 0.2 * i) for i in range(4)], lead=0.03),
    "corps side": lambda: P.Made(*[front.massed(band.snares(1.18, 220, 1.1, 0.06, 0.06, 1.6, rattle=1.1, ring=0.09, seed=41), 28, 0.006, seed=i + 9, secs=0.3) for i in range(5)], lead=0.03),
    "massed hands": lambda: P.Made(*[band.clapping(70, 0.007, i + 30) for i in range(4)], lead=0.03),
    # A short hard kick on B, over a bass on E.
    "pile": lambda: P.Stack(("pile dry", 1.0, 1.0), heavy=0.8),
    "pile dry": lambda: P.Made(*band.kicks(61.7, 0.07, 3.0, 2.4, 230, real=0.6, long=0.20)),
    "pile big": lambda: P.Stack(("pile long", 1.0, 1.0), heavy=1.0),
    "pile long": lambda: P.Made(*band.kicks(61.7, 0.11, 2.4, 3.0, 230, real=0.8, long=0.25)),
    "tin snare": lambda: P.Made(*band.snares(tune=1.12, body=228, crack=1.0, room=0.35, secs=0.13, drive=2.4, rattle=0.8, seed=9)),
    "tin snare dry": lambda: P.Made(*band.snares(tune=1.18, body=236, crack=0.9, room=0.08, secs=0.07, drive=1.8, rattle=0.9, seed=10)),
    "stamp": lambda: P.Made(*[E.clank(f, 0.10, 3.0, 0.8, i + 3) for i, f in enumerate((233, 236, 231))]),
    "loom": lambda: P.Made(*[E.clank(f, 0.012, 1.8, 1.4, i + 11) for i, f in enumerate((910, 980, 860, 1040))]),
    "hammer": lambda: P.Stack(("thump", 1.0, 0.92), ("clank", 0.9, 0.8), ("rail", 0.4, 0.75), heavy=1.0),
})
