#!/usr/bin/env python3
"""Listen to every rendered clip with a speech recogniser and compare what it
heard with lines.txt.

    python3 tools/voices/check.py [pattern ...] [--retake 6]

A clip passes when the words match, or when they sound the same to within a
phoneme or so ("board" for "bored"). `--retake N` reads a failed line again
up to N ways, keeps the best one and notes it in retakes.json, which render.py
follows from then on. Results go to check.json in the work folder.
"""
import argparse, fnmatch, json, os, pathlib, re, sys, tomllib

import numpy as np
from scipy import signal
import soundfile as sf

import render
from speech import RATE, Kokoro

HERE = pathlib.Path(__file__).resolve().parent
PASS = 0.86


def words(s):
    s = s.lower().replace("’", "'").replace("-", " ")
    for a, b in (("armour", "armor"), ("defence", "defense"), ("fuelled", "fueled"), ("levelled", "leveled"),
                 ("tyres", "tires"), ("defences", "defenses"), ("60", "sixty"), ("20", "twenty"), ("16", "sixteen"),
                 ("9th", "ninth"), ("10", "ten"), ("1", "one"), ("2", "two"), ("3", "three"), ("okay", "ok")):
        s = re.sub(rf"\b{a}\b", b, s)
    return re.sub(r"[^a-z ]", "", s).split()


def distance(a, b):
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        prev, row[0] = row[0], i
        for j, y in enumerate(b, 1):
            prev, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, prev + (x != y))
    return row[-1]


class Ear:
    def __init__(self, folder, threads=2):
        from misaki import en, espeak
        self.folder, self.threads, self.loaded = folder, threads, {}
        self.g2p = en.G2P(trf=False, british=False, fallback=espeak.EspeakFallback(british=False))

    def model(self, size):
        if size not in self.loaded:
            from faster_whisper import WhisperModel
            self.loaded[size] = WhisperModel(str(self.folder / f"whisper-{size}.en"), device="cpu",
                                             compute_type="int8", cpu_threads=self.threads)
        return self.loaded[size]

    def sounds(self, text):
        return re.sub(r"[^a-zA-Zæðŋɑɔəɛɜɡɪɹʃʊʌʒʤʧθᵊᵻɐɒ]", "", self.g2p(" ".join(words(text)))[0] or "")

    def score(self, text, heard):
        if words(text) == words(heard):
            return 1.0
        a, b = self.sounds(text), self.sounds(heard)
        return min(0.999, 1 - distance(a, b) / max(len(a), 1))

    def listen(self, x, text):
        """(score, what was heard, which recogniser). The bigger one has a
        second opinion on whatever the small one did not get."""
        y = signal.resample_poly(np.concatenate([np.zeros(RATE // 3), x, np.zeros(RATE // 2)]), 2, 3).astype(np.float32)
        best = (-1.0, "", "")
        for tag in ("base", "small"):
            seg, _ = self.model(tag).transcribe(y, language="en", beam_size=5, condition_on_previous_text=False)
            heard = " ".join(s.text.strip() for s in seg)
            s = self.score(text, heard)
            if s > best[0]:
                best = (s, heard, tag)
            if s >= 1.0:
                break
        return best


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("only", nargs="*")
    ap.add_argument("--retake", type=int, default=0)
    ap.add_argument("--models", type=pathlib.Path, default=pathlib.Path(os.environ.get("VOICE_MODELS", HERE / "models")))
    ap.add_argument("--report", type=pathlib.Path, default=HERE / "models" / "check.json")
    ap.add_argument("--threads", type=int, default=2)
    ap.add_argument("--new", action="store_true", help="only clips not in the report yet")
    ap.add_argument("--failed", action="store_true", help="only clips that failed last time")
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()
    cfg = tomllib.load(open(HERE / "speakers.toml", "rb"))
    kokoro = None
    ear = Ear(args.models, args.threads)
    lines = [l for l in render.read_lines() if not args.only or any(fnmatch.fnmatch(l[0], p) for p in args.only)]
    every = render.read_lines()
    path = HERE / "retakes.json"
    retakes = json.load(open(path)) if path.exists() else {}
    report = json.load(open(args.report)) if args.report.exists() else {}
    if args.new:
        lines = [l for l in lines if report.get(l[0], {}).get("text") != l[2]]
    if args.failed:
        lines = [l for l in lines if report.get(l[0], {}).get("score", 0) < PASS]
    lines = [l for l in lines if (render.OUT / f"{l[0]}.ogg").exists()][:args.limit or None]
    for i, (name, who, text) in enumerate(lines):
        x, _ = sf.read(render.OUT / f"{name}.ogg")
        s, heard, tag = ear.listen(x, text)
        first = s
        if s < PASS and args.retake and render.actor(name) is None:
            kokoro = kokoro or Kokoro(args.models / "kokoro", args.threads)
            sp = render.speaker(cfg, name)
            near = [t for _, w, t in every if w == who]
            had = retakes.get(name, 0)
            best = (s, heard, tag, had)
            for t in range(1, args.retake + 1):
                if t == had:
                    continue
                render.finish(render.perform(kokoro, sp, [text], t, near)[0], sp, name)
                got = ear.listen(sf.read(render.OUT / f"{name}.ogg")[0], text)
                if got[0] > best[0]:
                    best = (*got, t)
                if got[0] >= PASS:
                    break
            s, heard, tag, t = best
            retakes[name] = t
            if not t:
                retakes.pop(name)
            json.dump(retakes, open(path, "w"), indent=0, sort_keys=True)
            render.main_one(kokoro, cfg, every, name, t)
        report[name] = {"text": text, "heard": heard, "score": round(s, 3), "first": round(first, 3), "by": tag, "secs": round(len(x) / RATE, 2)}
        if s < PASS:
            print(f"{name}: {s:.2f} wrote {text!r} heard {heard!r}", flush=True)
        if i % 50 == 49:
            print(f"-- {i + 1}/{len(lines)}", flush=True)
            json.dump(report, open(args.report, "w"), indent=0)
    json.dump(report, open(args.report, "w"), indent=0)
    r = [report[n] for n, _, _ in lines]
    print(f"{len(r)} clips: {sum(v['score'] >= 1 for v in r)} word for word, "
          f"{sum(PASS <= v['score'] < 1 for v in r)} sound alike, {sum(v['score'] < PASS for v in r)} failed; "
          f"{sum(v['first'] >= PASS for v in r)} passed before retakes this run")


if __name__ == "__main__":
    main()
