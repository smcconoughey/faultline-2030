"""The drums, and the figures they play."""
import re

import numpy as np

import band
import engine as E
import samples
from engine import midi

C = "VCSL/"
I = C + "Idiophones/Struck Idiophones/"
M = C + "Membranophones/Struck Membranophones/"


class Drum:
    """One-shots at several strengths, evened out so a pattern can ask for
    0..1 and get a steady rise in weight and brightness."""

    def __init__(self, folder, match, loose=0.004, step=1.0, fx=""):
        z = [q for q in samples.index(folder) if re.search(match, q["name"])]
        assert z, (folder, match)
        self.z = sorted(z, key=lambda q: q["rms"])
        self.x = [np.load(samples.CACHE + "/" + q["file"]) for q in self.z]
        if fx:
            self.x = [E.eq(x, fx) for x in self.x]
        self.loose, self.step, self.last = loose, step, -1

    def play(self, track, beat, v, pan=0.0, step=1.0, choke=None):
        k = v * (len(self.z) - 1)
        i = int(np.clip(round(k + track.rng.uniform(-0.8, 0.8)), 0, len(self.z) - 1))
        if i == self.last and len(self.z) > 1:
            i = i - 1 if i else 1
        self.last = i
        track.hit(self.x[i], beat, 0.1 * v ** 1.6 / self.z[i]["rms"], self.step * step, pan, self.loose, choke,
                  lead=max(self.z[i]["rise"] - 0.006, 0.0))


class Hit:
    """A synthesised one-shot with the same interface."""

    def __init__(self, *xs):
        self.xs = xs

    def play(self, track, beat, v, pan=0.0, step=1.0, choke=None):
        x = self.xs[int(track.rng.integers(len(self.xs)))]
        track.hit(x, beat, 0.35 * v ** 1.4, step, pan, 0.001, choke)


class Made:
    """Synthesised one-shots at the recorded drums' level: the harder the
    stroke, the later in the list. The beat is `lead` seconds in."""

    def __init__(self, *xs, lead=0.0):
        self.xs, self.lead = xs, lead
        self.rms = [float(np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())) for x in xs]

    def play(self, track, beat, v, pan=0.0, step=1.0, choke=None):
        i = int(np.clip(round(v * (len(self.xs) - 1) + track.rng.uniform(-0.6, 0.6)), 0, len(self.xs) - 1))
        track.hit(self.xs[i], beat, 0.1 * v ** 1.6 / self.rms[i], step, pan, 0.001, choke, lead=self.lead)


class Stack:
    """Drums struck as one: (name, gain, step) each. The strokes of a
    `heavy` one are noted down, so that the low bus can make room."""

    def __init__(self, *parts, heavy=0.0):
        self.parts, self.heavy = parts, heavy

    def play(self, track, beat, v, pan=0.0, step=1.0, choke=None):
        for name, g, st in self.parts:
            drum(name).play(track, beat, min(v * g, 1.4), pan, st * step, choke)
        if self.heavy:
            track.song.hits.setdefault(track.layer, []).append((beat, self.heavy * min(v, 1.0)))


# Tuned toward D and A, so the drums sit in the key.
DRUMS = {
    "field drum": lambda: Drum(M + "Snare Drum, Rope Tension/Low", "tsn|_sn_", step=0.93),
    "brake drum": lambda: Drum(I + "Brake Drum", "Hammer"),
    "anvil": lambda: Drum(I + "Anvil", "Hit"),
    "sub": lambda: Hit(E.boom(82, 36.7, 0.6, 0.05, 1.8)),
    # The great drum: synthesised body, a recorded head and shell over it.
    "thump": lambda: Made(*[E.thump(hit=90 + 35 * i, dec=0.23, skin=0.5 + 0.25 * i, shell=0.7, drive=1.4 + 0.3 * i, seed=i + 1) for i in range(4)]),
    "clank": lambda: Made(*[E.clank(f, d, 2 + i, 0.4 + 0.1 * i, i) for i, (f, d) in enumerate(((168, 0.22), (171, 0.3), (165, 0.38)))]),
    "forge": lambda: Stack(("clank", 1.0, 1.0), ("brake drum", 0.55, 0.6), ("anvil", 0.4, 0.55)),
    # The band's kit (band.py): a dry machine kick, a longer one for the
    # layer on top, a crushed snare with its gated room, trash and steel.
    "kick": lambda: Stack(("kick dry", 1.0, 1.0), heavy=0.8),
    "kick dry": lambda: Made(*band.kicks()),
    "kick big": lambda: Stack(("kick long", 1.0, 1.0), heavy=1.0),
    "kick long": lambda: Made(*band.kicks(55, 0.18, 1.8, 2.8, real=0.8, long=0.34)),
    "rim snare": lambda: Made(*band.snares()),
    "dry snare": lambda: Made(*band.snares(1.0, 200, 0.9, 0.10, 0.10, 1.9, rattle=0.7, ring=0.10, seed=2)),
    "tom 22": lambda: Made(*band.toms("tom_22", 0.9)),
    "tom 18": lambda: Made(*band.toms("tom_18", 0.95)),
    "hat tight": lambda: Made(*band.plates("hihat_14/cl/cl", "vl[3-6]", 0.16, "hp:3000:2 peak:8500:3:0.8", 2.0)),
    "hat loose": lambda: Made(*band.plates("hihat_14/open/cl", "vl[456]", 0.9, "hp:1500:2", 2.0)),
    "hat machine": lambda: Made(*band.machine_hat()),
    "trash": lambda: Made(*band.plates("stack_3_layer/ed/oh", "vl[2-6]", 0.9, "hp:500:2 peak:3000:-3:0.8", 2.2)),
    "china": lambda: Made(*band.plates("china_18/cn/oh", "vl[2-5]", 2.2, "hp:350:2 peak:1500:-9:0.5 shelf:5000:4", 1.6, 0.9)),
    "boots left": lambda: Made(*[band.boots(foot=0, seed=i) for i in range(5)], lead=0.06),
    "boots right": lambda: Made(*[band.boots(foot=1, seed=i) for i in range(5)], lead=0.06),
    "boots far": lambda: Made(*[band.boots(46, 0.021, 0.12, i % 2, i + 20) for i in range(6)], lead=0.06),
    "clapping": lambda: Made(*[band.clapping(seed=i) for i in range(4)], lead=0.03),
    "rail": lambda: Made(*[band.steel(146.8, 0.5, 0.5 + 0.12 * i, i) for i in range(3)]),
    "pipe": lambda: Made(*[band.steel(220.2, 0.22, 0.6 + 0.12 * i, i + 9, 2.6) for i in range(3)]),
}
_drums = {}


def drum(name):
    if name not in _drums:
        _drums[name] = DRUMS[name]()
    return _drums[name]


# ---------- figures ----------

LEVELS = {"X": 1.0, "x": 0.72, "o": 0.48, "-": 0.3, ".": 0.0}


def beat(t, name, pat, bars, v=0.8, pan=0.0, step=1.0, choke=None, spread=0.0, gaps={}):
    """A drum pattern over `bars`; bars cycle through the '|' cells.
    `gaps` is {bar: beat}: silence from that beat of that bar to its end."""
    d = drum(name)
    pats = pat.replace(" ", "").split("|")
    for k, b in enumerate(bars):
        p = pats[k % len(pats)]
        for i, c in enumerate(p):
            g = LEVELS[c]
            if g and i * 4 / len(p) < gaps.get(b, 4):
                d.play(t, b * 4 + i * 4 / len(p), v * g, pan + spread * (-1) ** i, step, choke)


def span(a, b, step=1):
    """Bars `a` to `b`, counted from one as on paper, both included."""
    return list(range(a - 1, b, step))
