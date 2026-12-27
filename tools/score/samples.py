"""Sample instruments: finds the notes in a folder of the CC0 libraries,
measures how each one is really tuned, how loud it is and where it starts."""
import glob, json, os, re

import numpy as np
import soundfile as sf
from scipy.signal import resample_poly

SR = 44100
LIB = os.environ.get("FL_SAMPLES", "samples")
CACHE = os.path.join(LIB, "cache")
NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
DYN = {"pppp": 0, "ppp": 1, "pp": 2, "p": 3, "mp": 4, "mf": 5, "f": 6, "ff": 7, "fff": 8,
       "soft": 2, "med": 5, "loud": 7, "quiet": 2}


def load(path):
    x, sr = sf.read(path, dtype="float32", always_2d=True)
    if sr != SR:
        g = np.gcd(sr, SR)
        x = resample_poly(x, SR // g, sr // g, axis=0).astype(np.float32)
    if x.shape[1] == 1:
        x = np.repeat(x, 2, axis=1)
    return x[:, :2]


def pitch(m, nominal):
    """Fundamental near a note name in any octave, by harmonic sum over a
    long window; the octave the library means is settled by the caller."""
    n = min(len(m), SR * 2)
    s = np.abs(np.fft.rfft(m[:n] * np.hanning(n), 1 << 18))
    df = SR / (1 << 18)
    best = []
    for octave in range(-1, 4):
        mid = nominal + 12 * octave
        for cents in range(-60, 61, 2):
            f = 440 * 2 ** ((mid - 69 + cents / 100) / 12)
            if f < 25 or f > 4500:
                continue
            e = 0.0
            for h in range(1, 9):
                k = int(f * h / df)
                if k + 2 < len(s):
                    e += s[k - 2:k + 3].max() ** 0.5 * 0.84 ** (h - 1)
            # A real fundamental also has odd harmonics of its own.
            best.append((e, octave, cents))
    return max(best)


def first(m, thr=0.02):
    """Where the sound starts, just before it crosses the threshold."""
    e = np.abs(m)
    i = int(np.argmax(e > e.max() * thr))
    return max(0, i - 64)


def index(folder, shift=None):
    """All notes in `folder`; `shift` is the octave the names are off by."""
    os.makedirs(CACHE, exist_ok=True)
    key = re.sub(r"\W+", "_", folder)
    meta = os.path.join(CACHE, key + ".json")
    if os.path.exists(meta):
        return json.load(open(meta))
    out = []
    here = glob.escape(os.path.join(LIB, folder))
    for p in sorted(glob.glob(os.path.join(here, "*.wav")) + glob.glob(os.path.join(here, "*.flac"))):
        name = os.path.splitext(os.path.basename(p))[0]
        x = load(p)
        m = x.mean(1)
        if len(m) < 400 or np.abs(m).max() < 1e-4:
            continue
        i = first(m)
        x = x[i:]
        m = m[i:]
        # Trailing silence only costs memory.
        e = np.abs(m)
        last = len(e) - int(np.argmax(e[::-1] > e.max() * 0.0006))
        x, m = x[:last], m[:last]
        tok = re.split(r"[_\-. ]", name)
        note = next((t for t in tok if re.fullmatch(r"[A-Ga-g]#?\d", t)), None)
        vel = next((int(t[-1]) for t in tok if re.fullmatch(r"vl?\d", t)), None)
        if vel is None:
            vel = next((DYN[t] for t in tok if t in DYN), 0)
        w = np.sqrt(np.convolve(m * m, np.ones(2205) / 2205, "same"))
        z = {"file": f"{key}__{re.sub(r'[^A-Za-z0-9]+', '_', name)}.npy", "name": name, "vel": vel,
             "rms": float(w.max()), "len": len(x)}
        # When the note is really there, not just begun: figures line up on this.
        q = np.sqrt(np.convolve(m[:SR // 2] ** 2, np.ones(220) / 220, "same"))
        z["rise"] = float(np.argmax(q > 0.55 * q.max()) / SR)
        z["peak"] = float(np.abs(m).max())
        if note:
            nom = NOTE[note[0].upper()] + (1 if "#" in note else 0) + 12 * (int(note[-1]) + 1)
            seg = m[int(0.08 * SR):] if len(m) > SR // 2 else m
            _, o, c = pitch(seg, nom)
            z["note"], z["oct"], z["cents"] = nom, o, c
        np.save(os.path.join(CACHE, z["file"]), x)
        out.append(z)
    pitched = [z for z in out if "note" in z]
    if pitched:
        votes = [z["oct"] for z in pitched]
        o = shift if shift is not None else max(set(votes), key=votes.count)
        for z in pitched:
            z["midi"] = z["note"] + 12 * o
            z["tune"] = z["cents"] / 100
    json.dump(out, open(meta, "w"))
    return out
