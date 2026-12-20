#!/usr/bin/env python3
"""Weapon signature sounds for Faultline 2030.

Renders the battle sounds that have no recording (machine gun, marksman
rifle, anti-air gun, tank gun, mortar, rocket and missile launches, jet
pass, hits on armour, the incoming whistle and a vehicle cooking off) into
audio/<name>.wav: 32 kHz mono 16-bit, the same format the desktop game
embeds (rust/desktop/build.rs) and the browser can fetch.

Every sound is built the way a field recording sounds: a near-field
transient (muzzle blast or supersonic crack), a body (the bore's thump,
the motor's roar) and the land answering back (slap echoes off near cover
and a long low-passed roll off the far terrain), so each weapon is
recognisable by ear at a glance.

    pip install numpy scipy
    python3 tools/sfxgen.py            # writes every sound
    python3 tools/sfxgen.py mg sniper  # just these

Seeded, so the output is the same every run.
"""
import os
import sys
import wave

import numpy as np
from scipy.signal import butter, sosfilt

RATE = 32000
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "audio")
rng = np.random.default_rng(2030)


def n(sec):
    return int(sec * RATE)


def t(sec):
    return np.arange(n(sec)) / RATE


def noise(sec):
    return rng.standard_normal(n(sec))


def lp(x, f, order=2):
    return sosfilt(butter(order, min(f, RATE * 0.45), "low", fs=RATE, output="sos"), x)


def hp(x, f, order=2):
    return sosfilt(butter(order, f, "high", fs=RATE, output="sos"), x)


def bp(x, f0, f1, order=2):
    return sosfilt(butter(order, [f0, min(f1, RATE * 0.45)], "band", fs=RATE, output="sos"), x)


def dec(sec, tau, at=0.0):
    """Exponential decay starting at `at` seconds (silent before)."""
    tt = t(sec) - at
    return np.where(tt >= 0, np.exp(-np.maximum(tt, 0) / tau), 0.0)


def att(sec, rise, tau, at=0.0):
    """Quick linear rise then exponential decay."""
    tt = t(sec) - at
    up = np.clip(tt / max(rise, 1e-4), 0, 1)
    return np.where(tt >= 0, up * np.exp(-np.maximum(tt - rise, 0) / tau), 0.0)


def sweep(sec, f0, f1, tau=None, shape="exp"):
    """Sine gliding from f0 to f1 (exponential glide with time constant tau)."""
    tt = t(sec)
    if tau is None:
        f = f0 + (f1 - f0) * tt / sec
    else:
        f = f1 + (f0 - f1) * np.exp(-tt / tau)
    return np.sin(2 * np.pi * np.cumsum(f) / RATE)


def pad(x, sec):
    out = np.zeros(n(sec))
    out[: min(len(x), len(out))] = x[: len(out)]
    return out


def at(x, sec, total):
    """x delayed by `sec`, in a buffer `total` seconds long."""
    out = np.zeros(n(total))
    i = n(sec)
    k = min(len(x), len(out) - i)
    if k > 0:
        out[i : i + k] = x[:k]
    return out


def echoes(x, taps, cut, total):
    """Slap-back off nearby cover: delayed, duller copies."""
    y = pad(x, total)
    dull = lp(x, cut)
    for d, g in taps:
        y += at(dull * g, d, total)
    return y


def roll(total, start, peak, tail, cut, gain):
    """The far terrain answering: a low rumble that swells and fades."""
    tt = t(total) - start
    env = np.where(tt > 0, (1 - np.exp(-np.maximum(tt, 0) / peak)) * np.exp(-np.maximum(tt, 0) / tail), 0)
    return lp(noise(total), cut, 3) * env * gain


def crackle(sec, rate_hz, depth):
    """Grainy amplitude flutter (rocket motors, fire)."""
    g = lp(np.abs(noise(sec)), rate_hz)
    g = g / (np.max(np.abs(g)) + 1e-9)
    return 1 - depth + depth * g * 2


def finish(x, peak=0.89):
    x = x - np.mean(x)
    fade = min(len(x), n(0.02))
    x[-fade:] *= np.linspace(1, 0, fade) ** 2
    m = np.max(np.abs(x)) + 1e-9
    # Gentle saturation so transients bite without clipping.
    x = np.tanh(x / m * 1.4) / np.tanh(1.4)
    return x * peak


def write(name, x):
    os.makedirs(OUT, exist_ok=True)
    pcm = (np.clip(x, -1, 1) * 32767).astype("<i2")
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(pcm.tobytes())
    print(f"audio/{name}.wav  {len(x) / RATE:.2f} s")


# ---------- sounds ----------


def mg():
    """Vehicle machine gun: a heavier, lower report than a rifle, short slap."""
    T = 0.5
    crack = hp(noise(T), 3200) * dec(T, 0.004)
    blast = lp(noise(T), 2400) * dec(T, 0.022) * 1.4
    thump = sweep(T, 140, 70, 0.03) * dec(T, 0.045) * 0.9
    x = crack * 0.7 + blast + thump
    return finish(echoes(x, [(0.085, 0.32), (0.15, 0.18)], 1400, T) + roll(T, 0.04, 0.05, 0.18, 500, 0.12))


def sniper():
    """Marksman rifle: a whip-crack, a hard boom and a long roll down the valley."""
    T = 1.8
    nwave = np.zeros(n(T))
    k = n(0.0016)
    nwave[:k] = np.linspace(1, -1, k)
    crack = nwave * 1.2 + hp(noise(T), 2200) * dec(T, 0.006) * 1.1
    boom = lp(noise(T), 900) * att(T, 0.003, 0.07, 0.012) * 1.5 + sweep(T, 110, 55, 0.05) * dec(T, 0.09, 0.012)
    x = crack + boom
    return finish(echoes(x, [(0.12, 0.35), (0.23, 0.22), (0.41, 0.12)], 900, T) + roll(T, 0.15, 0.18, 0.55, 420, 0.45))


def aa_gun():
    """Anti-air cannon: a four-round burst, each a punchy thud with a metallic ring."""
    T = 0.62
    x = np.zeros(n(T))
    for i in range(4):
        s = 0.052 * i
        one = (
            lp(noise(T), 2200) * dec(T, 0.02) * 1.3
            + sweep(T, 180, 90, 0.02) * dec(T, 0.04)
            + np.sin(2 * np.pi * 1750 * t(T)) * dec(T, 0.025) * 0.18
            + hp(noise(T), 3500) * dec(T, 0.003) * 0.5
        )
        x += at(one * (1 - 0.06 * i), s, T)
    return finish(echoes(x, [(0.11, 0.25)], 1200, T) + roll(T, 0.08, 0.08, 0.25, 400, 0.18))


def tank_gun():
    """Main battle tank gun: a slam you feel, a sharp blast front, thunder rolling away."""
    T = 2.6
    front = hp(noise(T), 1500) * dec(T, 0.006) * 1.0
    blast = lp(noise(T), 3000) * dec(T, 0.03) * 1.6
    body = lp(noise(T), 380, 3) * att(T, 0.004, 0.22) * 2.2
    sub = sweep(T, 62, 28, 0.25) * dec(T, 0.35) * 1.3
    x = front + blast + body + sub
    x = echoes(x, [(0.16, 0.3), (0.31, 0.18)], 700, T)
    return finish(x + roll(T, 0.18, 0.3, 0.9, 260, 0.9))


def mortar():
    """Mortar: the hollow 'thoonk' of a bomb leaving the tube."""
    T = 0.9
    pop = bp(noise(T), 350, 1600) * dec(T, 0.035) * 1.2
    tube = sweep(T, 220, 120, 0.05) * dec(T, 0.08) * 1.4 + sweep(T, 440, 250, 0.04) * dec(T, 0.03) * 0.35
    click = hp(noise(T), 2500) * dec(T, 0.003) * 0.4
    x = pop + tube + click
    return finish(echoes(x, [(0.1, 0.28), (0.2, 0.15)], 900, T) + roll(T, 0.08, 0.1, 0.3, 350, 0.25))


def rocket():
    """Unguided rocket (launcher salvo or helicopter pod): bang, then a ripping roar that pulls away."""
    T = 1.5
    bang = lp(noise(T), 2500) * dec(T, 0.02) * 1.2 + sweep(T, 120, 60, 0.03) * dec(T, 0.05) * 0.8
    roar = bp(noise(T), 600, 5500) * crackle(T, 70, 0.6) * att(T, 0.03, 0.45, 0.01) * 1.3
    # Pulling away: the roar loses its top as it goes.
    far = lp(roar, 1200)
    k = np.clip(t(T) / 0.9, 0, 1)
    x = bang + roar * (1 - k) + far * k
    return finish(echoes(x, [(0.14, 0.22)], 900, T) + roll(T, 0.1, 0.12, 0.45, 350, 0.3))


def atgm():
    """Anti-tank missile: the launch pop, then the motor's hiss away down range."""
    T = 1.3
    pop = lp(noise(T), 1800) * dec(T, 0.018) * 1.4 + sweep(T, 160, 80, 0.02) * dec(T, 0.04)
    hiss = hp(noise(T), 1800) * crackle(T, 120, 0.3) * att(T, 0.04, 0.5, 0.07) * 0.75
    hiss = hiss * np.clip(1 - t(T) / 1.25, 0, 1)
    x = pop + hiss
    return finish(echoes(x, [(0.12, 0.2)], 1000, T) + roll(T, 0.06, 0.08, 0.3, 380, 0.2))


def sam():
    """Surface-to-air or air-to-air missile: a heavy booster roar climbing away."""
    T = 2.0
    thump = lp(noise(T), 900) * dec(T, 0.04) * 1.2 + sweep(T, 90, 45, 0.05) * dec(T, 0.1)
    roar = (lp(noise(T), 2200) * 0.8 + bp(noise(T), 300, 4000) * 0.6) * crackle(T, 45, 0.55) * att(T, 0.06, 0.8, 0.02) * 1.3
    k = np.clip(t(T) / 1.6, 0, 1)
    x = thump + roar * (1 - 0.6 * k) + lp(roar, 700) * 0.6 * k
    return finish(x + roll(T, 0.15, 0.2, 0.6, 300, 0.35))


def jet_pass():
    """Fast jet low overhead: the roar swells, a turbine whine slides down as it passes, a rumble trails."""
    T = 4.2
    tt = t(T)
    c, v, d0, tp = 343.0, 230.0, 45.0, 1.6
    x_pos = v * (tt - tp)
    dist = np.sqrt(x_pos**2 + d0**2)
    vr = -v * x_pos / dist  # positive approaching
    amp = (d0 / dist) ** 1.5
    bright = np.clip(vr / v * 0.5 + 0.5, 0, 1)
    roar_hi = bp(noise(T), 700, 7000)
    roar_lo = lp(noise(T), 500, 3)
    roar = (roar_hi * bright + roar_lo * (1.4 - bright)) * crackle(T, 25, 0.25)
    f = 2600 * c / (c - vr * 0.9)
    whine = np.sin(2 * np.pi * np.cumsum(f) / RATE) * 0.12 * bright
    x = (roar + whine) * amp
    # The ground's rumble arrives late and stays.
    x += roll(T, tp - 0.2, 0.3, 1.2, 220, 0.6)
    fade = np.clip(tt / 0.4, 0, 1)
    return finish(x * fade)


def hit():
    """Bullets and autocannon on armour: a click and a hard metallic ping."""
    T = 0.4
    click = hp(noise(T), 3000) * dec(T, 0.0025) * 1.2
    ring = sum(np.sin(2 * np.pi * f * t(T) + p) * a for f, a, p in [(2150, 0.5, 0.0), (3380, 0.35, 1.1), (5230, 0.22, 2.3), (1460, 0.3, 0.5)]) * dec(T, 0.05)
    thud = lp(noise(T), 600) * dec(T, 0.015) * 0.6
    return finish(click + ring + thud, 0.8)


def armor_hit():
    """A shell or missile striking a hull: the bang and the whole vehicle ringing like a bell."""
    T = 1.2
    bang = lp(noise(T), 2600) * dec(T, 0.025) * 1.5
    bell = sum(np.sin(2 * np.pi * f * t(T) + p) * a * dec(T, tau) for f, a, p, tau in [(310, 0.55, 0.0, 0.3), (523, 0.45, 0.7, 0.22), (871, 0.35, 1.9, 0.16), (1433, 0.25, 2.8, 0.1), (2210, 0.15, 0.3, 0.06)])
    sub = sweep(T, 80, 40, 0.06) * dec(T, 0.12) * 0.9
    x = bang + bell + sub
    return finish(echoes(x, [(0.13, 0.2)], 900, T) + roll(T, 0.1, 0.1, 0.35, 300, 0.25))


def incoming():
    """A shell coming down: the falling whistle and air tearing, cut off at impact."""
    T = 1.25
    tt = t(T)
    f = 1900 - 1150 * (tt / T) ** 1.3 + 25 * np.sin(2 * np.pi * 7 * tt)
    whistle = np.sin(2 * np.pi * np.cumsum(f) / RATE)
    rush = bp(noise(T), 500, 3000) * 0.55
    env = (tt / T) ** 1.6
    x = (whistle * 0.55 + rush) * env
    end = n(0.012)
    x[-end:] *= np.linspace(1, 0, end)
    return finish(x, 0.75)


def vehicle_kill():
    """A vehicle killed: the blast, torn metal, then the ammunition cooking off."""
    T = 3.0
    blast = lp(noise(T), 2000) * dec(T, 0.05) * 1.6 + lp(noise(T), 300, 3) * att(T, 0.005, 0.35) * 2.0
    sub = sweep(T, 55, 25, 0.3) * dec(T, 0.5) * 1.2
    metal = sum(np.sin(2 * np.pi * f * t(T) + p) * a for f, a, p in [(420, 0.3, 0.2), (690, 0.25, 1.3), (1130, 0.18, 2.1)]) * dec(T, 0.18, 0.02)
    x = blast + sub + metal
    for s, g in [(0.55, 0.55), (0.92, 0.4), (1.3, 0.65), (1.75, 0.3), (2.1, 0.35)]:
        pop = lp(noise(T), 2500) * dec(T, 0.02) * g + hp(noise(T), 3000) * dec(T, 0.004) * g * 0.4
        x += at(pop, s, T)
    fire = bp(noise(T), 800, 6000) * lp(np.abs(noise(T)) ** 3, 40) * 2.5 * att(T, 0.4, 1.4, 0.2)
    x += fire * 0.35
    return finish(echoes(x, [(0.15, 0.25), (0.3, 0.12)], 700, T) + roll(T, 0.2, 0.35, 1.0, 240, 0.8))


SOUNDS = {
    "mg": mg,
    "sniper": sniper,
    "aa-gun": aa_gun,
    "tank-gun": tank_gun,
    "mortar": mortar,
    "rocket": rocket,
    "atgm": atgm,
    "sam": sam,
    "jet-pass": jet_pass,
    "hit": hit,
    "armor-hit": armor_hit,
    "incoming": incoming,
    "vehicle-kill": vehicle_kill,
}

if __name__ == "__main__":
    want = sys.argv[1:] or list(SOUNDS)
    for k in want:
        write(k, SOUNDS[k]())
