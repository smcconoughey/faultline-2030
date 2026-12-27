"""Kokoro-82M on onnxruntime: text to 24 kHz speech with the timing of every
phoneme, which the published export does not return by itself."""
import json, os, warnings

import numpy as np

RATE = 24000
PAUSE = 10  # duration steps of 25 ms between the words said first and the line
BEFORE, AFTER = int(0.09 * RATE), int(0.16 * RATE)  # samples kept around the line, faded


class Kokoro:
    def __init__(self, folder, threads=2):
        import onnx
        import onnxruntime as ort
        warnings.filterwarnings("ignore")
        from misaki import en, espeak

        g = onnx.load(os.path.join(folder, "model.onnx"))
        # The durations become an output, and "least" an input that can stretch each of them.
        at, node = next((i, n) for i, n in enumerate(g.graph.node) if n.name == "/encoder/Round")
        steps, node.output[0] = node.output[0], "steps_as_read"
        g.graph.node.insert(at + 1, onnx.helper.make_node("Max", ["steps_as_read", "least"], [steps]))
        g.graph.input.append(onnx.helper.make_tensor_value_info("least", onnx.TensorProto.FLOAT, [1, "sequence_length"]))
        g.graph.output.append(onnx.helper.make_tensor_value_info(steps, onnx.TensorProto.FLOAT, None))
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

    def read(self, line, mix, british=False, speed=1.0, row=0, first="All set."):
        """Read `line` after the words `first` and a pause, which are cut away
        again. By itself a short line comes out slow and solemn, and between
        others it runs into them. `row` nudges which style row is used."""
        a, b = (self.phonemes(t, british) for t in (first, line))
        ids = [0] + [self.vocab[c] for c in a + " " + b] + [0]
        start = len(a) + 2
        stop = start + len(b.rstrip(".!?,;: "))
        least = np.zeros((1, len(ids)), np.float32)
        least[0, len(a)] = PAUSE  # the full stop of `first`
        style = self.style(mix)
        at = min(max(len(ids) - 2 + row, 1), len(style) - 1)
        wav, dur = self.net.run(None, {
            "input_ids": np.array([ids], np.int64),
            "style": style[at:at + 1],
            "speed": np.array([speed], np.float32),
            "least": least})
        wav = wav.ravel()
        ends = np.concatenate([[0], np.cumsum(np.maximum(dur.ravel(), 1))])
        ends *= len(wav) / ends[-1]
        # Some voices hum in the pause and breathe after the last word, so the
        # phonemes say where to cut, not the level.
        x = wav[max(int(ends[start]) - BEFORE, 0):int(ends[stop]) + AFTER].copy()
        n, m = BEFORE * 2 // 3, min(AFTER * 3 // 4, len(x) // 3)
        x[:n] *= np.linspace(0, 1, n) ** 2
        x[-m:] *= np.linspace(1, 0, m) ** 2
        return trim(x)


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
