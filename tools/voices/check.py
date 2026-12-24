#!/usr/bin/env python3
"""Listen to every rendered clip with a speech recogniser and compare what it
heard with lines.txt.

    python3 tools/voices/check.py [pattern ...] [--retake 6]     the clips not heard yet
    python3 tools/voices/check.py --failed --retake 9            another try at the bad ones
    python3 tools/voices/check.py --again                        all of them

A clip passes when the words match, or when they sound the same to within a
phoneme or so ("board" for "bored"). `--retake N` reads a failed line again
up to N ways and keeps the best one. Scores go to clips.json. A run can be
stopped at any time; the next one goes on from there.
"""
import argparse, fnmatch, io, os, pathlib, re, sys, tomllib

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
    ap.add_argument("only", nargs="*", help="clip name patterns; everything by default")
    ap.add_argument("--retake", type=int, default=0, metavar="N")
    ap.add_argument("--failed", action="store_true", help="only clips that failed before")
    ap.add_argument("--again", action="store_true", help="clips heard before as well")
    ap.add_argument("--limit", type=int, default=0, help="stop after this many clips")
    ap.add_argument("--models", type=pathlib.Path, default=pathlib.Path(os.environ.get("VOICE_MODELS", HERE / "models")))
    ap.add_argument("--threads", type=int, default=2)
    args = ap.parse_args()
    cfg = tomllib.load(open(HERE / "speakers.toml", "rb"))
    every = render.read_lines()
    render.lock()
    clips = render.load_clips(every)
    lines = [l for l in every if clips.get(l[0], {}).get("text") == l[2]]
    if len(lines) < len(every):
        print(f"{len(every) - len(lines)} lines have no clip yet: run render.py")
    if args.only:
        lines = [l for l in lines if any(fnmatch.fnmatch(l[0], p) for p in args.only)]
    if args.failed:
        lines = [l for l in lines if clips[l[0]].get("score", 1) < PASS]
    elif not args.again:
        lines = [l for l in lines if "score" not in clips[l[0]]]
    lines = lines[:args.limit or None]
    kokoro, ear, progress = None, Ear(args.models, args.threads), render.Progress(len(lines))
    retaken = 0
    for i, (name, who, text) in enumerate(lines, 1):
        best = ear.listen(sf.read(render.OUT / f"{name}.ogg")[0], text)
        had = clips[name].get("take", 0)
        better = None
        if best[0] < PASS and args.retake and render.actor(name) is None:
            kokoro = kokoro or Kokoro(args.models / "kokoro", args.threads)
            sp = render.speaker(cfg, name)
            near = [t for _, w, t in every if w == who]
            for take in range(1, args.retake + 1):
                if take == had:
                    continue
                ogg = render.finish(render.perform(kokoro, sp, [text], take, near)[0], sp, name)
                got = ear.listen(sf.read(io.BytesIO(ogg))[0], text)
                if got[0] > best[0]:
                    best, better = got, ({"text": text, "take": take}, ogg)
                if got[0] >= PASS:
                    break
        if better:
            render.store(clips, {name: better})
            retaken += 1
        score, heard, _ = best
        clips[name]["score"] = round(score, 3)
        if score < PASS:
            print(f"{name}: {score:.2f} wrote {text!r} heard {heard!r}", flush=True)
        if i % 10 == 0 or i == len(lines):
            render.save_clips(clips)
        progress.show(i, name)
    s = [clips[n]["score"] for n, _, _ in lines]
    print(f"{len(s)} clips: {sum(v >= 1 for v in s)} word for word, {sum(PASS <= v < 1 for v in s)} sound alike, "
          f"{sum(v < PASS for v in s)} failed; {retaken} read again")


if __name__ == "__main__":
    main()
