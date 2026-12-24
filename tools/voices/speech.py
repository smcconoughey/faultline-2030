"""Kokoro-82M on onnxruntime: text to 24 kHz speech with the timing of every
phoneme, which the published export does not return by itself."""
import json, os, warnings

import numpy as np

RATE = 24000
FRAME = 600  # samples per duration step


class Kokoro:
    def __init__(self, folder, threads=2):
        import onnx
        import onnxruntime as ort
        warnings.filterwarnings("ignore")
        from misaki import en, espeak

        g = onnx.load(os.path.join(folder, "model.onnx"))
        rounded = next(n.output[0] for n in g.graph.node if n.name == "/encoder/Round")
        g.graph.output.append(onnx.helper.make_tensor_value_info(rounded, onnx.TensorProto.FLOAT, None))
        opt = ort.SessionOptions()
        opt.intra_op_num_threads = threads
        opt.log_severity_level = 3
        # Threads with nothing to do sleep; others may need the cores.
        opt.add_session_config_entry("session.intra_op.allow_spinning", "0")
        # Every script has its own length, so kept buffers only pile up.
        opt.enable_cpu_mem_arena = False
        opt.enable_mem_pattern = False
        self.net = ort.InferenceSession(g.SerializeToString(), opt, providers=["CPUExecutionProvider"])
        self.vocab = json.load(open(os.path.join(folder, "tokenizer.json")))["model"]["vocab"]
        self.folder = folder
        self.voices = {}
        self.g2p = {b: en.G2P(trf=False, british=b, fallback=espeak.EspeakFallback(british=b)) for b in (False, True)}

    def style(self, mix):
        """A voice, or several blended: {"am_onyx": 0.6, "am_michael": 0.4}."""
        key = json.dumps(mix, sort_keys=True)
        if key not in self.voices:
            total = sum(mix.values())
            self.voices[key] = sum(
                w / total * np.fromfile(os.path.join(self.folder, "voices", v + ".bin"), np.float32).reshape(-1, 256)
                for v, w in mix.items())
        return self.voices[key]

    def phonemes(self, text, british):
        p = self.g2p[british](text)[0]
        lost = [c for c in p if c not in self.vocab]
        if lost:
            raise ValueError(f"no phonemes for {text!r}: {p!r}")
        return p

    def read(self, lines, mix, british=False, speed=1.0, row=0):
        """Read `lines` in one breath and cut them apart. Short lines come
        out weak on their own; `row` nudges which style row is used."""
        ids, spans = [0], []
        for t in lines:
            p = self.phonemes(t, british)
            a = len(ids)
            ids += [self.vocab[c] for c in p]
            body = len(p.rstrip(".!?,;: "))
            spans.append((a, a + body, len(ids)))
            ids.append(self.vocab[" "])
        ids[-1] = 0
        style = self.style(mix)
        at = min(max(len(ids) - 2 + row, 1), len(style) - 1)
        wav, dur = self.net.run(None, {
            "input_ids": np.array([ids], np.int64),
            "style": style[at:at + 1],
            "speed": np.array([speed], np.float32)})
        wav = wav.ravel()
        ends = np.concatenate([[0], np.cumsum(np.maximum(dur.ravel(), 1))]) * FRAME
        ends *= len(wav) / ends[-1]
        out, prev = [], 0
        for i, (a, b, c) in enumerate(spans):
            last = i + 1 == len(spans)
            stop = len(wav) if last else quietest(wav, int(ends[b]), int(ends[spans[i + 1][0]]))
            out.append(trim(wav[prev:stop]))
            prev = stop
        return out


def quietest(x, a, b):
    """The middle of the quietest 30 ms between a and b."""
    n = 720
    a = max(a - n // 2, 0)
    if b - a <= n:
        return (a + b) // 2
    e = np.convolve(x[a:b] ** 2, np.ones(n), "valid")
    return a + int(np.argmin(e)) + n // 2


def trim(x, floor=-42.0, before=0.02, after=0.07):
    n = 240
    k = len(x) // n
    if k < 4:
        return x
    e = np.sqrt((x[:k * n].reshape(k, n) ** 2).mean(1)) + 1e-9
    loud = np.flatnonzero(20 * np.log10(e / e.max()) > floor)
    a = max(loud[0] * n - int(before * RATE), 0)
    b = min((loud[-1] + 1) * n + int(after * RATE), len(x))
    return x[a:b]
