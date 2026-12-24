# Voices

Every spoken line in the game is synthetic. The words are original, written for this game, and are in `tools/voices/lines.txt`. [`tools/voices/README.md`](tools/voices/README.md) says when each is spoken, how often, and how to write or change one. Nobody was recorded and no real person's voice was cloned for it.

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

`en_core_web_sm` goes into the venv: `voices/bin/pip install` the 3.8.0 wheel from the releases of github.com/explosion/spacy-models.

Then, after any change to `lines.txt`:

```
voices/bin/python tools/voices/render.py --list       # what would be renamed, deleted and read
voices/bin/python tools/voices/render.py              # do it; or name patterns: 'uk-*' '*-move-2'
voices/bin/python tools/voices/check.py --retake 6    # listen to the new ones, read the bad ones again
```

`clips.json` notes what every clip says, which reading of the line it is and how well the recogniser understood it. A line whose words have not changed keeps its recording when its number or situation changes: the clip is renamed. It is read again only if it goes to another speaker, or into or out of a mood (`[mood]` in `speakers.toml`, now `attack` and `fire`). Clips whose line is gone are deleted. Both tools can be stopped at any time and go on from there when started again; commit `clips.json` together with `audio/voice/`.

A change to a voice in `speakers.toml` is not noticed by itself: `render.py --again 'uk-tank-*'` reads those clips again.

## Replacing a clip with an actor's reading

Clips are named `<faction>-<announcer or unit class>-<situation>-<number>.ogg`, numbered in the order of the wordings in `lines.txt`. Either:

- put the raw recording in `tools/voices/takes/` as `<clip name>.wav` and run `render.py --again '<clip name>'`, which trims it, gives it the speaker's radio or room colour and matches its level; or
- drop a finished mono Ogg Vorbis file straight into `audio/voice/` under the same name.

Change the words in `lines.txt` and run `render.py` first if the actor says something else: a clip counts as saying what its line said when it was made. The game plays whatever it finds. Record new actors and their licences in the table above.
