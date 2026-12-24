# Spoken lines

Everything said in a match: the announcer's news and the units' answers. The words are in `lines.txt`, the voices in `speakers.toml`, the recordings in `audio/voice/`, and what is said when is decided in `rust/desktop/src/voice.rs`. Where the voices come from, their licences and the set-up for recording: [`VOICE_CREDITS.md`](../../VOICE_CREDITS.md).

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

"Every" is the shortest time between two of a kind. With a "+" it grows by half each time, up to five times as long, and shrinks again after a quiet minute or so. "Unseen" news is left out when it happens where the player is looking.

| Key | Spoken when | Every | Wordings |
| --- | --- | --- | --- |
| `start`, `victory`, `defeat` | the match begins and ends | once | 4 each |
| `base_attack` | a new attack on your base, unseen | 20 s | 6 |
| `ally_attack` | a new attack on an ally's base, unseen | 30 s | 3 |
| `in_missile`, `in_bomber`, `in_drones`, `in_airborne`, `in_guns`, `in_hyper` | an enemy strike is on its way | 20 s +, each | 3, `in_hyper` 2 |
| `super_enemy`, `super_ready` | an enemy has built a superweapon; yours is charged | 5 s | 3 each |
| `launch` | you fire your superweapon | 4 s | 4 |
| `building_lost` | a building is destroyed, unseen | 45 s | 5 |
| `unit_lost` | four units lost in 20 s, or one that cost 1,500 or more, unseen | 90 s + | 6 |
| `low_power` | not enough power (not Ashfall, which needs none) | 75 s | 4 |
| `no_funds`, `no_build` | an order is refused: too little money, bad spot | 90 s + | 5, 4 |
| `derrick_taken`, `derrick_lost` | an oil well changes hands (taken: unseen) | 45 s + for all wells and sites | 4 each |
| `site_taken`, `site_lost` | the same for a refinery, port, landmark or tech campus | shared with the wells | 3 each |
| `ready_inf`, `ready_veh`, `ready_air`, `ready_ship` | units are trained, unseen, several as one line | 75 s + for all four | 5, ships 3 |
| `built` | any other building is finished or upgraded, unseen | 40 s + for all `built_*` | 4 |
| `built_power`, `built_depot`, `built_barracks`, `built_factory`, `built_airfield`, `built_tech`, `built_guard` | the same by kind; `built_guard` is any defensive building | as `built` | 3 each |
| `built_super` | your superweapon is built | 5 s | 2 |
| `research` | an upgrade is finished | 45 s + | 5 |
| `promotion` | a unit reaches the second rank or higher, unseen | 120 s + | 4 |
| `upkeep` | the army is too large for its supply | 150 s + | 3 |
| `points_ours`, `points_theirs` | a side reaches 80 and 90 percent of a win on points | | 3 each |
| `hacked` | an enemy hacker or spy balloon works on you | 60 s | 3 |
| `enemy_out` | an enemy player is beaten | | 3 |
| `crate` | a supply drop, unseen | 300 s + | 4 |
| `player_out`, `points`, `over` | `neutral` only, beside `start` and `crate` | | 3 each |
| **Units:** `select` | units are picked that were not picked in the last 40 s | see below | 9 |
| `move` | any order that is not one of the next two | | 8 |
| `attack` | attack, fire at a spot, sabotage | | 8 |
| `work` | builders: build, repair, clear | | 8 |
| `fire` | a unit near the camera loses a third of its health in four seconds | 40 s | 6 |

Ashfall has no `built_power` or `built_airfield`, because it cannot build either.

## How the game chooses

- **Wording:** each situation is a shuffled pack of cards. Every wording is heard once before any comes again, the last one never twice in a row, and the packs carry on from match to match.
- **One voice at a time.** Announcer lines wait in a queue, the most urgent first. A line that has waited too long is dropped. Strikes, `base_attack` and `super_enemy` cut in on whatever is being said.
- **Unit answers** are given at once or not at all: the first order after eight quiet seconds always, then about one in six seconds. In a mixed group the class most of the money is in answers first, then the others take turns.
- **Options:** Announcer (everything, warnings only, off), "Units answer when selected and ordered", and the voice volume.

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
- **A new kind of building:** `built_<kind>` without clips falls back to `built`. **Any other new situation** needs its key in `voice.rs`: `on_event` says when, `rule` how urgent it is and how often it may come.

## Trying it

The clips are built into the program, so build again after a change. From the repository root:

```
FL_PLAY=dustdevil FL_FACTIONS=uk,russia FL_VOICE_LOG=1 cargo run --manifest-path rust/desktop/Cargo.toml --release
```

starts a match as the first nation against a bot and prints every line as it is spoken, with its clip name. To hear one line, open its file in `audio/voice/`.
