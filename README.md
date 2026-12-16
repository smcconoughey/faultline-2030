# Faultline 2030

An original 3D modern-warfare RTS that runs in the browser. Skirmish against bots or other players on fourteen maps with three factions fielding real-world hardware: Raptors, Abrams, Apaches, T-90s, Hinds, Grads, Shaheds and more.

## Play
**Online:** the `Deploy to GitHub Pages` workflow publishes the game on every push to `main`. One-time setup: Settings → Pages → Source: GitHub Actions. The site is then at `https://<owner>.github.io/faultline-2030/`.

**Locally:** serve the folder and open http://localhost:8000:

```
python3 -m http.server 8000
```

or `npx http-server -p 8000`. Opening `index.html` straight from disk also works, but browsers block local textures that way, so terrain and models fall back to flat colours. three.js loads from a CDN, so the first load needs a connection.

- **Skirmish** lets you pick the map, each slot's faction, general, team, colour and bot difficulty, plus starting cash, fog of war and graphics quality.
- **Quick Battle** drops you into a random small map.
- **Multiplayer** is peer to peer with no server. The host creates an invite code per guest, each guest sends back a reply code, and the host then sets up the match (remote players, bots and teams in any mix, up to the map's player count). Everyone should use the same browser engine; a checksum warns if games drift apart. A bot takes over for anyone who disconnects.
- **How to Play** lists the controls. Short version: left-drag selects, right-click orders, `A` attack-moves, `` ` `` selects every unit (`Ctrl+A` the army; the row of buttons above the minimap does the same and lists your control groups), `Q W E R T Y` / `Z X C V B N` are the command grid, `F1`–`F6` fire powers, `Ctrl+1..9` sets control groups.

## Native frontend preview

A Rust desktop tactical-client prototype now lives in `rust/desktop/`. On a
machine with the Rust toolchain installed, run `npm run desktop` for a release
build or `npm run desktop:debug` while developing. It currently provides a
native skirmish and multiplayer launch controls plus a 2D tactical command
view backed by the Rust simulation. The Rust multiplayer host supports up to
16 total players, LAN discovery, direct public-address joins, an optional
self-hosted lobby directory and checksum snapshot recovery. Public internet
matches need a reachable forwarded host TCP port. The browser Three.js client
remains the full game while the native frontend is developed.

## What is in it
- **Factions**, each with its own rules and three generals:
  - *Atlantic Coalition*: networked precision. Scouts and drones mark targets so artillery and aircraft hit harder, the airfield comes straight after power, vehicles take field kits (active protection, scout mast, repair), Firebases upgrade to C-RAM, TOW or counter-battery radar, and a Supply Drop Zone brings cargo flights.
  - *Iron Meridian*: industrial mass. Ground units fight harder in formation and near a Command Track, the power grid can be overcharged for faster production at a risk, and you pick Heavy Industry (cheaper, faster builds) or a Cyber Operations Hub (income and EMP specialists).
  - *Ashfall Network*: hidden and cheap. No power grid, tunnels that link the map, buildings that repair themselves, wrecks that turn into veterancy upgrades, roadside charges, decoys and a Black Market.
- **Field repair**: units that have not been hit for 8 seconds slowly repair near their own headquarters, vehicle building or supply depot.
- **Opening forks**: the tech chain is not linear. Several buildings accept any one of two or three prerequisites, so each faction has more than one opening.
- **Researched powers**: each general has three powers and each faction three more (Tomahawk Salvo, Growler Jamming, Supply Airlift; Dongfeng Strike, Conscription Drive, Cyber Heist; Mortar Rain, Scrap Run, Decoy Field). Every power is researched once at a specific building, so strikes arrive only after the base can support them. A general's second and third powers also need command rank, earned by destroying enemy units and buildings and capturing derricks, and the third needs the faction's technology building standing.
- **Commitments**: one doctrine choice per faction commits you to a style.
- **Electronic warfare and point defense**: jammers shorten enemy sight and ground drones, C-RAM and lasers shoot down rockets and drones, stealth units need detectors. A C-RAM Firebase holds eight intercepts and then reloads for 8 seconds, so a salvo bigger than the magazine gets through.
- **Breaking a defended base**: the late game has tools built for it.
  - *Kill chain*: Satellite Scan and Coalition satellite passes mark the buildings they show for 30 seconds. Datalinked fire hits marked buildings harder, and guided rockets and Tomahawks aimed at them cannot be shot down.
  - *Counter-battery*: artillery that fires in range of a radar Firebase, or anywhere on the map while the other side runs a Comms Relay, is shown and marked for 15 seconds, and idle Paladins and HIMARS in range fire back.
  - *SEAD*: Growler Jamming silences air defenses, gun positions, C-RAM and radars for 15 seconds, crashes FPVs and Shaheds and slows Drone Workshops. HARM Strike sends six missiles at whatever is emitting.
  - *Leonidas*: a Coalition microwave escort that burns out every small drone in a cone and gives its position away each time it fires.
  - *Expeditionary C-RAM*: an upgrade that lets Avengers shoot down five rockets or one Scud before a 15 second reload.
  - *Strike missions and Replicator*: autonomous units take a Strike order that goes for power plants, air defenses, radars and marked artillery. Replicator adds bandwidth and gives every HIMARS salvo two Switchblades.
  - *Ashfall*: the Sapper digs a charge in under a building from 30 away, where no point defense can reach it; the Decoy Salvo empties C-RAM magazines before the real one lands; the Car Bomb passes for a supply pickup until it is close; and a building that falls can be rebuilt on its rubble at half price and twice the speed.
  - *Power Marks*: past minute 15, a researched strike or disruption power can be marked up twice for cash and command rank. Each mark recharges it 15% faster, widens jamming and blackouts by 20%, and makes every hit take 5% of the maximum health of base defenses and power plants.
- **Logistics strain**: an army worth more than the supply chain carries ($16,000, plus $3,000 per supply depot and $5,000 for the Coalition's Logistics AI) costs upkeep every second, in three bands shown beside the cash counter. Sitting on a huge army is expensive; using it is not.
- **Strategic points**: optional, on by default. Derricks count 1, refineries 3 and a held strongpoint 2. From minute 12 the side that holds the most fills a meter by its lead every second, and a full meter wins the match. Derrick upgrades at the supply depot raise what they pay by 40%.
- **Autonomous units**: Fury wingmen, the F-35 Lightning, Altius hunters, Robot Wolves and the Jiu Tian drone carrier take a zone and a standing order (Escort, Raid, Hunt, Strike, Swarm, Free hunt, Suppress) instead of direct control. They cost more than crewed units and draw on a bandwidth cap that comes from command buildings, so killing the building idles the robots. They avoid defenses they have seen, chase decoys and stall inside a Jammer Van's field. Meridian buildings can run as a Dark Factory that queues its own units; the Coalition can buy a Logistics AI for its supply chain.
- **F-35 Lightning**: the Coalition's late-game strike fighter (needs a Comms Relay, 2 bandwidth). It hunts air defenses, gun positions and garrisons by itself, map-wide or inside a painted zone: it takes the least-covered site first, fires its two AARGM-ER missiles, flies home to rearm and goes out again, and scouts enemy bases when it knows of no target. It is stealthy: nothing can see or shoot it until it fires (then for 4 seconds) unless a detector, an Avenger's radar or an air-defense battery close by is tracking it.
- **Cyber Specialists** (Meridian): besides shutting things down and siphoning cash, a specialist keeps the link on a building it has shut down and takes it over after 14 seconds (headquarters, air bases and strategic buildings excepted), and enemy units near it occasionally defect. The Deep Cover upgrade at the Cyber Operations Hub ($3,000) turns specialists into spies that stay unseen until they hack a building or turn a unit.
- **Maps**: Dust Devil, Frostline, Breakwater Terminal and Serpent Pass (2 players), Tripoint (3), Crossroads, Kessler Atoll, Whiteout Pass and Slagworks (4), Starfall Basin and Polar Manifold (5), Six Winds (6), Iron Circuit and Twin Fronts (8). Whiteout Pass and Twin Fronts default to teams.
- **Objectives**: oil refineries pay $90 every 2 seconds and take 10 seconds to capture. Strongpoints are sandbagged blockhouses on key ground: they garrison like any civilian building, with the tall-building sight and range bonus and three times a house's hit points. Ground units shoot 15% farther at targets well below them and see 20% farther from high ground.
- **Supply drops**: from 1:15, a crate parachutes onto contested ground about once a minute and shows on the minimap. The first ground unit to reach it opens it for $800, a field promotion for nearby units, a full repair, or an intel sweep that shows the enemy headquarters. Bots send their nearest fighter. Switch it off under Supply drops in the skirmish setup.
- **Career**: every match earns career XP towards a command level and title (Recruit to General of the Army), saved in the browser. There are 14 medals (First Blood, Rampage, Tank Buster, Fortress, Giant Slayer and more), three standing contracts that pay bonus XP (for example "Destroy 25 enemy vehicles" or "Win on Frostline"), win streaks and personal records. The main menu shows your level and contracts; click it for the full service record. Leaving a match early counts as a loss.
- **Battle feedback**: a live score in the top bar, announcements for first blood, multi-kills, medals and finished contracts, and named veterans: a unit promoted in the field gets a callsign, is announced at Elite and Heroic, and is mourned when it falls. The after-action report shows the score, an army-strength graph for every player, the most valuable unit, medals, records and the XP bar filling.
- **Strategic buildings**: each faction has a superweapon (five minutes to charge; the impact area keeps burning afterwards). The Coalition and Meridian can build a launch complex: the rocket goes up 90 seconds after it is finished, and from then on every enemy headquarters is revealed for 3 seconds once a minute. Ashfall builds a Propaganda Tower instead, which unlocks Panic Broadcast: an enemy building shuts down and changes sides 8 seconds later unless its owner sells it first.
- **Power**: Coalition Turbine Plants are cheap and quick, Meridian Power Blocks are big and slow. Each can research a reactor at its technology building that replaces the plant in the build menu with one that gives a third more power for a little more money.
- **Economy**: haulers carry supplies from piles to a depot or the headquarters; rifle infantry capture oil derricks and refineries for steady income.
- **Bots**: easy, medium, hard and brutal. They pick one of three openings, train a second builder inside the first minute and a half, start attacking on their own clock rather than all at once, build a base, defend it, capture derricks, garrison strongpoints and buildings near their base, keep driving lanes between their buildings, use powers, commitments, upgrades and autonomous units, and attack in waves that get bigger and more expensive as the game goes on. They favour tech units more as time passes, pull a beaten wave back to regroup, and send badly damaged vehicles home to repair.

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
