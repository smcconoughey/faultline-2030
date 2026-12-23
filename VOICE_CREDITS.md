# Voices

Every spoken line in the game is synthetic. The words are original, written for this game, and are in `tools/voices/lines.txt`. Nobody was recorded and no real person's voice was cloned for it.

## Source

| What | Title | Author | Source | Licence |
| --- | --- | --- | --- | --- |
| All of `audio/voice/*.ogg` | Kokoro-82M v1.0, with its stock voices | hexgrad | https://huggingface.co/hexgrad/Kokoro-82M | Apache-2.0 |
| The export used to run it | Kokoro-82M-v1.0-ONNX | onnx-community | https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX | Apache-2.0 |

The model itself is not part of the game or this repository, only the sound it made. Which stock voices speak for whom, often two or three blended, is in `tools/voices/speakers.toml`. Radio, room and level processing is done by `tools/voices/render.py`; no other sound is mixed in.

Used to make and check the clips, and not shipped: misaki (pronunciation, MIT), espeak-ng through espeakng-loader (words misaki does not know, GPL-3.0), spaCy and its `en_core_web_sm` model (MIT), Whisper `base.en` and `small.en` as converted by Systran for faster-whisper (MIT).

## Making them again

```
python3.12 -m venv voices && voices/bin/pip install -r tools/voices/requirements.txt
```

Put these under `tools/voices/models/` (ignored by git), each from its publisher's page on Hugging Face:

- `kokoro/`: `model.onnx` (from `onnx/`), `tokenizer.json` and `voices/*.bin` from `onnx-community/Kokoro-82M-v1.0-ONNX`
- `whisper-base.en/` and `whisper-small.en/`: every file of `Systran/faster-whisper-base.en` and `-small.en`
- `en_core_web_sm`: install the wheel from `spacy/en_core_web_sm` with pip

Then:

```
voices/bin/python tools/voices/render.py              # everything, or name patterns: 'uk-*' '*-move-2'
voices/bin/python tools/voices/check.py --retake 6    # listen to it all, read the bad ones again
```

`retakes.json` records which reading of a line is used where the first came out wrong, so a full render gives the same set again.

## Replacing a clip with an actor's reading

Clips are named `<faction>-<announcer or unit class>-<situation>-<number>.ogg`, numbered in the order of the wordings in `lines.txt`. Either:

- put the raw recording in `tools/voices/takes/` as `<clip name>.wav` and run `render.py '<clip name>'`, which trims it, gives it the speaker's radio or room colour and matches its level; or
- drop a finished mono Ogg Vorbis file straight into `audio/voice/` under the same name.

More wordings can be added with the next number. The game plays whatever it finds. Record new actors and their licences in the table above.
