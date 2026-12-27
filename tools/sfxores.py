#!/usr/bin/env python3
"""Sounds of the machines that star metal and chips buy: audio/fx/<name>_<n>.ogg.

Made from nothing: noise, sines and filters, no recordings. The tools, the
loudness and the encoder are those of sfxbuild.py.

    pip install numpy scipy
    python3 tools/sfxores.py            # everything
    python3 tools/sfxores.py rail-gun   # just this one
"""
import glob
import os
import sys
import zlib

import numpy as np

import sfxbuild as b
from sfxbuild import FAR, OUT, R, bp, dec, drive, encode, far, finish, hp, land, loudness, lp, n, snapfront, sub, sweep, swell, tt, white

# As long as the rules take to charge the gun (`w.charge` in data.js).
CHARGE = 1.2


def rail_charge(i):
    """Coils filling up: mains hum, a whine that climbs, corona spitting off the rails."""
    s = CHARGE + 0.16
    k = np.clip(tt(s) / CHARGE, 0, 1)
    f = (118 + 4 * i) * 17.0 ** (k ** 1.35)
    p = 2 * np.pi * np.cumsum(f) / R
    whine = (np.sin(p) + 0.42 * np.sin(2 * p + 0.4) + 0.2 * np.sin(3.01 * p)) * k ** 1.7
    hum = sum(np.sin(2 * np.pi * h * 100 * tt(s) + h) / h for h in (1, 2, 3, 5, 7)) * k ** 0.8
    spit = np.zeros(n(s))
    at = 0.25
    while at < CHARGE:
        b.put(spit, bp(white(0.012), 2600, 11000) * dec(0.012, 0.0022), at, b.rng.uniform(0.3, 1.0) * at / CHARGE)
        at += b.rng.exponential(0.09 * (1.12 - at / CHARGE))
    x = lp(np.tanh(whine * 1.3), 5200) * 0.5 + hum * 0.32 + spit * 1.1
    # It lets go in one go.
    return x * np.where(tt(s) > CHARGE, np.exp(-(tt(s) - CHARGE) / 0.03), 1.0)


def rail_gun(i):
    """No powder: a crack at eight times the speed of sound, the arc behind it, air falling in."""
    s = 2.8
    crack = np.zeros(n(s))
    m = n(0.0011)
    crack[:m] = np.linspace(1, -1, m)
    arc = bp(white(s), 1700, 12000) * swell(s, 0.0006, 0.05) * (0.55 + 0.45 * np.sign(lp(white(s), 210)))
    zip_ = sweep(s, 5600 + 300 * i, 260, 0.03) * dec(s, 0.055)
    wake = bp(white(s), 2600, 8000) * swell(s, 0.004, 0.09) * 0.5 + bp(white(s), 700, 2600) * swell(s, 0.012, 0.2) * 0.6 + bp(white(s), 140, 700) * swell(s, 0.03, 0.36) * 0.9
    ring = sum(np.sin(2 * np.pi * f * (1 + 0.012 * i) * tt(s)) * dec(s, d) * g for f, d, g in ((418, 0.5, 1.0), (1127, 0.36, 0.7), (1983, 0.22, 0.5), (3307, 0.13, 0.35)))
    x = crack * 1.5 + snapfront(s, 2.4, 0.004) + arc * 0.75 + zip_ * 0.24 + wake * 0.32 + ring * 0.05 + sub(s, 165, 33, 0.13, 1.1)
    return land(drive(x, 2.0), s, 0.5, 0.75, 2400, 0.13)


def tank_heavy(i):
    """140 mm: slower and lower than the guns around it, and it slaps the ground."""
    s = 2.8
    blast = lp(white(s), 1500) * swell(s, 0.0012, 0.055) * 1.5 + lp(white(s), 320) * swell(s, 0.012, 0.22) * 2.2
    slap = lp(white(s), 900) * swell(s, 0.004, 0.05, 0.075 + 0.006 * i) * 0.6
    x = blast + slap + snapfront(s, 2.2, 0.003) + bp(white(s), 900, 5000) * dec(s, 0.018) * 0.9 + sub(s, 104 - 3 * i, 27, 0.22, 1.7)
    return land(drive(x, 2.5), s, 0.55, 0.85, 1300, 0.14)


def brimstone(i):
    """A pop out of the box, then a motor that tears away."""
    s = 1.5
    pop = lp(white(s), 900) * dec(s, 0.016) * 1.3 + sub(s, 210, 90, 0.03, 0.5)
    lit = 0.035
    flutter = 0.72 + 0.28 * np.sin(2 * np.pi * (74 + 7 * i) * tt(s) + 3 * np.sin(2 * np.pi * 9 * tt(s)))
    motor = bp(white(s), 260, 1500) * swell(s, 0.018, 0.42, lit) * 1.1 + bp(white(s), 1500, 6000) * swell(s, 0.01, 0.24, lit) * 1.0 + hp(white(s), 6000) * swell(s, 0.006, 0.1, lit) * 0.5
    return land(drive(pop + motor * flutter, 1.6), s, 0.28, 0.35, 1900, 0.08)


def robot_gun(i):
    """50 mm, one round: short and hard, with the breech behind it."""
    s = 0.7
    x = snapfront(s, 1.6, 0.002) + bp(white(s), 320, 3400) * dec(s, 0.021) * 1.2 + lp(white(s), 420) * dec(s, 0.045) * 1.3 + sub(s, 176 - 5 * i, 62, 0.05, 0.9)
    clack = sum(np.sin(2 * np.pi * f * (1 + 0.02 * i) * tt(s)) * dec(s, 0.012, 0.055) for f in (1730, 2640, 3890)) * 0.07
    return land(drive(x, 1.9) + clack, s, 0.32, 0.16, 2300, 0.06)


def robot_lock(i):
    """The pack has agreed on somebody: two notes and a servo."""
    s = 0.34
    x = np.zeros(n(s))
    for k, f in ((0.0, 1480), (0.085, 2217)):
        e = 0.07
        b.put(x, np.sin(2 * np.pi * f * (1 + 0.01 * i) * tt(e)) * np.sin(np.pi * tt(e) / e) ** 0.6, k, 0.5)
    servo = sweep(s, 260, 720, 0.09) * swell(s, 0.02, 0.09) * (0.6 + 0.4 * np.sign(np.sin(2 * np.pi * 63 * tt(s))))
    return x + bp(servo, 300, 3000) * 0.4


SOUNDS = {
    "rail-charge": (rail_charge, 2, -21, 4, R),
    "rail-gun": (rail_gun, 4, -11, 4, R),
    "far-rail": (lambda i: far(rail_gun(i), 4.5, 1.3, 1150), 4, -15, 3, FAR),
    "tank-heavy": (tank_heavy, 4, -11, 4, R),
    "brimstone": (brimstone, 6, -16, 4, R),
    "robot-gun": (robot_gun, 5, -17, 4, R),
    "robot-lock": (robot_lock, 2, -27, 4, R),
}


def main():
    for name in sys.argv[1:] or SOUNDS:
        fn, count, lufs, q, rate = SOUNDS[name]
        for old in glob.glob(f"{OUT}/{name}_[0-9]*.ogg"):
            os.remove(old)
        for i in range(count):
            b.rng = np.random.default_rng(zlib.crc32(f"{name}{i}".encode()))
            x = finish(fn(i), lufs)
            encode(f"{OUT}/{name}_{i + 1}.ogg", x, q, rate)
        print(f"{name}: {np.atleast_2d(x).shape[1] / R:.2f} s, {loudness(x):.1f} LUFS")


if __name__ == "__main__":
    main()
