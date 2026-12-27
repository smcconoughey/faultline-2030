# Tools

Run from the repository root after `npm install`. The browser scripts use Playwright's Chromium and serve three.js from `node_modules`, so they work offline.

- `node tools/build.mjs [entry] [out] [--dev] [--inline-art]`: bundle `src/` into one page. Defaults to `src/main.js` and `index.html` (not committed; the preview scripts below need it).
- `npm test`: headless checks of the old browser simulation (every map runs, same seed replays identically).
- `node tools/simrun.mjs <map> <minutes> [difficulty]`: headless bot match, no browser. Prints credits, unit and building counts, kills and income once a game minute.
- `node tools/play.cjs <map> <seconds[@camera],...> <out> [quality] [human|spectate]`: bot match in headless Chromium with screenshots written to `.shots/`. Camera is `p/<player>/<distance>`, `f/0/<distance>` (follow the fighting) or `x/z/distance/yaw`.
- `node tools/view.cjs units,<faction or id+id>,<spacing>,x,<distance> <out>`: render unit or building models on a plain floor.
- `node tools/fxgallery.cjs <out> [page.html] [quality]`: weapon-effects contact sheet. Stages shooters and targets, fires them through the renderer's sim hooks without stepping the sim, and screenshots each effect at a few moments into `.shots/<out>_<row>_<col>.png`. Pass an older build's page to compare.
- `node tools/mapdump.mjs <map>`: ASCII dump of a map's terrain and blocking grid.
- `python3 tools/fetch_photos.py`: search Wikimedia Commons for public-domain and CC BY photo candidates into `tools/raw/` (rate-limited, slow).
- `python3 tools/pick_photos.py`: crop the chosen candidates into `art/` and rewrite `CREDITS.md`. Set `PHOTO_RAW` to read candidates from a folder other than `tools/raw/`; a slot whose candidate file is not on disk keeps the portrait already in `art/`.
- `python3 tools/portraits.py <map> <factions> "<id>@<x>,<z>" [...]`: photograph units or buildings in the running desktop game for `rust/desktop/assets/portraits/` (the script explains the settings).
- `python3 tools/voices/render.py [pattern]`: render the announcer and unit lines in `tools/voices/lines.txt` that have no clip in `audio/voice/` yet; `tools/voices/check.py` listens to them with a speech recogniser. When each line is spoken and how to change one: [`tools/voices/README.md`](voices/README.md). Set-up and how to use an actor's recordings: `VOICE_CREDITS.md`.
