# Spoken lines

Everything said in a match: the commander's news, and what the units say. The words are in `lines.txt`, the voices in `speakers.toml`, the recordings in `audio/voice/`, and what is said when is decided in `rust/desktop/src/voice.rs`. Where the voices come from, their licences and the set-up for recording: [`VOICE_CREDITS.md`](../../VOICE_CREDITS.md).

## Who speaks

| Nation (name in the files) | Announcer | How they talk | An order to move |
| --- | --- | --- | --- |
| United States (`coalition`) | a man, headset in an operations room | brisk and confident, contractions | "Hang on, moving." |
| China (`meridian`) | a woman, loudspeaker in a large hall | precise, formal, "we" before "I" | "Taking up the new position." |
| Ashfall Front (`ashfall`) | a woman, cheap handheld radio | improvised, close, quick | "Foot is down." |
| United Kingdom (`uk`) | a woman, good microphone in a quiet room | calm, understated, still clear | "Setting off now." |
| Russia (`russia`) | a man, bunker intercom | blunt, few words, full stops | "Brakes off, rolling." |
| North Korea (`korea`) | a man, horn loudspeakers over a yard | strict, drilled, like a report | "Column, follow." |
| `neutral` | a woman, no radio | plain; only for spectators | |

The units of a nation share four to six speakers. Infantry are heard in the open, vehicles over a radio, pilots through a helmet microphone, ships over a bridge intercom.

## When a line is spoken

There are two kinds of speaker, and they do not wait for each other. The **commander** (`<nation>-announcer`) tells only what has no voice on the field or decides the match. Everything else comes from the **units**, from where they stand.

"Every" is the shortest time between two of a kind. With a "+" it grows by half each time, up to five times as long, and shrinks again after a quiet minute or so. "Unseen" news is left out when it happens where the player is looking.

| Commander | Spoken when | Every |
| --- | --- | --- |
| `start`, `victory`, `defeat` | the match begins and ends | once |
| `base_attack` | a new attack on your base, unseen | 20 s |
| `ally_attack` | a new attack on an ally's base, unseen | 30 s |
| `in_missile`, `in_bomber`, `in_drones`, `in_airborne`, `in_guns`, `in_hyper` | an enemy strike is on its way | 20 s +, each |
| `super_enemy`, `built_super`, `super_ready` | an enemy has built a superweapon; yours is built; yours is charged | 5 s |
| `launch` | you fire your superweapon | 4 s |
| `building_lost` | a building is destroyed, unseen | 45 s |
| `derrick_lost`, `site_lost` | the enemy takes an oil well; a refinery, port, landmark or tech campus | 45 s + for both |
| `low_power` | not enough power (not Ashfall, which needs none) | 75 s |
| `no_funds`, `no_build` | an order is refused: too little money, bad spot | 90 s + |
| `upkeep` | the army is too large for its supply | 150 s + |
| `points_ours`, `points_theirs` | a side reaches 80 and 90 percent of a win on points | 5 s |
| `hacked` | an enemy hacker or spy balloon works on you | 60 s |
| `enemy_out` | an enemy player is beaten | 1 s |
| `player_out`, `points`, `over`, `crate` | `neutral` only, beside `start` | |

| Units | Spoken when | By whom | Every |
| --- | --- | --- | --- |
| `select` | units are picked that were not picked in the last 40 s | whoever answers | 4 s after the last answer |
| `move`, `attack`, `work` | an order: `attack` also for firing at a spot and sabotage, `work` for building, repairing and clearing, `move` for all others | whoever answers | as soon as the last answer is over |
| `lost` | a unit dies (not a drone) | a unit within 25 m, of the same class if there is one | 30 s + |
| `fire` | a unit loses a third of its health in four seconds | itself | 40 s + |
| `taken` | you take an oil well or another site | a unit that took it | 20 s + |
| `built`, or `built_power`, `built_depot`, `built_barracks`, `built_factory`, `built_airfield`, `built_tech`, `built_guard` | a building is finished or upgraded; `built_guard` is any defensive building | the nearest builder at it | 20 s + for all of them |
| `rank` | a unit reaches the second rank or higher | itself | 60 s + |
| `ready` | a unit is trained | itself, where it comes out | 30 s + |
| `low` | a unit has less than a third of its health and has not been hit for six seconds | itself | 60 s + |

The times for units count for each class by itself.

## How the game chooses

- **Wording:** each situation is a shuffled pack of cards. Every wording is heard once before any comes again, the last one never twice in a row, and the packs carry on from match to match. The same words, whoever says them, are not heard twice within a minute if there are others.
- **The commander** says one thing at a time. The lines wait in a queue, the most urgent first, and one that has waited too long is dropped. Strikes, `base_attack` and `super_enemy` cut in on whatever the commander is saying.
- **Who answers:** the unit nearest to the middle of the view, of the classes that make up a fair part of the group by cost. An order cuts "yes?" short.
- **Reports** (everything a unit says that is not an answer) are given into silence only, one in six seconds at most, and within three seconds or not at all. If two come together the one higher up in the table is given. In a fierce fight, when the battle music is on, only `lost` and `fire` are left.
- **Earshot:** a unit is heard from where it stands: panned, quieter and duller with distance, fainter the higher the camera, and it is followed while it speaks. If it is too far off to be made out the line is not said at all, by anyone; the message on screen has to do. That is a little beyond the edge of the screen, and at the farthest zoom just at its sides.
- **Loudness:** the commander is in front, and effects, music and units go down under that voice. Units lower nothing but the music, and that by a tenth. At most two units speak at once.
- **A missing clip** is silence. No nation borrows from another.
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

1. The first two or three words are the news: what and where. "Base under attack." "Barracks ready."
2. Short. `select` at most 4 words, `move`, `attack` and `work` 5, `fire` 6, announcer 9, `start`, `victory` and `defeat` 14. Never one short word alone.
3. No names of the player's own force, no callsigns, no persons. Nobody should ask "who is that?". Say "oil well", not "derrick".
4. No jargon and no riddles. "One is ready": one what? "Missiles are flying": whose?
5. True every time it is heard. A match can end on points with every base standing; some maps have no oil; the `drone` class includes robots on the ground.
6. Plain and short survives the thirtieth time, clever does not. At most one dry line in ten, none in `select`, `built`, `ready_*` or `base_attack`.
7. Within a situation every wording starts with a different word and says it in a different way. No line twice in a nation, and as good as none shared between nations.
8. A few `select` lines in every class should speak to the player: "Where to?", "Show us the plan."
9. The nation shows in rhythm and choice of words, never in mock accents or clichés. No politics, no religion, no real people, nothing from other games or films.
10. For the synthesiser: no digits, symbols or abbreviations, a comma where a breath belongs, "!" only in `fire`.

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
