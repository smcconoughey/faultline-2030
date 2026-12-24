"""A small offline studio. Every buffer is a ring as long as the loop, and
reverbs, filters and dynamics run around it, so what comes out loops with
no seam: the tail of the last bar is already under the first."""
import os

import numpy as np
from numba import njit
from scipy.fft import irfft, rfft
from scipy.signal import butter, sosfilt, sosfiltfilt

import samples
from samples import SR

BEAT = 24500  # 108 bpm at 44.1 kHz, exactly
BAR = 4 * BEAT
S16 = BEAT // 4
NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
_mem = {}


def midi(n):
    if not isinstance(n, str):
        return n
    a = 1
    p = NAMES[n[0]]
    while n[a] in "#b":
        p += 1 if n[a] == "#" else -1
        a += 1
    return p + 12 * (int(n[a:]) + 1)


def hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def db(x):
    return 10 ** (x / 20)


@njit(cache=True, fastmath=True)
def _put(buf, src, at, step, gl, gr, att, hold, rel, lp):
    """Add `src` to the ring from frame `at`, resampled by `step`, with an
    attack, a hold and a release (frames), and a one-pole low-pass."""
    n = len(buf)
    m = len(src) - 3
    pos = 1.0
    za = zb = 0.0
    k = 0
    while pos < m and k < hold + rel:
        i = int(pos)
        t = pos - i
        e = 1.0
        if k < att:
            x = k / att
            e = x * x * (3 - 2 * x)
        if k > hold:
            x = 1 - (k - hold) / rel
            e *= x * x
        a0, a1, a2, a3 = src[i - 1, 0], src[i, 0], src[i + 1, 0], src[i + 2, 0]
        l = a1 + 0.5 * t * (a2 - a0 + t * (2 * a0 - 5 * a1 + 4 * a2 - a3 + t * (3 * (a1 - a2) + a3 - a0)))
        a0, a1, a2, a3 = src[i - 1, 1], src[i, 1], src[i + 1, 1], src[i + 2, 1]
        r = a1 + 0.5 * t * (a2 - a0 + t * (2 * a0 - 5 * a1 + 4 * a2 - a3 + t * (3 * (a1 - a2) + a3 - a0)))
        za += lp * (l - za)
        zb += lp * (r - zb)
        j = (at + k) % n
        buf[j, 0] += za * e * gl
        buf[j, 1] += zb * e * gr
        pos += step
        k += 1


@njit(cache=True, fastmath=True)
def _saws(n, freqs, amps, pans, phases, vib_hz, vib_amt, shape, drift):
    """Band-limited (polyBLEP) saws or pulses, summed in stereo."""
    out = np.zeros((n, 2), np.float32)
    for v in range(len(freqs)):
        p = phases[v]
        gl = amps[v] * np.cos((pans[v] + 1) * np.pi / 4)
        gr = amps[v] * np.sin((pans[v] + 1) * np.pi / 4)
        vp = phases[v] * 6.283
        for i in range(n):
            t = i / 44100.0
            swell = min(1.0, t / 0.6)
            f = freqs[v] * (1 + vib_amt * swell * np.sin(6.283 * vib_hz * (1 + 0.13 * phases[v]) * t + vp)
                            + drift * np.sin(6.283 * 0.31 * t + 3 * vp))
            d = f / 44100.0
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
            if shape > 0:
                q = p + shape
                if q >= 1:
                    q -= 1
                s2 = 2 * q - 1
                if q < d:
                    x = q / d
                    s2 -= x + x - x * x - 1
                elif q > 1 - d:
                    x = (q - 1) / d
                    s2 -= x * x + x + x + 1
                s = (s - s2) * 0.7
            out[i, 0] += s * gl
            out[i, 1] += s * gr
    return out


@njit(cache=True, fastmath=True)
def _ladder(x, cut, res, drive):
    """Four-pole low-pass with a soft-clipped feedback path; `cut` per frame."""
    out = np.empty_like(x)
    for c in range(x.shape[1]):
        a = b = d = e = 0.0
        for i in range(len(x)):
            g = 1 - np.exp(-6.283 * min(cut[i], 18000.0) / 44100.0)
            u = np.tanh(drive * (x[i, c] - res * (e - 0.35 * x[i, c])))
            a += g * (u - a)
            b += g * (a - b)
            d += g * (b - d)
            e += g * (d - e)
            out[i, c] = e
    return out


@njit(cache=True, fastmath=True)
def _follow(level, att, rel):
    e = level[0]
    out = np.empty_like(level)
    for i in range(len(level)):
        k = att if level[i] > e else rel
        e = level[i] + k * (e - level[i])
        out[i] = e
    return out


def round_(f, x, lead):
    """Run `f` on `x` with the last `lead` frames in front of it, so its
    state at the loop point is the one it would have on the second pass."""
    lead = min(lead, len(x))
    return f(np.concatenate([x[-lead:], x]))[lead:]


def eq(x, spec):
    """'hp:80 lp:9000 peak:300:-3:1 shelf:6000:2 low:120:1.5'"""
    for s in spec.split():
        k, *a = s.split(":")
        a = [float(v) for v in a]
        if k in ("hp", "lp"):
            sos = butter(int(a[1]) if len(a) > 1 else 2, a[0], "highpass" if k == "hp" else "lowpass", fs=SR, output="sos")
        else:
            w = 2 * np.pi * a[0] / SR
            A = 10 ** (a[1] / 40)
            q = a[2] if len(a) > 2 else 0.7
            al, c = np.sin(w) / (2 * q), np.cos(w)
            if k == "peak":
                bb = [1 + al * A, -2 * c, 1 - al * A]
                aa = [1 + al / A, -2 * c, 1 - al / A]
            else:
                sg = 1 if k == "low" else -1
                r = 2 * np.sqrt(A) * al
                bb = [A * ((A + 1) - sg * (A - 1) * c + r), sg * 2 * A * ((A - 1) - sg * (A + 1) * c), A * ((A + 1) - sg * (A - 1) * c - r)]
                aa = [(A + 1) + sg * (A - 1) * c + r, -sg * 2 * ((A - 1) + sg * (A + 1) * c), (A + 1) + sg * (A - 1) * c - r]
            sos = np.array([[*bb, *aa]]) / aa[0]
        x = round_(lambda v: sosfilt(sos, v, axis=0), x, SR)
    return x.astype(np.float32)


def compress(x, thr, ratio, att=0.01, rel=0.15, knee=6.0, key=None, mix=1.0):
    k = x if key is None else key

    def gain(v):
        p = np.sqrt((v * v).mean(1) + 1e-12)
        sos = butter(1, 60, fs=SR, output="sos")
        p = np.maximum(sosfilt(sos, p), 1e-6)
        o = 20 * np.log10(p) - thr
        g = np.where(o < -knee / 2, 0, np.where(o > knee / 2, o, (o + knee / 2) ** 2 / (2 * knee))) * (1 - 1 / ratio)
        g = _follow(g.astype(np.float64), np.exp(-1 / (att * SR)), np.exp(-1 / (rel * SR)))
        return 10 ** (-g / 20)

    g = round_(gain, k, 2 * SR)
    return (x * (mix * g + 1 - mix)[:, None]).astype(np.float32)


def ring(x, gain):
    """A filter with no phase shift, right round the loop: `gain` of Hz."""
    g = gain(np.maximum(np.arange(len(x) // 2 + 1) * (SR / len(x)), 1e-3)).astype(np.float32)
    return irfft(rfft(x, axis=0) * (g if x.ndim == 1 else g[:, None]), len(x), axis=0).astype(np.float32)


def under(x, f, order=3):
    """What is below `f` Hz; the rest is exactly x - under(x, f)."""
    return ring(x, lambda h: 1 / (1 + (h / f) ** (2 * order)))


def centre_low(x, f=110):
    """Everything below about `f` Hz in mono."""
    s = under((x[:, 0] - x[:, 1]) * 0.5, f, 4)
    return x + np.stack([-s, s], 1)


def crunch(x, drive=2.5, low=90, tone=3200, mix=0.6, bias=0.25, fat=0.5):
    """A drive stage for a bus. Below `low` Hz only a gentle bend (`fat`),
    which adds a little of the octaves above; over it real clipping, mixed
    in by `mix`, with a cabinet's roll-off at `tone`."""
    lo = under(x, low)
    hi = x - lo
    r = np.sqrt((hi ** 2).mean()) * 3 + 1e-9
    y = np.tanh(drive * hi / r + bias) - np.float32(np.tanh(bias))
    y = eq(y.astype(np.float32), f"hp:{low}:1 lp:{tone}:3")
    y *= np.sqrt((hi ** 2).mean() / ((y ** 2).mean() + 1e-12))
    if fat:
        k = fat / (np.percentile(np.abs(lo), 99.9) + 1e-9)
        lo = np.tanh(lo * k + 0.15) / k
        lo = lo - lo.mean(0)
    return (lo + (1 - mix) * hi + mix * y).astype(np.float32)


def press(x, mix=0.4, over=-6, ratio=8, att=0.004, rel=0.09):
    """Parallel compression: a flattened copy under the untouched one."""
    r = 20 * np.log10(np.sqrt((x ** 2).mean()) + 1e-9)
    y = compress(x, r + over, ratio, att, rel)
    y *= np.sqrt((x ** 2).mean() / ((y ** 2).mean() + 1e-12))
    return x + np.float32(mix) * y


def limit(x, top):
    """Look-ahead limiter: 3 ms ahead, smooth 60 ms release."""
    p = np.abs(x).max(1)
    need = np.maximum(p / top, 1.0)
    w = 132
    from scipy.ndimage import maximum_filter1d, uniform_filter1d
    need = maximum_filter1d(need, 2 * w + 1, mode="wrap")
    need = round_(lambda v: _follow(v.astype(np.float64), 0.0, np.exp(-1 / (0.06 * SR))), need, SR)
    need = np.maximum(uniform_filter1d(need, w, mode="wrap"), 1.0)
    y = x / need[:, None]
    return np.clip(y, -top, top).astype(np.float32)


_ir = {}


def room(name):
    """Stereo reverb tails built from noise that decays faster the higher
    it is, after a pattern of early reflections."""
    if name in _ir:
        return _ir[name]
    t60, pre, bright, early = {"hall": (2.9, 0.028, 5200, 0.5), "stage": (1.5, 0.014, 6500, 0.9),
                               "room": (0.55, 0.004, 8000, 1.2), "vast": (5.5, 0.045, 3600, 0.25)}[name]
    rng = np.random.default_rng(hash_(name))
    n = int(SR * t60 * 1.15)
    out = np.zeros((n, 2))
    t = np.arange(n) / SR
    edges = [40, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
    for lo, hi in zip(edges, edges[1:]):
        f = np.sqrt(lo * hi)
        rt = t60 * (1.12 if f < 300 else 1.0) / (1 + (f / bright) ** 1.4)
        sos = butter(2, [lo, hi], "bandpass", fs=SR, output="sos")
        v = sosfiltfilt(sos, rng.standard_normal((n, 2)), axis=0)
        out += v * (10 ** (-3 * t / rt))[:, None] / (1 + f / 14000)
    out *= (1 - np.exp(-t / 0.012))[:, None]
    out /= np.sqrt((out ** 2).sum(0))
    for k in range(14):
        d = int(SR * (0.004 + 0.075 * (t60 / 3) ** 0.5 * rng.random() ** 0.8))
        g = early * 0.16 * 0.9 ** k * rng.choice([-1, 1])
        c = rng.random()
        out[d, 0] += g * np.cos(c * np.pi / 2)
        out[d, 1] += g * np.sin(c * np.pi / 2)
    ir = np.concatenate([np.zeros((int(pre * SR), 2)), out])
    _ir[name] = ir
    return ir


def hash_(s):
    h = 2166136261
    for c in str(s).encode():
        h = ((h ^ c) * 16777619) & 0xFFFFFFFF
    return h


def reverb(x, name):
    ir = room(name)
    n = len(x)
    out = np.empty_like(x)
    for c in (0, 1):
        h = np.zeros(n, np.float32)
        m = min(n, len(ir))
        h[:m] = ir[:m, c]
        out[:, c] = irfft(rfft(x[:, c]) * rfft(h), n)
    return out


def kweight(x):
    """The K weighting of ITU-R BS.1770, as other loudness meters have it."""
    w = 2 * np.pi * 38 / SR
    al, c = np.sin(w), np.cos(w)
    hp = np.array([(1 + c) / 2, -(1 + c), (1 + c) / 2, 1 + al, -2 * c, 1 - al]) / (1 + al)
    w = 2 * np.pi * 1500 / SR
    A = 10 ** (4 / 40)
    al, c = np.sin(w) / 2 ** 0.5, np.cos(w)
    r = 2 * np.sqrt(A) * al
    b = [A * ((A + 1) + (A - 1) * c + r), -2 * A * ((A - 1) + (A + 1) * c), A * ((A + 1) + (A - 1) * c - r)]
    a = [(A + 1) - (A - 1) * c + r, 2 * ((A - 1) - (A + 1) * c), (A + 1) - (A - 1) * c - r]
    return sosfilt(np.vstack([hp, np.array([*b, *a]) / a[0]]), x, axis=0)


def loud(x):
    """Gated loudness, LUFS."""
    y = kweight(x)
    h = SR // 10
    n = len(y) // h
    p = (y[:n * h] ** 2).sum(1).reshape(n, h).mean(1)
    q = np.convolve(p, np.ones(4) / 4, "valid") if n > 4 else p
    q = q[q > 1e-7]
    if len(q) == 0:
        return -99.0
    g = q[q > q.mean() * 0.1]
    return -0.691 + 10 * np.log10(g.mean())


class Inst:
    """A pitched sample instrument."""

    def __init__(self, folder, lead=0.0, att=0.002, rel=0.12, bright=1.0, even=0.92, tune=0.0):
        self.z = [q for q in samples.index(folder) if "midi" in q]
        self.vels = sorted({q["vel"] for q in self.z})
        # `lead` caps how early a note may start to speak on the beat.
        self.lead, self.att, self.rel, self.bright, self.even, self.tune = lead, att, rel, bright, even, tune
        self.last = None

    def pick(self, m, v, rng):
        k = self.vels[min(len(self.vels) - 1, int(v * len(self.vels)))]
        near = sorted(self.z, key=lambda q: abs(q["midi"] - m) + 1.7 * abs(self.vels.index(q["vel"]) - self.vels.index(k)))
        d = abs(near[0]["midi"] - m)
        same = [q for q in near[:8] if q["midi"] == near[0]["midi"] and q["vel"] == near[0]["vel"]]
        # Never the same recording twice running when there is another.
        other = [q for q in same if q["name"] != self.last] or same
        q = other[int(rng.integers(len(other)))]
        self.last = q["name"]
        return q, d

    def data(self, q):
        f = q["file"]
        if f not in _mem:
            _mem[f] = np.load(os.path.join(samples.CACHE, f))
        return _mem[f]


class Track:
    def __init__(self, song, name, level, pan=0.0, width=1.0, hall=0.0, stage=0.0, rm=0.0, vast=0.0, fx="", comp=None, sat=0.0, bus=""):
        self.song, self.name, self.level, self.pan, self.width = song, name, level, pan, width
        self.send = {"hall": hall, "stage": stage, "room": rm, "vast": vast}
        self.fx, self.comp, self.sat, self.bus = fx, comp, sat, bus
        self.buf = np.zeros((song.n, 2), np.float32)
        self.rng = np.random.default_rng(hash_(name))
        self.ride = None

    # `at` and `dur` are in beats from the top of the loop.
    # `hard` asks for a recording played at least that hard, whatever `v` is.
    def note(self, inst, n, at, dur, v=0.6, rel=None, att=None, loose=0.006, bend=0.0, hard=0.0):
        m = midi(n)
        rng = self.rng
        v = float(np.clip(v * (1 + 0.07 * rng.standard_normal()), 0.03, 1.0))
        q, _ = inst.pick(m, max(v, hard), rng)
        src = inst.data(q)
        c = float(np.clip(q["tune"], -0.15, 0.15))
        step = 2 ** ((m - q["midi"] - c + inst.tune + bend + 0.02 * rng.standard_normal()) / 12)
        g = 0.1 * v ** 1.5 / q["rms"] ** inst.even / 0.04 ** (1 - inst.even)
        lead = min(max(q["rise"] - 0.006, 0.0), inst.lead)
        start = int(at * BEAT + SR * (loose * rng.standard_normal() - lead))
        a = int(SR * (inst.att if att is None else att)) + 1
        r = int(SR * (inst.rel if rel is None else rel)) + 1
        hold = max(int(dur * BEAT + SR * lead), a)
        lp = min(1.0, 0.18 + inst.bright * max(v, hard) * 1.15)
        _put(self.buf, src, start % self.song.n, step, g, g, a, hold, r, lp)

    def hit(self, src, at, g=1.0, step=1.0, pan=0.0, loose=0.003, choke=None, lp=1.0, lead=0.0):
        """A one-shot at a beat."""
        rng = self.rng
        start = int(at * BEAT + SR * (loose * rng.standard_normal() - lead / step))
        step *= 1 + 0.008 * rng.standard_normal()
        g *= 1 + 0.06 * rng.standard_normal()
        a = (pan + 1) * np.pi / 4
        hold = int(choke * SR) if choke else len(src) * 4
        _put(self.buf, src, start % self.song.n, step, g * np.cos(a) * 1.414, g * np.sin(a) * 1.414, 1, hold, int(0.05 * SR), lp)

    def add(self, x, at):
        i = int(at * BEAT) % self.song.n
        j = (i + np.arange(len(x))) % self.song.n
        self.buf[j] += x

    def out(self):
        x = self.buf
        if not x.any():
            return x, None
        if self.fx:
            x = eq(x, self.fx)
        if self.comp:
            r = 20 * np.log10(np.sqrt((x ** 2).mean()) + 1e-9)
            x = compress(x, r + self.comp[0], self.comp[1], *self.comp[2:])
        if self.sat:
            # Soft clipping `sat` dB under the peaks: density, not distortion.
            top = np.percentile(np.abs(x), 99.98) * db(-self.sat)
            x = (np.tanh(x / top) * top).astype(np.float32)
        # Even out the odd hit that stands far above the rest of its part.
        top = np.sqrt((x ** 2).mean()) * db(18)
        if np.abs(x).max() > top:
            x = limit(x, top)
        x = x * db(self.level - loud(x))
        if self.ride is not None:
            x = x * self.ride[:, None]
        m, s = x.mean(1), (x[:, 0] - x[:, 1]) * 0.5 * self.width
        a = (self.pan + 1) * np.pi / 4
        x = np.stack([(m + s) * np.cos(a), (m - s) * np.sin(a)], 1) * 1.414
        return x.astype(np.float32), self.send


# What the two buses of a layer do to their sum. `duck` is how many dB the
# bus gives way under a heavy drum at full strength.
RIG = {"low": dict(drive=2.2, low=95, tone=3000, mix=0.5, fat=0.5, press=0.25, duck=5.0),
       "drums": dict(drive=1.6, low=85, tone=7000, mix=0.35, fat=0.6, press=0.45, duck=0.0)}


class Song:
    def __init__(self, bars, title=""):
        self.bars, self.n, self.title = bars, bars * BAR, title
        self.open, self.dry, self.wet = [], {}, {}
        # Per layer: the parts on each bus, what the bus does, heavy drums.
        self.sums, self.rig, self.hits = {}, {}, {}
        # Per layer: the ceiling of its limiter, 0.8 if not set.
        self.top = {}

    def track(self, layer, name, level, **k):
        """Start a part. Only this one and the one before it stay open for
        notes: older parts are mixed down at once to keep memory small.
        bus="low" or bus="drums" sends it through that bus of the layer."""
        t = Track(self, name, level, **k)
        t.layer = layer
        self.open.append(t)
        while len(self.open) > 2:
            self.close(self.open.pop(0))
        return t

    def bus(self, layer, name, **k):
        """Change what a bus does: any of the settings in RIG."""
        self.rig.setdefault((layer, name), {}).update(k)

    def close(self, t):
        x, send = t.out()
        t.buf = None
        if send is None:
            print("   silent:", t.name)
            return
        if t.layer not in self.dry:
            self.dry[t.layer], self.wet[t.layer] = np.zeros((self.n, 2), np.float32), {}
        if t.bus:
            k = (t.layer, t.bus)
            self.sums[k] = self.sums[k] + x if k in self.sums else x
        else:
            self.dry[t.layer] += x
        wet = self.wet[t.layer]
        for k, g in send.items():
            if g:
                wet[k] = wet.get(k, 0) + x * np.float32(g)

    def curve(self, points):
        """A gain ride: [(bar, dB), ...], straight in dB, round the loop."""
        b = [p[0] for p in points] + [points[0][0] + self.bars]
        v = [p[1] for p in points] + [points[0][1]]
        x = np.arange(self.n) / BAR
        x = np.where(x < b[0], x + self.bars, x)
        return (10 ** (np.interp(x, b, v) / 20)).astype(np.float32)

    def dips(self, layer, depth, others=0.4):
        """The gain that makes room for heavy drums: down just before each,
        back within an eighth. The drums of the layers over this one, which
        play on top of it in the game, count for a part of it."""
        g = np.zeros(self.n, np.float32)
        a, h, r = int(0.006 * SR), int(0.055 * SR), int(0.17 * SR)
        shape = np.concatenate([np.linspace(0, 1, a), np.ones(h), np.cos(np.linspace(0, np.pi, r)) * 0.5 + 0.5])
        order = ["calm", "tension", "battle"]
        for name, hits in self.hits.items():
            if name != layer and not (layer in order and name in order and order.index(name) > order.index(layer)):
                continue
            for at, v in hits:
                j = (int(at * BEAT) - a + np.arange(len(shape))) % self.n
                g[j] = np.maximum(g[j], shape * v * (1 if name == layer else others))
        return (10 ** (-depth * np.minimum(g, 1) / 20)).astype(np.float32)

    def mix(self, layer, target, glue=(4, 1.6), top=None, fx="hp:28"):
        while self.open:
            self.close(self.open.pop(0))
        x = self.dry.pop(layer)
        for k in [k for k in self.sums if k[0] == layer]:
            y, c = self.sums.pop(k), {**RIG[k[1]], **self.rig.get(k, {})}
            was = loud(y)
            if c["drive"]:
                y = crunch(y, c["drive"], c["low"], c["tone"], c["mix"], fat=c["fat"])
            if c["press"]:
                y = press(y, c["press"])
            y *= np.float32(db(was - loud(y)))
            if c["duck"]:
                y *= self.dips(layer, c["duck"])[:, None]
            x += y
        for k, w in self.wet.pop(layer).items():
            x += eq(reverb(eq(w, "hp:170 lp:9000"), k), "hp:110")
        x = centre_low(eq(x, fx))
        # The glue listens with the bottom turned down, or every low note
        # would pull the rest of the band with it.
        key = eq(x, "low:120:-9")
        r = 20 * np.log10(np.sqrt((key ** 2).mean()) + 1e-9)
        x = compress(x, r + glue[0], glue[1], 0.03, 0.25, key=key)
        x = x * np.float32(db(target - loud(x)))
        return limit(x, top or self.top.get(layer, 0.8))


# ---------- synthesisers: each returns stereo audio for one note ----------

def env(n, a, d, s, r_at, r):
    """ADSR over `n` frames: attack, decay (s), sustain level, release."""
    t = np.arange(n) / SR
    e = np.minimum(t / max(a, 1e-4), 1.0)
    e = e * (s + (1 - s) * np.exp(-np.maximum(t - a, 0) / max(d, 1e-4)))
    return (e * np.clip(1 - (t - r_at) / max(r, 1e-3), 0, 1) ** 2).astype(np.float32)


def pad(m, dur, cut=900, voices=7, spread=11, a=0.9, r=1.4, res=0.25, seed=0, move=0.35, shape=0.0, oct_=0.0):
    """Warm detuned saws behind a slowly moving four-pole filter."""
    rng = np.random.default_rng(hash_((m, seed, round(dur, 2))))
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    c = np.linspace(-1, 1, voices) * spread + rng.standard_normal(voices) * 1.5
    f = hz(m) * 2 ** (c / 1200)
    amp = np.ones(voices) / voices ** 0.5
    if oct_:
        f = np.append(f, hz(m - 12) * np.array([1.001, 0.999]))
        amp = np.append(amp, [oct_, oct_])
    x = _saws(n, f, amp, np.linspace(-0.9, 0.9, len(f)) * rng.permutation([1, -1] * len(f))[:len(f)],
              rng.random(len(f)), 0.0, 0.0, shape, 0.0008)
    t = np.arange(n) / SR
    lfo = 1 + move * np.sin(2 * np.pi * (0.11 + 0.05 * rng.random()) * t + rng.random() * 6.28)
    x = _ladder(x, cut * lfo * (0.55 + 0.45 * np.minimum(t / (a * 1.5), 1)), res, 0.5)
    return x * env(n, a, 1, 1, s, r)[:, None]


def choir(m, dur, vowel="ah", a=0.5, r=1.2, seed=0, voices=8):
    """A distant wordless group: vibrato voices through vowel formants."""
    rng = np.random.default_rng(hash_((m, seed, vowel, round(dur, 2))))
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    f = hz(m) * 2 ** (rng.standard_normal(voices) * 9 / 1200)
    x = _saws(n, f, np.ones(voices) / voices ** 0.5, rng.uniform(-0.8, 0.8, voices), rng.random(voices), 5.1, 0.0052, 0.0, 0.0015)
    x += rng.standard_normal((n, 2)).astype(np.float32) * 0.05
    forms = {"ah": ((650, 90, 1.0), (1080, 110, 0.5), (2650, 170, 0.16), (3000, 200, 0.08)),
             "oh": ((430, 80, 1.0), (820, 90, 0.36), (2600, 170, 0.07), (3000, 200, 0.04)),
             "oo": ((330, 70, 1.0), (640, 80, 0.18), (2400, 170, 0.03), (2900, 200, 0.02))}[vowel]
    y = np.zeros_like(x)
    for fc, bw, g in forms:
        k = 1.0 if m < 60 else 1.12
        sos = butter(1, [fc * k - bw, fc * k + bw], "bandpass", fs=SR, output="sos")
        y += (sosfilt(sos, x, axis=0) * g).astype(np.float32)
    y += (sosfilt(butter(2, 380, fs=SR, output="sos"), x, axis=0) * 0.25).astype(np.float32)
    return y * env(n, a, 1, 1, s, r)[:, None]


def seq(m, dur, cut=700, amt=3.0, dec=0.16, res=0.9, shape=0.0, drive=1.4, sub=0.4, r=0.05, width=0.25, seed=0):
    """Analogue sequencer note: two oscillators, a sub, a filter envelope."""
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    f = hz(m)
    rng = np.random.default_rng(hash_((seed,)))
    x = _saws(n, np.array([f * 1.0025, f * 0.9975]), np.array([0.6, 0.6]), np.array([-width, width]), rng.random(2), 0., 0., shape, 0.0004)
    t = np.arange(n) / SR
    x += (np.sin(2 * np.pi * f / 2 * t) * sub)[:, None].astype(np.float32)
    x = _ladder(x, cut * (1 + amt * np.exp(-t / dec)), res, drive)
    return x * env(n, 0.002, 0.6, 0.75, s, r)[:, None]


def glass(m, dur=4.0, ratio=3.5, idx=1.6, dec=1.3, seed=0):
    """Two-operator FM bell, soft and glassy."""
    n = int(min(dur * BEAT / SR + 0.6, 7) * SR)
    t = np.arange(n) / SR
    f = hz(m)
    out = []
    for c in (-3, 3):
        g = f * 2 ** (c / 1200)
        mod = idx * np.exp(-t / (dec * 0.25)) * np.sin(2 * np.pi * g * ratio * t)
        out.append(np.sin(2 * np.pi * g * t + mod) * np.exp(-t / dec) * (1 - np.exp(-t / 0.002)))
    x = np.stack(out, 1)
    return (x * np.clip((n / SR - t) / 0.4, 0, 1)[:, None]).astype(np.float32)


def boom(f0=95, f1=34, dec=0.55, click=0.3, drive=2.0, seed=1):
    """Sub drop under the big drums."""
    n = int(SR * dec * 4)
    t = np.arange(n) / SR
    f = f1 + (f0 - f1) * np.exp(-t / 0.045)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / dec)
    rng = np.random.default_rng(seed)
    c = sosfilt(butter(2, [900, 5000], "bandpass", fs=SR, output="sos"), rng.standard_normal(n)) * np.exp(-t / 0.006) * click
    x = np.tanh(drive * (x + c)) / np.tanh(drive)
    x *= np.clip((n / SR - t) / 0.1, 0, 1)
    return np.stack([x, x], 1).astype(np.float32)


def locked(f, n, at):
    """The phase of a steady tone, in cycles, counted from the top of the
    loop: two parts on the same note then always add up and never cancel,
    also from one layer to the next."""
    return f / SR * (np.arange(n) + int(at * BEAT))


def sub(m, dur, at=0.0, v=1.0, h2=0.4, h3=0.12, a=0.012, r=0.07, dip=0.15):
    """The floor: a sine with a little of its octave and twelfth, so that
    small speakers still hint at it. `at` is the beat it starts on."""
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    p = 2 * np.pi * locked(hz(m), n, at)
    x = np.sin(p) + h2 * np.sin(2 * p) + h3 * np.sin(3 * p)
    t = np.arange(n) / SR
    e = np.sin(np.minimum(t / a, 1) * np.pi / 2) ** 2 * (1 - dip + dip * np.exp(-t / 0.12))
    e *= np.sin(np.clip((s + r - t) / r, 0, 1) * np.pi / 2) ** 2
    x = (x * e * 0.5 * v).astype(np.float32)
    return np.stack([x, x], 1)


def growl(m, dur, at=0.0, v=0.8, cut=420, snap=2.2, yaw=0.45, rate=1.0, res=1.1, drive=3.0, low=0.45, half=0.5,
          rasp=0.35, r=0.05, seed=0):
    """A saturated bass that moves. Detuned saws and one an octave down
    (`half`, which is what growls) go through a filter that snaps open on
    the attack and then yaws, `rate` times a beat and by `yaw`; then into
    clipping. `rasp` is noise that follows the tone, `low` the clean
    fundamental beneath. `v` opens the filter as well."""
    s = dur * BEAT / SR
    n = int((s + r) * SR)
    f = hz(m)
    rng = np.random.default_rng(hash_((m, seed, round(at * 4))))
    t = np.arange(n) / SR
    p = locked(f, n, at)
    x = _saws(n, np.array([f * 1.004, f * 0.996, f / 2]), np.array([0.55, 0.55, half]), np.array([-0.5, 0.5, 0.0]),
              np.array([p[0] % 1, (p[0] + 0.25) % 1, (p[0] / 2) % 1]), 0.0, 0.0, 0.0, 0.0004)
    x *= (1 + 0.3 * np.sin(np.pi * p))[:, None].astype(np.float32)
    # Clip the overtones, not the fundamental: that stays clean below.
    x = 2 * sosfilt(butter(1, 3 * f, "highpass", fs=SR, output="sos"), x, axis=0).astype(np.float32)
    b = at + t * SR / BEAT
    move = 1 + yaw * -np.cos(2 * np.pi * rate * b)
    c = cut * (0.45 + 0.75 * v) * (1 + snap * v * np.exp(-t / 0.07)) * move
    y = _ladder(x, c, res, drive)
    y = np.tanh(2.2 * y + 0.35) - np.tanh(0.35)
    if rasp:
        z = sosfilt(butter(2, [350, 2600], "bandpass", fs=SR, output="sos"), rng.standard_normal((n, 2)), axis=0)
        y += rasp * v * z * np.abs(y) ** 1.5
    y = sosfilt(butter(2, 1.35 * f, "highpass", fs=SR, output="sos"), y, axis=0)
    y += (low * (np.sin(2 * np.pi * p) + 0.35 * np.sin(4 * np.pi * p)))[:, None]
    return (y * env(n, 0.004, 0.25, 0.8, s, r)[:, None] * 0.5).astype(np.float32)


def thump(f1=47, f0=84, hit=150, drop=0.10, dec=0.30, skin=0.35, shell=0.5, drive=2.0, seed=1):
    """A very large drum: the pitch falls from `hit` Hz over the note to
    `f0` at once and on to `f1` within `drop` seconds or so; `shell` is the
    ring of the head's other modes, `skin` the stick on it."""
    n = int(SR * dec * 5)
    t = np.arange(n) / SR
    rng = np.random.default_rng(seed)
    f = f1 + (f0 - f1) * np.exp(-t / drop) + hit * np.exp(-t / 0.009)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / dec)
    for q, g, d in ((1.59, 0.5, 0.10), (2.14, 0.34, 0.075), (2.65, 0.26, 0.055), (3.5, 0.18, 0.04), (4.2, 0.12, 0.03)):
        w = f0 * q * (1 + 0.012 * rng.standard_normal())
        x += shell * g * np.sin(2 * np.pi * w * t + rng.random() * 1.5) * np.exp(-t / d)
    z = rng.standard_normal(n)
    x += skin * sosfilt(butter(2, [900, 3600], "bandpass", fs=SR, output="sos"), z) * np.exp(-t / 0.006) * 1.6
    x += skin * sosfilt(butter(2, [170, 650], "bandpass", fs=SR, output="sos"), z) * np.exp(-t / 0.028) * 2.5
    x = np.tanh(drive * x) / np.tanh(drive) * np.minimum(t / 0.002, 1) * np.clip((n / SR - t) / 0.08, 0, 1)
    return np.stack([x, x], 1).astype(np.float32)


def clank(f=170, dec=0.35, drive=3.0, noise=0.5, seed=1):
    """A big steel plate under a hammer: low, sour partials, clipped."""
    n = int(SR * dec * 5)
    t = np.arange(n) / SR
    rng = np.random.default_rng(seed)
    out = []
    for side in (0, 1):
        x = np.zeros(n)
        for k, q in enumerate((1, 1.47, 2.09, 2.56, 3.39, 4.08, 5.17, 6.72, 8.9)):
            w = f * q * (1 + 0.006 * rng.standard_normal())
            x += np.sin(2 * np.pi * w * t + rng.random() * 6.28) * np.exp(-t * (1 + 0.55 * k) / dec) / (1 + 0.35 * k)
        z = sosfilt(butter(2, [600, 6000], "bandpass", fs=SR, output="sos"), rng.standard_normal(n))
        out.append(np.tanh(drive * (0.5 * x + noise * z * np.exp(-t / 0.012))))
    x = np.stack(out, 1) * np.minimum(t / 0.0008, 1)[:, None] * np.clip((n / SR - t) / 0.1, 0, 1)[:, None]
    return x.astype(np.float32)


def bed(n, lo, hi, seed=1, tilt=3.0):
    """`n` frames of low noise that loops: rumble, wind in a big space."""
    x = np.random.default_rng(seed).standard_normal((n, 2)).astype(np.float32)
    return ring(x, lambda h: (lo / np.maximum(h, lo)) ** (tilt / 6) / (1 + (lo / h) ** 8) ** 0.5 / (1 + (h / hi) ** 8) ** 0.5)


def riser(beats, lo=300, hi=6000, seed=3, tone=None):
    """Filtered noise that opens up over some beats and stops."""
    n = int(beats * BEAT)
    rng = np.random.default_rng(seed)
    t = np.linspace(0, 1, n)
    x = rng.standard_normal((n, 2)).astype(np.float32) * 0.5
    if tone:
        x += _saws(n, np.array([hz(tone), hz(tone) * 1.006]), np.array([.5, .5]), np.array([-.6, .6]), rng.random(2), 0., 0., 0., 0.001) * t[:, None].astype(np.float32)
    x = _ladder(x, lo * (hi / lo) ** t, 1.6, 0.8)
    x = eq(np.concatenate([x, np.zeros((SR, 2), np.float32)]), "hp:220")[:n]
    e = t ** 2.4 * np.clip((1 - t) * n / (0.012 * SR), 0, 1)
    return (x * e[:, None]).astype(np.float32)


def dirt(x, drive=4.0, tone=3000):
    """Amp-like clipping and a cabinet roll-off, for whole tracks."""
    r = np.sqrt((x ** 2).mean()) + 1e-9
    y = np.tanh(drive * x / (r * 3)) + 0.15 * np.tanh(drive * x / r + 0.4)
    return eq((y - y.mean(0)).astype(np.float32), f"hp:60 lp:{tone}:4 peak:900:3:0.8")
