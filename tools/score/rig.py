"""The wall: rhythm guitars from recordings of whole power chords, struck
under the palm and left to ring, straight off two guitars (CC0, see
MUSIC_CREDITS.md), through the amplifier of band.py and speakers whose curve
was measured from the same chords before and after a real rig; and the last
stage, which makes a finished record of a layer."""
import glob
import os
import re

import numpy as np
from scipy.fft import irfft, rfft
from scipy.signal import butter, resample_poly, sosfiltfilt

import band
import engine as E
import samples
from engine import BEAT, SR, db, eq, hash_

STD = "carbonthief-pc/SampleData/"
_chords = {}


def _strike(path, secs, palm):
    """A recorded chord, its stroke 8 ms in and as loud as all the others."""
    x = band.direct(path, secs)
    e = np.sqrt(np.convolve(x[:SR // 4] ** 2, np.ones(66) / 66, "same"))
    i = max(0, int(np.argmax(e > 0.45 * e.max())) - int(0.008 * SR))
    x = x[i:].copy()
    x[:88] *= np.linspace(0, 1, 88, dtype=np.float32)
    a, b = (0.0, 0.12) if palm else (0.05, 0.45)
    return x / np.sqrt((x[int(a * SR):int(b * SR)] ** 2).mean()) * (0.20 if palm else 0.16)


def chords(kind):
    """[(midi, recording)] of "palm" or "open"."""
    if not _chords:
        out = {"palm": [], "open": []}
        for p in sorted(glob.glob(os.path.join(samples.LIB, band.SEVEN, "*Power*.wav"))):
            i = int(re.match(r"Sample(\d+)", os.path.basename(p))[1])
            k = "palm" if i < 21 else "open"
            out[k].append((35 + i % 21, _strike(band.SEVEN + os.path.basename(p), 1.4 if i < 21 else 6.0, i < 21)))
        for p in sorted(glob.glob(os.path.join(samples.LIB, STD, "*.wav"))):
            i = int(re.match(r"Sample(\d+)", os.path.basename(p))[1])
            k, j = ("open", i) if i < 24 else ("palm", i - 25)
            out[k].append((40 + j // 2, _strike(STD + os.path.basename(p), 6.0 if i < 24 else 1.4, i > 23)))
        _chords.update(out)
    return _chords[kind]


class Rhythm:
    """One pass over the part by one player. `who` is his number: at any
    moment no two of them have the same recording under their hands."""

    def __init__(self, n, who, push=0.0, loose=2.2, cents=0.0):
        self.buf = np.zeros(n, np.float32)
        self.rng = np.random.default_rng(hash_(("rhythm", who)))
        self.who, self.push, self.loose, self.cents, self.count = who, push, loose, cents, {}

    def chord(self, root, at, dur, v, palm, bend=None, fade=0.007, tight=0.0):
        kind = "palm" if palm else "open"
        # A chord slackened by a tone sounds bigger, a tightened one smaller.
        pool = sorted((abs(m - root) + (1.2 if m < root else 0), i) for i, (m, _) in enumerate(chords(kind)))
        pool = [i for c, i in pool if c <= max(pool[0][0], 2.3)][:9] if palm else [i for c, i in pool if c <= 2.2][:6] or [pool[0][1]]
        k = self.count.get((root, kind), 0)
        self.count[root, kind] = k + 1
        m, x = chords(kind)[pool[(k * (1 if len(pool) % 2 == 0 else 2) + self.who * (2 if len(pool) > 6 else 1) + k // len(pool)) % len(pool)]]
        rng = self.rng
        start = int(at * BEAT + SR * (0.001 * (self.push + self.loose * rng.standard_normal()) - 0.008))
        stop = int(dur * BEAT + 0.008 * SR)
        n = stop + int(fade * SR)
        t = np.arange(0, n + 64, 64) / SR
        curve = np.full(len(t), (self.cents + 2.0 * rng.standard_normal()) / 100)
        if bend:
            curve = curve + np.interp(t * SR / BEAT, [p[0] for p in bend], [p[1] for p in bend])
        v *= 1 + 0.05 * rng.standard_normal()
        band._pluck(self.buf, start, x, 2 ** ((root - m) / 12), curve, n, stop, int(fade * SR), v, tight, min(1.0, 0.45 + 0.6 * v))

    def play(self, hits, v=0.9, length=0.9, tight=0.0):
        """The riff, as from band.tab."""
        for h in hits:
            u = v * (1.12 if "!" in h.marks else 0.62 if "," in h.marks else 1.0)
            if h.mute:
                self.chord(h.root, h.at, h.dur * length, u, True, tight=tight)
                continue
            bend = [(0, -2), (0.05, -2), (0.17, 0)] if "/" in h.marks else [(0, 1), (0.05, 1), (0.17, 0)] if "\\" in h.marks else None
            if "~" in h.marks:
                t = np.arange(0, h.dur + 0.1, 0.03)
                w = 0.16 * np.clip((t - 0.6) / 0.6, 0, 1) * np.sin(2 * np.pi * 2.4 * t)
                bend = list(zip(t, w + (np.interp(t, [p[0] for p in bend], [p[1] for p in bend]) if bend else 0)))
            self.chord(h.root, h.at, h.dur - 0.03, u, False, bend, 0.012)

    def tremolo(self, root, at, dur, v=0.7, per=4, palm=True):
        for i in range(int(round(dur * per))):
            self.chord(root, at + i / per, 1 / per, v * (1.0 if i % per == 0 else 0.86), palm)


# The speakers, dB for every twelfth of an octave from 50 Hz.
BOX = (-4.9, -2.3, -0.4, 2.3, 5.8, 7.8, 11, 11, 11, 12, 12, 12, 12, 11, 11, 10, 10, 10, 10, 10, 10, 11, 10, 10, 9.5, 9.2, 8.2, 8.2, 8.3, 8.5, 8.6, 8.3, 6.8, 5.5, 5.0, 4.4,
       4.1, 3.5, 2.5, 2.7, 2.5, 0.9, -0.5, -2.9, 0.5, 1.2, 1.7, 0.3, 0.2, -0.6, -1.6, -1.8, 0.7, -2.9, -3.4, -0.9, 1.5, -4.0, -3.5, -3.7, -0.9, 1.8, 0.4, -1.5, -0.9, 4.0, 4.2, 1.7, 3.9, 2.4, 0.5, 2.4,
       3.8, 4.1, 2.8, 4.3, 4.2, 4.1, 3.0, 2.3, 2.1, -0.1, -3.2, -5.7, -9.2, -7.5, -11, -18, -17, -21, -24, -22, -29, -18, -20, -17, -17, -17, -20, -28, -30, -34)


def speaker(x, seed=1, low=0.0, high=0.0):
    """The box and the microphone in front of it, a little further to one
    side for every `seed`; `low` and `high` tilt it by so many dB."""
    rng = np.random.default_rng(hash_(("box", seed)))
    f0 = 50 * 2 ** (0.05 * rng.standard_normal())
    n = 1 << 13
    fr = np.maximum(np.arange(n // 2 + 1) * SR / n, 1.0)
    o = np.log2(fr / f0) * 12
    d = np.interp(o, np.arange(-1, len(BOX) + 1), [-7.5, *BOX, -40])
    d = np.where(o < 0, -5 + 1.6 * o, d) + 1.2 * np.interp(o, np.arange(0, 100, 5), rng.standard_normal(20))
    d = d + low / (1 + (fr / 250) ** 2) + high / (1 + (2500 / fr) ** 2)
    d = np.maximum(d, -70)
    c = irfft(d * np.log(10) / 20, n)
    w = np.zeros(n)
    w[0] = w[n // 2] = 1
    w[1:n // 2] = 2
    ir = irfft(np.exp(rfft(c * w)), n)[:4096] * np.hanning(8192)[4096:]
    # The floor in front of the box.
    k = int(0.0029 * (1 + 0.12 * rng.standard_normal()) * SR)
    ir[k:] += 0.09 * eq(ir[:-k, None].astype(np.float32), "lp:1800:1")[:, 0]
    h = np.zeros(len(x), np.float32)
    h[:4096] = ir
    return irfft(rfft(x) * rfft(h), len(x)).astype(np.float32)


def wall(t, hits, who=((-1, "wall", 0.0), (1, "wall", 0.0)), v=0.9, drive=1.0, low=0.0, high=0.0, more=None, tight=0.0, length=0.9, first=0, loose=2.2):
    """The part played once per entry of `who` (side, amplifier, push in ms),
    every one through a box of his own."""
    for i, (side, model, push) in enumerate(who):
        p = Rhythm(t.song.n, first + i, push, loose, 2.5 * np.sign(side))
        p.play(hits, v, length, tight)
        if more:
            more(p)
        y = band.amp(p.buf, model, drive, seed=first + i, cab=0, dyn=0.35)
        y = speaker(y, first + i + 1, low, high)
        y = y / (np.sqrt((y ** 2).mean()) + 1e-9) * 0.1
        a = (side + 1) * np.pi / 4
        t.buf[:, 0] += y * np.float32(np.cos(a) * 1.414)
        t.buf[:, 1] += y * np.float32(np.sin(a) * 1.414)


# What modern heavy records measure, third octaves from 40 Hz, dB.
SHAPE = dict(zip((40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000),
                 (0, 2.5, 4, 5.5, 5.5, 5, 5, 4.5, 2, 0, -1, -3, -4, -4, -4, -4, -3.5, -3, -1.5, -1.5, -2.5, -4, -7, -10, -13, -18, -28)))


def thirds(x):
    P = np.abs(rfft(x, axis=0)) ** 2
    f = np.arange(len(P)) * SR / len(x)
    P = P.sum(1)
    c = np.cumsum(P)
    at = lambda q: c[np.minimum(np.searchsorted(f, q), len(c) - 1)]
    return np.array([10 * np.log10(at(k * 2 ** (1 / 6)) - at(k * 2 ** (-1 / 6)) + 1e-12) for k in SHAPE])


# The files stay 4 dB under full scale, because Vorbis adds up to 2.5 dB to a
# peak; the mixer brings the level back.
TOP = 0.63


def finish(x, lufs, much=0.6, dense=1.0, shape=(), form=None, top=TOP, most=5.0):
    """Mastering: the balance goes `much` of the way to SHAPE (each of
    `shape` adds to that), the bottom is held level and mono, then glue, a parallel
    squeeze, soft clipping and a limiter. `dense` is how hard it is pushed,
    `form` the gain that lets the breaks fall away behind all that."""
    want = np.array(list(SHAPE.values())) + sum(np.interp(np.log(list(SHAPE)), np.log([p[0] for p in q]), [p[1] for p in q]) for q in shape if q)
    have = thirds(x)
    mid = slice(4, 16)
    d = (want - want[mid].mean()) - (have - have[mid].mean())
    d = np.clip(np.convolve(np.pad(d, 1, "edge"), (0.25, 0.5, 0.25), "valid") * much, -most, most)
    print("   balance:", " ".join(f"{k}:{v:+.0f}" for k, v in zip(SHAPE, d)))
    lf = np.log(list(SHAPE))
    x = E.ring(x, lambda f: 10 ** (np.interp(np.log(f), lf, d) / 20) / (1 + (24 / f) ** 6))
    x = E.centre_low(x, 120)
    rms = lambda v: 20 * np.log10(np.sqrt((v ** 2).mean()) + 1e-9)
    lo = E.under(x, 130)
    hi = x - lo
    lo = E.compress(lo, rms(lo) - 1, 1 + 1.5 * dense, 0.012, 0.12)
    x = lo + hi
    key = eq(x, "low:120:-8")
    x = E.compress(x, rms(key) + 1, 1 + 0.7 * dense, 0.025, 0.2, key=key)
    x = E.press(x, 0.45 * dense, -8, 6, 0.006, 0.08)
    if form is not None:
        x = x * form[:, None]
    return level(weight(x), lufs, top)


def weight(x, up=3.5, room=-3.5, over=0.5):
    """More weight at the same loudness: kick, boots and bass come up between
    45 and 110 Hz, the low mids where the guitars sit make room for it, and
    the bottom gets overtones up to 240 Hz for speakers that have no bottom."""
    lo = E.under(x, 110).mean(1)
    r = np.sqrt((lo ** 2).mean()) * 1.5 + 1e-9
    h = np.tanh(lo / r + 0.35) * r
    h = E.ring(h, lambda f: 1 / (1 + (105 / f) ** 8) / (1 + (f / 230) ** 6))
    p = ((30, -2), (42, 0.6 * up), (52, up), (95, up), (125, 0.3 * up), (165, 0), (220, 0.8 * room), (300, room), (400, 0.6 * room), (560, 0))
    x = E.ring(x, lambda f: 10 ** (np.interp(np.log(f), np.log([q[0] for q in p]), [q[1] for q in p]) / 20))
    return x + (over * h)[:, None].astype(np.float32)


def level(x, lufs, top=TOP):
    """To the loudness it is played at, soft clipping and a limiter."""
    for _ in range(3):
        x = x * np.float32(db(lufs - E.loud(x)))
        x = clip(x, top * 0.98, 0.72)
    return E.limit(x, top)


def clip(x, top, knee):
    """Soft clipping at four times the rate: straight up to `knee` of the
    top, round from there."""
    out = np.empty_like(x)
    pad = 256
    for c in (0, 1):
        y = resample_poly(np.concatenate([x[-pad:, c], x[:, c], x[:pad, c]]), 4, 1)
        a = np.abs(y) / top
        y = np.where(a > knee, np.sign(y) * top * (knee + (1 - knee) * np.tanh((a - knee) / (1 - knee))), y)
        out[:, c] = resample_poly(y, 1, 4)[pad:-pad]
    return out


# ---------- laying out a piece ----------

class Form:
    """The sections of a piece: Form("riff 8 tune 8 ...") and then
    f("riff tune") for their bars counted from 0, f("tune", -1) without the
    last one, f.last("tune") for that one alone, f.at["tune"] for the first."""

    def __init__(self, text):
        self.at, self.long, b = {}, {}, 0
        w = text.split()
        for name, n in zip(w[::2], w[1::2]):
            self.at[name], self.long[name] = b, int(n)
            b += int(n)
        self.bars = b

    def __call__(self, names, end=0):
        return [b for k in names.split() for b in range(self.at[k], self.at[k] + self.long[k] + end)]

    def last(self, names):
        return [self.at[k] + self.long[k] - 1 for k in names.split()]

    def ride(self, song, **db_):
        """A gain by section, dB; two numbers for one that changes on the way."""
        p = []
        for k, a in self.at.items():
            v = db_.get(k, 0)
            v0, v1 = v if isinstance(v, tuple) else (v, v)
            p += [(a, v0), (a + self.long[k] - 0.08, v1)]
        return song.curve(p)


def riffs(form, low, per=16, **cells):
    """The text of each section, to play in one go. A section can be given
    as (text, semitones up)."""
    out = []
    for k, c in cells.items():
        c, up_ = c if isinstance(c, tuple) else (c, 0)
        c = c if isinstance(c, list) else [c]
        assert len(c) == form.long[k], (k, len(c))
        out += up(band.tab(" | ".join(c), form.at[k], low, per), up_)
    return sorted(out, key=lambda h: h.at)


def up(hits, by):
    return [band.Hit(h.at, h.dur, h.root + by, h.mute, h.marks) for h in hits]


def drill(notes, cell, by=0):
    """A tune made into a riff: the note that sounds is struck again in the
    rhythm of `cell`, sixteenths of a bar, `by` semitones from where it is
    written. 'X' rings to the next stroke, 'x' is chugged."""
    out = []
    for at, d, m, _ in notes:
        k = round(d * 4)
        c = [cell[(round(at * 4) + i) % len(cell)] for i in range(k)]
        c[0] = "X"
        on = [i for i in range(k) if c[i] != "."] + [k]
        out += [band.Hit(at + i / 4, (j - i) / 4, m + by, c[i] == "x", "!" if c[i] == "X" else "") for i, j in zip(on, on[1:])]
    return out


def third(notes, scale=(0, 2, 3, 5, 7, 8, 10), home=2, steps=2):
    """A second voice, so many steps of the scale over the tune."""
    out = []
    for at, d, m, marks in notes:
        o = min(range(7), key=lambda i: abs(scale[i] - (m - home) % 12))
        q = o + steps
        out.append((at, d, m - scale[o] + scale[q % 7] + 12 * (q // 7), marks))
    return out


def lay(t, x, at, g=1.0):
    """`x` ends up with its loudest 50 ms at `g`."""
    p = np.sqrt(np.convolve((x ** 2).mean(1), np.ones(2205) / 2205, "same").max())
    t.add((x / p * 0.1 * g).astype(np.float32), at)


def hum(n, m, g=0.16):
    """A transformer on the note `m`, beating with the pulse."""
    x = np.arange(n)
    q = 2 * np.pi * np.round(E.hz(m) * n / SR) / n * x
    y = (np.sin(q) + 0.6 * np.sin(2 * q + 1) + 0.35 * np.sin(3 * q) + 0.2 * np.sin(5 * q + 2) + 0.12 * np.sin(7 * q)) * (1 + 0.25 * np.sin(2 * np.pi * x / BEAT))
    return (y * g)[:, None].astype(np.float32)


def pulse_bass(t, hits, sweep, sub=0.9, grit=0.5, square=0.45, cut=1.15, dec=0.09, length=0.72, **k):
    """A sequenced bass: a filtered voice, a clean one an octave down and a
    share of it through the bass player's amplifier."""
    n = t.song.n
    y = band.acid(n, hits, cut * sweep, 2.6, dec, 1.8, 2.2, square, length, **k)
    z = band.acid(n, hits, 0.8, 0.4, dec, 0.0, 1.0, 0.0, 0.9, up=-12)
    if grit:
        g = band.amp(y, "grind", 0.6, gated=False, noise=-90, dyn=0.3, cab=5)
        y = y + grit * g * np.float32(np.sqrt((y ** 2).mean() / (g ** 2).mean()))
    t.buf += np.stack([y + sub * z] * 2, 1)
