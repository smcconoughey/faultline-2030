"""The band: instruments, drums, and the figures they play."""
import re

import numpy as np

import engine as E
import samples
from engine import Inst, midi

V, C = "VSCO-2-CE/", "VCSL/"
S = V + "Strings/"
B = V + "Brass/"
W = V + "Woodwinds/"
Z = C + "Chordophones/Zithers/"
I = C + "Idiophones/Struck Idiophones/"
M = C + "Membranophones/Struck Membranophones/"


def lazy(*a, **k):
    made = []

    def get():
        if not made:
            made.append(Inst(*a, **k))
        return made[0]
    return get


SUS = dict(lead=0.16, att=0.07, rel=0.38)
SPIC = dict(lead=0.11, att=0.002, rel=0.10)
INST = {
    "violins": lazy(S + "Violin Section/susVib", **SUS),
    "violins spic": lazy(S + "Violin Section/Spic", **SPIC),
    "violins trem": lazy(S + "Violin Section/Trem", **SUS),
    "violins pizz": lazy(S + "Violin Section/Pizz", rel=0.3, lead=0.04),
    "violas": lazy(S + "Viola Section/susvib", **SUS),
    "violas spic": lazy(S + "Viola Section/spic", **SPIC),
    "violas trem": lazy(S + "Viola Section/trem", **SUS),
    "cellos": lazy(S + "Cello Section/susvib", **SUS),
    "cellos spic": lazy(S + "Cello Section/spic", **SPIC),
    "cellos trem": lazy(S + "Cello Section/trem", **SUS),
    "cellos pizz": lazy(S + "Cello Section/pizzT", rel=0.4, lead=0.04),
    "bass": lazy(S + "Solo Contrabass/SusVib", **SUS),
    "bass spic": lazy(S + "Solo Contrabass/Spic", **SPIC),
    "bass pizz": lazy(S + "Solo Contrabass/Pizz", rel=0.4, lead=0.04),
    "violin": lazy(S + "Solo Violin/Arco Vib", lead=0.09, att=0.05, rel=0.3, bright=0.7),
    "harp": lazy(S + "Harp", rel=1.2),
    "horns": lazy(B + "F Horn/sus", lead=0.09, att=0.03, rel=0.3),
    "horns stac": lazy(B + "F Horn/stac", lead=0.05, rel=0.1),
    "trombones": lazy(B + "Tenor Trombone/sus", lead=0.09, att=0.03, rel=0.25),
    "trombones stac": lazy(B + "Tenor Trombone/stac", lead=0.05, rel=0.1),
    "trumpets": lazy(B + "Trumpet/sus", lead=0.04, att=0.03, rel=0.22),
    "tuba": lazy(B + "Tuba/sus", lead=0.09, att=0.03, rel=0.25),
    "tuba stac": lazy(B + "Tuba/stac", lead=0.05, rel=0.1),
    "clarinet": lazy(W + "Clarinet/susLong", lead=0.05, att=0.04, rel=0.25),
    "flute": lazy(W + "Flute/susvib", lead=0.05, att=0.04, rel=0.25),
    "oboe": lazy(W + "Oboe/Vib", lead=0.04, att=0.04, rel=0.2),
    "bassoon": lazy(W + "Bassoon/sus", lead=0.04, att=0.03, rel=0.2),
    "bassoon stac": lazy(W + "Bassoon/stac", lead=0.05, rel=0.1),
    "piano": lazy(Z + "Grand Piano, Steinway B/Sus", rel=0.5, bright=1.2, even=0.8),
    "strumstick": lazy(C + "Chordophones/Composite Chordophones/Strumstick/Finger", rel=0.25),
    "folk harp": lazy(C + "Chordophones/Composite Chordophones/Folk Harp", rel=0.9),
    "marimba": lazy(I + "Marimba", rel=0.5),
    "vibes": lazy(I + "Vibraphone/Soft Mallets", rel=1.2),
    "bowed vibes": lazy(I + "Vibraphone/Bowed", lead=0.25, att=0.3, rel=1.5),
    "hand chimes": lazy(I + "Hand Chimes", rel=1.5),
    "glasses": lazy(C + "Idiophones/Friction Idiophones/Wine Glasses/Sustains/Slow", lead=0.3, att=0.4, rel=1.2),
    "psaltery": lazy(Z + "Psaltery, Bowed and Plucked/LongBow", lead=0.08, att=0.1, rel=0.8),
    "organ": lazy(C + "Aerophones/Edge-blown Aerophones/Pipe Organ/Quiet", lead=0.04, att=0.12, rel=0.5),
    "organ pedal": lazy(C + "Aerophones/Edge-blown Aerophones/Pipe Organ/Quiet Pedal", lead=0.04, att=0.12, rel=0.5),
}


class Drum:
    """One-shots at several strengths, evened out so a pattern can ask for
    0..1 and get a steady rise in weight and brightness."""

    def __init__(self, folder, match, loose=0.004, step=1.0):
        z = [q for q in samples.index(folder) if re.search(match, q["name"])]
        assert z, (folder, match)
        self.z = sorted(z, key=lambda q: q["rms"])
        self.x = [np.load(samples.CACHE + "/" + q["file"]) for q in self.z]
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


BIG = V + "VSCO 1 Percussion/drums/other/ethnic/giant/"
# Tuned toward D and A, so the drums sit in the key.
DRUMS = {
    "ensemble": lambda: Drum(BIG + "mallet", "hit", step=0.853),
    "ensemble sticks": lambda: Drum(BIG + "sticks", "hit", step=0.957),
    "ensemble hand": lambda: Drum(BIG + "hand", "hit", step=0.957),
    "bass drum": lambda: Drum(M + "Bass Drum 2", r"hit_", step=0.856),
    "concert bass": lambda: Drum(M + "Bass Drum 1", r"hit_", step=0.853),
    "tom": lambda: Drum(M + "Tom 1/Mallet", "HitM"),
    "low tom": lambda: Drum(M + "Tom 2/Mallet", "HitM", step=0.8),
    "tom stick": lambda: Drum(M + "Tom 1/Stick", "HitS"),
    "low tom stick": lambda: Drum(M + "Tom 2/Stick", "HitS", step=0.8),
    "snare": lambda: Drum(M + "Snare Drum, Modern 1", "HitSN"),
    "field drum": lambda: Drum(M + "Snare Drum, Rope Tension/Low", "tsn|_sn_", step=0.93),
    "frame drum": lambda: Drum(M + "Frame Drum", "HDrumL_Hit_v3|HDrumL_Hit_v2", step=0.79),
    "frame muted": lambda: Drum(M + "Frame Drum", "HitMuted_v3"),
    "cajon low": lambda: Drum(I + "Cajon", "hit3"),
    "cajon slap": lambda: Drum(I + "Cajon", "hit1"),
    "shaker down": lambda: Drum(I + "Shaker, Small", "(Double|LowFaster)_Down", 0.002),
    "shaker up": lambda: Drum(I + "Shaker, Small", "HighFaster_Up|LowFaster_Up", 0.002),
    "hat": lambda: Drum(I + "Hi-Hat Cymbal", "HitC"),
    "brake drum": lambda: Drum(I + "Brake Drum", "Hammer"),
    "brake ring": lambda: Drum(I + "Brake Drum", "Susp"),
    "anvil": lambda: Drum(I + "Anvil", "Hit"),
    "claps": lambda: Drum(I + "Claps", "^Clap"),
    "wood": lambda: Drum(I + "Woodblock", "wood_click_"),
    "claves": lambda: Drum(I + "Claves", "Claves1"),
    "cymbal": lambda: Drum(I + "Suspended Cymbal 1", "hit_(f|mp|pp|fff)1"),
    "crash": lambda: Drum(I + "Clash Cymbals 1", "(ff|mf|mp)"),
    "timp D": lambda: Drum(M + "Timpani 1/Hit", "Timpani1", step=73.42 / 91),
    "timp A": lambda: Drum(M + "Timpani 1/Hit", "Timpani2", step=110 / 121.5),
    "sub": lambda: Hit(E.boom(82, 36.7, 0.6, 0.05, 1.8)),
}
_drums = {}


def drum(name):
    if name not in _drums:
        _drums[name] = DRUMS[name]()
    return _drums[name]


def swell(name):
    """A recorded cymbal swell, as audio."""
    f, n = {"2s": ("Suspended Cymbal 1", "cresc_2s"), "4s": ("Suspended Cymbal 1", "cresc_4s"),
            "7s": ("Suspended Cymbal 1", "cresc_7.5s"), "b4s": ("Suspended Cymbal 2", "cresc_4s")}[name]
    q = next(q for q in samples.index(I + f) if n in q["name"])
    x = np.load(samples.CACHE + "/" + q["file"])
    return x, int(np.abs(x).mean(1).argmax())


# ---------- harmony ----------

KIND = {"": (0, 4, 7), "m": (0, 3, 7), "7": (0, 4, 7, 10), "m7": (0, 3, 7, 10), "maj7": (0, 4, 7, 11), "5": (0, 7),
        "sus": (0, 5, 7), "sus2": (0, 2, 7), "add9": (0, 4, 7, 14), "m9": (0, 3, 7, 10, 14), "6": (0, 4, 7, 9),
        "69": (0, 4, 7, 9, 14), "madd9": (0, 3, 7, 14), "q": (0, 5, 10), "7sus": (0, 5, 7, 10), "dim": (0, 3, 6),
        "m6": (0, 3, 7, 9), "b9": (0, 4, 7, 13), "maj9": (0, 4, 7, 11, 14)}


class Chord:
    def __init__(self, s):
        self.s = s
        top, _, bass = s.partition("/")
        root, kind = re.fullmatch(r"([A-G][#b]?)(.*)", top).groups()
        self.root = midi(root + "2") % 12
        self.pcs = [(self.root + k) % 12 for k in KIND[kind]]
        self.bass = midi(bass + "2") % 12 if bass else self.root

    def low(self, lo):
        """The bass note at or above `lo`."""
        return lo + (self.bass - lo) % 12

    def ladder(self, lo, n=16):
        """Chord tones upward from `lo`."""
        return [m for m in range(lo, lo + 60) if m % 12 in self.pcs][:n]


def chords(s):
    """'D*2 Bm7 G/B' -> one chord a bar."""
    out = []
    for t in s.split():
        c, _, n = t.partition("*")
        out += [Chord(c)] * int(n or 1)
    return out


def runs(prog):
    i = 0
    while i < len(prog):
        j = i
        while j < len(prog) and prog[j].s == prog[i].s:
            j += 1
        yield i, j - i, prog[i]
        i = j


def voicing(ch, prev, lo, hi, n):
    """`n` chord tones between `lo` and `hi`, moving as little as it can."""
    from itertools import combinations
    pool = [m for m in range(lo, hi + 1) if m % 12 in ch.pcs]
    best = None
    for v in combinations(pool, n):
        gaps = [b - a for a, b in zip(v, v[1:])]
        if gaps and min(gaps) < 2:
            continue
        cost = 6 * (len(set(ch.pcs)) - len({m % 12 for m in v})) * (n >= len(ch.pcs))
        cost += sum(1.5 for g in gaps if g < 3) + sum(2 for g in gaps if g > 9)
        cost += sum(abs(a - b) for a, b in zip(v, prev)) if prev else abs(np.mean(v) - (lo + hi) / 2) * n
        if best is None or cost < best[0]:
            best = (cost, v)
    return best[1]


# ---------- figures ----------

LEVELS = {"X": 1.0, "x": 0.72, "o": 0.48, "-": 0.3, ".": 0.0}


def hold(t, inst, prog, lo, hi, n, v=0.45, bars=None, most=2):
    """Sustained chords, re-struck at least every `most` bars."""
    ins = INST[inst]()
    prev = None
    for i, k, ch in runs(prog):
        prev = voicing(ch, prev, lo, hi, n)
        j = 0
        while j < k:
            d = min(most, k - j)
            if bars is None or (i + j) in bars:
                for m in prev:
                    t.note(ins, m, (i + j) * 4, d * 4 + 0.15, v)
            j += d


def pads(t, prog, lo, hi, n, bars=None, synth=E.pad, **k):
    prev = None
    for i, d, ch in runs(prog):
        prev = voicing(ch, prev, lo, hi, n)
        for j in range(0, d, 4):
            if bars is None or (i + j) in bars:
                for a, m in enumerate(prev):
                    t.add(synth(m, min(4, d - j) * 4, seed=a, **k), (i + j) * 4)


def line(t, inst, notes, bar=0, v=0.6, over=0.12, up=0, swell_=0.12, **k):
    """A melody: 'D4:1.5 A3:.5 r:1 ...', lengths in beats. The middle of a
    long note's phrase leans in a little."""
    ins = INST[inst]() if isinstance(inst, str) else inst
    at = bar * 4.0
    toks = notes.replace("|", " ").split()
    for q, tok in enumerate(toks):
        n, _, d = tok.partition(":")
        d = float(d)
        if n != "r":
            top = v * (1 + swell_ * np.sin(np.pi * ((q % 8) + 0.5) / 8) + (0.06 if at % 4 == 0 else 0))
            t.note(ins, midi(n) + up, at, d + (over if d > 0.4 else 0), top, **k)
        at += d


def figure(t, inst, prog, steps, lo, bars=None, v=0.6, length=0.9, lift=None, pan=None, **k):
    """An ostinato: 'steps' are rungs of the chord's ladder from `lo`, one
    a division of the bar ('0 2 1 2 ...', '.' rests, '!' accents)."""
    ins = INST[inst]() if isinstance(inst, str) else inst
    pats = [p.split() for p in steps.split("|")]
    for b, ch in enumerate(prog):
        if bars is not None and b not in bars:
            continue
        lad = ch.ladder(lo)
        p = pats[b % len(pats)]
        d = 4 / len(p)
        for i, s in enumerate(p):
            if s == ".":
                continue
            acc = 1.3 if "!" in s else (1.0 if i * d % 1 == 0 else 0.84)
            m = lad[int(s.strip("!"))]
            vv = v * acc * (lift[b % len(lift)] if lift else 1)
            if callable(ins):
                t.add(ins(m, d * length) * min(vv, 1.2) * 0.4, b * 4 + i * d)
            else:
                t.note(ins, m, b * 4 + i * d, d * length, vv, **k)


def bassline(t, inst, prog, pat, lo, bars=None, v=0.7, length=0.9, **k):
    """The chord's bass note in a rhythm: 'X.x.x.x.', '^' an octave up."""
    ins = INST[inst]() if isinstance(inst, str) else inst
    pats = pat.split("|")
    for b, ch in enumerate(prog):
        if bars is not None and b not in bars:
            continue
        p = pats[b % len(pats)]
        d = 4 / len(p)
        i = 0
        while i < len(p):
            c = p[i]
            if c in ".=":
                i += 1
                continue
            j = i + 1
            while j < len(p) and p[j] == "=":
                j += 1
            m = ch.low(lo) + (12 if c == "^" else 0)
            vv = v * (0.72 if c == "^" else LEVELS[c])
            if callable(ins):
                t.add(ins(m, d * (j - i) * length) * min(vv, 1.2) * 0.4, b * 4 + i * d)
            else:
                t.note(ins, m, b * 4 + i * d, d * (j - i) * length, vv, **k)
            i = j


def beat(t, name, pat, bars, v=0.8, pan=0.0, step=1.0, choke=None, spread=0.0):
    """A drum pattern over `bars`; bars cycle through the '|' cells."""
    d = drum(name)
    pats = pat.replace(" ", "").split("|")
    for k, b in enumerate(bars):
        p = pats[k % len(pats)]
        for i, c in enumerate(p):
            g = LEVELS[c]
            if g:
                d.play(t, b * 4 + i * 4 / len(p), v * g, pan + spread * (-1) ** i, step, choke)


def rise(t, bar, name="4s", v=1.0):
    """A cymbal swell that lands on the start of `bar`."""
    x, top = swell(name)
    t.add(x * v, bar * 4 - top / E.BEAT)


def span(a, b, step=1):
    """Bars `a` to `b`, counted from one as on paper, both included."""
    return list(range(a - 1, b, step))
