#!/usr/bin/env python3
"""Renders the game's music into audio/music/ (see MUSIC_CREDITS.md).

    FL_SAMPLES=<folder with checkouts of the libraries named there> \\
        python3 tools/score/render.py [us china ashfall uk russia nkorea menu victory defeat]

Needs numpy, scipy, numba, soundfile and ffmpeg. Each piece takes a minute
or two and about 1.5 GB of memory. FL_KEEP=<folder> also keeps the wavs.
"""
import os
import subprocess
import sys
import tempfile

import numpy as np
import soundfile as sf

import engine as E
import factions
import menu

OUT = os.path.join(os.path.dirname(__file__), "../../audio/music")
# Loudness of each layer alone, LUFS. With the levels in soundtrack.rs the
# three add up to about -20, -17.6 and -15.2.
LAYERS = {"calm": -20.2, "tension": -19.5, "battle": -18.4}
# Vorbis quality. Distortion and cymbals want more than an orchestra did.
QUALITY = {"calm": 3, "tension": 3, "battle": 4}


def write(name, x, title, q):
    keep = os.environ.get("FL_KEEP")
    if keep:
        sf.write(os.path.join(keep, name + ".wav"), x, E.SR, subtype="FLOAT")
    with tempfile.TemporaryDirectory() as d:
        w = os.path.join(d, "a.wav")
        sf.write(w, x, E.SR, subtype="FLOAT")
        path = os.path.join(OUT, name + ".ogg")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", w, "-c:a", "libvorbis", "-q:a", str(q),
                        "-metadata", "title=" + title, path], check=True)
    n = sf.info(path).frames
    print(f"{name}: {len(x) / E.SR:.2f} s, {E.loud(x):.1f} LUFS, {os.path.getsize(path) / 1e6:.2f} MB" + (
        "" if n == len(x) else f"  FRAMES {n} != {len(x)}"), flush=True)


def main():
    os.makedirs(OUT, exist_ok=True)
    for name in sys.argv[1:] or [*factions.FACTIONS, "menu", "victory", "defeat"]:
        if name in factions.FACTIONS:
            s = factions.FACTIONS[name]()
            for layer, lufs in LAYERS.items():
                write(f"{name}-{layer}", s.mix(layer, lufs), f"Faultline: {s.title}, {layer}", QUALITY[layer])
        elif name == "menu":
            s = menu.menu()
            write("menu", s.mix("menu", -18.5, glue=(5, 1.4), top=0.9), "Faultline: Menu", 4)
        else:
            s = getattr(menu, name)()
            x = s.mix("stinger", -15.0, top=0.9)
            # Not a loop: bring the lead-in of the first notes round from the
            # far end of the ring, and let the last of the room fade out.
            x = np.roll(x, int(0.18 * E.SR), axis=0)
            n = int(1.5 * E.SR)
            x[-n:] *= (np.linspace(1, 0, n) ** 2)[:, None].astype(np.float32)
            write(name, x, f"Faultline: {s.title}", 4)


main()
