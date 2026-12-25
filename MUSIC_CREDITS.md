# Music credits

All music in the game is original to it. Nothing quotes an anthem, a folk tune or another game's score.

## Rendered by `tools/score/`

`audio/music/*.ogg` (the music of the six factions, three pieces each for calm, tension and battle, the menu theme, the victory and defeat stingers) are composed as code in `tools/score/` (one file per faction, and `menu.py`) and rendered by `tools/score/render.py`, with synthesisers and reverbs written for it (`engine.py`), a band with amplifiers, a drum kit, machinery and sequencers (`band.py`), a wall of rhythm guitars and the mastering (`rig.py`) and samples from six libraries, all dedicated to the public domain under CC0 1.0. Credit is not required; it is given gladly.

| Library | Author | Licence | Source | Commit used |
|---|---|---|---|---|
| VSCO 2 Community Edition (North Korea, Ashfall Front, menu, victory and defeat only) | Versilian Studios LLC (Sam Gossner and contributors) | CC0 1.0 | https://github.com/sgossner/VSCO-2-CE | `440300901dfe` |
| Versilian Community Sample Library | Versilian Studios LLC (Sam Gossner and contributors) | CC0 1.0 | https://github.com/sgossner/VCSL | `c1ea7bcc3c73` |
| Electric Guitar FSBS (direct) | FreePats project | CC0 1.0 | https://github.com/freepats/electric-guitar-FSBS-direct | `4c1d54601836` |
| Black And Blue Basses | Karoryfer Samples (D. Smolken) | CC0 1.0 | https://github.com/sfzinstruments/karoryfer.black-and-blue-basses | `6e7d674cdb41` |
| Big Rusty Drums | Karoryfer Samples (D. Smolken), on a kit by Zygmunt Szpaderski | CC0 1.0 | https://github.com/sfzinstruments/karoryfer.big-rusty-drums | `f07ce00df34a` |
| Power Chords Std DI | Carbonthief | CC0, Public Domain | https://files.renoise.com/forum/downloads/Instruments/Carbonthief-Power_Chords_Std_DI/ | as of 2026-12-25 |
| Seven String Guitar | Carbonthief | CC0, Public Domain | https://files.renoise.com/forum/downloads/Instruments/Carbonthief-Seven_String_Guitar/ | as of 2026-12-25 |

From the Versilian Community Sample Library: a rope-tension snare, an anvil and brake drums. From Carbonthief's two guitars: whole power chords, under the palm and ringing, and the single notes of the seven-string, recorded straight from the pickup; the amplifier is made here, and the curve of its loudspeaker was measured against his "Power Chords Std Processed" (CC0), which is not itself in the game. From the FreePats guitar: single strings for scrapes and slides. From Black And Blue Basses: the picked bass. The column of the United States is massed from footsteps the game already uses as sound effects, by Fantozzi and Corsica_S (both CC0, listed in AUDIO_CREDITS.md). From Big Rusty Drums: kick, rimshot, two toms, hi-hat, china and cymbal stack, layered with synthesised bodies and a gated room. The other nations' boots, clapping, pipes and rails, hydraulics, radio static, siren, risers and sequencers, and the Ashfall Front's oil drums, sheet metal, chains and engines (`tools/score/scrap.py`), as well as the shouting machines, horns, hand drums and massed drums in front of the guitars (`tools/score/front.py`), are synthesised or made of the drums above; no singer was recorded and no voice imitated; the static carries no words. The samples themselves are not in this repository.

| Score | Faction | Mode and pulse |
|---|---|---|
| `us-*` | United States | Industrial groove metal in D minor at 108: a column on the road and a dry rimshot in front, tight guitars, a riff off the beat, a tune that climbs a fifth |
| `china-*` | China | Machine metal at 120 on D E G A C, chords and tune in fourths: a sequencer stepping from left to right in front, struck plates, guitars cut up by its gate, bursts of sixteenths counting to seven against the four |
| `ashfall-*` | Ashfall Front | Salvage metal in twelve-eight, limping 3+3+2+2+2: guitars down to A, bottleneck, oil drums, car doors, an old engine |
| `uk-*` | United Kingdom | Dry, quick metal at 126 in G dorian, 3+3+2: an overdriven bass guitar and a rolling side drum in front, guitars that strike and ring, two leads in thirds |
| `russia-*` | Russia | Industrial metal at half time, 92, in B with a flat second: machines that shout like men and an anvil on the third beat in front, the tune struck as a riff by the guitars and a saw bass, great boots, tank engine and tracks |
| `nkorea-*` | North Korea | Industrial metal in E on the tritone: one pulse of even eighths in unison, boots and claps on every beat, siren |

North Korea, the Ashfall Front, the menu theme and the two stingers are for now the recordings of the earlier score (`tools/score/factions.py` and `menu.py` before this version), all at 108, with a new master; their drums also come from VSCO 2 CE. The menu and the stingers are played by the same band, in D: the menu unfolds from a sequenced pulse over sixty bars, victory is the band's last cadence, defeat the machine losing power.

A faction's three pieces have the same bars, key and tempo, so that one can take over from another in the middle of a phrase. The bars are whole numbers of samples at 44.1 kHz; the mixer knows them (`grid` in `rust/desktop/src/audio.rs`).

## Earlier track

`audio/faultline-ambient.ogg` is the project's own, from before this score. It was a WAV and is now Ogg Vorbis at quality 7, otherwise untouched.
