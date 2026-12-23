#!/usr/bin/env python3
"""Render lines.txt to audio/voice/*.ogg.

    python3 tools/voices/render.py [pattern ...]      e.g. 'uk-*'  '*-move-2'

Each clip goes through the same steps: read by Kokoro (or taken from
takes/<clip>.wav, a recording of an actor, when there is one), trimmed,
coloured for its speaker (speakers.toml), levelled and written as mono
24 kHz Ogg Vorbis. See VOICE_CREDITS.md for the set-up.
"""
import argparse, fnmatch, json, os, pathlib, subprocess, sys, tomllib, zlib

import numpy as np
from scipy import signal

from speech import RATE, Kokoro, trim

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "audio" / "voice"
LUFS = -18.0
PEAK = 10 ** (-1.5 / 20)
# Lines read in one breath: enough to be past the model's weak spot for
# short text, few enough to stay unhurried.
GROUP_CHARS = 110


def read_lines(path=HERE / "lines.txt"):
    """[(clip name, who, text)], in file order."""
    out, who = [], None
    for raw in open(path, encoding="utf-8"):
        s = raw.strip()
        if not s or s.startswith("#"):
            continue
        if s.startswith("["):
            who = s.strip("[]")
            continue
        when, texts = (p.strip() for p in s.split("=", 1))
        for i, t in enumerate(texts.split("|"), 1):
            out.append((f"{who}-{when}-{i}", who, t.strip()))
    return out


def speaker(cfg, name):
    """How clip `name` is spoken."""
    faction, part, when, _ = name.split("-")
    s = dict(cfg["speaker"][cfg["cast"][faction][part]])
    s["colour"] = cfg["colour"][s.get("colour") or cfg["link"][part]]
    mood = cfg["mood"].get(when, {}) if part != "announcer" else {}
    for k, v in mood.items():
        s[k] = s.get(k, 1.0) * v
    return s


def groups(lines):
    """Neighbouring lines of one speaker in one mood, read together."""
    out, size = [], 0
    mood = lambda l: (l[1], next((w for w in ("-attack-", "-fire-") if w in l[0]), ""))
    for l in lines:
        if out and mood(out[-1][0]) == mood(l) and size + len(l[2]) <= GROUP_CHARS:
            out[-1].append(l)
            size += len(l[2])
        else:
            out.append([l])
            size = len(l[2])
    # A lone short line at the end of a section joins the group before it.
    for i in range(len(out) - 1, 0, -1):
        if len(out[i]) == 1 and len(out[i][0][2]) < 40 and mood(out[i - 1][0]) == mood(out[i][0]):
            out[i - 1] += out.pop(i)
    return out


# Ways to read a line again when a take comes out wrong: read between
# other neighbours, a little slower or faster, from another style row.
RETAKES = [(1.0, 0), (0.94, 0), (0.97, 25), (1.03, -20), (0.9, 40), (1.0, 60), (0.93, -30), (0.87, 15), (1.06, 30)]


def perform(kokoro, sp, texts, take=0, neighbours=()):
    """Read `texts`; for a retake, only the first is wanted."""
    pitch = sp.get("pitch", 1.0)
    k, row = RETAKES[take % len(RETAKES)]
    script = list(texts)
    if take:
        n = [t for t in neighbours if t != texts[0]]
        lead = n[take % len(n)] if n else "Standing by."
        tail = n[(take * 3 + 1) % len(n)] if n else "Standing by."
        script = [lead, texts[0], tail]
    clips = kokoro.read(script, sp["voice"], sp.get("british", False), sp.get("speed", 1.0) * k / pitch, row)
    if take:
        clips = clips[1:2]
    if abs(pitch - 1.0) > 0.001:
        clips = [signal.resample_poly(c, 1000, round(1000 * pitch)) for c in clips]
    return clips


# ---- colour


def biquad(kind, f, q=0.707, gain=0.0):
    a = 10 ** (gain / 40)
    w = 2 * np.pi * f / RATE
    al, c = np.sin(w) / (2 * q), np.cos(w)
    if kind == "peak":
        b, d = [1 + al * a, -2 * c, 1 - al * a], [1 + al / a, -2 * c, 1 - al / a]
    elif kind == "low":
        r = 2 * np.sqrt(a) * al
        b = [a * ((a + 1) - (a - 1) * c + r), 2 * a * ((a - 1) - (a + 1) * c), a * ((a + 1) - (a - 1) * c - r)]
        d = [(a + 1) + (a - 1) * c + r, -2 * ((a - 1) + (a + 1) * c), (a + 1) + (a - 1) * c - r]
    b, d = np.array(b), np.array(d)
    return np.concatenate([b, d]) / d[0]


def compress(x, thr, ratio, attack=0.004, release=0.09):
    n = 24
    lev = np.abs(np.pad(x, (0, -len(x) % n))).reshape(-1, n).max(1)
    ka, kr = np.exp(-n / (attack * RATE)), np.exp(-n / (release * RATE))
    env, e = np.empty(len(lev)), 0.0
    for i, v in enumerate(lev):
        k = ka if v > e else kr
        e = env[i] = v + k * (e - v)
    over = np.maximum(20 * np.log10(env + 1e-9) - thr, 0)
    down = np.interp(np.arange(len(x)), np.arange(len(lev)) * n + n / 2, -over * (1 - 1 / ratio))
    return x * 10 ** (down / 20)


def colour(x, c, seed):
    rng = np.random.default_rng(seed)
    x = x / (np.sqrt((x ** 2).mean()) + 1e-9) * 0.1
    lo, hi = c["band"]
    sos = [signal.butter(c.get("slope", 2), lo, "highpass", fs=RATE, output="sos")]
    if hi < RATE / 2 - 500:
        sos.append(signal.butter(c.get("slope", 2) + 1, hi, "lowpass", fs=RATE, output="sos"))
    if "body" in c:
        sos.append(biquad("low", 180, gain=c["body"])[None])
    for f, gain, q in c.get("eq", []):
        sos.append(biquad("peak", f, q, gain)[None])
    x = np.pad(x, (0, int(0.12 * RATE)))
    for s in sos:
        x = signal.sosfilt(s, x)
    x = compress(x, c.get("thr", -24), c.get("ratio", 2.5))
    drive = c.get("drive", 0.0)
    if drive:
        k = 1 + 9 * drive
        up = signal.resample_poly(x, 2, 1)
        x = signal.resample_poly(np.tanh(up * k * 2) / (k * 2), 1, 2)
        # The harmonics do not get past the radio either.
        x = signal.sosfilt(sos[1] if hi < RATE / 2 - 500 else sos[0], x)
    room = c.get("room")
    if room:
        secs, mix = room
        n = int(secs * RATE)
        ir = rng.standard_normal(n) * np.exp(-5.5 * np.arange(n) / n)
        ir[:int(0.006 * RATE)] = 0
        ir = signal.sosfilt(signal.butter(1, [250, 4200], "bandpass", fs=RATE, output="sos"), ir)
        wet = signal.fftconvolve(np.pad(x, (0, n)), ir)[:len(x) + n]
        wet *= np.sqrt((x ** 2).mean() / ((wet ** 2).mean() + 1e-12))
        x = np.pad(x, (0, n)) + mix * wet
    if c.get("key"):
        # The set keying off: a breath of static after the last word.
        x = trim(x, -40, 0.015, 0.03)
        n = int(0.07 * RATE)
        hiss = signal.sosfilt(signal.butter(2, [900, 3000], "bandpass", fs=RATE, output="sos"), rng.standard_normal(n))
        hiss *= np.minimum(np.arange(n) / 60, 1) * np.linspace(1, 0.2, n) * c["key"] / hiss.std()
        x = np.concatenate([x, hiss * np.sqrt((x ** 2).mean())])
    x = trim(x, -46, 0.015, 0.06)
    n = min(int(0.008 * RATE), len(x) // 4)
    x[:n] *= np.linspace(0, 1, n)
    m = min(int(0.035 * RATE), len(x) // 4)
    x[-m:] *= np.linspace(1, 0, m)
    return x


# ---- level

# ITU-R BS.1770 K-weighting at 48 kHz.
K = np.array([[1.53512485958697, -2.69169618940638, 1.19839281085285, 1, -1.69065929318241, 0.73248077421585],
              [1.0, -2.0, 1.0, 1, -1.99004745483398, 0.99007225036621]])


def loudness(x):
    """LUFS of the spoken part, in 100 ms blocks: whole-programme gating
    needs longer clips than these."""
    y = signal.sosfilt(K, signal.resample_poly(x, 2, 1))
    n = 4800
    y = np.pad(y, (0, -len(y) % n)).reshape(-1, n)
    p = (y ** 2).mean(1)
    p = p[p > 10 ** (-7)]
    p = p[p > p.mean() * 0.1]
    return -0.691 + 10 * np.log10(p.mean())


def level(x):
    for _ in range(3):
        x = x * 10 ** ((LUFS - loudness(x)) / 20)
        # Rounds off the odd peak that would hold the whole line down.
        a = np.abs(x)
        knee = PEAK * 0.7
        x = np.where(a > knee, np.sign(x) * (knee + (PEAK - knee) * np.tanh((a - knee) / (PEAK - knee))), x)
    return x


def write(x, path, quality="0"):
    pcm = (np.clip(x, -1, 1) * 32767).astype("<i2").tobytes()
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                    "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                    "-c:a", "libvorbis", "-q:a", quality, "-page_duration", "5000000", str(path)], input=pcm, check=True)


def finish(raw, sp, name):
    write(level(colour(raw, sp["colour"], zlib.crc32(name.encode()))), OUT / f"{name}.ogg")


def actor(name):
    path = HERE / "takes" / f"{name}.wav"
    if not path.exists():
        return None
    import soundfile as sf
    x, rate = sf.read(path, always_2d=True)
    return trim(signal.resample_poly(x.mean(1), RATE, rate))


def main_one(kokoro, cfg, lines, name, take):
    """Render one clip as main() would."""
    g = next(g for g in groups(lines) if any(n == name for n, _, _ in g))
    i = [n for n, _, _ in g].index(name)
    sp = speaker(cfg, name)
    if take:
        raw = perform(kokoro, sp, [g[i][2]], take, [t for _, w, t in lines if w == g[i][1]])[0]
    else:
        raw = perform(kokoro, sp, [t for _, _, t in g])[i]
    finish(raw, sp, name)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("only", nargs="*", help="clip name patterns; everything by default")
    ap.add_argument("--model", default=os.environ.get("KOKORO", HERE / "models" / "kokoro"))
    ap.add_argument("--threads", type=int, default=2)
    ap.add_argument("--missing", action="store_true", help="skip clips already rendered")
    ap.add_argument("--limit", type=int, default=0, help="stop after about this many clips")
    args = ap.parse_args()
    cfg = tomllib.load(open(HERE / "speakers.toml", "rb"))
    lines = read_lines()
    names = {n for n, _, _ in lines}
    # Which take of a line is used, where the first one misread (check.py).
    path = HERE / "retakes.json"
    retakes = json.load(open(path)) if path.exists() else {}
    want = lambda n: (not args.only or any(fnmatch.fnmatch(n, p) for p in args.only)) and not (
        args.missing and (OUT / f"{n}.ogg").exists())
    OUT.mkdir(parents=True, exist_ok=True)
    if not args.only:
        for f in OUT.glob("*.ogg"):
            if f.stem not in names:
                f.unlink()
    kokoro = None
    todo = sum(want(n) for n in names)
    done = 0
    for g in groups(lines):
        if not any(want(n) for n, _, _ in g):
            continue
        if args.limit and done >= args.limit:
            break
        sp = speaker(cfg, g[0][0])
        texts = [t for _, _, t in g]
        first = None
        for i, (name, who, text) in enumerate(g):
            if not want(name):
                continue
            raw = actor(name)
            if raw is None:
                kokoro = kokoro or Kokoro(args.model, args.threads)
                take = retakes.get(name, 0)
                if take:
                    near = [t for n, w, t in lines if w == who]
                    raw = perform(kokoro, sp, [text], take, near)[0]
                else:
                    first = first or perform(kokoro, sp, texts)
                    raw = first[i]
            finish(raw, sp, name)
            done += 1
        print(f"\r{done}/{todo} {g[-1][0]:<44}", end="", file=sys.stderr, flush=True)
    print(file=sys.stderr)


if __name__ == "__main__":
    main()
