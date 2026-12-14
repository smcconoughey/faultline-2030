# Faultline 2030

An original 3D modern-warfare RTS that runs in the browser. Skirmish against bots or other players on ten maps with three factions fielding real-world hardware: Raptors, Abrams, Apaches, T-90s, Hinds, Grads, Shaheds and more.

## Play
Open `index.html` in a browser, or serve the folder (`python3 -m http.server`, then http://localhost:8000). three.js loads from a CDN, so the first load needs a connection.

- **Skirmish** lets you pick the map, each slot's faction, general, team, colour and bot difficulty, plus starting cash, fog of war and graphics quality.
- **Quick Battle** drops you into a random small map.
- **Multiplayer** is peer to peer with no server. The host creates an invite code per guest, each guest sends back a reply code, and the host then sets up the match (remote players, bots and teams in any mix, up to the map's player count). Everyone should use the same browser engine; a checksum warns if games drift apart. A bot takes over for anyone who disconnects.
- **How to Play** lists the controls. Short version: left-drag selects, right-click orders, `A` attack-moves, `Q W E R T Y` / `Z X C V B N` are the command grid, `F1`–`F3` fire general powers, `Ctrl+1..9` sets control groups.

## What is in it
- **Factions**: Atlantic Coalition (precision and air power), Iron Meridian (massed armor and artillery), Ashfall Network (cheap, fast, improvised, no power grid). Three generals each, with their own bonuses and powers.
- **Maps**: Dust Devil and Frostline (2 players), Tripoint (3), Crossroads, Kessler Atoll and Whiteout Pass (4), Starfall Basin (5), Six Winds (6), Iron Circuit and Twin Fronts (8). Whiteout Pass and Twin Fronts default to teams.
- **Economy**: haulers carry supplies from piles to a depot or the headquarters; rifle infantry capture oil derricks for a steady trickle.
- **Bots**: easy, medium, hard and brutal. They build a base, defend it, capture derricks, use powers and attack in growing waves.

## Layout
- `index.html`: the built game (generated, do not edit by hand)
- `src/`: the source, as ES modules
  - `sim.js`: deterministic 30 Hz simulation with no rendering code. Every player input goes through `G.cmd(player, command)`, which is what multiplayer replays on every computer.
  - `net.js`: WebRTC data-channel sessions with hand-swapped invite codes; the lockstep turn loop is in `main.js`
  - `ai.js`: bot opponents
  - `data.js`: factions, generals, units, buildings, powers, difficulty
  - `maps.js`: map definitions and terrain generation
  - `render.js`, `fx.js`, `kit.js`, `models_*.js`: renderer, particles and procedural models
  - `ui.js`, `audio.js`, `main.js`, `index.tpl.html`: menus, HUD, sound, main loop, page template
- `art/`: portrait photos (400x300), loaded by the HUD; a rendered cameo is used when one is missing
- `CREDITS.md`: photo sources and licenses
- `tools/`: build and test scripts (see `tools/README.md`)

## Build
```bash
npm install
```
```bash
npm run build
```
`npm run build:single` also embeds the portraits, giving one self-contained file.
