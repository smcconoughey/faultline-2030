"""A metal band: guitars and bass through amplifiers, a drum kit, a marching
column, machinery and sequenced synths.

Guitars and bass are direct recordings of single strings (CC0, see
MUSIC_CREDITS.md); every note is picked anew, muted by the palm or let
ring, and each take has its own timing, tuning and picking. A take is one mono ring that goes through a whole amplifier at once, as it
would from a real pickup, so chords and overlapping notes distort together."""
import glob
import os
import re

import numpy as np
import soundfile as sf
from numba import njit
from scipy.fft import irfft, rfft
from scipy.signal import butter, firwin, resample_poly, sosfilt

import engine as E
import samples
from engine import BEAT, SR, db, eq, hash_, hz, midi, ring

GTR = "electric-guitar-FSBS-direct/samples/bridge/"
BASS = "karoryfer.black-and-blue-basses/Samples/babyblue/reg/"
KIT = "karoryfer.big-rusty-drums/Samples/"
SEVEN = "carbonthief-seven/SampleData/"


# ---------- strings ----------

def direct(path, secs):
    """A direct recording, mono, from just before the pick; evened out."""
    key = os.path.join(samples.CACHE, "di_" + re.sub(r"\W+", "_", path) + ".npy")
    if os.path.exists(key):
        return np.load(key)
    os.makedirs(samples.CACHE, exist_ok=True)
    x, sr = sf.read(os.path.join(samples.LIB, path), dtype="float32", always_2d=True)
    x = x[:int((secs + 0.2) * sr), 0]
    if sr != SR:
        g = np.gcd(sr, SR)
        x = resample_poly(x, SR // g, sr // g)
    x = eq(np.concatenate([x, np.zeros(SR // 4, np.float32)]), "hp:22")
    e = np.abs(x)
    i = int(np.argmax(e > e[:SR].max() * 0.06))
    # Some begin with the plectrum resting on the string: go by the note.
    i = max(i, int(np.argmax(e > e[:SR].max() * 0.34)) - int(0.0025 * SR))
    x = x[max(0, i - 20):][:int(secs * SR)].copy()
    x[:40] *= np.linspace(0, 1, 40, dtype=np.float32)
    x = x / np.sqrt((x[int(0.05 * SR):int(0.45 * SR)] ** 2).mean()) * 0.16
    np.save(key, x.astype(np.float32))
    return x.astype(np.float32)


_banks = {}


def bank(name):
    """{midi: [recordings]} of the guitar or the bass."""
    if name in _banks:
        return _banks[name]
    out = {}
    if name == "guitar":
        for p in sorted(glob.glob(os.path.join(samples.LIB, GTR, "*.wav"))):
            m = re.match(r"([A-G]#?\d)_s\d_(\d+)\.wav", os.path.basename(p))
            if m:
                out.setdefault(midi(m[1]), []).append(direct(GTR + os.path.basename(p), 5.0))
    elif name == "seven":
        # Single notes of a seven-string, one for every fret from the low B.
        for p in glob.glob(os.path.join(samples.LIB, SEVEN, "*.wav")):
            i = int(re.match(r"Sample(\d+)", os.path.basename(p))[1]) - 42
            if 0 <= i < 46:
                out[35 + i] = [direct(SEVEN + os.path.basename(p), 6.0)]
    else:
        for p in sorted(glob.glob(os.path.join(samples.LIB, BASS, "*.wav"))):
            m = re.match(r"babyblue_([a-g])(b?)(\d)_ff_rr\d\.wav", os.path.basename(p))
            if m:
                n = midi(m[1].upper() + ("b" if m[2] else "") + m[3]) - 12
                out.setdefault(n, []).append(direct(BASS + os.path.basename(p), 4.0))
    _banks[name] = out
    return out


@njit(cache=True, fastmath=True)
def _pluck(buf, at, src, step, bend, n, stop, fade, gain, mute, tone):
    """Lay one recorded string into the ring `buf`. `bend` is in semitones,
    one value every 64 frames; `mute` damps the highs first and the lows
    last, as a palm on the bridge does; `tone` is a one-pole low-pass."""
    m = len(buf)
    pos = 1.0
    top = len(src) - 3
    a = b = c = lp = 0.0
    ka, kb, kc = 1 - np.exp(-6.2832 * 170 / 44100), 1 - np.exp(-6.2832 * 620 / 44100), 1 - np.exp(-6.2832 * 2000 / 44100)
    da = np.exp(-mute * 5.2 / 44100)
    dl = np.exp(-mute * 9.5 / 44100)
    dm = np.exp(-mute * 20.0 / 44100)
    dh = np.exp(-mute * 42.0 / 44100)
    ea = el = em = eh = 1.0
    r = step
    for k in range(n):
        if pos >= top:
            break
        if k % 64 == 0:
            r = step * 2.0 ** (bend[min(k // 64, len(bend) - 1)] / 12)
        i = int(pos)
        t = pos - i
        a0, a1, a2, a3 = src[i - 1], src[i], src[i + 1], src[i + 2]
        x = a1 + 0.5 * t * (a2 - a0 + t * (2 * a0 - 5 * a1 + 4 * a2 - a3 + t * (3 * (a1 - a2) + a3 - a0)))
        if mute > 0:
            a += ka * (x - a)
            b += kb * (x - b)
            c += kc * (x - c)
            x = a * ea + (b - a) * el + (c - b) * em + (x - c) * eh
            ea *= da
            el *= dl
            em *= dm
            eh *= dh
        lp += tone * (x - lp)
        e = gain
        if k > stop:
            e *= max(0.0, 1 - (k - stop) / fade) ** 2
        if mute > 0 and k < 1600:
            e *= 1 + 0.9 * np.exp(-k / 420.0)
        buf[(at + k) % m] += lp * e
        pos += r


TOKEN = re.compile(r"([A-Ga-g][b#]?)(\^*)(_*)([!,~/\\'&]*)")


class Hit:
    __slots__ = ("at", "dur", "root", "mute", "marks")

    def __init__(self, at, dur, root, mute, marks):
        self.at, self.dur, self.root, self.mute, self.marks = at, dur, root, mute, marks


def tab(text, bar=0, low="C2", per=16):
    """A riff as text, a token for each sixteenth and bars split by '|'.
    'D' lets the chord on D ring, 'd' chugs it under the palm, '=' holds,
    '.' is silence. After the note: '^' an octave up, '_' one down, '!' an
    accent, ',' a ghost, '/' slides in from below, '\\' from above, '~' vibrato, "'" a single
    string, '&' a pinched harmonic. `low` is the lowest note of the tuning;
    every root is the first of its name above it."""
    lo = midi(low)
    out = []
    for b, cell in enumerate(text.split("|")):
        toks = cell.split()
        assert len(toks) == per, (len(toks), cell)
        d = 4 / per
        for i, s in enumerate(toks):
            at = (bar + b) * 4 + i * d
            if s == "=":
                if out:
                    out[-1].dur += d
                continue
            if s == ".":
                continue
            n, up, down, marks = TOKEN.fullmatch(s).groups()
            pc = midi(n[0].upper() + n[1:] + "2") % 12
            out.append(Hit(at, d, lo + (pc - lo) % 12 + 12 * len(up) - 12 * len(down), n[0].islower(), marks))
    return out


class Take:
    """One performance of a part by one player: `play` the riffs, then
    `amp` it. `push` is the player's place against the beat and `loose` the
    scatter round it, in ms; `cents` the tuning."""

    def __init__(self, n, seed, kind="guitar", push=0.0, loose=2.5, cents=0.0, chord=(0, 7, 12), tone=1.0):
        self.buf = np.zeros(n, np.float32)
        self.rng = np.random.default_rng(hash_((seed, kind)))
        self.kind, self.push, self.loose, self.chord, self.tone = kind, push, loose, chord, tone
        # Every string is a little out in its own way.
        self.tune = cents + self.rng.standard_normal(8) * (1.6 if kind == "guitar" else 0.8)
        self.last = {}

    def string(self, m, at, dur, v, mute=0.0, bend=None, s=0, off=0.0, fade=0.012):
        """One string: `at` and `dur` in beats, `bend` [(beats, semitones)]."""
        rng = self.rng
        start = int(at * BEAT + SR * (off + 0.001 * (self.push + self.loose * rng.standard_normal())))
        stop = int(dur * BEAT)
        n = stop + int(fade * SR)
        t = np.arange(0, n + 64, 64) / SR
        # A hard-picked slack string starts sharp and settles.
        curve = (0.10 + 0.22 * v) * np.exp(-t / 0.045) * (1.3 if mute else 1.0) * (42 / max(m, 30)) ** 2
        curve = curve + self.tune[s % 8] / 100 + 0.01 * rng.standard_normal()
        if bend:
            curve = curve + np.interp(t * SR / BEAT, [p[0] for p in bend], [p[1] for p in bend])
        zones = bank(self.kind)
        # The low guitar string at C is slack and dull: E and F tuned down
        # serve better. Never far up, where a string turns to wire.
        far = {q: abs(q - m) + (3 if q == 36 and self.kind == "guitar" else 0) + (2 if q > m + 3 else 0) for q in zones}
        best = min(far.values())
        pool = [(q, i) for q in zones if far[q] <= best + (1 if self.kind == "guitar" else 0) for i in range(len(zones[q]))]
        pool = [p for p in pool if p not in self.last.get(s, ())] or pool
        q, i = pool[int(rng.integers(len(pool)))]
        self.last[s] = (self.last.get(s, ()) + ((q, i),))[-3:]
        tone = self.tone * (0.35 + 0.65 * v)
        _pluck(self.buf, start, zones[q][i], 2 ** ((m - q) / 12), curve, n, stop, int(fade * SR), v ** 1.2, mute, tone)
        # The plectrum: a click that is there before the note is.
        if s == 0 or not mute:
            c = int(0.010 * SR)
            z = np.convolve(rng.standard_normal(c + 6), [0.2, 0.3, 0.3, 0.2, -0.3, -0.4, -0.3], "valid")
            z = z * np.exp(-np.arange(c) / (0.0016 * SR)) * v * (0.34 if mute else 0.10)
            j = (start + np.arange(c)) % len(self.buf)
            self.buf[j] += z.astype(np.float32)

    def play(self, hits, v=0.85, mute=2.4, length=0.76, chug=(0, 7)):
        """The riff. `mute` is how hard the palm presses, `chug` the strings
        that sound under it, `length` how long a chug may last."""
        rng = self.rng
        for h in hits:
            acc = 1.18 if "!" in h.marks else 0.55 if "," in h.marks else 1.0
            u = min(1.0, v * acc * (1 + 0.05 * rng.standard_normal()))
            one = "'" in h.marks
            if h.mute:
                for i, k in enumerate(self.chord[:1] if one else chug):
                    self.string(h.root + k, h.at, max(h.dur * length, 0.1), u * (1 if i == 0 else 0.7), mute * (1 + 0.12 * rng.standard_normal()), s=i, off=0.0012 * i)
                continue
            bend = None
            if "/" in h.marks:
                bend = [(0, -2), (0.04, -2), (0.16, 0)]
            elif "\\" in h.marks:
                bend = [(0, 1), (0.05, 1), (0.17, 0)]
            if "~" in h.marks:
                t = np.arange(0, h.dur + 0.1, 0.03)
                w = 0.22 * np.clip((t - 0.35) / 0.5, 0, 1) * np.sin(2 * np.pi * 2.6 * t)
                bend = list(zip(t, w + (np.interp(t, [p[0] for p in bend], [p[1] for p in bend]) if bend else 0)))
            d = h.dur - 0.035
            for i, k in enumerate((0,) if one else self.chord):
                self.string(h.root + k, h.at, d, u * (1, 0.92, 0.7)[min(i, 2)], 0, bend, i, off=0.0022 * i)
            if "&" in h.marks:
                self.string(h.root + 31, h.at, d, u * 0.8, 0.05, [(0, 0.3), (0.3, 0), (0.6, 0.35), (0.9, -0.1), (1.2, 0.35)], 6)

    def tremolo(self, root, at, dur, v=0.7, per=8, chord=None):
        """Picked `per` times a beat for `dur` beats."""
        for i in range(int(dur * per)):
            for j, k in enumerate(self.chord if chord is None else chord):
                self.string(root + k, at + i / per, 1 / per + 0.02, v * (0.82 + 0.18 * (i % 2 == 0)) * (1, 0.9, 0.8)[min(j, 2)], 0.0, s=j, fade=0.02)

    def scrape(self, at, dur, v=0.5, down=True):
        """The edge of the plectrum dragged along a wound string."""
        n = int(dur * BEAT)
        rng = self.rng
        t = np.linspace(0, 1, n)
        rate = (1500 * 0.22 ** t) if down else (420 * 4 ** t)
        p = np.cumsum(rate * (1 + 0.06 * E.ring(rng.standard_normal(n).astype(np.float32), lambda h: h < 30) * 20)) / SR
        x = (2 * (p % 1) - 1) ** 5 + 0.35 * rng.standard_normal(n) * ((p % 1) < 0.25)
        x = sosfilt(butter(2, [500, 5500], "bandpass", fs=SR, output="sos"), x) * np.minimum(1, 12 * t) * np.minimum(1, 25 * (1 - t))
        j = (int(at * BEAT) + np.arange(n)) % len(self.buf)
        self.buf[j] += (x * 0.3 * v).astype(np.float32)

    def dead(self, at, v=0.6):
        """Strings damped by the left hand and struck: a scratch."""
        for s, k in enumerate((38, 45, 50)):
            self.string(k + self.rng.uniform(-0.4, 0.4), at + 0.004 * s, 0.09, v * 0.8, 5.0, s=s)


# ---------- amplifiers ----------

def _kernel(over=8, taps=16):
    h = firwin(over * taps * 2, 0.92 / over, window=("kaiser", 8.0))
    return h.astype(np.float64)


@njit(cache=True, fastmath=True)
def _amp(x, h, over, lead, g, bias, cutlo, cuthi, tone, sag):
    """`x` through len(g) valve stages at `over` times the rate. After each
    stage a coupling capacitor (cutlo) and the next grid's low-pass (cuthi);
    before the last one, the tone stack (biquads). `sag` lets the supply
    give way under a loud passage. The first `lead` frames only settle it."""
    n = len(x)
    fs = 44100.0 * over
    T = len(h) // over
    S = len(g)
    kl = 1 - np.exp(-6.283185307 * cutlo / fs)
    kh = 1 - np.exp(-6.283185307 * cuthi / fs)
    zl = np.zeros(S)
    zh = np.zeros(S)
    zt = np.zeros((len(tone), 2))
    off = np.tanh(bias)
    hist = np.zeros(T)
    dl = np.zeros(len(h))
    p = 0
    out = np.empty(n - lead, np.float32)
    env = 0.0
    ks = 1 - np.exp(-1 / (0.030 * 44100.0))
    kr = 1 - np.exp(-1 / (0.120 * 44100.0))
    for i in range(n):
        for j in range(T - 1, 0, -1):
            hist[j] = hist[j - 1]
        hist[0] = x[i]
        for q in range(over):
            u = 0.0
            for j in range(T):
                u += hist[j] * h[j * over + q]
            u *= over
            for s in range(S):
                if s == S - 1:
                    for b in range(len(tone)):
                        y = tone[b, 0] * u + zt[b, 0]
                        zt[b, 0] = tone[b, 1] * u - tone[b, 3] * y + zt[b, 1]
                        zt[b, 1] = tone[b, 2] * u - tone[b, 4] * y
                        u = y
                    u *= 1 - sag * env
                v = g[s] * u + bias[s]
                # The two halves of the wave bend at different speeds.
                u = (np.tanh(v) if v < 0 else v / (1 + v * v * v * v) ** 0.25 * 0.88) - off[s] * (1 if bias[s] < 0 else 0.88)
                zl[s] += kl[s] * (u - zl[s])
                u -= zl[s]
                zh[s] += kh[s] * (u - zh[s])
                u = zh[s]
            p = p - 1 if p else len(h) - 1
            dl[p] = u
        a = abs(u)
        env += (ks if a > env else kr) * (a - env)
        if i >= lead:
            y = 0.0
            L = len(h)
            for j in range(L - p):
                y += h[j] * dl[p + j]
            for j in range(L - p, L):
                y += h[j] * dl[p + j - L]
            out[i - lead] = y
    return out


def _peak(f, gain, q, fs, kind="peak"):
    w = 2 * np.pi * f / fs
    A = 10 ** (gain / 40)
    al, c = np.sin(w) / (2 * q), np.cos(w)
    if kind == "peak":
        b, a = [1 + al * A, -2 * c, 1 - al * A], [1 + al / A, -2 * c, 1 - al / A]
    else:
        sg = 1 if kind == "low" else -1
        r = 2 * np.sqrt(A) * al
        b = [A * ((A + 1) - sg * (A - 1) * c + r), sg * 2 * A * ((A - 1) - sg * (A + 1) * c), A * ((A + 1) - sg * (A - 1) * c - r)]
        a = [(A + 1) + sg * (A - 1) * c + r, -sg * 2 * ((A - 1) + sg * (A + 1) * c), (A + 1) + sg * (A - 1) * c - r]
    return [b[0] / a[0], b[1] / a[0], b[2] / a[0], a[1] / a[0], a[2] / a[0]]


# hp: how tight the input is; push: a pedal's hump before the amp; g: gain of
# each stage; tone: the stack (Hz, dB, Q).
AMPS = {
    # The wall: high gain, middle pulled out.
    "wall": dict(hp=115, push=(850, 6, 0.6), g=(9.0, 6.5, 4.0, 1.9), bias=(0.25, -0.35, 0.3, -0.12), lo=(18, 85, 55, 20), hi=(9500, 7000, 7500, 11000),
                 tone=((110, 3.5, 0.8), (520, -6.5, 0.7), (3300, 3.0, 0.8)), sag=0.12),
    # The knife: less gain, more middle, for the takes under the wall.
    "knife": dict(hp=140, push=(1100, 5, 0.6), g=(7.0, 5.0, 3.2, 1.7), bias=(0.3, -0.3, 0.25, -0.1), lo=(18, 110, 60, 20), hi=(9500, 8000, 8000, 11000),
                  tone=((120, 2.0, 0.8), (420, -2.0, 0.7), (1300, 2.0, 0.8)), sag=0.08),
    # A lead sound: thick, dark at the top, singing.
    "lead": dict(hp=170, push=(780, 7, 0.5), g=(9.0, 6.0, 4.0, 1.7), bias=(0.3, -0.3, 0.3, -0.1), lo=(18, 110, 70, 20), hi=(7500, 5200, 5200, 8000),
                 tone=((250, 1.5, 0.8), (800, 3.0, 0.7), (3200, -3.0, 0.8)), sag=0.15),
    # Barely breaking up.
    "clean": dict(hp=80, push=(900, 2, 0.6), g=(1.6, 1.3), bias=(0.3, -0.2), lo=(18, 40), hi=(9000, 9000), tone=((400, -3.0, 0.7),), sag=0.0),
    # The bass player's: everything above the fundamental torn up.
    "grind": dict(hp=90, push=(750, 5, 0.6), g=(6.0, 4.5, 2.4), bias=(0.35, -0.3, 0.2), lo=(18, 60, 20), hi=(8000, 6000, 7000),
                  tone=((500, -3.0, 0.8), (1900, 3.5, 0.9)), sag=0.05),
}


def gate(key, open_=-34.0, close=8.0, hold=0.006, shut=0.007):
    """The gain of a noise gate that listens to the clean signal: opens in
    under a millisecond `open_` dB under the loudest, closes `close` dB
    lower and shuts within `shut` seconds."""
    top = np.percentile(np.abs(key), 99.9) + 1e-9
    return E.round_(lambda v: _gate(v, top * db(open_), top * db(open_ - close), int(hold * SR), 1 / (shut * SR)), np.abs(key), SR // 2)


@njit(cache=True)
def _gate(a, hi, lo, hold, down):
    out = np.empty(len(a), np.float32)
    g = 0.0
    left = 0
    on = False
    e = 0.0
    for i in range(len(a)):
        e = max(a[i], e * 0.9985)
        if e > hi:
            on = True
        elif e < lo:
            on = False
        if on:
            left = hold
            g = min(1.0, g + 0.03)
        elif left > 0:
            left -= 1
        else:
            g = max(0.0, g - down)
        out[i] = g * g * (3 - 2 * g)
    return out


def punch(key, much=0.35, floor_=-24.0):
    """The gain that hands a part of the clean signal's own dynamics back to
    the flattened one: chugs thump and die away again."""
    e = E.round_(lambda v: E._follow(v.astype(np.float64), np.exp(-1 / (0.0015 * SR)), np.exp(-1 / (0.022 * SR))), np.abs(key), SR // 2)
    r = np.clip(e / (np.percentile(e, 97) + 1e-9), db(floor_), 1.3)
    return (r ** much).astype(np.float32)


def amp(di, model="wall", drive=1.0, noise=-62.0, gated=True, seed=0, over=8, cab=1, dyn=0.5, box={}, **k):
    """A direct signal (mono ring) through one of AMPS and a cabinet, `box`
    being settings of that."""
    a = {**AMPS[model], **k}
    key = di
    f, gain, q = a["push"]
    x = eq(di, f"hp:{a['hp']}:2 peak:{f}:{gain}:{q}")
    rms = np.percentile(np.abs(x), 99.5) + 1e-9
    x = x / rms
    rng = np.random.default_rng(hash_(("hiss", seed)))
    x = x + (db(noise) * rng.standard_normal(len(x))).astype(np.float32)
    g = np.array(a["g"], np.float64)
    g[0] *= drive
    fs = SR * over
    tone = np.array([_peak(*t, fs) for t in a["tone"]])
    lead = SR // 2
    y = _amp(np.concatenate([x[-lead:], x]).astype(np.float64), _kernel(over), over, lead, g, np.array(a["bias"], np.float64),
             np.array(a["lo"], np.float64), np.array(a["hi"], np.float64), tone, a["sag"])
    if gated:
        y = y * gate(key)
    if dyn:
        y = y * punch(key, dyn)
    return cabinet(y, cab, **box) if cab else y


def cabinet(x, seed=1, top=5200, bottom=112, dark=0.0):
    """Four twelve-inch speakers with a microphone close to one of them: no
    phase trickery, only what such a box does to the spectrum, and one
    late, dull reflection from the floor. Each `seed` is another place."""
    rng = np.random.default_rng(hash_(("cab", seed)))
    j = lambda s: 1 + s * rng.standard_normal()
    b, t = bottom * j(0.05), top * j(0.04)
    pts = [(20, -46), (0.42 * b, -22), (0.68 * b, -7), (0.88 * b, 1.5), (b, 3.6), (1.35 * b, 1.8), (220, -0.5), (330, -2.5), (480, -4.0),
           (750, -2.5), (1100, -0.5), (1700, 0.0), (2500, 1.0 - dark), (3300, 2.6 - 2 * dark), (0.8 * t, 1.5 - 3 * dark), (t, -5 - 4 * dark), (1.2 * t, -17), (1.5 * t, -30),
           (2 * t, -46), (3 * t, -70), (22050, -90)]
    dips = [(1180 * j(0.1), 3.5, 9), (2050 * j(0.08), 3.0, 10), (2850 * j(0.07), 5.0, 11), (4350 * j(0.05), 7.0, 10), (680 * j(0.08), 2.0, 6), (1500 * j(0.1), -1.8, 6), (3650 * j(0.05), -2.5, 8)]
    n = 1 << 13
    fr = np.maximum(np.arange(n // 2 + 1) * SR / n, 1.0)
    d = np.interp(np.log(fr), np.log([p[0] for p in pts]), [p[1] for p in pts])
    d = np.convolve(np.pad(d, 6, "edge"), np.hanning(13) / np.hanning(13).sum(), "valid")
    for f, g, q in dips:
        d = d - g / (1 + (q * (fr / f - f / fr)) ** 2)
    # Minimum phase from the magnitude.
    c = irfft(d * np.log(10) / 20, n)
    w = np.zeros(n)
    w[0] = w[n // 2] = 1
    w[1:n // 2] = 2
    ir = irfft(np.exp(rfft(c * w)), n)[:4096] * np.hanning(8192)[4096:]
    k = int(0.0031 * j(0.15) * SR)
    ir[k:] += 0.10 * sosfilt(butter(1, 1500, fs=SR, output="sos"), ir[:-k])
    m = len(x)
    h = np.zeros(m, np.float32)
    h[:4096] = ir[:m] if m < 4096 else ir
    return irfft(rfft(x) * rfft(h), m).astype(np.float32)


# ---------- drums ----------

def shot(folder, match, tail=1.2):
    """Recorded one-shots, softest first, cut to `tail` seconds."""
    z = sorted((q for q in samples.index(KIT + folder) if re.search(match, q["name"])), key=lambda q: q["rms"])
    out = []
    for q in z:
        x = np.load(os.path.join(samples.CACHE, q["file"]))[max(0, int((q["rise"] - 0.004) * SR)):][:int(tail * SR)].copy()
        n = min(len(x), int(max(0.05, 0.4 * tail) * SR))
        x[-n:] *= np.linspace(1, 0, n, dtype=np.float32)[:, None] ** 1.5
        out.append(x / (np.abs(x).max() + 1e-9))
    return out


def bandnoise(n, lo, hi, rng, ch=2):
    return sosfilt(butter(2, [lo, hi], "bandpass", fs=SR, output="sos"), rng.standard_normal((n, ch)), axis=0)


def shut(x, at, fade=0.012):
    """Cut off `at` seconds in, as a gate does."""
    t = np.arange(len(x)) / SR
    return (x * (np.clip(1 - (t - at) / fade, 0, 1) ** 2)[:, None])[:int((at + fade) * SR) + 1].astype(np.float32)


def gated_room(x, secs=0.24, seed=1, lo=220, hi=7000, pre=0.006, slope=0.55):
    """The big room behind a snare, shut before it can die away."""
    rng = np.random.default_rng(hash_(("gated", seed)))
    n = int(secs * SR)
    t = np.arange(n) / n
    ir = bandnoise(n, lo, hi, rng) * (np.minimum(t / 0.04, 1) * slope ** t * np.clip((1 - t) / 0.06, 0, 1))[:, None]
    ir /= np.sqrt((ir ** 2).sum(0))
    m = len(x) + n + int(pre * SR)
    k = 1 << int(np.ceil(np.log2(m)))
    y = irfft(rfft(x, k, axis=0) * rfft(ir, k, axis=0), k, axis=0)[:len(x) + n]
    return np.concatenate([np.zeros((int(pre * SR), 2)), y])


def lay(*parts):
    """Sum of (audio, gain, delay in ms)."""
    parts = [(np.repeat(x[:, None], 2, 1) if x.ndim == 1 else x, g, int(d * SR / 1000)) for x, g, d in parts]
    out = np.zeros((max(len(x) + d for x, g, d in parts), 2))
    for x, g, d in parts:
        out[d:d + len(x)] += x * g
    return out


def hot(x, drive):
    return np.tanh(drive * x) / np.tanh(drive)


def kicks(f=55, dec=0.095, click=2.6, drive=2.2, drop=210, n=6, real=0.55, long=0.26):
    """A dry machine kick with a chest: a falling sine in tune with itself
    (`f`), under the beater and skin of a recorded 24-inch drum."""
    got = shot("kick_24/kick/kick", r"k_vl(9|1[0-4])_", 0.5)
    got = got[::max(1, len(got) // n)][-n:]
    out = []
    for i, r in enumerate(got):
        rng = np.random.default_rng(i + 40)
        k = 0.55 + 0.45 * i / max(1, len(got) - 1)
        m = int(0.6 * SR)
        t = np.arange(m) / SR
        w = f + 34 * np.exp(-t / 0.028) + drop * k * np.exp(-t / 0.0065)
        x = np.sin(2 * np.pi * np.cumsum(w) / SR) * np.exp(-t / dec) * np.minimum(t / 0.0012, 1)
        c = bandnoise(m, 1800, 6500, rng, 1)[:, 0] * np.exp(-t / 0.0036) * click * k
        r = eq(r, "hp:95:2 peak:330:-7:0.8 peak:3600:12:0.6 lp:9000:1")
        y = hot(lay((x, 1.0, 0), (r, real, 0)), drive * (0.7 + 0.3 * k))
        out.append(shut(hot(lay((y, 1.0, 0), (c, 0.6, 0)), 1.2), long, 0.03))
    return out


def snares(tune=0.90, body=178, crack=1.0, room=0.55, secs=0.235, drive=2.6, n=6, rattle=0.6, tone=0.42, slope=0.6, ring=0.13, seed=1):
    """A deep wooden snare hit on the rim, crushed, and its room: that one
    is squeezed flat and stays up until the gate shuts on it."""
    top = shot("snare_14/rimshot/top", "sn_rims_vl[3-6]_", 0.45)
    low = shot("snare_14/rimshot/btm", "sn_rims_vl[3-6]_", 0.45)
    out = []
    for i in range(n):
        j = int(i * (len(top) - 1) / max(1, n - 1))
        rng = np.random.default_rng(hash_((seed, i)))
        k = 0.6 + 0.4 * i / max(1, n - 1)
        a, b = [resample_poly(x, 100, int(round(100 * tune)), axis=0) for x in (top[j], low[min(j, len(low) - 1)])]
        m = int(0.4 * SR)
        t = np.arange(m) / SR
        w = body * (1 + 0.7 * np.exp(-t / 0.009))
        s = np.sin(2 * np.pi * np.cumsum(w) / SR) * np.exp(-t / 0.038) + 0.5 * np.sin(2 * np.pi * np.cumsum(w * 1.72) / SR) * np.exp(-t / 0.022)
        z = bandnoise(m, 700, 8500, rng) * (np.exp(-t / 0.050) + 0.8 * np.exp(-t / 0.004))[:, None] * 0.6 * k
        a = eq(a.astype(np.float32), "hp:150:2 peak:195:-11:1.6 peak:480:-2:1 peak:1300:4:0.8 shelf:2500:6")
        b = eq(b.astype(np.float32), "hp:350:2 shelf:3000:4")
        d = hot(lay((a, 1.1 * crack, 0), (b, rattle, 0.3), (s, tone, 0), (z, rattle, 0)), drive * k)
        d = d * np.exp(-np.arange(len(d)) / (ring * SR))[:, None]
        r = gated_room(d, secs * (0.85 + 0.15 * k), hash_((seed, i)), 260, 7500, slope=slope)
        r = hot(r / np.sqrt((r ** 2).mean()) * 0.55, 1.6)
        out.append(shut(hot(lay((d, 1.0, 0), (r / np.abs(r).max(), room / 2, 0)), 1.3), 0.03 + secs, 0.015))
    return out


def toms(which="tom_22", tune=0.92, room=0.35, n=6, long=0.55, drive=1.8):
    tag = {"tom_22": r"t22_vl[4-7]", "tom_18": r"t18_vl[4-8]"}[which]
    got = shot(which + "/center/cl", tag, 0.9)
    out = []
    for i, x in enumerate(got[::max(1, len(got) // n)][-n:]):
        x = resample_poly(x, 100, int(round(100 * tune)), axis=0).astype(np.float32)
        x = hot(eq(x, "hp:45 peak:350:-6:0.8 peak:80:3:1 peak:3500:4:0.8"), drive)
        r = gated_room(x, 0.3, hash_((which, i)), 160, 4500)
        out.append(shut(lay((x, 1.0, 0), (r / np.abs(r).max(), room, 0)), long, 0.05))
    return out


def plates(folder, match, tail, fx, drive=1.5, step=1.0):
    """Cymbals: trashier than they were."""
    out = []
    for x in shot(folder, match, tail):
        if step != 1:
            x = resample_poly(x, 100, int(round(100 * step)), axis=0).astype(np.float32)
        out.append(hot(eq(x, fx), drive).astype(np.float32))
    return out


def machine_hat(n=5, dec=0.03, seed=5):
    """The sharp little hat of a drum machine: six squares and some noise."""
    out = []
    for i in range(n):
        rng = np.random.default_rng(seed + i)
        m = int(SR * (dec * 6 + 0.01))
        t = np.arange(m) / SR
        x = sum(np.sign(np.sin(2 * np.pi * f * 1.62 * t + rng.random() * 6)) for f in (263, 400, 421, 474, 587, 845)) / 6
        x = np.stack([x, x], 1) + 0.5 * rng.standard_normal((m, 2))
        x = sosfilt(butter(3, 7200, "highpass", fs=SR, output="sos"), x, axis=0) * np.exp(-t / (dec * (0.7 + 0.12 * i)))[:, None]
        out.append((x * 0.8).astype(np.float32))
    return out


def machine_snare(tone=190, secs=0.13, n=4, seed=3):
    """The snare of a drum machine: two sines and noise, cut off square."""
    out = []
    for i in range(n):
        rng = np.random.default_rng(hash_(("machine snare", seed, i)))
        m = int((secs + 0.02) * SR)
        t = np.arange(m) / SR
        k = 0.6 + 0.4 * i / max(1, n - 1)
        x = np.sin(2 * np.pi * (tone * t + 0.9 * (1 - np.exp(-t / 0.012)))) * np.exp(-t / 0.035) + 0.6 * np.sin(2 * np.pi * tone * 1.78 * t) * np.exp(-t / 0.02)
        z = bandnoise(m, 1100, 9000, rng) * (np.exp(-t / 0.075) + 0.7 * np.exp(-t / 0.004))[:, None]
        out.append(shut(hot(x[:, None] * 0.45 + z * 0.9 * k, 2.2), secs, 0.008))
    return out


# ---------- the column ----------

def boots(men=34, spread=0.012, near=1.0, foot=0, seed=1, grit=0.5):
    """One step of a marching column: `men` heels and soles, no two alike,
    scattered `spread` seconds round the beat (which is 60 ms in). `near`
    1 is beside the road, 0 is far off."""
    rng = np.random.default_rng(hash_(("boots", seed, foot)))
    n = int(0.42 * SR)
    out = np.zeros((n, 2))
    t = np.arange(int(0.16 * SR)) / SR
    for _ in range(men):
        z = rng.standard_normal(len(t))
        f = rng.uniform(62, 105) * (1.0 if foot else 1.08)
        d = rng.uniform(0.6, 1.4)
        heel = np.sin(2 * np.pi * f * t * (1 + 0.5 * np.exp(-t / 0.008)) + rng.random()) * np.exp(-t / (0.030 * d))
        sole = sosfilt(butter(1, [rng.uniform(260, 480), rng.uniform(1200, 2600)], "bandpass", fs=SR, output="sos"), z) * np.exp(-t / (0.011 * d)) * 1.3
        scuff = sosfilt(butter(1, [2200, 7000], "bandpass", fs=SR, output="sos"), z) * np.exp(-((t - 0.035 * d) / 0.02) ** 2) * 0.22 * grit
        x = (heel * 0.9 + sole + scuff) * rng.uniform(0.5, 1.1)
        at = int(SR * np.clip(0.06 + spread * rng.standard_normal(), 0.005, 0.2))
        p = rng.uniform(0.15, 0.85)
        out[at:at + len(t), 0] += x * np.cos(p * np.pi / 2)
        out[at:at + len(t), 1] += x * np.sin(p * np.pi / 2)
    out = hot(out / np.abs(out).max() * 1.2, 1.6)
    return eq(out.astype(np.float32), f"lp:{900 + 6500 * near:.0f}:1 hp:45")


def clapping(people=14, spread=0.009, seed=1):
    rng = np.random.default_rng(hash_(("claps", seed)))
    n = int(0.3 * SR)
    out = np.zeros((n, 2))
    t = np.arange(int(0.08 * SR)) / SR
    for _ in range(people):
        f = rng.uniform(900, 2100)
        x = sosfilt(butter(1, [f * 0.7, f * 1.6], "bandpass", fs=SR, output="sos"), rng.standard_normal(len(t))) * np.exp(-t / rng.uniform(0.006, 0.014))
        at = int(SR * np.clip(0.03 + spread * rng.standard_normal(), 0, 0.1))
        p = rng.random()
        out[at:at + len(t), 0] += x * np.cos(p * np.pi / 2)
        out[at:at + len(t), 1] += x * np.sin(p * np.pi / 2)
    return (hot(out / np.abs(out).max(), 1.5)).astype(np.float32)


# ---------- machinery ----------

def steel(f=147, dec=0.5, bright=0.6, seed=1, drive=2.0):
    """A length of pipe or rail struck once: a free bar's partials."""
    n = int(SR * dec * 5)
    t = np.arange(n) / SR
    rng = np.random.default_rng(hash_(("steel", seed)))
    out = np.zeros((n, 2))
    for k, q in enumerate((1.0, 2.756, 5.404, 8.933, 13.34, 18.64)):
        for side in (0, 1):
            w = f * q * (1 + 0.004 * rng.standard_normal())
            if w < 9000:
                out[:, side] += np.sin(2 * np.pi * w * t + rng.random() * 6.28) * np.exp(-t * (1 + 0.8 * k) / dec) * bright ** (k * 0.7)
    out += bandnoise(n, 1200, 7000, rng) * np.exp(-t / 0.003)[:, None] * 0.8
    return (hot(out * 0.6, drive) * np.minimum(t / 0.0006, 1)[:, None] * np.clip((n / SR - t) / 0.08, 0, 1)[:, None]).astype(np.float32)


def hydraulic(dur=0.8, seed=1, down=True):
    """A ram: the valve, the air, the end of the stroke."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    u = t / dur
    rng = np.random.default_rng(hash_(("ram", seed)))
    x = rng.standard_normal((n, 2)).astype(np.float32)
    c = 3200 * 0.18 ** u if down else 500 * 5.5 ** u
    air = E._ladder(x, c, 2.2, 0.6) * (np.minimum(u / 0.06, 1) * (1 - u) ** 0.8)[:, None]
    air = sosfilt(butter(1, 260, "highpass", fs=SR, output="sos"), air, axis=0)
    y = np.zeros((n + int(0.4 * SR), 2))
    y[:n] += air / np.abs(air).max()
    for at, g, f in ((0.0, 0.5, 900), (dur * 0.97, 1.0, 130)):
        k = E.clank(f, 0.09, 2.5, 0.6, seed)
        i = int(at * SR)
        k = k[:len(y) - i]
        y[i:i + len(k)] += k * g * 0.6
    return y.astype(np.float32)


def servo(dur, m, seed=1, back=False):
    """A motor that turns to its place and stops: it runs up to the note
    `m`, stays there and brakes; `back` turns the other way, a fourth lower."""
    rng = np.random.default_rng(hash_(("servo", seed)))
    n = int(dur * SR)
    t = np.arange(n) / SR
    v = np.clip(np.minimum(t / (0.18 * dur), (dur - t) / (0.12 * dur)), 0, 1)
    v = v * v * (3 - 2 * v)
    f = hz(m - (5 if back else 0)) * (0.25 + 0.75 * v)
    p = 2 * np.pi * np.cumsum(f) / SR
    # The poles of the motor, its gears, and the carrier of the drive.
    x = np.sin(p + 0.9 * np.sin(p / 3)) + 0.45 * np.sin(2 * p + 1) + 0.3 * np.sin(3 * p) + 0.10 * np.sin(2 * np.pi * 3520 * t)
    x = x * (0.15 + 0.85 * v) + 0.25 * bandnoise(n, 900, 3500, rng, 1)[:, 0] * v
    x = hot(x, 1.4) * np.minimum(t / 0.004, 1) * np.clip((dur - t) / 0.006, 0, 1)
    a = rng.uniform(0.3, 0.7)
    return np.stack([x * a, x * (1 - a)], 1).astype(np.float32)


def knock(f=72, seed=1, puff=0.6):
    """One stroke of a big slow diesel: the blow, the valve gear after it
    and the exhaust."""
    rng = np.random.default_rng(hash_(("knock", seed)))
    n = int(0.26 * SR)
    t = np.arange(n) / SR
    x = np.sin(2 * np.pi * np.cumsum(f * (1 + 1.1 * np.exp(-t / 0.007))) / SR) * np.exp(-t / 0.05)
    x = x[:, None] + bandnoise(n, 1300, 5000, rng) * np.exp(-t / 0.004)[:, None] * 0.35
    k = int(rng.uniform(0.019, 0.026) * SR)
    x[k:] += bandnoise(n - k, 1800, 5500, rng) * np.exp(-t[:n - k] / 0.003)[:, None] * 0.3
    x += bandnoise(n, 90, 420, rng) * (np.minimum(t / 0.015, 1) * np.exp(-t / 0.055))[:, None] * 1.6 * puff
    return (hot(x * 0.8, 1.6) * np.clip((0.26 - t) / 0.03, 0, 1)[:, None]).astype(np.float32)


def radio(dur, seed=1, lo=420, hi=2300):
    """Static on an empty channel, squelch and a drifting carrier: no voice,
    no code."""
    rng = np.random.default_rng(hash_(("radio", seed)))
    n = int(dur * SR)
    t = np.arange(n) / SR
    x = bandnoise(n, lo, hi, rng, 1)[:, 0]
    k = int(0.05 * SR)
    a = np.repeat(rng.random(n // k + 2) ** 2, k)[:n]
    a = sosfilt(butter(1, 25, fs=SR, output="sos"), a)
    f = rng.uniform(500, 900) + 240 * np.sin(2 * np.pi * rng.uniform(0.07, 0.2) * t + rng.random() * 6)
    w = np.sin(2 * np.pi * np.cumsum(f) / SR) * 0.16 * (0.5 + 0.5 * np.sin(2 * np.pi * 0.5 * t + rng.random() * 6))
    x = np.tanh(2.5 * (x * (0.35 + 0.9 * a) + w))
    e = np.minimum(t / 0.01, 1) * np.clip((dur - t) / 0.02, 0, 1)
    x = x * e
    return np.stack([x, x], 1).astype(np.float32) * 0.5


def siren(beats, lo=196, hi=392, turns=1.0, seed=1):
    """A rotor siren wound up and let go `turns` times in `beats`."""
    n = int(beats * BEAT)
    t = np.arange(n) / n
    u = 0.5 - 0.5 * np.cos(2 * np.pi * turns * t)
    f = lo * (hi / lo) ** (u ** 0.7)
    p = np.cumsum(f) / SR
    out = np.zeros((n, 2))
    for side, d in ((0, 1.0), (1, 1.5)):
        for g, r in ((1.0, 1.0), (0.6, 1.2)):
            q = (p * r * (1 + 0.0004 * d)) % 1
            out[:, side] += g * np.tanh(3 * np.sin(2 * np.pi * q) + 0.8)
    out = sosfilt(butter(2, [300, 1500], "bandpass", fs=SR, output="sos"), out, axis=0)
    return (out * (np.minimum(t / 0.1, 1) * np.minimum((1 - t) / 0.12, 1) * (0.25 + 0.75 * u))[:, None] * 0.4).astype(np.float32)


def backwards(x, beats, power=1.5):
    """A sound turned round so that it ends after `beats`, dead."""
    n = int(beats * BEAT)
    y = x[:n][::-1].copy()
    if len(y) < n:
        y = np.concatenate([np.zeros((n - len(y), 2), np.float32), y])
    t = np.linspace(0, 1, n)
    return (y * (t ** power * np.minimum((1 - t) * n / (0.006 * SR), 1))[:, None]).astype(np.float32)


# ---------- sequenced synths ----------

@njit(cache=True, fastmath=True)
def _osc(freq, square):
    out = np.empty(len(freq), np.float32)
    p = 0.0
    for i in range(len(freq)):
        d = freq[i] / 44100.0
        p += d
        if p >= 1:
            p -= 1
        s = 2 * p - 1
        if p < d:
            x = p / d
            s -= x + x - x * x - 1
        elif p > 1 - d:
            x = (p - 1) / d
            s -= x * x + x + x + 1
        if square > 0:
            q = p + square
            if q >= 1:
                q -= 1
            z = 2 * q - 1
            if q < d:
                x = q / d
                z -= x + x - x * x - 1
            elif q > 1 - d:
                x = (q - 1) / d
                z -= x * x + x + x + 1
            s = (s - z) * 0.7
        out[i] = s
    return out


def acid(n, hits, cut=300, env=4.0, dec=0.13, res=3.0, drive=2.5, square=0.0, length=0.6, up=0, glide=0.045):
    """One voice of a sequenced synth over the whole ring of `n` frames, so
    that notes slide into each other: '/' glides from the note before, '!'
    kicks the filter open, ',' is soft. `cut` is Hz or a curve over the
    ring, such as Song.curve() gives, times 300 Hz."""
    f = np.zeros(n, np.float32)
    a = np.zeros(n, np.float32)
    e = np.zeros(n, np.float32)
    hits = sorted(hits, key=lambda h: h.at)
    k = 1 - np.exp(-1 / (glide * SR))
    for i, h in enumerate(hits):
        s, z = int(h.at * BEAT), int((hits[i + 1].at if i + 1 < len(hits) else n / BEAT) * BEAT)
        z = min(z, n)
        p = hz(h.root + up)
        t = np.arange(z - s)
        f[s:z] = p
        if "/" in h.marks and i:
            f[s:z] = p + (f[s - 1] - p) * np.exp(-k * t)
        acc = 1.35 if "!" in h.marks else 0.6 if "," in h.marks else 1.0
        on = h.dur * BEAT * (1.0 if i + 1 < len(hits) and "/" in hits[i + 1].marks else length)
        a[s:z] = (np.minimum(t / 60, 1) * np.exp(-np.maximum(t - on, 0) / (0.006 * SR)) * acc) if len(t) else 0
        e[s:z] = np.exp(-t / ((dec if acc <= 1 else dec * 0.6) * SR)) * acc ** 1.7
    if hits and hits[0].at > 0:
        f[:int(hits[0].at * BEAT)] = hz(hits[0].root + up)
    x = _osc(np.maximum(f, 20.0).astype(np.float64), square)[:, None]
    c = (np.full(n, float(cut)) if np.isscalar(cut) else np.asarray(cut, np.float64) * 300) * (1 + env * e)
    c = np.concatenate([c[-SR:], c])
    # The amplifier comes after the filter, which would sing on by itself.
    return E._ladder(np.concatenate([x[-SR:], x]), np.minimum(c, 9000).astype(np.float64), res, drive)[SR:, 0] * a


def sync(m, dur, hard=3.3, soft=2.05, dec=0.16, cut=2600, drive=1.6, last=0.03, seed=0, bend=0.0):
    """A hard lead note, `dur` in beats: a saw torn back to its start by a
    second oscillator on the note; what tears runs from `hard` times the
    note down to `soft`. `bend` semitones it comes from."""
    over = 8
    s = dur * BEAT / SR
    n = int((s + last + 0.01) * SR)
    t = np.arange(n * over) / (SR * over)
    out = []
    for c in (-4, 4):
        f = hz(m) * 2 ** ((c / 100 + bend * np.exp(-t / 0.02)) / 12)
        p = (np.cumsum(f) / (SR * over) + 0.1 * (c > 0)) % 1
        r = soft + (hard - soft) * np.exp(-t / dec)
        x = 2 * ((p * r) % 1) - 1
        x = 0.75 * x + 0.45 * (2 * p - 1)
        out.append(resample_poly(x, 1, over)[:n])
    x = np.stack([out[0] + 0.5 * out[1], 0.5 * out[0] + out[1]], 1).astype(np.float32)
    t = t[::over][:n]
    x = E._ladder(x, cut * (0.75 + 0.6 * np.exp(-t / 0.12)), 0.6, drive)
    return (x * E.env(n, 0.002, 0.5, 0.78, s, last)[:, None]).astype(np.float32)


def stab(m, dur=0.5, notes=(0, 7, 12, 15), cut=2200, seed=1, secs=0.2):
    """A sampled-sounding chord stab: stacked saws, a crunch, a gated room."""
    rng = np.random.default_rng(hash_(("stab", seed, m)))
    n = int(dur * SR)
    t = np.arange(n) / SR
    f = np.concatenate([[hz(m + k) * 0.996, hz(m + k) * 1.004] for k in notes])
    x = E._saws(n, f, np.full(len(f), 0.4), np.linspace(-0.8, 0.8, len(f)), rng.random(len(f)), 0., 0., 0., 0.002)
    x = E._ladder(x, cut * (0.35 + np.exp(-t / 0.09)), 0.5, 1.6) * np.exp(-t / (dur * 0.35))[:, None]
    x = hot(x, 2.0)
    r = gated_room(x, secs, seed, 250, 4000)
    return shut(lay((x, 1.0, 0), (r / np.abs(r).max(), 0.45, 0)), dur + secs * 0.5, 0.03)


# ---------- putting it on tracks ----------

def players_(t, perform, who, spread=1.0, **k):
    """Several players on one track, each with a take of his own. `who` is
    [(side, seed, amplifier, cabinet, push in ms)], side -1 left to 1 right;
    `perform(take)` plays the part. All end up equally loud."""
    for side, seed, model, cab, push in who:
        tk = Take(t.song.n, seed, push=push, cents=1.5 * np.sign(side or 0.3) + seed % 3 - 1, **{q: k[q] for q in ("kind", "chord", "tone", "loose") if q in k})
        perform(tk)
        y = amp(tk.buf, model, seed=seed, cab=cab, **{q: v for q, v in k.items() if q not in ("kind", "chord", "tone", "loose")})
        y = y / (np.sqrt((y ** 2).mean()) + 1e-9) * 0.1
        a = (side * spread + 1) * np.pi / 4
        t.buf[:, 0] += y * np.float32(np.cos(a) * 1.414)
        t.buf[:, 1] += y * np.float32(np.sin(a) * 1.414)


def bassist(t, hits, seed=1, low=0.8, v=0.9, mute=1.0, length=0.92, model="grind", drive=1.0, split=150, more=None, **k):
    """The bass guitar: below `split` Hz clean and level, above it torn up.
    `more(take)` plays what the riff text cannot say."""
    tk = Take(t.song.n, seed, "bass", push=0.0, loose=1.2, chord=(0,))
    tk.play(hits, v, mute, length, chug=(0,))
    if more:
        more(tk)
    x = tk.buf
    lo = E.under(x, split, 2)
    lo = E.compress(np.stack([lo, lo], 1), 20 * np.log10(np.sqrt((lo ** 2).mean()) + 1e-9) - 4, 5, 0.004, 0.09)[:, 0]
    hi = amp(x, model, drive, gated=True, seed=seed, cab=0, dyn=0.25, **k)
    hi = eq(hi, f"hp:{split}:2 lp:3800:3 peak:400:-4:0.9 peak:1000:2:1")
    lo *= np.float32(low / (np.sqrt((lo ** 2).mean()) + 1e-9))
    hi *= np.float32((1 - low) / (np.sqrt((hi ** 2).mean()) + 1e-9))
    t.buf += ((lo + hi) * 0.1)[:, None]


def echo(t, beats=0.75, back=0.35, times=4, dark=2200, cross=True):
    """Repeats of everything on the track so far, darker each time."""
    x = t.buf.copy()
    for i in range(1, times + 1):
        x = np.roll(x, int(beats * BEAT), axis=0)
        x = eq(x, f"lp:{dark}:1 hp:200:1") * np.float32(back)
        t.buf += x[:, ::-1] if cross and i % 2 else x


def give_way(song, parts, depth=3.0, hold=0.07, back=0.10):
    """The gain with which a wall of guitars leans back while the snare
    speaks. `parts` is [(pattern, bars)] as for players.beat."""
    g = np.zeros(song.n, np.float32)
    a, h, r = int(0.004 * SR), int(hold * SR), int(back * SR)
    shape = np.concatenate([np.linspace(0, 1, a), np.ones(h), np.cos(np.linspace(0, np.pi, r)) * 0.5 + 0.5])
    for pat, bars in parts:
        for i, b in enumerate(bars):
            cell = pat.split("|")[i % len(pat.split("|"))]
            for q, c in enumerate(cell):
                if c in "xX":
                    j = (int((b * 4 + q * 4 / len(cell)) * BEAT) - a + np.arange(len(shape))) % song.n
                    g[j] = np.maximum(g[j], shape)
    return (10 ** (-depth * g / 20)).astype(np.float32)


def moved(hits, roots, home="D", per=4):
    """The same figure on another root every `per` beats."""
    pc = lambda s: midi(s + "2") % 12
    out = []
    for h in hits:
        d = (pc(roots[int(h.at // per) % len(roots)]) - pc(home) + 5) % 12 - 5
        out.append(Hit(h.at, h.dur, h.root + d, h.mute, h.marks))
    return out


def only(hits, *bars):
    """The hits in the given spans of bars, [(first, last)], from one."""
    return [h for h in hits if any(a - 1 <= h.at / 4 < b for a, b in bars)]


def melody(text, bar=0, up=0):
    """'A4:1.5 G4:.5 r:1' -> [(beat, beats, midi, marks)]; '/' after the
    length slides in, '~' shakes the held note."""
    at, out = bar * 4.0, []
    for tok in text.replace("|", " ").split():
        n, d = tok.split(":")
        marks = d.lstrip("0123456789.")
        d = float(d[:len(d) - len(marks)])
        if n != "r":
            out.append((at, d, midi(n) + up, marks))
        at += d
    return out


def sing(take, notes, v=0.85, chord=(0,), hold_=0.97):
    """A lead line on the guitar."""
    for at, d, m, marks in notes:
        t = np.arange(0, d + 0.1, 0.03)
        w = 0.28 * np.clip((t - 0.5) / 0.4, 0, 1) * np.sin(2 * np.pi * 2.9 * t) if "~" in marks or d >= 1.5 else 0 * t
        if "/" in marks:
            w = w - 1.0 * np.clip(1 - (t - 0.05) / 0.17, 0, 1)
        for i, k in enumerate(chord):
            take.string(m + k, at, d * hold_, v * (1 if i == 0 else 0.8), 0.0, list(zip(t, w)), i, fade=0.03)


def lead_synth(n, notes, cut=1500, square=0.32, glide=0.03, env=1.2, up=-12):
    """The line on a synth, one voice, legato."""
    h = [Hit(at, d, m, False, "/" if i else "") for i, (at, d, m, k) in enumerate(notes)]
    a = acid(n, h, cut, env, 0.35, 0.5, 1.2, square, 0.96, up=up, glide=glide)
    b = acid(n, h, cut * 1.1, env, 0.35, 0.5, 1.2, 0.0, 0.96, up=up + 0.09, glide=glide * 1.3)
    return np.stack([a + 0.6 * b, 0.6 * a + b], 1)
