# Spoken lines

Everything said in a match: the commander's news, and what the units say. The words are in `lines.txt`, the voices in `speakers.toml`, the recordings in `audio/voice/`, and what is said when is decided in `rust/desktop/src/voice.rs`. Where the voices come from, their licences and the set-up for recording: [`VOICE_CREDITS.md`](../../VOICE_CREDITS.md).

## Who speaks

| Nation (name in the files) | Commander | How its people talk | An order to move |
| --- | --- | --- | --- |
| United States (`coalition`) | a man, headset in an operations room | relaxed and clipped, contractions | "Heading out." |
| China (`meridian`) | a woman, loudspeaker in a large hall | exact, collective, "we" before "I" | "Advancing together." |
| Ashfall Front (`ashfall`) | a woman, cheap handheld radio | hurried, close to the ground, no ranks | "Foot is down." |
| United Kingdom (`uk`) | a woman, good microphone in a quiet room | understated and dry | "Off we go." |
| Russia (`russia`) | a man, bunker intercom | blunt, short whole sentences | "Good. We walk." |
| North Korea (`korea`) | a man, horn loudspeakers over a yard | drilled and formal, reports and commands | "Column, follow." |
| `neutral` | a woman, no radio | plain; only for spectators | |

The units of a nation share four to six speakers. Three units of the special operations general have a class and a voice to themselves (`class` in `voice.rs`): Delta Force (`delta`), calm and almost bored, the Navy SEALs (`seal`), hushed and close to the microphone, and the Little Bird (`littlebird`), quick and dry through a helmet radio. Infantry are heard in the open, vehicles over a radio, pilots through a helmet microphone, ships over a bridge intercom.

## When a line is spoken

There are two kinds of speaker, and they do not wait for each other. The **commander** (`<nation>-announcer`) tells only what has no voice on the field or decides the match. Everything else comes from the **units**, from where they stand.

"Every" is the shortest time between two of a kind. With a "+" it grows by half each time, up to five times as long, and shrinks again after a quiet minute or so. "Unseen" news is left out when it happens where the player is looking.

| Commander | Spoken when | Every | Wordings |
| --- | --- | --- | --- |
| `start`, `victory`, `defeat` | the match begins and ends | once | 4 each |
| `base_attack` | a new attack on your base, unseen | 20 s | 5, United States 7 |
| `ally_attack` | a new attack on an ally's base, unseen | 30 s | 3 |
| `in_missile`, `in_bomber`, `in_drones`, `in_airborne`, `in_raid`, `in_guns`, `in_hyper` | an enemy strike is on its way | 20 s +, each | 3 each |
| `raided`, `raid_taken`, `raid_locked` | a night raid on you: raiders at your headquarters; they have your commander; your powers are locked | 5 to 20 s | 3 each |
| `raid_hold`, `raid_got`, `raid_paid`, `raid_back`, `raid_home`, `raid_lost` | your own night raid (United States only) | 5 to 20 s | 3 each |
| `super_enemy`, `built_super`, `super_ready` | an enemy has built a superweapon; yours is built; yours is charged | 5 s | 3 each |
| `launch` | you fire your superweapon | 4 s | 3 |
| `building_lost` | a building is destroyed, unseen | 45 s | 4 |
| `derrick_lost`, `site_lost` | the enemy takes an oil well; a refinery, port, landmark or tech campus | 45 s + for both | 3 each |
| `low_power` | not enough power (not Ashfall, which needs none) | 75 s | 4 |
| `no_funds`, `no_build` | an order is refused: too little money, bad spot | 90 s + | 4 each, United States 5 for money |
| `upkeep` | the army is too large for its supply | 150 s + | 3 |
| `points_ours`, `points_theirs` | a side reaches 80 and 90 percent of a win on points | 5 s | 3 each |
| `hacked` | an enemy hacker or spy balloon works on you | 60 s | 3 |
| `enemy_out` | an enemy player is beaten | 1 s | 3 |
| `player_out`, `points`, `over`, `crate` | `neutral` only, beside `start` | | 3 each |

| Units | Spoken when | By whom | Every | Wordings |
| --- | --- | --- | --- | --- |
| `select` | units are picked that were not picked in the last 40 s | whoever answers | 4 s after the last answer | 8, `tank` and `inf` 16 |
| `move`, `attack`, `work` | an order: `attack` also for firing at a spot and sabotage, `work` for building, repairing and clearing, `move` for all others | whoever answers | 4 s after the last answer, from one `move` to the next 15 s; the first order to a selection at once, and the first `attack` or `work` after a `move`; no `move` within 3 s of an answer to `select`. Capturing has the words of `move`, but not its 3 and 15 s | 8 to 36, the more the oftener a nation hears them |
| `lost` | a unit dies (not a drone) | a unit within 25 m, of the same class if there is one | 30 s + | 4, `inf` 5 |
| `fire` | a unit loses a third of its health in four seconds | itself | 40 s + | 4 |
| `charge` | a charge is set, and they walk away from it | the SEAL who set it | 8 s + | 8 |
| `taken` | you take an oil well or another site | a unit that took it | 20 s + | 4 |
| `built`, or `built_power`, `built_depot`, `built_barracks`, `built_factory`, `built_airfield`, `built_tech`, `built_guard` | a building is finished or upgraded; `built_guard` is any defensive building | the nearest builder at it | 20 s + for all of them | 6, by kind 4 each |
| `rank` | a unit reaches the second rank or higher | itself | 60 s + | 4 |
| `ready` | a unit is trained | itself, where it comes out | 30 s + | 4 or 5 |
| `low` | a unit has less than a third of its health and has not been hit for six seconds | itself | 60 s + | 4 |

The times for units count for each class by itself. Every class has every key, except:

- `work` and `built`: only `eng`. Ashfall has no `built_power` and `built_airfield`, because it cannot build either.
- `attack`: not `eng`, whose builders are unarmed, but in the United States and the United Kingdom, where some are.
- `taken`: only classes with somebody on foot: `inf` and `sniper`, `eng` where it walks (not China and Russia), `arty` in Ashfall and North Korea, `drone`, `delta` and `seal` in the United States.
- `charge`: only `seal`.

## How the game chooses

- **Wording:** each situation is a shuffled pack of cards. Every wording is heard once before any comes again, the last one never twice in a row, and the packs carry on from match to match. The same words, whoever says them, are not heard twice within a minute if there are others.
- **The commander** says one thing at a time. The lines wait in a queue, the most urgent first, and one that has waited too long is dropped. Strikes, `base_attack` and `super_enemy` cut in on whatever the commander is saying.
- **Who answers:** the unit nearest to the middle of the view, of the classes that make up a fair part of the group by cost. An order cuts "yes?" short. Units that have just answered to being picked move off without another word; after that the first order is always answered. Quick clicks one after another get one answer. A `move` that is taken without a word gets a faint click of the radio.
- **Reports** (everything a unit says that is not an answer) are given into silence only, one in six seconds at most, and within three seconds or not at all. If two come together the one higher up in the table is given. In a fierce fight, when the battle music is on, only `lost` and `fire` are left.
- **Earshot:** a unit is heard from where it stands: panned, quieter and duller with distance, fainter the higher the camera, and it is followed while it speaks. If it is too far off to be made out the line is not said at all, by anyone; the message on screen has to do. That is a little beyond the edge of the screen, and at the farthest zoom just at its sides.
- **Loudness:** the commander is in front, and effects, music and units go down under that voice. Units lower nothing but the music, and that by a tenth. At most two units speak at once.
- **A missing clip** is silence. No nation borrows from another, but France, the joke nation without voices, which gets the United States commander.
- **Options:** Announcer (everything, warnings only, off), "Units speak", which turns off all of it, and the voice volume for both.

How loud a unit is, in dB below the commander and below a rifle shot at the same place (loudest tenth of a second), measured from the clips and the mixer's sums at the default volumes:

| Camera distance | Middle of the view | Side edge of a 16:9 screen |
| --- | --- | --- |
| 40 m | 6, 4 | 11, 5 |
| 80 m | 9, 7 | 15, 8 |
| 105 m (at the start) | 12, 9 | 18, 11 |
| 120 m | 14, 10 | 21, 12 |
| 190 m (farthest) | 20, 14 | 27, 14 |

## How to write a line

A player hears these lines thousands of times.

1. **A unit says one to three words, four only now and then**: never more, and 2.6 on average at most. **The commander says two to four, five at the very most**; `start`, `victory` and `defeat` six. Commander 3 to 7 wordings for each key; units 8 to 36 for `select`, `move` and `attack`, the more the oftener they are heard, 4 to 6 for the others.
2. Say it aloud a hundred times in a row. If it annoys, cut it. Plain survives, clever does not. At most one dry line in ten, none in `base_attack`.
3. The commander's first words are the news: what and where. "Base under attack." "Oil well lost." It must be clear whose: "Enemy missiles.", "Our swarm is away."
4. No names of the player's own force, no callsigns, no persons. Nobody should ask "who is that?". Say "oil well", not "derrick".
5. No riddles, and no jargon that hides what is meant.
6. True every time it is heard. Whoever died may have been a soldier, a tank or a ship, so `lost` does not say which. Some maps have no oil. The class `drone` includes robots on the ground, `heli` a balloon and an airship, `ship` submarines, and `arty` mortars carried on foot.
7. Within a situation every wording starts with a different word. No line twice in a nation, and few shared between nations.
8. A few `select` lines in every class should speak to the player: "Where to?", "Tell us where."
9. The nation shows in rhythm and choice of words, never in mock accents, broken English or clichés. No politics, no religion, no real people, nothing from other games or films.
10. For the synthesiser: no digits, symbols or abbreviations, a comma where a breath belongs, "!" only in `fire`. No words that are read in two ways, such as "lead", "live", "wind" or "wound".

## Changing lines

- **Change or add one:** edit `lines.txt`; wordings are separated by `|`. Any number is fine, the game plays what it finds.
- **Record:** `render.py --list` shows what would be done, `render.py` does it, `check.py --retake 6` listens to the result and reads bad ones again. A line whose words stay the same keeps its recording, even under another number. The set-up (once) is in `VOICE_CREDITS.md`.
- **Commit** `lines.txt`, `clips.json` and `audio/voice/` together.
- **An actor instead:** put the raw recording in `takes/<clip name>.wav` and run `render.py --again '<clip name>'`, or drop a finished mono Ogg Vorbis file into `audio/voice/`. A clip is called `<nation>-<announcer or class>-<key>-<number>`, for example `uk-tank-move-3`, the third wording in that row of `lines.txt`.
- **A new kind of building:** `built_<kind>` without clips falls back to `built`. **Any other new situation** needs its key in `voice.rs`. For the commander `on_event` says when, `rule` how urgent it is and how often it may come; for units `field` and `told_by_units` do.

## Trying it

The clips are built into the program, so build again after a change. From the repository root:

```
FL_PLAY=dustdevil FL_FACTIONS=uk,russia FL_VOICE_LOG=1 cargo run --manifest-path rust/desktop/Cargo.toml --release
```

starts a match as the first nation against a bot and prints every line as it is spoken, with its clip name, and for a unit how much of its voice comes through (1 right in front of the camera). To hear one line, open its file in `audio/voice/`.
