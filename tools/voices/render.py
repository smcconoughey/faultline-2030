#!/usr/bin/env python3
"""Render lines.txt to audio/voice/*.ogg.

    python3 tools/voices/render.py                  read whatever has no clip yet
    python3 tools/voices/render.py 'uk-*' '*-move-2'     the same, these clips only
    python3 tools/voices/render.py --list           say what would be done, do nothing
    python3 tools/voices/render.py --again 'uk-*'   read these again

clips.json notes what every clip says. A line keeps its recording for as long
as its words, its speaker and its mood stay the same: if its number or
situation changes, the clip is renamed. Clips whose line is gone are deleted.
A run can be stopped at any time; the next one goes on from there.

Each clip goes through the same steps: read by Kokoro (or taken from
takes/<clip>.wav, a recording of an actor, when there is one), trimmed,
coloured for its speaker (speakers.toml), levelled and written as mono
24 kHz Ogg Vorbis. See VOICE_CREDITS.md for the set-up.
"""
import argparse, collections, fnmatch, json, os, pathlib, subprocess, sys, time, tomllib, zlib

import numpy as np
from scipy import signal

from speech import RATE, Kokoro, trim

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "audio" / "voice"
CLIPS = HERE / "clips.json"
LUFS = -18.0
PEAK = 10 ** (-1.5 / 20)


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
            if not t.strip():
                sys.exit(f"lines.txt: [{who}] {when} has an empty wording")
    twice = {n for n, c in collections.Counter(n for n, _, _ in out).items() if c > 1}
    if twice:
        sys.exit(f"lines.txt: written twice: {', '.join(sorted(twice))}")
    return out


# ---- the recordings there are


def load_clips(lines):
    """{clip name: {"text": what it says, "take": which reading, "score": how
    well check.py understood it}}"""
    clips = json.load(open(CLIPS, encoding="utf-8")) if CLIPS.exists() else {}
    there = {f.stem for f in OUT.glob("*.ogg")}
    # A file put there by hand is taken to say its line.
    text = {n: t for n, _, t in lines}
    return {n: clips.get(n) or {"text": text.get(n, "")} for n in sorted(there)}


def save_clips(clips):
    part = CLIPS.with_suffix(".part")
    rows = (f"{json.dumps(n)}: {json.dumps(c, ensure_ascii=False)}" for n, c in sorted(clips.items()))
    part.write_text("{\n" + ",\n".join(rows) + "\n}\n", encoding="utf-8")
    os.replace(part, CLIPS)


def lock():
    """One run at a time writes clips.json."""
    try:
        import fcntl
    except ImportError:
        return
    lock.held = os.open(HERE, os.O_RDONLY)
    try:
        fcntl.flock(lock.held, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        sys.exit("render.py or check.py is already running")


def mood(cfg, name):
    _, part, when, _ = f"{name}---".split("-")[:4]
    return when if part != "announcer" and when in cfg["mood"] else ""


def plan(cfg, lines, clips):
    """What the lines need: ({old name: new name}, [clips to delete], [clips to read])."""
    sound = lambda name, text: (name.lstrip("_").rsplit("-", 2)[0], mood(cfg, name), text)
    stay = {n for n, _, t in lines if n in clips and clips[n]["text"] == t}
    spare = {}
    for n, c in clips.items():
        if n not in stay:
            spare.setdefault(sound(n, c["text"]), []).append(n)
    moves, read = {}, []
    for n, _, t in lines:
        if n in stay:
            continue
        old = spare.get(sound(n, t))
        if old:
            moves[old.pop(0)] = n
        else:
            read.append(n)
    return moves, [n for left in spare.values() for n in left], read


def tidy(clips, moves, drop):
    """Delete and rename clips. New names are noted before the files get them,
    so that every file is accounted for wherever this is cut short."""
    for n in drop:
        (OUT / f"{n}.ogg").unlink(missing_ok=True)
        clips.pop(n)
    # Aside first ("_<name>"), as a new name may still be another clip's old one.
    mark = "_" * (1 + max((len(a) - len(a.lstrip("_")) for a in moves), default=0))
    for step in ({a: mark + a for a in moves}, {mark + a: b for a, b in moves.items()}):
        clips.update({b: clips[a] for a, b in step.items()})
        save_clips(clips)
        for a, b in step.items():
            os.replace(OUT / f"{a}.ogg", OUT / f"{b}.ogg")
        for a in step:
            clips.pop(a)
    save_clips(clips)


def store(clips, new):
    """Write finished clips, {name: (note, ogg)}. The note goes first: one
    without a file is forgotten by the next run, and the line read again."""
    clips.update({n: note for n, (note, _) in new.items()})
    save_clips(clips)
    part = HERE / "clip.part"
    for n, (_, ogg) in new.items():
        part.write_bytes(ogg)
        os.replace(part, OUT / f"{n}.ogg")


# ---- reading


def speaker(cfg, name):
    """How clip `name` is spoken."""
    faction, part, _, _ = name.split("-")
    s = dict(cfg["speaker"][cfg["cast"][faction][part]])
    s["colour"] = cfg["colour"][s.get("colour") or cfg["link"][part]]
    for k, v in cfg["mood"].get(mood(cfg, name), {}).items():
        s[k] = s.get(k, 1.0) * v
    return s


# Ways to read a line again when a take comes out wrong: after other words, a
# little slower or faster, from another style row.
TAKES = [("All set.", 1.0, 0), ("Copy that.", 1.0, 20), ("All set.", 0.93, 30), ("That's it.", 0.97, 0),
         ("Copy that.", 0.9, 45), ("Wait.", 1.05, 10), ("That's it.", 0.88, 70), ("All set.", 1.08, -5)]


def perform(kokoro, sp, text, take=0):
    pitch = sp.get("pitch", 1.0)
    first, k, row = TAKES[take % len(TAKES)]
    x = kokoro.read(text, sp["voice"], sp.get("british", False), sp.get("speed", 1.0) * k / pitch, row, first)
    if abs(pitch - 1.0) > 0.001:
        x = signal.resample_poly(x, 1000, round(1000 * pitch))
    return x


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


def hush(x, share, rng):
    """Swaps this share of the voice for breath: noise in the shape of the
    mouth, as in a whisper."""
    n, keep = 1024, 40
    _, _, s = signal.stft(x, RATE, nperseg=n, noverlap=n * 3 // 4)
    cep = np.fft.irfft(np.log(np.abs(s) + 1e-7), axis=0)
    cep[keep:-keep + 1] = 0
    shape = np.exp(np.fft.rfft(cep, axis=0).real)
    _, _, air = signal.stft(rng.standard_normal(len(x)), RATE, nperseg=n, noverlap=n * 3 // 4)
    f = np.fft.rfftfreq(n, 1 / RATE)[:, None]
    _, y = signal.istft(air * shape * f / (f + 500), RATE, nperseg=n, noverlap=n * 3 // 4)
    y = np.pad(y, (0, max(0, len(x) - len(y))))[:len(x)]
    y *= np.sqrt((x ** 2).mean() / ((y ** 2).mean() + 1e-12))
    return np.sqrt(1 - share) * x + np.sqrt(share) * y


def colour(x, c, seed):
    rng = np.random.default_rng(seed)
    if "breath" in c:
        x = hush(x, c["breath"], rng)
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


def encode(x, quality="0"):
    pcm = (np.clip(x, -1, 1) * 32767).astype("<i2").tobytes()
    return subprocess.run(["ffmpeg", "-v", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                           "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                           "-c:a", "libvorbis", "-q:a", quality, "-page_duration", "5000000", "-f", "ogg", "-"],
                          input=pcm, stdout=subprocess.PIPE, check=True).stdout


def finish(raw, sp, name):
    """The finished clip, as Ogg Vorbis."""
    c = sp["colour"]
    return encode(level(colour(raw, c, zlib.crc32(name.encode()))) * 10 ** (-c.get("quiet", 0) / 20))


def actor(name):
    path = HERE / "takes" / f"{name}.wav"
    if not path.exists():
        return None
    import soundfile as sf
    x, rate = sf.read(path, always_2d=True)
    return trim(signal.resample_poly(x.mean(1), RATE, rate))


class Progress:
    """How far a run has got: one line that changes, or in a log one now and then."""

    def __init__(self, todo):
        self.todo, self.since, self.last = todo, time.monotonic(), 0.0

    def show(self, done, name):
        now = time.monotonic()
        per = (now - self.since) / max(done, 1)
        left = per * (self.todo - done)
        text = f"{done}/{self.todo}  {per:.1f} s each, {left / 60:.0f} min left  {name}"
        if sys.stderr.isatty():
            print(f"\r{text:<100}", end="" if done < self.todo else "\n", file=sys.stderr, flush=True)
        elif now - self.last > 15 or done >= self.todo:
            print(text, file=sys.stderr, flush=True)
            self.last = now


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("only", nargs="*", help="clip name patterns; everything by default")
    ap.add_argument("--list", action="store_true", help="only list what would be renamed, deleted and read")
    ap.add_argument("--again", action="store_true", help="read lines again that have a clip")
    ap.add_argument("--limit", type=int, default=0, help="stop after this many clips")
    ap.add_argument("--model", default=os.environ.get("KOKORO", HERE / "models" / "kokoro"))
    ap.add_argument("--threads", type=int, default=2)
    args = ap.parse_args()
    cfg = tomllib.load(open(HERE / "speakers.toml", "rb"))
    lines = read_lines()
    text = {n: t for n, _, t in lines}
    if not args.list:
        lock()
        OUT.mkdir(parents=True, exist_ok=True)
    clips = load_clips(lines)
    moves, drop, read = plan(cfg, lines, clips)
    read = set(text if args.again else read)
    if args.only:
        read = {n for n in read if any(fnmatch.fnmatch(n, p) for p in args.only)}
    todo = [l for l in lines if l[0] in read][:args.limit or None]
    if args.list:
        for a, b in moves.items():
            print(f"rename  {a} -> {b}  {text[b]}")
        for n in drop:
            print(f"delete  {n}  {clips[n]['text']}")
        for n, _, t in todo:
            print(f"read    {n}  {t}")
    print(f"{len(lines)} lines: {len(moves)} clips to rename, {len(drop)} to delete, {len(todo)} to read")
    if args.list:
        return
    tidy(clips, moves, drop)
    kokoro, done, progress = None, 0, Progress(len(todo))
    for name, _, line in todo:
        sp, note = speaker(cfg, name), {"text": line}
        raw = actor(name)
        if raw is None:
            kokoro = kokoro or Kokoro(args.model, args.threads)
            # The first reading came out wrong before (check.py): take the same way out.
            take = clips.get(name, {}).get("take", 0)
            if take:
                note["take"] = take
            raw = perform(kokoro, sp, line, take)
        store(clips, {name: (note, finish(raw, sp, name))})
        done += 1
        progress.show(done, name)


if __name__ == "__main__":
    main()
