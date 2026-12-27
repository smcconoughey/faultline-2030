#!/usr/bin/env python3
"""Builds the desktop game's sound effects: audio/fx/<name>_<n>.ogg.

Each sound is cut from field recordings (AUDIO_CREDITS.md lists every
source), cleaned, layered with a little synthesis where a camera microphone
could not hold the blast, and set to its place in the mix by measured
loudness (SOUNDS below, in LUFS). Far versions are the near ones as the land
returns them: no crack, a long dull roll.

    pip install numpy scipy
    python3 tools/sfxbuild.py --src DIR              # everything
    python3 tools/sfxbuild.py --src DIR rifle mg     # just these

It prints each sound's length, loudness and peaks, and the sources it used.
DIR holds the downloads, laid out as in `where()`. ffmpeg must be on the
path. Seeded per file, so the output is the same every run.
"""
import glob
import os
import subprocess
import sys
import zlib

import numpy as np
from scipy.signal import butter, fftconvolve, istft, resample_poly, sosfilt, sosfiltfilt, stft

R = 48000
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OUT = os.path.join(ROOT, "audio", "fx")
SRC = "sfx-src"
rng = np.random.default_rng(1)
used = set()

# ---------- sources ----------


def where(sid):
    """File of a source: a DVIDS id, aporee_x_y, fa:<gun>/<take>, <pack>:<file>,
    ia:<item> on archive.org, or fx:<take> for one of the game's own, built before."""
    if sid.isdigit():
        return f"{SRC}/dv/{sid}/a.m4a"
    if sid.startswith("aporee_"):
        return glob.glob(f"{SRC}/ap/{sid}/a.*")[0]
    pack, f = sid.split(":")
    if pack == "ia":
        return glob.glob(f"{SRC}/ia/{f}/a.[wf]*")[0]
    if pack == "fx":
        return f"{OUT}/{f}.ogg"
    if pack == "fa":
        return f"{SRC}/firearm/x/Prepared SFX Library/{f}.wav"
    d = {"bang": "25-cc0-bang-firework-sfx/x", "metal": "100-cc0-metal-and-wood-sfx/x",
         "break": "75-cc0-breaking-falling-hit-sfx/x", "misc": "100-cc0-sfx-2/x", "loop": "30-cc0-sfx-loops/x",
         "snow": "42-snow-and-gravel-footsteps/x/Corsica_S-Walking_in_Snow",
         "step": "fantozzis-footsteps-grasssand-stone/x/Fantozzi-footsteps/flac",
         "shop": "68-workshop-sounds/x/workshop"}[pack]
    return glob.glob(f"{SRC}/oga/{d}/{f}.*")[0]


def read(sid, t0, dur, ch=1):
    used.add(sid)
    t0 = max(t0, 0.0)
    af = f"pan=mono|c0=0.5*c0+0.5*c1," if ch == 1 else ""
    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-ss", f"{t0:.4f}", "-t", f"{dur:.4f}", "-i", where(sid),
         "-af", f"aformat=channel_layouts=stereo,{af}aresample={R}", "-f", "f32le", "-"],
        capture_output=True, check=True).stdout
    x = np.frombuffer(raw, "<f4").astype(np.float64)
    return x if ch == 1 else x.reshape(-1, 2).T


# ---------- tools ----------


def n(s):
    return int(round(s * R))


def tt(s):
    return np.arange(n(s)) / R


def filt(x, kind, f, order=2, zero=False):
    s = butter(order, f, kind, fs=R, output="sos")
    return (sosfiltfilt if zero else sosfilt)(s, x)


def lp(x, f, o=2):
    return filt(x, "low", min(f, R * 0.45), o)


def hp(x, f, o=2):
    return filt(x, "high", f, o)


def bp(x, a, b, o=2):
    return filt(x, "band", [a, min(b, R * 0.45)], o)


def white(s):
    return rng.standard_normal(n(s))


def fit(x, s):
    y = np.zeros(n(s))
    k = min(len(x), len(y))
    y[:k] = x[:k]
    return y


def put(y, x, s, g=1.0):
    i = n(s)
    k = min(len(x), len(y) - i)
    if k > 0:
        y[i:i + k] += x[:k] * g
    return y


def pitch(x, r):
    """Play `r` times as fast."""
    if abs(r - 1) < 1e-3:
        return x
    p = np.arange(0, len(x) - 1, r)
    return np.interp(p, np.arange(len(x)), lp(x, R * 0.45 / r) if r > 1 else x)


def norm(x, p=1.0):
    return x * (p / (np.max(np.abs(x)) + 1e-9))


def dec(s, tau, a=0.0):
    t = tt(s) - a
    return np.where(t >= 0, np.exp(-np.maximum(t, 0) / tau), 0.0)


def swell(s, rise, tau, a=0.0):
    t = np.maximum(tt(s) - a, 0)
    return (1 - np.exp(-t / rise)) * np.exp(-t / tau)


def sweep(s, f0, f1, tau):
    return np.sin(2 * np.pi * np.cumsum(f1 + (f0 - f1) * np.exp(-tt(s) / tau)) / R)


def quiet(x, noise, k=1.6, floor=0.05):
    """Take the background out: gate each band against the noise before the shot."""
    N = 1024
    if len(noise) < N * 2:
        return x
    _, _, P = stft(noise, R, nperseg=N, noverlap=N * 3 // 4)
    _, _, X = stft(x, R, nperseg=N, noverlap=N * 3 // 4)
    lvl = np.sqrt((np.abs(P) ** 2).mean(1, keepdims=True)) + 1e-9
    g = np.clip(1 - k * lvl / (np.abs(X) + 1e-12), floor, 1)
    # Smooth over bands and frames so it does not twinkle.
    g = np.apply_along_axis(lambda v: np.convolve(v, np.ones(5) / 5, "same"), 0, g)
    g = np.apply_along_axis(lambda v: np.convolve(np.pad(v, 1, "edge"), np.ones(3) / 3, "valid"), 1, g)
    _, y = istft(X * g, R, nperseg=N, noverlap=N * 3 // 4)
    return fit(y, len(x) / R)


def tail(x):
    """Out over the last quarter, so a take never stops dead."""
    k = len(x) // 4
    x[-k:] *= np.cos(np.linspace(0, np.pi / 2, k)) ** 2
    return x


def cut(spec, dur, rate=1.0, clean=True, snap=True):
    """`id@seconds`: a mono take, found by its onset, cleaned of background."""
    sid, t = spec.rsplit("@", 1)
    t = float(t)
    back = min(0.45, t)
    x = hp(read(sid, t - back, back + dur * rate + 0.3), 28)
    i = n(back)
    if snap:
        a, b = max(i - n(0.12), 0), min(i + n(0.2), len(x))
        e = np.abs(x[a:b])
        on = a + int(np.argmax(e > 0.22 * e.max()))
    else:
        on = i
    pre = x[max(on - n(0.35), 0):max(on - n(0.03), 0)]
    if clean:
        x = quiet(x, pre)
    y = x[max(on - n(0.002), 0):]
    return tail(fit(norm(pitch(y, rate)[:n(dur)]), dur))


_clips = {}


def clip(sid, dur, rate=1.0, t0=0.0):
    """A pack sound from its start."""
    used.add(sid)
    k = (sid, dur, rate, t0)
    if k not in _clips:
        _clips[k] = trimmed(*k)
    return _clips[k].copy()


def trimmed(sid, dur, rate, t0):
    x = read(sid, t0, dur * rate + 0.05)
    e = np.abs(x)
    i = int(np.argmax(e > 0.06 * e.max()))
    return tail(fit(norm(pitch(hp(x[max(i - n(0.002), 0):], 30), rate)[:n(dur)]), dur))


def fall(x, hold, tau):
    """Let a take ring for `hold`, then die away."""
    t = np.arange(len(x)) / R
    return x * np.exp(-np.maximum(t - hold, 0) / tau)


def land(x, s, wet, tau=0.5, bright=1800.0, near=0.09):
    """Open country answering a shot: slaps off cover, then a roll that dulls as it goes."""
    ir = np.zeros(n(min(s, tau * 6)))
    L = len(ir) / R
    for f, k in [(bright, 0.35), (bright * 0.45, 0.7), (bright * 0.16, 1.25)]:
        ir += lp(rng.standard_normal(len(ir)), f, 2) * swell(L, 0.03, tau * k, near * 0.5) * (1 + 0.6 * lp(rng.standard_normal(len(ir)), 9) * 20)
    ir /= np.sqrt((ir ** 2).sum()) + 1e-9
    for g in (0.5, 0.33, 0.2):
        put(ir, lp(rng.standard_normal(n(0.02)) * dec(0.02, 0.005), bright), near * rng.uniform(0.8, 3.5), g * 0.12)
    w = fftconvolve(fit(x, s), ir)[:n(s)]
    e = np.sqrt((x ** 2).sum() / ((w ** 2).sum() + 1e-12))
    return fit(x, s) + w * e * wet


def far(x, s, tau=0.9, top=900.0, drop=0.06):
    """The same sound from a long way off."""
    d = lp(lp(fit(x, s), top), top * 1.4)
    y = land(d, s, 1.7, tau, top, 0.16)
    # Air and ground take the edge off the front.
    k = n(drop)
    y[:k] *= np.linspace(0.25, 1, k) ** 1.2
    return y


def drive(x, k):
    return np.tanh(norm(x) * k) / np.tanh(k)


def snapfront(s, a=1.0, tau=0.0025):
    """The very top of a blast, which 16 kHz camera sound has lost."""
    return hp(white(s), 5000) * dec(s, tau) * 0.35 * a


def sub(s, f0, f1, tau, g):
    return sweep(s, f0, f1, tau * 0.6) * swell(s, 0.004, tau) * g


def grains(s, sids, count, t0, t1, rates, g=1.0, thin=1.6):
    """A scatter of small sounds, thinning out: falling earth, rubble, splinters."""
    y = np.zeros(n(s))
    pool = [clip(k, 1.4) for k in sids]
    for _ in range(count):
        u = rng.random() ** thin
        x = pitch(pool[rng.integers(len(pool))], rng.uniform(*rates))
        put(y, x, t0 + (t1 - t0) * u, g * rng.uniform(0.25, 1.0) * (1 - 0.7 * u))
    return y


ROCKS = [f"break:bfh1_rock_falling_0{i}" for i in range(1, 10)]
RUBBLE = ROCKS + [f"break:bfh1_rock_breaking_0{i}" for i in (1, 2, 3)]
METAL = [f"break:bfh1_metal_falling_0{i}" for i in range(1, 6)]
WOOD = [f"break:bfh1_wood_breaking_0{i}" for i in range(1, 5)]
GLASS = [f"break:bfh1_glass_breaking_0{i}" for i in range(1, 7)]
HITS = [f"break:bfh1_metal_hit_0{i}" for i in range(1, 7)]


def fire(s, t0=0.0):
    x = read("aporee_57170_65435", 300 + t0, s)
    return norm(hp(x, 500))


# ---------- weapons ----------

RIFLE = ["fa:AK-47/C_28P@0.61", "fa:AK-47/C_28P@3.25", "fa:AR-15/D_32P@0.70", "fa:AR-15/D_32P@5.65",
         "fa:SKS/U_14P@6.75", "fa:SKS/U_14P@13.29"]
SNIPER = ["fa:Mosin Nagant/M_21P@1.03", "fa:Mosin Nagant/M_21P@5.01", "fa:Mosin Nagant/M_21P@9.15",
          "fa:Mosin Nagant/M_21P@14.13"]
MG = ["914893@167.13", "914893@180.46", "914893@188.21", "914893@167.62", "914893@180.95", "914893@188.72"]
TANK = ["962491@88.52", "962491@33.88", "962491@40.83", "883259@3.34", "932827@118.77"]
HOW = ["1005278@36.92", "1005278@40.14", "1005278@45.31", "1005278@50.1", "926221@67.78"]
MORTAR = ["846187@3.62", "846187@10.53", "846187@16.41", "919069@12.34", "919069@45.68"]
HIMARS = ["909031@77.34", "909031@90.48", "909031@102.44", "909031@111.2", "909031@117.7", "913577@76.14"]
PATRIOT = ["975591@0.69", "975591@9.81", "975591@21.01", "975591@30.44"]
SM = ["975009@5.42", "975009@24.48", "975009@42.68", "902897@22.73"]
ATGM = ["914893@204.32", "914893@211.95", "992405@84.09", "985440@144.5"]
BLAST = ["925976@66.64", "955635@19.57", "955635@52.81", "bang:cannon_01@0", "bang:cannon_03@0", "bang:bang_04@0"]


def rifle(i):
    s = 0.55
    x = fall(cut(RIFLE[i], s), 0.035, 0.07) + sub(s, 170, 80, 0.03, 0.35)
    return land(drive(x, 1.5), s, 0.3, 0.13, 2600, 0.06)


def mg(i):
    # Two or three rounds: events come about a burst apart.
    s = 0.6
    x = cut(MG[i], 0.235)
    x[-n(0.03):] *= np.linspace(1, 0, n(0.03))
    x = fit(x, s) + lp(white(s), 180) * dec(s, 0.1) * 0.6
    return land(drive(x, 1.6), s, 0.3, 0.12, 2000, 0.07)


def sniper(i):
    s = 2.0
    x = fall(cut(SNIPER[i], s), 0.06, 0.16) + sub(s, 120, 55, 0.07, 0.5)
    return land(drive(x, 1.6), s, 0.42, 0.55, 1700, 0.16)


def one_auto(i):
    s = 0.7
    a = fall(cut("985810@105.99", s, [1.0, 0.94, 1.07, 0.9, 1.12][i]), 0.03, 0.05)
    b = fall(cut(["fa:1917/B_24P@", "fa:Arisaka/E_25P@"][i % 2] + first(["fa:1917/B_24P", "fa:Arisaka/E_25P"][i % 2]), s, 0.72 + 0.03 * i), 0.04, 0.07)
    return a + b * 0.7 + sub(s, 130, 60, 0.05, 0.6) + snapfront(s)


_first = {}


def first(sid):
    """Time of the loudest shot in a take."""
    if sid not in _first:
        x = np.abs(read(sid, 0, 40))
        k = int(np.argmax(x > 0.7 * x.max()))
        _first[sid] = f"{k / R:.3f}"
    return _first[sid]


def autocannon(i):
    return land(drive(one_auto(i), 1.8), 0.85, 0.35, 0.22, 1700, 0.09)


def aa_gun(i):
    s = 0.95
    x = np.zeros(n(s))
    for k in range(5):
        put(x, pitch(one_auto((i + k) % 5), 1.18), 0.054 * k * rng.uniform(0.97, 1.03), 1 - 0.05 * k)
    buzz = cut("914177@89.02", 0.3, 1.0 + 0.05 * i, clean=False)
    x = norm(x) + put(np.zeros(n(s)), fall(buzz, 0.2, 0.03), 0, 0.35)
    return land(drive(x, 1.7), s, 0.3, 0.2, 1500, 0.1)


def tank_gun(i):
    s = 2.8
    x = fall(cut(TANK[i], 1.2), 0.09, 0.2)
    y = norm(fit(x, s)) + snapfront(s, 1.6, 0.004) + sub(s, 74, 30, 0.3, 0.95)
    y += lp(white(s), 420, 3) * swell(s, 0.004, 0.16) * 2.4
    return land(drive(y, 1.5), s, 0.5, 0.75, 1100, 0.15)


def cannon(i):
    s = 1.9
    x = fall(cut((TANK + ["343997@32.87"])[[3, 5, 1, 4][i]], 0.9, 1.22), 0.06, 0.12)
    y = norm(fit(x, s)) + snapfront(s, 1.2) + sub(s, 100, 44, 0.16, 0.8) + lp(white(s), 650, 3) * swell(s, 0.003, 0.09) * 1.6
    return land(drive(y, 1.4), s, 0.4, 0.45, 1400, 0.12)


def artillery(i):
    s = 3.2
    x = fall(cut(HOW[i], 1.6), 0.25, 0.4)
    y = norm(fit(x, s)) + snapfront(s, 0.9, 0.004) + sub(s, 62, 26, 0.38, 1.0)
    y += lp(white(s), 300, 3) * swell(s, 0.008, 0.26) * 2.6
    return land(drive(y, 1.4), s, 0.6, 1.0, 900, 0.2)


def mortar(i):
    s = 1.3
    x = fall(cut(MORTAR[i], 0.9), 0.1, 0.16)
    y = norm(fit(x, s)) + sub(s, 210, 105, 0.07, 0.75) + bp(white(s), 250, 700) * dec(s, 0.05) * 0.8
    return land(drive(y, 1.4), s, 0.35, 0.32, 1200, 0.12)


def roar(s, lo, hi, tau, flutter=60, rise=0.03):
    g = lp(np.abs(white(s)), flutter)
    return norm(bp(white(s), lo, hi) * (0.4 + g / g.max())) * swell(s, rise, tau)


def rocket(i):
    s = 1.9
    x = fall(cut(HIMARS[i], 1.7, [1.25, 1.18, 1.3, 1.22, 1.15, 1.28][i]), 0.5, 0.35)
    y = norm(fit(x, s)) + sub(s, 120, 55, 0.08, 0.6) + roar(s, 500, 6000, 0.4) * 0.35
    return land(drive(y, 1.5), s, 0.3, 0.45, 1300, 0.13)


def atgm(i):
    s = 1.6
    x = fall(cut(ATGM[i], 1.4, [1.0, 1.05, 1.0, 0.97][i]), 0.35, 0.3)
    y = norm(fit(x, s)) + sub(s, 150, 70, 0.05, 0.5) + roar(s, 1800, 9000, 0.35, 120, 0.05) * 0.3
    return land(drive(y, 1.5), s, 0.28, 0.35, 1400, 0.11)


def sam(i):
    s = 2.6
    x = fall(cut(SM[i], 2.4, 1.08), 1.0, 0.55)
    y = norm(fit(x, s)) + sub(s, 90, 40, 0.14, 0.7) + roar(s, 250, 4500, 0.8, 45) * 0.35
    return land(drive(y, 1.5), s, 0.35, 0.6, 1200, 0.15)


def missile(i):
    s = 3.0
    x = fall(cut(PATRIOT[i], 2.6, 0.95), 1.3, 0.6)
    y = norm(fit(x, s)) + sub(s, 80, 34, 0.2, 0.9) + roar(s, 150, 3000, 1.0, 35, 0.05) * 0.45
    return land(drive(y, 1.6), s, 0.4, 0.8, 1000, 0.17)


# ---------- impacts ----------


def burst(spec, s, rate, hold, tau, low, depth):
    """The body of an explosion: a real blast, slowed, with the ground under it."""
    sid = spec.split("@")[0]
    x = cut(spec, 1.4, rate) if sid.isdigit() else clip(sid, 1.4, rate)
    y = norm(fit(fall(x, hold, tau), s)) + snapfront(s, 1.0, 0.004)
    y += sub(s, low * 2.2, low, depth, 1.0) + lp(white(s), low * 9, 3) * swell(s, 0.005, depth * 0.7) * 2.3
    return drive(y, 1.5)


def explosion(i):
    s = 2.4
    y = burst(BLAST[i], s, [0.85, 0.8, 0.9, 0.62, 0.7, 0.66][i], 0.07, 0.17, 34, 0.24)
    y = land(y, s, 0.45, 0.6, 1300, 0.13)
    return y + grains(s, ROCKS, 16, 0.35, 1.7, (0.8, 1.7), 0.09)


def heavy_explosion(i):
    s = 4.0
    a = burst(BLAST[i], s, [0.62, 0.58, 0.66, 0.45, 0.5][i], 0.14, 0.32, 25, 0.5)
    put(a, burst(BLAST[(i + 3) % 6], 2.0, 0.55, 0.05, 0.2, 30, 0.3), 0.045, 0.5)
    y = land(drive(a, 1.6), s, 0.6, 1.1, 900, 0.19)
    return y + grains(s, RUBBLE, 34, 0.5, 3.0, (0.55, 1.3), 0.12)


def vehicle_kill(i):
    s = 3.6
    y = burst(BLAST[[0, 3, 1, 4, 2][i]], s, 0.75, 0.1, 0.22, 30, 0.34)
    y = land(y, s, 0.45, 0.8, 1100, 0.15)
    y = put(y, clip(METAL[i], 1.5, 0.62), 0.05, 0.4)
    y = put(y, clip(HITS[i], 1.0, 0.45), 0.012, 0.35)
    for _ in range(3 + i % 3):
        pop = fall(clip(f"bang:bang_0{rng.integers(1, 10)}", 0.4, rng.uniform(0.8, 1.2)), 0.03, 0.08)
        put(y, pop, rng.uniform(0.55, 2.3), rng.uniform(0.12, 0.3))
    y += fit(fire(s, i * 7.0), s) * swell(s, 0.5, 1.3, 0.2) * 0.35
    return y + grains(s, METAL + ROCKS, 9, 0.6, 2.4, (0.8, 1.4), 0.13)


def hit(i):
    s = 0.42
    ring = fall(clip(HITS[i], s, [1.7, 1.5, 1.9, 1.6, 1.8, 1.45][i]), 0.004, 0.05)
    x = ring + hp(white(s), 3500) * dec(s, 0.0025) * 0.9 + lp(white(s), 700) * dec(s, 0.014) * 2
    return drive(x, 1.4)


def armor_hit(i):
    s = 1.5
    bell = fall(clip(HITS[i], 1.2, [0.55, 0.48, 0.62, 0.5, 0.58][i]), 0.05, 0.2)
    slam = fall(clip(["metal:metal_slam_01", "metal:metal_hit_01", "metal:metal_hit_03", "metal:metal_hit_04", "metal:metal_hit_05"][i], 1.0, 0.6), 0.03, 0.12)
    y = fit(burst(BLAST[(i + 1) % 6], 1.0, 1.1, 0.03, 0.07, 48, 0.12), s)
    y = put(y, bell, 0.004, 0.55)
    y = put(y, slam, 0.0, 0.5)
    return land(drive(y, 1.6), s, 0.3, 0.35, 1400, 0.12)


def incoming(i):
    s = 1.25
    t = tt(s)
    top, bot, curve = [(2100, 760, 1.3), (1750, 620, 1.6), (2400, 900, 1.1), (1500, 560, 1.4)][i]
    f = top + (bot - top) * (t / s) ** curve + 18 * np.sin(2 * np.pi * (6 + i) * t)
    ph = 2 * np.pi * np.cumsum(f) / R
    w = np.sin(ph) * 0.45 + np.sin(2.003 * ph) * 0.1
    rush = bp(white(s), 400, 2600)
    y = (w * (0.7 + 0.3 * lp(white(s), 30) * 6) + norm(rush) * 0.7) * (t / s) ** 1.9
    y[-n(0.012):] *= np.linspace(1, 0, n(0.012))
    return y


def foghorn(i):
    # A bridge's air horn a mile off: a reed that settles as the pressure comes up, over water.
    s = 7.0
    f0, hold = [(104.0, 2.6), (87.0, 3.0)][i]
    t = tt(s)
    f = f0 * (1 - 0.05 * np.exp(-t / 0.12)) * (1 - 0.06 * np.clip((t - hold) / 0.4, 0, 1))
    ph = 2 * np.pi * np.cumsum(f) / R
    y = sum(np.sin(k * ph + 0.4 * k) / k ** 0.8 * (1.6 if 2 <= k <= 5 else 1.0) for k in range(1, 15))
    y *= np.clip(t / 0.16, 0, 1) ** 1.5 * np.exp(-np.maximum(t - hold, 0) / 0.11) * (1 + 0.02 * lp(white(s), 14) * 12)
    y = lp(norm(y) + 0.05 * norm(bp(white(s), 200, 900)) * (t < hold), 950)
    return land(y, s, 0.9, 1.1, 700, 0.3)


def thunder(i):
    # Strokes a few miles off, made by hand: a torn front as the near end of the channel arrives,
    # then the rest of it, longer and duller the farther along the cloud it lies.
    s = 11.0
    near = [0.85, 0.5, 0.2, 0.05][i]
    y = np.zeros(n(s))
    at = 0.05
    for k in range([13, 15, 12, 11][i]):
        f = (1500 * near + 260) * np.exp(-k * 0.2) + 48
        r = bp(white(2.6), 24, f) * swell(2.6, 0.02 + 0.04 * k * (1.2 - near), 0.15 + 0.045 * k)
        put(y, norm(r) * np.exp(-k * 0.09) * (0.15 + 0.85 * rng.random() ** 1.6), min(at, s - 1.0))
        at += 0.08 + 0.8 * rng.random() ** 2 * (0.6 + 0.08 * k)
    roll = lp(white(s), 95) * swell(s, 0.35, 3.0) * (0.65 + 0.35 * norm(lp(white(s), 2.2)))
    y = norm(y) + norm(roll) * 0.42
    if near > 0.4:
        tear = hp(white(0.5), 900) * dec(0.5, 0.07) * (rng.random(n(0.5)) < 0.12)
        y += fit(lp(tear, 5200), s) * near * 0.5 / (np.max(np.abs(tear)) + 1e-9)
    return land(y, s, 0.55, 2.2, 520, 0.4)


def building_collapse(i):
    s = 5.0
    y = burst(BLAST[[3, 1, 4, 0][i]], s, 0.5, 0.06, 0.2, 27, 0.4) * 0.55
    rumble = lp(white(s), 170, 3) * swell(s, 0.35, 1.0, 0.1)
    y += norm(rumble) * 0.75
    y += norm(grains(s, RUBBLE, 85, 0.12, 3.6, (0.42, 1.0), 1.0, 1.25)) * 0.75
    y += norm(grains(s, WOOD + METAL, 14, 0.2, 2.6, (0.5, 0.85), 1.0, 1.1)) * 0.4
    y += norm(grains(s, GLASS, 5, 0.1, 1.4, (0.8, 1.1), 1.0)) * 0.14
    dust = bp(white(s), 300, 2200) * swell(s, 0.7, 1.1, 0.4)
    return land(y + norm(dust) * 0.16, s, 0.2, 0.7, 1200, 0.1)


def debris(i):
    s = 2.2
    return norm(grains(s, ROCKS, 26, 0.0, 1.8, (0.8, 1.6), 1.0, 1.2)) + norm(lp(white(s), 300) * swell(s, 0.2, 0.5)) * 0.15


def fallen(i):
    """A soldier goes down: weight and kit on the ground, nothing more."""
    s = 0.8
    y = lp(white(s), 260, 3) * swell(s, 0.008, 0.05) * 5 + sub(s, 95, 55, 0.05, 0.5)
    y = norm(y)
    put(y, lp(clip(["step:Fantozzi-SandL1", "step:Fantozzi-SandR2", "step:Fantozzi-SandL3", "step:Fantozzi-SandR1", "step:Fantozzi-SandR3"][i], 0.4, 0.7), 2500), 0.03, 0.5)
    put(y, lp(clip(["shop:workshop - metal drop", "shop:workshop - metal drop 2", "shop:workshop - clink thud", "shop:workshop - dull ping", "shop:workshop - metal drop 3"][i], 0.5, 0.9), 5000), 0.11 + 0.02 * i, 0.22)
    return y


def reload_(i):
    """The breech after a big gun has fired: case out, block home."""
    s = 1.1
    y = np.zeros(n(s))
    a = ["metal:lock_open_01", "metal:metal_open_01", "metal:tools_03", "metal:metal_close_01"][i]
    put(y, fall(clip(a, 0.5, 0.75), 0.15, 0.1), 0.0, 0.6)
    put(y, fall(clip("metal:metal_slam_01", 0.6, [0.7, 0.62, 0.78, 0.66][i]), 0.05, 0.12), 0.42 + 0.03 * i, 1.0)
    return land(lp(y, 5200), s, 0.25, 0.12, 2200, 0.03)


# ---------- aircraft passing ----------


def jet_pass(i):
    # Real passes, cut round the moment they are overhead.
    sid, t, a, s = [("950518", 117.7, 2.1, 5.0), ("950518", 125.6, 2.2, 5.2), ("950518", 135.6, 2.6, 5.0), ("760559", 22.6, 3.6, 4.6)][i]
    x = norm(hp(read(sid, t - a, s), 35))
    t_ = np.arange(len(x)) / R
    env = np.minimum(np.clip(t_ / 1.4, 0, 1) ** 1.5, np.clip((len(x) / R - t_) / 1.6, 0, 1) ** 1.4)
    return x * env


def jet(i):
    # Higher and slower: strike aircraft and transports on their way in.
    sid, t, s = [("950518", 19.0, 7.0), ("950518", 33.0, 7.0), ("950518", 78.0, 7.5)][i]
    x = pitch(norm(hp(read(sid, t, s), 30)), 0.88)
    k = len(x) / R
    t_ = np.arange(len(x)) / R
    env = np.minimum(np.clip(t_ / 1.8, 0, 1) ** 1.5, np.clip((k - t_) / 2.6, 0, 1) ** 1.5)
    return lp(x, 7000) * env


# ---------- the big strikes ----------


def launch_ballistic(i):
    """A theatre missile off its launcher: ignition, then a crackling roar that climbs away."""
    s = 6.0
    a = fit(fall(cut(PATRIOT[[0, 2][i]], 2.8, 0.6), 2.6, 1.0), s)
    y = norm(a) + sub(s, 60, 24, 0.5, 1.0) + roar(s, 60, 1400, 2.2, 22, 0.15) * 1.0 + roar(s, 900, 5000, 1.1, 60, 0.05) * 0.3
    return land(drive(y, 1.4), s, 0.5, 1.3, 800, 0.2)


def launch_cruise(i):
    """Booster kick, then a small jet settling into its run."""
    s = 4.2
    a = fit(fall(cut(SM[[0, 2][i]], 2.0, 0.85), 0.8, 0.4), s)
    t = tt(s)
    whine = np.sin(2 * np.pi * np.cumsum(620 + 480 * np.clip(t / 1.2, 0, 1) - 130 * np.clip(t - 1.6, 0, 3)) / R)
    jet_ = (bp(white(s), 500, 3800) * 0.8 + whine * 0.14) * swell(s, 0.5, 1.5, 0.5)
    y = norm(a) + norm(jet_) * 0.5 + sub(s, 80, 36, 0.2, 0.7)
    return land(drive(y, 1.5), s, 0.35, 0.8, 1100, 0.16)


def cruise_pass(i):
    """A cruise missile or one-way drone over the roofs: a turbine that rises, drops and is gone."""
    s = 2.6
    t = tt(s)
    p = 220 * (t - 1.9)
    d = np.sqrt(p ** 2 + 55 ** 2)
    v = -220 * p / d
    f = [900, 780, 1010][i] * 343 / (343 - v * 0.9)
    y = (np.sin(2 * np.pi * np.cumsum(f) / R) * 0.18 + np.sin(4.01 * np.pi * np.cumsum(f) / R) * 0.08 + norm(bp(white(s), 300, 5000)))
    y = y * (55 / d) ** 1.4
    y[-n(0.05):] *= np.linspace(1, 0, n(0.05))
    return y * np.clip(t / 0.5, 0, 1)


def cruise_impact(i):
    s = 3.8
    y = burst(BLAST[[0, 1, 3][i]], s, 0.68, 0.1, 0.24, 28, 0.42)
    put(y, burst(BLAST[[4, 5, 2][i]], 2.0, 0.8, 0.03, 0.1, 40, 0.2), 0.0, 0.5)
    y = land(drive(y, 1.7), s, 0.5, 0.95, 1100, 0.16)
    return y + grains(s, RUBBLE, 30, 0.4, 2.8, (0.6, 1.4), 0.12)


def nwave(s, ms, at_):
    y = np.zeros(n(s))
    k = n(ms / 1000)
    return put(y, np.linspace(1, -1, k), at_)


def ballistic_impact(i):
    """A heavy warhead arriving faster than its own sound: crack, blast, and the ground heaving."""
    s = 5.5
    y = lp(nwave(s, 7, 0.0), 6000) * 1.1
    b = burst(BLAST[[1, 0, 3][i]], s - 0.09, 0.42, 0.22, 0.45, 21, 0.8)
    put(y, b, 0.09, 1.0)
    put(y, burst(BLAST[[4, 3, 5][i]], 2.5, 0.5, 0.06, 0.3, 30, 0.4), 0.16, 0.6)
    y = land(drive(y, 1.5), s, 0.7, 1.6, 750, 0.24)
    return y + grains(s, RUBBLE, 55, 0.7, 4.2, (0.45, 1.1), 0.12)


def hyper_impact(i):
    """A glider at many times the speed of sound: the double boom of its shock, then the hit."""
    s = 5.0
    y = lp(nwave(s, 9, 0.0) + nwave(s, 9, 0.115) * 0.85, 5000) * 1.3
    y += hp(white(s), 1500) * (dec(s, 0.01) + dec(s, 0.01, 0.115)) * 0.5
    put(y, burst(BLAST[[2, 0, 1][i]], s - 0.3, 0.5, 0.16, 0.35, 23, 0.65), 0.29, 1.0)
    y = land(drive(y, 1.5), s, 0.6, 1.5, 850, 0.22)
    return y + grains(s, RUBBLE, 30, 0.8, 3.6, (0.5, 1.2), 0.1)


def kinetic_impact(i):
    """Rods of falling metal, no explosive: a tearing arrival and one enormous crack into rock."""
    s = 4.2
    y = np.zeros(n(s))
    tear = bp(white(0.2), 900, 9000) * (tt(0.2) / 0.2) ** 3
    put(y, norm(tear), 0.0, 0.55)
    hitat = 0.2
    put(y, lp(nwave(0.05, 4, 0), 9000), hitat, 1.5)
    put(y, hp(white(0.3), 900) * dec(0.3, 0.02), hitat, 0.9)
    put(y, clip(["break:bfh1_rock_breaking_01", "break:bfh1_rock_breaking_02", "break:bfh1_rock_breaking_03", "break:bfh1_rock_hit_01"][i], 1.4, 0.38), hitat + 0.01, 0.8)
    put(y, sub(2.0, 58, 22, 0.45, 1.0), hitat, 1.1)
    put(y, clip(HITS[i], 1.4, 0.3), hitat, 0.25)
    y = land(drive(y, 1.6), s, 0.55, 1.2, 1300, 0.2)
    return y + grains(s, ROCKS, 40, 0.5, 3.2, (0.5, 1.3), 0.12)


def bunker_impact(i):
    """A penetrator: a dull thud as it goes in, a beat of nothing, then the ground lifts."""
    s = 6.0
    y = np.zeros(n(s))
    put(y, lp(white(0.3), 380, 3) * dec(0.3, 0.04) * 6 + sub(0.3, 90, 45, 0.06, 1.0), 0.0, 0.5)
    put(y, clip("break:bfh1_rock_hit_01", 0.6, 0.55), 0.0, 0.35)
    b = lp(burst(BLAST[[3, 1][i]], 4.5, 0.36, 0.3, 0.6, 19, 1.0), 900)
    put(y, b, 0.62, 1.3)
    put(y, norm(lp(white(3.5), 110, 3)) * swell(3.5, 0.15, 1.0), 0.66, 0.9)
    y = land(drive(y, 1.4), s, 0.5, 1.5, 500, 0.2)
    return y + grains(s, RUBBLE, 70, 1.1, 5.0, (0.38, 0.95), 0.17, 1.2)


def fire_impact(i):
    """Thermobaric and incendiary: a breath in, a deep slow whump, and the air burning."""
    s = 4.6
    y = np.zeros(n(s))
    put(y, bp(white(0.12), 300, 3000) * (tt(0.12) / 0.12) ** 2, 0.0, 0.12)
    put(y, norm(lp(white(3.0), 210, 3) * swell(3.0, 0.03, 0.45)) + sub(3.0, 58, 24, 0.55, 1.0), 0.11, 1.0)
    put(y, fall(clip("bang:cannon_04", 1.2, 0.4), 0.1, 0.3), 0.11, 0.5)
    fl = lp(np.abs(white(s)), 11)
    y += norm(bp(white(s), 120, 1500) * (fl / fl.max()) ** 2) * swell(s, 0.35, 1.2, 0.15) * 0.6
    y += fit(fire(s, 40 + 9 * i), s) * swell(s, 0.6, 1.8, 0.3) * 0.3
    return land(drive(y, 1.6), s, 0.4, 1.0, 700, 0.16)


def bomb_fall(i):
    """Free-fall bombs: the long whistle, two voices beating against each other."""
    s = 2.6
    t = tt(s)
    y = np.zeros(n(s))
    for k in range(3):
        f = (1650 + 210 * k + 90 * i) * (1 - 0.55 * (t / s) ** 1.7) + 9 * np.sin(2 * np.pi * (4 + k) * t)
        y += np.sin(2 * np.pi * np.cumsum(f) / R + k) * (0.35 - 0.07 * k)
    y = (y + norm(bp(white(s), 350, 2200)) * 0.5) * (t / s) ** 1.6
    y[-n(0.03):] *= np.linspace(1, 0, n(0.03))
    return y


def drone_wave(i):
    """One-way attack drones: several two-stroke engines, none quite in tune."""
    s = 7.0
    t = tt(s)
    y = np.zeros(n(s))
    for k in range(5):
        c = 2.6 + 0.55 * k + 0.2 * i
        p = 52 * (t - c)
        d = np.sqrt(p ** 2 + (28 + 7 * k) ** 2)
        f = (78 + 5.5 * rng.uniform(-1, 1)) * 343 / (343 + 52 * p / d) * (1 + 0.006 * np.sin(2 * np.pi * rng.uniform(0.7, 1.6) * t))
        ph = np.cumsum(f) / R + rng.random()
        # A two-stroke is a train of exhaust pulses.
        pulse = np.exp(-((ph % 1.0) * 7)) + 0.5 * np.exp(-(((ph + 0.5) % 1.0) * 9))
        y += hp(pulse - 0.2, 70) * (30 / d) ** 1.1 * (1 + 0.15 * lp(white(s), 25) * 8)
    y = lp(y, 3800) + norm(bp(white(s), 400, 2500)) * 0.04
    return norm(y) * np.minimum(np.clip(t / 1.2, 0, 1), np.clip((s - t) / 1.4, 0, 1))


# ---------- boots ----------


def step(sids, cut_, rate):
    def go(i):
        x = clip(sids[i], 0.3, rate)
        return fall(lp(x, cut_), 0.08, 0.05) + fit(lp(white(0.1), 160) * dec(0.1, 0.02) * 0.8, 0.3)
    return go


STEP_SOFT = [f"step:Fantozzi-Sand{k}" for k in ("L1", "R1", "L2", "R2", "L3", "R3")]
STEP_STONE = [f"step:Fantozzi-Stone{k}" for k in ("L1", "R1", "L2", "R2", "L3", "R3")]
STEP_SNOW = [f"snow:Corsica_S-Walking_on_snow_covered_gravel_{k}" for k in ("02", "04", "06", "09", "12", "15")]


# ---------- loops ----------


# Steady stretches: source, second.
TANK_LOOP = ("876178", 69.0)
TRUCK_LOOP = ("901188", 79.0)
HELI_LOOP = ("843935", 96.0)
JET_LOOP = ("950518", 77.0)
DRONE_LOOP = ("994341", 159.3)
WORKS_LOOP = ("aporee_58348_66939", 38.0)
FOREST_T, STEPPE_T, DESERT_T, WINTER_T, TROPIC_T, TOWN_T = 113, 160, 158, 137, 29.5, 28


def even(x, k=0.7, secs=1.2):
    """Hold a take's level steady, so a loop does not breathe."""
    m = np.atleast_2d(x).mean(0)
    w = n(secs) // 2
    c = np.cumsum(np.pad(m ** 2, (w + 1, w), "reflect"))
    e = np.sqrt(np.maximum((c[2 * w:] - c[:-2 * w])[:len(m)] / (2 * w), 1e-9))
    return x * (e.mean() / e) ** k


def ring(x, s, xf):
    """Cut to `s` seconds that run into their own start."""
    x = np.atleast_2d(x)
    k, L = n(xf), n(s)
    # A drone must meet itself in step: try lengths a hair shorter.
    m = lp(x.mean(0), 1500)
    fits = [(np.dot(m[:k:4], m[L - d:L - d + k:4]) / np.sqrt(np.dot(m[L - d:L - d + k:4], m[L - d:L - d + k:4]) + 1e-12), d) for d in range(0, n(0.06), 12)]
    c, d = max(fits)
    c /= np.sqrt(np.dot(m[:k:4], m[:k:4]) + 1e-12)
    a = np.linspace(0, np.pi / 2, k)
    # Even power for noise, even amplitude for what is in step.
    i, o = np.sin(a), np.cos(a)
    g = 1 / np.sqrt(1 + 2 * max(c, 0) * i * o)
    y = x[:, :L - d].copy()
    y[:, :k] = (y[:, :k] * i + x[:, L - d:L - d + k] * o) * g
    if d:
        p = np.arange(L) * (L - d) / L
        w = np.concatenate([y, y[:, :2]], 1)
        y = np.stack([np.interp(p, np.arange(w.shape[1]), v) for v in w])
    return y


def bed(sid, t, s, xf=2.0, low=40, k=0.5):
    x = read(sid, t, s + xf + 0.1, 2)
    return ring(even(np.stack([hp(c, low) for c in x]), k, 3.0), s, xf)


def hum(s, notes):
    """Steady tones that close on themselves over `s` seconds."""
    t = tt(s)
    return sum(g * np.sin(2 * np.pi * round(f * s) / s * t + 2 * np.pi * rng.random()) for f, g in notes)


def wrapnoise(s, a, b, xf=0.8):
    x = bp(rng.standard_normal((n(s + xf + 0.5))), a, b)[n(0.4):]
    return norm(ring(x, s, xf)[0])


def firing(s, hz, cyl, rough=0.25):
    """Exhaust pulses of a big diesel, closing on themselves."""
    N = int(round(s * hz))
    y = np.zeros(n(s) + n(0.3))
    amp = 1 + rough * rng.standard_normal(N) * 0.5 + 0.18 * np.array([((i % cyl) in (0, 3)) for i in range(N)])
    k = tt(0.12)
    for i in range(N):
        f = 62 + 9 * ((i % cyl) / cyl)
        y_ = np.sin(2 * np.pi * f * k) * np.exp(-k / 0.018) + 0.4 * np.sin(2 * np.pi * f * 2.7 * k) * np.exp(-k / 0.008)
        put(y, y_, i * s / N, amp[i])
    y[:n(0.3)] += y[n(s):n(s) + n(0.3)]
    return norm(y[:n(s)])


def loop_tank(i):
    s = 7.0
    x = norm(bed(*TANK_LOOP, s, 1.0, 45, 0.8)[0])
    return x + firing(s, 26.0, 12) * 0.7 + hum(s, [(1180, 0.02), (1764, 0.012)])


def loop_tracks(i):
    # Links over the sprocket, and pins that want grease.
    s = 6.0
    N = 84
    y = np.zeros(n(s) + n(1))
    pool = [clip(f"shop:workshop - {k}", 0.16, r) for k, r in (("metal tapping", 0.9), ("clink", 0.7), ("clink1", 0.75), ("dull ping", 0.8), ("clink thud", 0.8))]
    for k in range(N):
        x = pool[rng.integers(len(pool))]
        put(y, pitch(x, rng.uniform(0.8, 1.15)), (k + 0.12 * rng.random()) * s / N, rng.uniform(0.3, 1.0) * (1.3 if k % 4 == 0 else 0.8))
    for _ in range(5):
        L = rng.uniform(0.15, 0.35)
        t = tt(L)
        f = rng.uniform(1500, 2300)
        put(y, np.sin(2 * np.pi * np.cumsum(f * (1 + 0.04 * np.sin(2 * np.pi * 7 * t))) / R) * np.sin(np.pi * t / L) ** 2, rng.uniform(0, s), 0.10)
    y[:n(1)] += y[n(s):]
    return bp(np.tile(norm(y[:n(s)]), 2), 180, 5200)[n(s):][:n(s)] + wrapnoise(s, 60, 300) * 0.35


def loop_wheeled(i):
    s = 6.0
    x = norm(bed(*TRUCK_LOOP, s, 1.0, 50, 0.8)[0])
    return x + firing(s, 38.0, 6, 0.15) * 0.45 + wrapnoise(s, 500, 2500) * 0.12


def loop_heli(i):
    return norm(bed(*HELI_LOOP, 8.0, 1.0, 35, 0.6)) + np.atleast_2d(norm(firing(8.0, 18.0, 4, 0.05))) * 0.35


def loop_jet(i):
    return bed(*JET_LOOP, 9.0, 1.5, 40, 0.9)


def loop_drone(i):
    s = 6.0
    x = norm(bed(*DRONE_LOOP, s, 0.8, 140, 0.8)[0])
    m = hum(s, [(f * k, 0.3 / k) for f in (186, 191.5, 197, 203) for k in (1, 2, 3, 4, 5)])
    return x * 0.45 + norm(m) * 0.6


def loop_ship(i):
    return bed("aporee_19202_22291", 20, 12.0, 2.0, 28)


def loop_fire(i):
    x = bed("aporee_57170_65435", 340, 12.0, 1.0, 60, 0.4)
    return np.tanh(norm(x) * 7)


def loop_works(i):
    s = 14.0
    x = norm(bed(*WORKS_LOOP, s, 1.5, 50, 0.6))
    y = np.zeros(n(s))
    for k, t0 in enumerate((1.1, 1.62, 2.1, 2.66, 7.3, 7.75, 8.3, 10.9, 11.35)):
        put(y, clip(f"shop:workshop - metal hammering {2 + k % 3}", 0.35, 0.95), t0, rng.uniform(0.3, 0.6))
    put(y, clip("shop:workshop - ratchet1", 0.8), 4.6, 0.3)
    put(y, clip("shop:workshop - drill1", 1.4, 0.95), 12.0, 0.2)
    return x + lp(y, 7000) * np.array([[0.6], [0.8]])


def loop_base(i):
    s = 10.0
    h = hum(s, [(50, 0.7), (100, 1.0), (150, 0.25), (200, 0.3), (300, 0.12), (400, 0.05)])
    return np.stack([norm(h) * 0.5 + wrapnoise(s, 90, 700) * 0.7 + wrapnoise(s, 900, 3000) * 0.1 for _ in range(2)])


def bed_forest(i):
    a = bed("aporee_70023_81561", FOREST_T, 28.0, 3.0, 150, 0.4)
    return norm(a) + norm(bed("aporee_37592_43037", 30, 28.0, 3.0, 120, 0.4)) * 0.35


def bed_steppe(i):
    return bed("aporee_38613_44126", STEPPE_T, 26.0, 3.0, 60, 0.4)


def bed_desert(i):
    # Dry wind over a hillside, and its lonely low note.
    x = norm(bed("aporee_67722_78391", DESERT_T, 28.0, 3.0, 60, 0.4))
    g = np.stack([wrapnoise(28.0, 170, 420, 3.0) for _ in range(2)])
    t = tt(28.0)
    return x + g * 0.35 * (0.5 + 0.5 * np.sin(2 * np.pi * 2 * t / 28.0) * np.sin(2 * np.pi * 3 * t / 28.0))


def bed_winter(i):
    x = norm(bed("aporee_52815_60335", WINTER_T, 28.0, 3.0, 60, 0.3))
    t = tt(28.0)
    gust = 0.35 + 0.65 * (0.5 + 0.25 * np.sin(2 * np.pi * 3 * t / 28) + 0.25 * np.sin(2 * np.pi * 5 * t / 28 + 1))
    w = np.stack([wrapnoise(28.0, 420, 640, 3.0) for _ in range(2)])
    return x + w * 0.22 * gust ** 2


def bed_tropic(i):
    return norm(bed("aporee_28450_32875", TROPIC_T, 26.0, 3.0, 200, 0.4))


def bed_surf(i):
    return bed("aporee_58041_66542", 20, 30.0, 4.0, 35, 0.2)


def bed_town(i):
    return bed("aporee_61568_70813", TOWN_T, 28.0, 3.0, 60, 0.4)


# ---------- the interface ----------


def chime(s, notes, bright=0.35):
    """Struck glass and a soft fundamental: clear over a battle, never shrill."""
    y = np.zeros(n(s))
    for at_, f, g, tau in notes:
        L = s - at_
        t = tt(L)
        x = np.sin(2 * np.pi * f * t) * np.exp(-t / tau)
        x += bright * np.sin(2 * np.pi * f * 2.0 * t) * np.exp(-t / (tau * 0.5))
        x += bright * 0.35 * np.sin(2 * np.pi * f * 3.01 * t) * np.exp(-t / (tau * 0.22))
        put(y, x * np.clip(t / 0.003, 0, 1), at_, g)
    return y


def ui_click(i):
    # A real switch, with a soft body under it.
    s = 0.09
    x = fall(clip(["misc:sfx100v2_switch_01", "misc:sfx100v2_switch_02", "misc:sfx100v2_switch_01"][i], s, [1.0, 1.0, 1.12][i]), 0.006, 0.012)
    return lp(x, 9000) + np.sin(2 * np.pi * 420 * tt(s)) * dec(s, 0.010) * 0.3


def ui_deny(i):
    s = 0.34
    y = np.zeros(n(s))
    for at_, f in ((0.0, 196.0), (0.12, 155.6)):
        t = tt(0.18)
        x = sum(np.sin(2 * np.pi * f * k * t) / k for k in (1, 2, 3, 5)) * np.exp(-t / 0.055) * np.clip(t / 0.004, 0, 1)
        put(y, lp(x, 1500), at_)
    return y


def ui_ready(i):
    return chime(0.9, [(0.0, 587.3, 0.8, 0.13), (0.1, 880.0, 1.0, 0.24)])


def built(i):
    s = 1.4
    y = chime(s, [(0.16, 440.0, 0.8, 0.2), (0.3, 659.3, 1.0, 0.34), (0.3, 329.6, 0.4, 0.3)])
    put(y, fall(clip("metal:metal_close_01", 0.4, 0.9), 0.05, 0.05), 0.0, 0.7)
    return y


def credits(i):
    s = 0.6
    y = chime(s, [(0.0, 1174.7, 0.8, 0.05), (0.055, 1568.0, 1.0, 0.12)], 0.45)
    return put(y, fall(clip("metal:keys_0%d" % (i + 1), 0.3, 1.2), 0.03, 0.05), 0.0, 0.25)


def placement(i):
    s = 0.7
    y = lp(white(s), 320, 3) * swell(s, 0.004, 0.06) * 6 + sub(s, 110, 52, 0.08, 0.8)
    y = norm(y)
    put(y, fall(clip(["metal:metal_close_01", "metal:metal_slam_01"][i], 0.5, 0.8), 0.03, 0.06), 0.01, 0.45)
    return y + grains(s, ROCKS, 5, 0.05, 0.4, (0.9, 1.4), 0.15)


def rank_up(i):
    return chime(1.5, [(0.0, 523.3, 0.7, 0.16), (0.1, 659.3, 0.75, 0.18), (0.2, 784.0, 1.0, 0.42), (0.2, 392.0, 0.4, 0.36)])


def medal(i):
    return chime(2.2, [(0.0, 523.3, 0.6, 0.15), (0.12, 659.3, 0.65, 0.16), (0.24, 784.0, 0.7, 0.2), (0.38, 1046.5, 1.0, 0.6), (0.38, 523.3, 0.5, 0.6), (0.38, 784.0, 0.35, 0.5)])


def multi_kill(i):
    s = 1.1
    y = norm(sub(s, 150, 48, 0.16, 1.0) + lp(white(s), 500, 3) * swell(s, 0.003, 0.06) * 3)
    return y + chime(s, [(0.05, 293.7, 0.45, 0.25), (0.05, 440.0, 0.3, 0.22), (0.15, 587.3, 0.4, 0.3)], 0.6)


def alert(i):
    s = 1.1
    y = np.zeros(n(s))
    for at_ in (0.0, 0.26, 0.52):
        t = tt(0.24)
        f = 698.5 if at_ != 0.26 else 554.4
        x = (np.sin(2 * np.pi * f * t) + 0.45 * np.sin(4 * np.pi * f * t) + 0.25 * np.sin(6 * np.pi * f * t))
        put(y, x * np.minimum(np.clip(t / 0.006, 0, 1), np.exp(-np.maximum(t - 0.1, 0) / 0.05)), at_)
    return lp(y, 4200)


# ---------- special operations: rotors, miniguns, ropes, the raid ----------


def takes(name, i, s, ch=1):
    return read(f"fx:{name}_{i}", 0, s, ch)


def round_(y, s):
    """What runs over the end of a loop goes back to its start."""
    k = n(s)
    out = y[:k].copy()
    out[:len(y) - k] += y[k:]
    return out


def slap(w, f, body, bright):
    """One blade going by: a pressure step, the thump behind it and the air it cuts."""
    s = 0.16
    t = tt(s) - 4 * w
    step_ = -t / w * np.exp(0.5 - 0.5 * (t / w) ** 2)
    thump = np.where(t > 0, np.sin(2 * np.pi * f * np.maximum(t, 0)) * np.exp(-np.maximum(t, 0) / body), 0)
    air = bp(white(s), 250, bright) * np.exp(-0.5 * ((t - w) / (2.2 * w)) ** 2)
    return step_ + 0.8 * thump, air


def gusts(s, depth):
    """A slow, uneven swell that closes on itself."""
    t = tt(s)
    y = sum(np.sin(2 * np.pi * k / s * t + 2 * np.pi * rng.random()) / k ** 0.5 for k in (1, 2, 3, 5))
    return 1 + depth * y / np.abs(y).max()


def rotor(s, revs, blades, w, f, body, bright, air=0.35, phase=0.0, rough=0.08):
    """`revs` whole turns in `s` seconds. No two blades of a rotor are alike,
    and they come round again every turn."""
    y = np.zeros(n(s + 0.3))
    own = 1 + rough * rng.standard_normal(blades)
    late = rng.normal(0, 0.012, blades)
    for k in range(revs * blades):
        hit_, wind = slap(w, f, body, bright)
        put(y, own[k % blades] * rng.uniform(0.92, 1.08) * (hit_ + air * wind * rng.uniform(0.6, 1.4)), (k + phase + late[k % blades] + 0.006 * rng.standard_normal() + 0.05) * s / (revs * blades))
    return norm(round_(y, s) * gusts(s, 0.16))


def wide(x, d=0.0007):
    """A mono loop on two speakers, the right one a hair later."""
    return np.stack([x, np.roll(x, n(d))])


def flyby(sid, t, s, rate, hiss, near, xf=1.0, k=1.5):
    """A helicopter going over, held where it is loudest: `s` seconds from `t`,
    cleaned with the background at `hiss`. The air has taken the top of it, so
    every beat gets some back (`near`)."""
    want = (s + xf + 0.2) * rate
    x, bg = read(sid, t, want, 2), read(sid, hiss, 3.5, 2)
    x = np.stack([pitch(quiet(hp(c, 35), hp(b, 35), k, 0.12), rate) for c, b in zip(x, bg)])
    x = even(x, 0.85, 0.9)
    m = x.mean(0)
    beat = lp(np.abs(bp(m, 90, 1100)), 55)
    beat = np.maximum(beat, 0) / (np.quantile(beat, 0.97) + 1e-9)
    air = np.stack([bp(rng.standard_normal(len(m)), 900, 5000) for _ in range(2)])
    return norm(x) + near * air * np.minimum(beat, 1.4) ** 2


def loop_littlebird(i):
    # A light helicopter by the pad, turned up until its three blades pass as
    # often as six: a buzz. The blades close by are made.
    s = 6.0
    real = ring(flyby("ia:helicopter_202212", 404, s, 1.92, 449, 0.05, k=0.6), s, 1.0)
    main = rotor(s, 48, 6, 0.0011, 165, 0.006, 6500, 0.5, rough=0.14)
    whine = hum(s, [(2470, 0.5), (4940, 0.2), (3310, 0.25)])
    x = norm(real) * 0.75 + wide(main * 0.5 + norm(whine) * 0.02)
    return np.stack([hp(np.concatenate([c, c]), 75)[n(s):] for c in x])


def loop_blackhawk(i):
    # Four long blades, seventeen a second: each one is a chop.
    s = 7.0
    x = ring(flyby("ia:MarineOne_201604", 22.4, s, 0.9, 79, 0.10), s, 0.9)
    return x + wide(hum(s, [(79, 0.03), (158, 0.02)]))


def loop_chinook(i):
    # Two rotors through each other's air.
    s = 8.0
    x = ring(flyby("aporee_55447_63382", 43.6, s, 0.92, 0.5, 0.12), s, 0.9)
    return np.stack([weight(c, 0.6) for c in x])


def rotor_flare(i):
    # It stands on its tail to stop, and every blade claps.
    s = 2.8
    x = flyby("aporee_55447_63382", [46.2, 48.3][i], s, [0.88, 0.92][i], 0.5, 0.2).mean(0)[:n(s)]
    x = drive(np.sign(x) * np.abs(norm(x)) ** 1.25, 3.0)
    return hp(x, 60) * np.interp(tt(s), [0, 0.7, 1.4, s], [0, 1, 0.9, 0]) ** 1.3


def weight(x, k):
    """Leave `k` of what is under 75 Hz: small speakers have none of it, and
    the mix has enough."""
    y = np.concatenate([x, x])
    return norm(y - (1 - k) * lp(y, 75))[len(x):]


GUN_RATE = 62


def loop_minigun(i):
    # Sixty rounds a second. No single one is heard, only the tear.
    s = 2.0
    N = int(s * GUN_RATE)
    y = np.zeros(n(s + 0.4))
    pool = [norm(hp(fit(takes("rifle", k, 0.05), 0.05), 160) * dec(0.05, 0.0034)) for k in range(1, 7)]
    for k in range(N):
        x = fit(pitch(pool[rng.integers(6)], rng.uniform(0.94, 1.08)), 0.05)
        g = [1.0, 0.8, 0.95, 0.75, 1.05, 0.88][k % 6] * rng.uniform(0.9, 1.1)
        put(y, x + bp(white(0.05), 900, 7000) * dec(0.05, 0.0022) * 0.28, (k + 0.03 * rng.standard_normal() + 0.2) / GUN_RATE, g)
    y = norm(round_(y, s))
    x = np.tanh(1.9 * y) + wrapnoise(s, 200, 1600, 0.4) * 0.10 + hum(s, [(62, 0.06), (124, 0.07), (930, 0.02), (1860, 0.012)])
    return wide(x, 0.0004)


def minigun_down(i):
    # The last rounds roll away while the barrels run out.
    s = 1.15
    t = tt(s)
    f = 170 + 830 * np.exp(-t / 0.34)
    ph = 2 * np.pi * np.cumsum(f) / R
    y = (np.sin(ph) + 0.5 * np.sin(2 * ph) + 0.25 * np.sin(3.01 * ph)) * 0.10 * np.exp(-t / 0.42)
    a = 0.0
    while a < 0.8:
        put(y, bp(white(0.012), 1800, 6500) * dec(0.012, 0.0025), a, 0.10 * np.exp(-a / 0.4))
        a += 0.018 + 0.075 * a
    echo = lp(white(s), 1500) * dec(s, 0.13) * 0.55 + lp(white(s), 420) * dec(s, 0.3) * 0.8
    return y + echo * np.clip(t / 0.01, 0, 1)


def clack(s, fs, tau, g=1.0):
    t = tt(s)
    y = sum(np.sin(2 * np.pi * f * rng.uniform(0.97, 1.03) * t + rng.random() * 6) * np.exp(-t / (tau * rng.uniform(0.7, 1.2))) for f in fs)
    return g * (y / len(fs) + white(s) * np.exp(-t / 0.0008) * 0.5)


def suppressed(i):
    # The gas is caught; what is left is the bolt, and a cough.
    s = 0.24
    y = bp(white(s), 260, 1900) * dec(s, 0.013) * 0.55 + sub(s, 210, 110, 0.012, 0.35)
    put(y, clack(0.05, (2350, 3720, 5100), 0.0035), 0.004, 0.55)
    put(y, clack(0.05, (1850, 2900, 4300), 0.005), 0.041 + 0.004 * rng.random(), 0.5)
    return hp(y, 90)


def rocket_pod(i):
    # Out of the tube with a thud, and away with a hiss.
    s = 1.25
    t = tt(s)
    y = sub(s, 140, 58, 0.035, 0.42) + lp(white(s), 900) * dec(s, 0.03) * 0.6
    lo, mid, hi = bp(white(s), 500, 1500), bp(white(s), 1500, 4000), bp(white(s), 4000, 10000)
    burn = np.clip(t / 0.02, 0, 1) * (0.25 + 0.75 * np.exp(-t / 0.16)) * np.exp(-t / 0.42)
    k = np.clip(t / 0.7, 0, 1)
    y += 1.5 * burn * (lo * (0.4 + 0.3 * k) + mid * (0.75 - 0.35 * k) + hi * 0.5 * (1 - k) ** 2) * (1 + 0.25 * np.sin(2 * np.pi * rng.uniform(26, 38) * t))
    return y


def charge_beep(i):
    s = 0.085
    t = tt(s)
    return np.sin(2 * np.pi * 2350 * t) * np.minimum(np.clip(t / 0.003, 0, 1), np.clip((s - t) / 0.02, 0, 1)) + 0.12 * clack(s, (3100, 5200), 0.003)


def charge_blast(i):
    # Set by hand against the wall: all of it at once, and gone.
    s = 2.4
    x = norm(fit(takes("heavy-explosion", i + 1, 1.6), s)) * dec(s, 0.42)
    crack = hp(white(s), 900) * dec(s, 0.0045) * 1.1 + bp(white(s), 250, 2600) * dec(s, 0.03) * 0.9
    y = drive(x * 0.9 + crack + sub(s, 130, 34, 0.09, 1.2), 2.4)
    for a, g in ((0.11, 0.22), (0.19, 0.14)):
        put(y, lp(crack[:n(0.4)], 2200), a + 0.02 * i, g)
    return y


def rope(i):
    # Gloves on the rope, then both boots.
    s = 0.95
    t = tt(s)
    down = 0.46 + 0.04 * (i % 3)
    env = np.interp(t, [0, 0.05, down - 0.06, down, s], [0, 0.7, 1, 0, 0])
    spin = np.cumsum(np.interp(t, [0, down], [34, 62])) / R
    whirr = (bp(white(s), 900, 3200) + 0.5 * bp(white(s), 3200, 7000) * np.clip(t / down, 0, 1)) * (0.45 + 0.55 * np.sin(2 * np.pi * spin) ** 2)
    y = norm(whirr * env) * 0.42
    for k, a in enumerate((down + 0.01, down + 0.06 + 0.02 * rng.random())):
        put(y, norm(takes("step-stone", 1 + (i + 3 * k) % 6, 0.3)), a, 0.8 - 0.2 * k)
        put(y, sub(0.2, 120, 62, 0.03, 0.9), a, 0.7 - 0.2 * k)
    return y


def power_down(i):
    # Relays let go one after another, and the hum runs out of breath.
    s = 4.2
    t = tt(s)
    f = 24 + 76 * np.exp(-np.maximum(t - 0.35, 0) / 0.95)
    ph = 2 * np.pi * np.cumsum(f) / R
    y = sum(g * np.sin(k * ph + k) for k, g in ((1, 1.0), (2, 0.9), (3, 0.35), (4, 0.35), (6, 0.16), (8, 0.1)))
    g = 2 * np.pi * np.cumsum(140 + 700 * np.exp(-np.maximum(t - 0.35, 0) / 0.6)) / R
    y = (y + 0.10 * np.sin(g)) * np.clip(t / 0.05, 0, 1) * np.exp(-np.maximum(t - 0.4, 0) / 1.1) * 0.32
    for a, k in ((0.0, 1.0), (0.21, 0.6), (0.34, 0.75), (0.58, 0.5), (0.83, 0.55), (0.97, 0.35)):
        a += 0.04 * rng.random()
        put(y, clack(0.12, (640, 1150, 1980, 3300), 0.012), a, 0.75 * k)
        put(y, sub(0.3, 105, 52, 0.05, 1.0), a, 0.9 * k)
    return land(lp(y, 5200), s, 0.25, 0.35, 1400, 0.05)


def power_up(i):
    s = 2.0
    t = tt(s)
    ph = 2 * np.pi * np.cumsum(100 - 60 * np.exp(-t / 0.3)) / R
    y = sum(g * np.sin(k * ph) for k, g in ((1, 1.0), (2, 0.8), (3, 0.25), (4, 0.2))) * np.interp(t, [0, 0.5, 1.0, s], [0, 1, 0.6, 0]) * 0.3
    put(y, clack(0.12, (720, 1300, 2300), 0.012), 0.02, 0.6)
    put(y, sub(0.3, 120, 60, 0.05, 1.0), 0.02, 0.8)
    return y


def night_bomb(i):
    # From far above, without a warning: the ground first, then the roll.
    s = 5.0
    x = lp(norm(fit(takes("heavy-explosion", i + 1, 3.0), s)), 1500)
    y = x + sub(s, 85, 26, 0.22, 1.3)
    roll = lp(white(s), 150) * swell(s, 0.12, 1.1) * 3.0 + bp(white(s), 120, 520) * swell(s, 0.25, 0.8) * 0.35
    for a in (0.42, 0.95, 1.7):
        put(y, lp(x[:n(1.4)], 420), a + 0.07 * i, 0.4 * np.exp(-a))
    return drive(y + roll, 1.4)


def night_jet(i):
    # Long gone when it is heard.
    s = 7.5
    t = tt(s)
    x = takes("loop-jet", 1, 9.0)[n([0, 1.3][i]):]
    x = fit(x, s)
    a = np.exp(-0.5 * ((t - 2.4) / np.where(t < 2.4, 0.95, 1.9)) ** 2)
    k = np.clip((t - 1.8) / 2.5, 0, 1)
    return (lp(x, 1100) * (1 - k) + lp(x, 330) * 1.5 * k) * a


def locked(i):
    # A steel door, and nothing after it.
    s = 2.6
    y = drive(sub(s, 95, 38, 0.12, 1.2) + clack(s, (210, 340, 565, 910, 1480), 0.16, 0.9) + lp(white(s), 900) * dec(s, 0.03), 1.8)
    put(y, clack(0.5, (860, 1490, 2380), 0.03), 0.36, 0.45)
    t = tt(s)
    for f, g in ((73.4, 0.30), (77.8, 0.24), (146.8, 0.12)):
        y += g * np.sin(2 * np.pi * f * t) * swell(s, 0.2, 0.8)
    return land(y, s, 0.3, 0.5, 1800, 0.04)


# ---------- the flight over the map before a match ----------
# In D like the menu theme, whose tune the cards pick out as they come.


def guitar(s, f, bright, g=1.0):
    """A fifth on a loud amp: saws, the amp, and its box."""
    t = tt(s)
    y = np.zeros(n(s))
    for r, k in ((1.0, 1.0), (1.5, 0.75), (2.0, 0.6)):
        for d in (0.997, 1.0, 1.0035):
            y += k * (2 * ((f * r * d * t + rng.random()) % 1.0) - 1)
    y = drive(lp(hp(y, 90), 2600), 3.2)
    return g * lp(y, bright, 3)


def tom(s, f, g=1.0):
    return g * (sub(s, f * 1.7, f, 0.16, 1.0) + bp(white(s), 180, 1500) * dec(s, 0.02) * 0.5)


def intro_swell(i):
    # Air rushing up into the push from C to D, let ring.
    s, hit = 3.0, 0.42
    t = tt(s)
    up = np.where(t < hit, (t / hit) ** 2.2, np.exp(-np.maximum(t - hit, 0) / 0.05))
    y = (hp(white(s), 900) * 0.3 + bp(white(s), 250, 1400) * 0.4) * up
    put(y, fall(guitar(hit, 65.4, 1700, 0.6), hit - 0.1, 0.02) * (tt(hit) / hit) ** 1.5, 0.0)
    rung = guitar(s - hit, 73.4, 2400) * swell(s - hit, 0.004, 0.62)
    dark = guitar(s - hit, 73.4, 650) * swell(s - hit, 0.02, 1.0)
    put(y, rung * 0.42 + dark * 0.6, hit)
    put(y, tom(1.4, 73.4, 0.95), hit)
    put(y, tom(0.8, 110, 0.4), hit - 0.15)
    put(y, chime(s - hit, [(0.0, 587.3, 0.3, 0.5), (0.02, 880.0, 0.2, 0.55), (0.04, 1174.7, 0.14, 0.45)], 0.3), hit)
    return land(y, s, 0.3, 0.5, 3200, 0.03)


def intro_card(k):
    # A tick, and under it the next note of the tune.
    f = [587.3, 698.5, 784.0, 880.0][k]

    def go(i):
        s = 1.0
        y = put(np.zeros(n(s)), clack(0.05, (2100, 3300, 4700), 0.004), 0.0, 0.5)
        y += chime(s, [(0.004, f, 0.75, 0.22), (0.004, f / 2, 0.4, 0.2)], 0.4)
        put(y, tom(0.4, f / 8, 0.5), 0.004)
        put(y, fall(guitar(0.3, f / 4, 1500, 0.2), 0.05, 0.05), 0.004)
        return land(y, s, 0.15, 0.2, 3600, 0.03)
    return go


def intro_crack(i):
    # The first snap, then the split running off both ways with the ground groaning under it.
    s = 3.6
    t = tt(s)
    y = snapfront(s, 2.6, 0.006) + sub(s, 150, 34, 0.42, 1.1) + bp(white(s), 300, 2400) * dec(s, 0.035) * 0.55
    at_ = 0.09
    while at_ < 1.9:
        g = (1 - at_ / 2.3) * rng.uniform(0.25, 0.8)
        put(y, bp(white(0.09), 500, rng.uniform(2500, 7000)) * dec(0.09, rng.uniform(0.004, 0.014)), at_, g * 1.7)
        at_ += rng.exponential(0.07) + 0.02
    groan = np.sin(2 * np.pi * np.cumsum(46 + 9 * np.sin(2 * np.pi * 0.8 * t) + 6 * lp(white(s), 6) * 20) / R)
    y += drive(groan * swell(s, 0.3, 0.9), 2.5) * 0.32 * swell(s, 0.2, 1.0)
    put(y, takes("building-collapse", 2, 3.0), 0.12, 0.5)
    put(y, takes("debris", 1, 1.8), 0.9, 0.35)
    # Where it leaves the two sides: the low note of the theme.
    put(y, guitar(s - 0.12, 36.7, 420, 0.5) * swell(s - 0.12, 0.05, 1.1), 0.12)
    return land(drive(y, 1.5), s, 0.35, 0.8, 1500, 0.09)


# ---------- far layers ----------


def far_of(fn, s, tau, top, picks=5):
    def go(i):
        return far(fn(i % picks), s, tau, top)
    return go


def far_small_arms(i):
    # Real takes from down the range, further off still.
    k = ["fa:AK-47/C_31P", "fa:AR-15/D_24P", "fa:SKS/U_19P", "fa:AK-47/C_36P", "fa:AR-15/D_24P"][i]
    x = fall(cut(f"{k}@{first(k)}", 0.9, [1, 1, 1, 1, 0.9][i]), 0.1, 0.18)
    return far(x, 1.4, 0.4, 1500, 0.02)


# ---------- loudness ----------


def kweight(x):
    """ITU-R BS.1770 weighting at 48 kHz."""
    a = np.array([[1.53512485958697, -2.69169618940638, 1.19839281085285, 1, -1.69065929318241, 0.73248077421585],
                  [1.0, -2.0, 1.0, 1, -1.99004745483398, 0.99007225036621]])
    return sosfilt(a, x)


def loudness(x):
    """Loudest 400 ms, LUFS, as heard (mono goes to both speakers)."""
    x = np.atleast_2d(x)
    w = n(0.4)
    e = sum(np.cumsum(np.pad(kweight(c), (w, w)) ** 2) for c in x) * (2 if len(x) == 1 else 1)
    return -0.691 + 10 * np.log10(np.max(e[w:] - e[:-w]) / w + 1e-12)


def peak(x):
    return max(np.max(np.abs(resample_poly(c, 4, 1))) for c in np.atleast_2d(x))


def finish(x, lufs, top=0.84):
    """Trim, fade, set the level and round off any peak over about -1.5 dBTP."""
    x = x - x.mean()
    e = np.abs(x)
    last = len(e) - int(np.argmax(e[::-1] > e.max() * 0.0025))
    x = x[:min(last + n(0.05), len(x))].copy()
    k = min(n(0.15), len(x) // 4)
    x[-k:] *= np.cos(np.linspace(0, np.pi / 2, k)) ** 2
    k = n(0.0006)
    x[:k] *= np.linspace(0, 1, k)
    y, g = x, 1.0
    knee = top * 0.7
    for _ in range(5):
        g *= 10 ** ((lufs - loudness(y)) / 20)
        a = np.abs(x * g)
        y = np.where(a > knee, np.sign(x) * (knee + (top - knee) * np.tanh((a - knee) / (top - knee))), x * g)
    x = y
    p = peak(x)
    return x * min(1.0, 0.89 / p)


def finish_loop(x, lufs):
    x = np.atleast_2d(x)
    x = x - x.mean(1, keepdims=True)
    x = x * 10 ** ((lufs - loudness(np.concatenate([x, x], 1))) / 20)
    a = np.abs(x)
    return np.where(a > 0.6, np.sign(x) * (0.6 + 0.24 * np.tanh((a - 0.6) / 0.24)), x)


def scatter(s, count, one, g=0.7):
    """`count` small sounds strewn over `s` seconds that close on themselves."""
    y = np.zeros(n(s))
    for _ in range(count):
        x = one()
        a = rng.integers(0, len(y))
        k = min(len(x), len(y) - a)
        q = g ** (6 * rng.random())
        y[a:a + k] += x[:k] * q
        y[:len(x) - k] += x[k:] * q
    return y


def bed_rain(i):
    # Rain on open ground: a hiss that comes and goes in curtains, drops close by, a gutter running.
    s = 14.0
    t = tt(s)
    out = []
    for side in range(2):
        hiss = wrapnoise(s, 900, 9000) * 0.5 + wrapnoise(s, 250, 1400) * 0.35
        hiss *= 1 + 0.22 * np.sin(2 * np.pi * t * 2 / s + side * 1.1) + 0.12 * np.sin(2 * np.pi * t * 5 / s + 2 * side)

        def drop():
            f = 1400 * 2 ** (1.6 * rng.random())
            d = tt(0.03)
            return np.sin(2 * np.pi * (f * d + 9000 * d * d)) * np.exp(-d / 0.005) * 0.5 + white(0.03) * np.exp(-d / 0.0018) * 0.4

        def plop():
            f = 420 + 500 * rng.random()
            d = tt(0.09)
            return np.sin(2 * np.pi * (f * d + 2600 * d * d)) * np.exp(-d / 0.022) * np.clip(d / 0.004, 0, 1)

        out.append(norm(hiss) * 0.5 + scatter(s, 5200, drop) * 0.12 + scatter(s, 260, plop) * 0.10)
    return np.stack(out)


def loop_hull(i):
    # The same rain on steel plate and sheet roofs: every drop rings the metal a little.
    s = 9.0
    modes = [(610, 0.030), (940, 0.024), (1480, 0.019), (2230, 0.014), (3350, 0.010), (4700, 0.007)]

    def tick():
        d = tt(0.12)
        r = 0.9 + 0.25 * rng.random()
        y = sum(np.sin(2 * np.pi * f * r * d + 6.3 * rng.random()) * np.exp(-d / tau) * rng.random() for f, tau in modes)
        return y * 0.35 + white(0.12) * np.exp(-d / 0.0012) * 0.8

    return np.stack([scatter(s, 1900, tick) * 0.3 + wrapnoise(s, 700, 5200) * 0.16 for _ in range(2)])


def bed_gale(i):
    # A storm wind: a wide roar that heaves, and a whistle round edges that follows it.
    s = 16.0
    t = tt(s)
    turns = [(1, 0.5), (3, 0.32), (4, 0.2), (7, 0.14)]
    ph = 6.3 * rng.random(len(turns))
    heave = sum(g * np.sin(2 * np.pi * k * t / s + p) for (k, g), p in zip(turns, ph))
    k = 0.62 + 0.38 * np.tanh(heave * 1.4)
    out = []
    for side in range(2):
        y = wrapnoise(s, 60, 420) * (0.35 + 0.65 * k) + wrapnoise(s, 380, 1500) * 0.5 * k ** 2 + wrapnoise(s, 1500, 6000) * 0.22 * k ** 3
        for f, g in ((430, 0.10), (690, 0.06)):
            # Noise wound round a tone that rises with the gust.
            w = wrapnoise(s, 4, 16) * 0.5
            turn = np.cumsum(f * (0.82 + 0.3 * k)) / R
            turn *= round(turn[-1]) / turn[-1]
            y += np.sin(2 * np.pi * turn + 3.0 * w + side * 0.8) * (0.4 + 0.6 * np.abs(w)) * g * k ** 3
        out.append(y)
    return np.stack(out)


# name: (maker, how many, loudness, vorbis quality, sample rate)
FAR = 24000
SOUNDS = {
    "rifle": (rifle, 6, -20, 4, R), "mg": (mg, 6, -18.5, 4, R), "sniper": (sniper, 4, -17, 4, R),
    "autocannon": (autocannon, 5, -16.5, 4, R), "aa-gun": (aa_gun, 4, -15.5, 4, R),
    "tank-gun": (tank_gun, 5, -12.5, 4, R), "cannon": (cannon, 4, -14.5, 4, R), "artillery": (artillery, 5, -13, 4, R),
    "mortar": (mortar, 5, -16.5, 4, R), "rocket": (rocket, 6, -16, 4, R), "atgm": (atgm, 4, -17, 4, R),
    "sam": (sam, 4, -14.5, 4, R), "missile": (missile, 4, -13.5, 4, R),
    "explosion": (explosion, 6, -13.5, 4, R), "heavy-explosion": (heavy_explosion, 5, -11, 4, R),
    "vehicle-kill": (vehicle_kill, 5, -12.5, 4, R), "hit": (hit, 6, -24, 4, R), "armor-hit": (armor_hit, 5, -16.5, 4, R),
    "incoming": (incoming, 4, -19, 3, R), "foghorn": (foghorn, 2, -24, 3, R), "building-collapse": (building_collapse, 4, -12.5, 4, R),
    "debris": (debris, 4, -23, 3, R), "fallen": (fallen, 5, -25, 3, R), "reload": (reload_, 4, -26, 3, R),
    "jet-pass": (jet_pass, 4, -14.5, 4, R), "jet": (jet, 3, -15.5, 3, R),
    "launch-ballistic": (launch_ballistic, 2, -12.5, 4, R), "launch-cruise": (launch_cruise, 2, -14.5, 4, R),
    "cruise-pass": (cruise_pass, 3, -16.5, 3, R), "bomb-fall": (bomb_fall, 2, -19, 3, R), "drone-wave": (drone_wave, 2, -18, 3, R),
    "impact-cruise": (cruise_impact, 3, -11, 4, R), "impact-ballistic": (ballistic_impact, 3, -9.5, 4, R),
    "impact-hyper": (hyper_impact, 3, -10, 4, R), "impact-kinetic": (kinetic_impact, 4, -10.5, 4, R),
    "impact-bunker": (bunker_impact, 2, -9.5, 4, R), "impact-fire": (fire_impact, 3, -12, 4, R),
    "step-soft": (step(STEP_SOFT, 5000, 0.92), 6, -31, 3, R), "step-stone": (step(STEP_STONE, 6000, 0.9), 6, -31, 3, R),
    "step-snow": (step(STEP_SNOW, 7000, 0.95), 6, -30, 3, R),
    "far-small-arms": (far_small_arms, 5, -23, 3, FAR), "far-mg": (far_of(mg, 1.3, 0.4, 1200), 5, -22, 3, FAR),
    "far-auto": (far_of(autocannon, 1.8, 0.6, 900), 5, -19.5, 3, FAR),
    "far-cannon": (far_of(tank_gun, 4.0, 1.2, 600), 5, -15.5, 3, FAR),
    "far-artillery": (far_of(artillery, 4.5, 1.5, 420), 5, -15.5, 3, FAR),
    "far-rocket": (far_of(rocket, 3.4, 0.9, 900), 5, -19, 3, FAR),
    "far-boom": (far_of(explosion, 4.2, 1.3, 480, 6), 6, -16, 3, FAR),
    "far-heavy": (far_of(heavy_explosion, 5.5, 1.9, 340), 5, -13.5, 3, FAR),
    "suppressed": (suppressed, 6, -25, 4, R), "minigun-down": (minigun_down, 3, -25, 4, R), "rocket-pod": (rocket_pod, 5, -18, 4, R),
    "charge-beep": (charge_beep, 1, -31, 4, R), "charge-blast": (charge_blast, 3, -11.5, 4, R), "rope": (rope, 6, -22, 4, R),
    "rotor-flare": (rotor_flare, 2, -22, 4, R), "power-down": (power_down, 2, -17, 4, R), "power-up": (power_up, 1, -24, 4, R),
    "night-bomb": (night_bomb, 3, -12, 4, R), "night-jet": (night_jet, 2, -21, 3, R), "locked": (locked, 1, -15.5, 4, R),
    "ui-click": (ui_click, 3, -24, 4, R), "ui-deny": (ui_deny, 1, -20, 4, R), "ui-ready": (ui_ready, 1, -19, 4, R),
    "construction": (built, 1, -18, 4, R), "credits": (credits, 3, -22, 4, R), "placement": (placement, 2, -17, 4, R),
    "rank-up": (rank_up, 1, -18, 4, R), "medal": (medal, 1, -17, 4, R), "multi": (multi_kill, 1, -16, 4, R),
    "alert": (alert, 1, -15.5, 4, R),
    "intro-swell": (intro_swell, 1, -15.5, 4, R), "intro-crack": (intro_crack, 1, -12.5, 4, R),
    **{f"intro-card{k + 1}": (intro_card(k), 1, -19, 4, R) for k in range(4)},
    "thunder": (thunder, 4, -17, 3, FAR),
}
LOOPS = {
    "loop-tank": (loop_tank, 1, -21, 4, R), "loop-tracks": (loop_tracks, 1, -24, 4, R), "loop-wheeled": (loop_wheeled, 1, -23, 4, R),
    "loop-heli": (loop_heli, 1, -19, 4, R), "loop-littlebird": (loop_littlebird, 1, -20.5, 4, R),
    "loop-blackhawk": (loop_blackhawk, 1, -19, 4, R), "loop-chinook": (loop_chinook, 1, -18, 4, R), "loop-minigun": (loop_minigun, 1, -19.5, 4, R),
    "loop-jet": (loop_jet, 1, -21, 4, R), "loop-drone": (loop_drone, 1, -25, 4, R),
    "loop-ship": (loop_ship, 1, -23, 4, R), "loop-fire": (loop_fire, 1, -25, 4, R), "loop-works": (loop_works, 1, -25, 4, R),
    "loop-base": (loop_base, 1, -33, 4, R),
    "bed-forest": (bed_forest, 1, -31, 3, R), "bed-steppe": (bed_steppe, 1, -31, 3, R), "bed-desert": (bed_desert, 1, -31, 3, R),
    "bed-winter": (bed_winter, 1, -30, 3, R), "bed-tropic": (bed_tropic, 1, -32, 3, R), "bed-surf": (bed_surf, 1, -27, 3, R),
    "bed-town": (bed_town, 1, -32, 3, R), "bed-rain": (bed_rain, 1, -27, 3, R), "bed-gale": (bed_gale, 1, -25, 3, R),
    "loop-hull": (loop_hull, 1, -27, 3, R),
}
SOUNDS.update(LOOPS)


def encode(path, x, q, rate):
    x = np.atleast_2d(x)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(R), "-ac", str(len(x)), "-i", "-", "-map_metadata", "-1",
         "-fflags", "+bitexact", "-flags:a", "+bitexact", "-ar", str(rate), "-c:a", "libvorbis", "-q:a", str(q), path],
        input=x.T.astype("<f4").tobytes(), check=True)


def main():
    global SRC, rng
    a = sys.argv[1:]
    if "--src" in a:
        k = a.index("--src")
        SRC = a[k + 1]
        del a[k:k + 2]
    os.makedirs(OUT, exist_ok=True)
    names = a or list(SOUNDS)
    for name in names:
        fn, count, lufs, q, rate = SOUNDS[name]
        used.clear()
        for old in glob.glob(f"{OUT}/{name}_[0-9]*.ogg"):
            os.remove(old)
        row = []
        for i in range(count):
            rng = np.random.default_rng(zlib.crc32(f"{name}{i}".encode()))
            x = (finish_loop if name in LOOPS else finish)(fn(i), lufs)
            row.append(f"{loudness(x):.1f}/{20 * np.log10(peak(x)):.1f}")
            encode(f"{OUT}/{name}_{i + 1}.ogg", x, q, rate)
        print(f"{name}: {np.atleast_2d(x).shape[1] / R:.2f} s  LUFS/dBTP {' '.join(row)}  from {' | '.join(sorted(used))}", flush=True)


if __name__ == "__main__":
    main()
