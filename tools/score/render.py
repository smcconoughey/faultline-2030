#!/usr/bin/env python3
"""Renders the game's music into audio/music/ (see MUSIC_CREDITS.md).

    FL_SAMPLES=<folder with checkouts of the libraries named there> \\
        python3 tools/score/render.py [us china ashfall uk russia nkorea menu victory defeat]

Needs numpy, scipy, numba, soundfile and ffmpeg. A faction takes five
minutes and about 1.6 GB of memory. The two guitars from files.renoise.com
come as .xrni (a zip): unpack them, and turn the flacs in SampleData into
24-bit wavs of the same names. FL_KEEP=<folder> also keeps the wavs.
"""
import importlib
import os
import subprocess
import sys
import tempfile

import numpy as np
import soundfile as sf
from scipy.signal import resample_poly

import engine as E
import menu
import rig

OUT = os.environ.get("FL_OUT") or os.path.join(os.path.dirname(__file__), "../../audio/music")
# One bar of each, in samples. The engine reads its tempo once, so every piece gets a process of its own.
TEMPO = {"us": 98000, "china": 88200, "ashfall": 110400, "uk": 84000, "russia": 115200, "nkorea": 91200}
# Vorbis quality. Distortion and cymbals want more than an orchestra did.
QUALITY = {"calm": 3, "tension": 3, "battle": 4}


def write(name, x, title, q):
    keep = os.environ.get("FL_KEEP")
    if keep:
        sf.write(os.path.join(keep, name + ".wav"), x, E.SR, subtype="FLOAT")
    path = os.path.join(OUT, name + ".ogg")
    top = rig.TOP
    with tempfile.TemporaryDirectory() as d:
        w = os.path.join(d, "a.wav")
        for _ in range(4):
            sf.write(w, x, E.SR, subtype="FLOAT")
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", w, "-c:a", "libvorbis", "-q:a", str(q),
                            "-metadata", "title=" + title, path], check=True)
            y = sf.read(path, dtype="float32")[0]
            over = 20 * np.log10(peak(y)) + 1.6
            if over <= 0:
                break
            # What the encoder made of the peaks counts, not what went in.
            top *= 10 ** (-(over + 0.2) / 20)
            x = E.limit(x, top)
    print(f"{name}: {len(x) / E.SR:.2f} s, {E.loud(y):.1f} LUFS, true peak {over - 1.6:.1f}, {os.path.getsize(path) / 1e6:.2f} MB" + (
        "" if len(y) == len(x) else f"  FRAMES {len(y)} != {len(x)}"), flush=True)


def peak(x):
    """The true peak: between the samples as well, at four times the rate."""
    n, p = 1 << 19, 0.0
    for i in range(0, len(x), n):
        p = max(p, np.abs(resample_poly(x[max(0, i - 64):i + n + 64], 4, 1, axis=0)).max())
    return p


# Whole mixes, one for each state of the match: how much of the layers goes
# in, loudness, density of the mastering and what it adds to the balance.
STATES = {"calm": ((1.0, 0, 0), -22.0, 0.4, ((200, 0), (1000, -2), (3000, -5), (12000, -7))),
          "tension": ((0.5, 1.0, 0), -18.5, 0.8, ((1000, 0), (3000, -1.5), (12000, -2))),
          "battle": ((0.3, 1.0, 1.0), -15.5, 1.0, ((1000, 0), (5000, 0), (10000, -3), (16000, -4)))}


def states(name, s, much={"calm": 0.35, "tension": 0.7, "battle": 1.0}):
    parts = [s.raw(k) for k in STATES]
    for state, (gains, lufs, dense, shape) in STATES.items():
        x = sum(p * np.float32(g) for p, g in zip(parts, gains) if g)
        x = rig.finish(x, lufs, dense=dense, shape=(shape, s.shape), form=s.form ** np.float32(much[state]))
        write(f"{name}-{state}", np.roll(x, -s.start * E.BAR, axis=0), f"Faultline: {s.title}, {state}", QUALITY[state])


def main():
    os.makedirs(OUT, exist_ok=True)
    for name in sys.argv[1:] or [*TEMPO, "menu", "victory", "defeat"]:
        if name in TEMPO:
            if E.BEAT * 4 != TEMPO[name]:
                subprocess.run([sys.executable, __file__, name], env={**os.environ, "FL_BEAT": str(TEMPO[name] // 4)}, check=True)
            else:
                states(name, getattr(importlib.import_module(name), name)())
        elif name == "menu":
            s = menu.menu()
            write("menu", rig.finish(s.raw("menu"), -17.5, dense=0.9, form=s.form), "Faultline: Menu", 4)
        else:
            s = getattr(menu, name)()
            x = rig.finish(s.raw("stinger"), -16.5, much=0.5, dense=0.7)
            # Not a loop: bring the lead-in of the first notes round from the
            # far end of the ring, and let the last of the room fade out.
            x = np.roll(x, int(0.18 * E.SR), axis=0)
            n = int(1.5 * E.SR)
            x[-n:] *= (np.linspace(1, 0, n) ** 2)[:, None].astype(np.float32)
            write(name, x, f"Faultline: {s.title}", 4)


if __name__ == "__main__":
    main()
