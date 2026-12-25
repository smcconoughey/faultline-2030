# Music credits

All music in the game is original to it. Nothing quotes an anthem, a folk tune or another game's score.

## Rendered by `tools/score/`

`audio/music/*.ogg` (the six faction scores in three layers each, the menu theme, the victory and defeat stingers) are composed as code in `tools/score/factions.py` and `tools/score/menu.py` and rendered by `tools/score/render.py`, with synthesisers and reverbs written for it (`tools/score/engine.py`), a band with amplifiers, a drum kit, machinery and sequencers (`tools/score/band.py`) and samples from five libraries, all dedicated to the public domain under CC0 1.0. Credit is not required; it is given gladly.

| Library | Author | Licence | Source | Commit used |
|---|---|---|---|---|
| VSCO 2 Community Edition | Versilian Studios LLC (Sam Gossner and contributors) | CC0 1.0 | https://github.com/sgossner/VSCO-2-CE | `440300901dfe` |
| Versilian Community Sample Library | Versilian Studios LLC (Sam Gossner and contributors) | CC0 1.0 | https://github.com/sgossner/VCSL | `c1ea7bcc3c73` |
| Electric Guitar FSBS (direct) | FreePats project | CC0 1.0 | https://github.com/freepats/electric-guitar-FSBS-direct | `4c1d54601836` |
| Black And Blue Basses | Karoryfer Samples (D. Smolken) | CC0 1.0 | https://github.com/sfzinstruments/karoryfer.black-and-blue-basses | `6e7d674cdb41` |
| Big Rusty Drums | Karoryfer Samples (D. Smolken), on a kit by Zygmunt Szpaderski | CC0 1.0 | https://github.com/sfzinstruments/karoryfer.big-rusty-drums | `f07ce00df34a` |

From VSCO 2 CE: string sections, solo contrabass and violin, horn, trombone, trumpet, tuba, woodwinds, harp and the large ensemble drum. From VCSL: Steinway grand piano, pipe organ, marimba, vibraphone, hand chimes, wine glasses, strumstick, folk harp, and the drums, cymbals, shakers and struck metal. From the FreePats guitar: single strings recorded straight from the pickup; palm mutes, chords, slides, distortion and loudspeaker are made here. From Black And Blue Basses: the picked bass. From Big Rusty Drums: kick, rimshot, two toms, hi-hat, china and cymbal stack, layered with synthesised bodies and a gated room. The marching boots, clapping, pipes and rails, hydraulics, radio static, siren, risers and sequencers are synthesised; the static carries no words. The samples themselves are not in this repository.

| Score | Faction | Mode and pulse |
|---|---|---|
| `us-*` | United States | Industrial metal in D: down-tuned guitars, bass and drum kit, marching boots, steel, sequencers |
| `china-*` | China | Machine metal on D E G A C, chords and tune in fourths: bursts of sixteenths counting to seven against the four, sequenced bass in front of the guitars, motors and a press |
| `ashfall-*` | Ashfall Front | D minor in twelve-eight, frame drum, cajon, struck scrap, cellos |
| `uk-*` | United Kingdom | Dry industrial metal in D dorian, 3+3+2: mid-forward guitars, two leads in thirds, rope drum beside the kit, a diesel engine, an organ far behind |
| `russia-*` | Russia | Industrial metal at half time in B with a flat second: long slides, great boots, drop hammer, press and tank engine |
| `nkorea-*` | North Korea | Industrial metal in E on the tritone: one pulse of even eighths in unison, boots and claps on every beat, siren |

Every piece runs at 108 bpm, 98,000 samples a bar at 44.1 kHz, which is also the grid of the older match themes. The mixer relies on it.

## Earlier tracks

`audio/faultline-ambient.ogg`, `audio/faultline-early-game.ogg`, `audio/faultline-losing.ogg` and `audio/faultline-winning.ogg` are the project's own, from before this score. The ambient bed was a WAV and is now Ogg Vorbis at quality 7, otherwise untouched.
