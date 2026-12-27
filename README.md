# Faultline 2030

**Faultline 2030 is the RTS where you win by seeing first, striking at range, and holding the ground.**

It is an original modern-warfare RTS with a native desktop client written in Rust. Six nations field real 2030 hardware (Abrams, Challenger 3, Type 96B, T-14 Armata, Apaches, Raptors, Shaheds, Zumwalts and more) across fifteen maps, against bots or other players on your network, and each one is a different answer to that sentence.

## The war

2030. The arms-control treaties lapsed in 2028, and the great powers' spheres now meet along the Faultline: a belt of straits, mountain passes, oil coasts and Arctic ice where nobody will back down and nobody will declare war. Each power sends a named task force to hold what it can, and the Ashfall Front fights all of them for the burned coast it calls home.

The forces, commanders, places and events are fiction. The nations are real, and so is the hardware, in service or announced for 2030. Store and press copy is in [`STORE.md`](STORE.md).

All work merges to `main`, the only long-lived branch. The Rust desktop game is in `rust/`. The game is desktop only. `src/` holds what is left of the original browser version: the desktop catalog, maps, models and textures are exported from that code.

## Download

Test builds are published from every push to `main` on the [desktop-latest release](https://github.com/smcconoughey/faultline-2030/releases/tag/desktop-latest):

| Platform | File | Run |
| --- | --- | --- |
| Windows 10/11 (x64) | [Faultline2030-windows-x64.zip](https://github.com/smcconoughey/faultline-2030/releases/download/desktop-latest/Faultline2030-windows-x64.zip) | Unzip and start `Faultline2030.exe` |
| macOS 11+ (Apple silicon) | [Faultline2030-macos-arm64.zip](https://github.com/smcconoughey/faultline-2030/releases/download/desktop-latest/Faultline2030-macos-arm64.zip) | Unzip and open `Faultline 2030.app` |

Everything (models, maps, textures, photos and sound) is inside the one executable; there is nothing to install.

After that the game updates itself. It looks at this release once when it starts; when a newer build is there the main menu shows **Update available**, and **Install and restart** in that box (also under Options, Updates) downloads the build, checks it against the SHA-256 GitHub publishes, swaps it in and reopens the game. If the game sits somewhere it cannot write to, it downloads the new build and opens the folder instead.

The builds are not signed with a paid certificate, so the operating system warns the first time:

- **Windows:** SmartScreen says "Windows protected your PC" and names an unknown publisher. Choose **More info**, then **Run anyway**.
- **macOS:** the app is only ad-hoc signed. Right-click (or Control-click) the app, choose **Open**, then **Open** again. On macOS 15 and later, if that only offers to move it to the Trash, open **System Settings > Privacy & Security** and click **Open Anyway** under the Faultline message.

Allow the app through the firewall prompt (private networks) if you want to host or join LAN games.

Career progress and options are saved in `%APPDATA%\Faultline2030` on Windows, `~/Library/Application Support/Faultline2030` on macOS and `~/.local/share/Faultline2030` on Linux (`career.json` and `prefs.json`).

## The game

- **Six nations**, each a different answer to the same sentence, with three generals, its own units, powers, doctrine and rules.
  - *United States*, Joint Task Force Lancer. **See first. You win by marking.** Scouts and drones mark targets for artillery and aircraft, everything sees 10% farther, ground units shoot 5% farther, units cost 8% less than list price, the airfield comes early, vehicles take field kits, and Firebases upgrade into C-RAM, TOW or radar posts. Expensive, so every loss hurts.
  - *China*, the PLA Western Expeditionary Group. **Stay together. You win by staying together.** Command Tracks make the formations around them fight harder, vehicles and infantry are cheaper and train 15% faster, air defense reaches 10% farther, shipyards build faster, the grid can be overcharged, and Heavy Industry or a Cyber Operations Hub (pick one) grows the economy.
  - *Ashfall Front* (Jabhat al-Ramad), a militia, drone and missile network dug into the Sabkha Rift, a fictional oil coast where the 2027 refinery fires never went out. **Be everywhere. You win by being everywhere.** No power grid to bomb, tunnels under every town, cheap fighters, Shaheds and FPV drones, buildings that patch themselves, wrecks that become upgrades and buildings rebuilt on their own rubble.
  - *United Kingdom*, UK Strike Group Talisman. **Lose nothing. Every loss is a decision.** Every soldier, vehicle and aircraft arrives a Veteran with 5% more health; Challenger 3, Ajax, Archer, DragonFire, SAS, Typhoon, Type 45 and Storm Shadow.
  - *Russia*, the 9th Expeditionary Corps. **Fires. You win by fires.** Drones find, guns that fire 15% faster strike, cheaper assault infantry take what is left; T-72B3 to T-14, TOS-1A, Krasukha jamming, Lancets and Gerans, Iskander and Oreshnik.
  - *North Korea*, the KPA Expeditionary Corps. **Weight of fire. You win by weight of fire.** Everything costs 15% less and infantry trains faster, but older vehicles are weaker; Koksan guns, KN-25 rockets, Hwasong missiles, tunnels and An-2 night drops.
- **Nineteen maps**: Dust Devil, Frostline, Breakwater Terminal, Serpent Pass and Tidewater Strait (2 players), Tripoint (3), Crossroads, Kessler Atoll, Whiteout Pass and Slagworks (4), Starfall Basin, Polar Manifold and San Francisco (5; San Francisco is at night, with ports, landmarks and tech campuses to capture, desktop only), Falkenjoch (5, desktop only: five Alpine valleys round a snowbound plateau with four ways up, whose airfield, tank works, fortress guns and other strongholds each do something for whoever holds them), Six Winds (6), Iron Circuit, Twin Fronts, Wake Island and Frozen Isles (8).
- **Terrain and high ground**: every map has hills. Firing down hits up to 15% harder and reaches up to 12% farther. From a mountain (more than 6 m above the target) long-range weapons reach farther still, up to about half as far again for snipers and long missiles, while rifles gain almost nothing; artillery and rockets also throw a little farther down from there. Crests block direct fire, climbing is slow and height adds sight. From below nobody sees what stands on top of a mountain: go up the ramp, send aircraft, drones or a scan, or wait for a shot, which shows the shooter for a few seconds. Selected units on a hill show a HIGH GROUND chip.
- **Naval warfare**: every faction builds a naval yard on the coast and trains four ships of its own (US Mark VI, Arleigh Burke, Virginia and Zumwalt; Chinese militia trawler, Type 022, Type 055 and Type 052D; Ashfall Pirate Skiff, Flak Dhow, Drone Boat and Rocket Dhow; British Archer, Type 45, Astute and Type 26; Russian Raptor, Admiral Gorshkov, Improved Kilo and Buyan-M; North Korean Nongo, Chaho, Sang-O and Choe Hyon). Torpedoes and drone boats only hit ships, deck guns shell the shore, yards repair ships at the dock, and Pirate Skiffs board and capture damaged boats. Tidewater Strait is a two-island map built for it, and bots send fleets when both bases share a sea.
- **Trenches and field works**: idle infantry dig in, and a group of six or more digs a trench in stages. Bases dig zigzag trench lines toward the nearest enemy that barracks units man on their own, with a wire belt further out. Engineers lay mines, sandbags, wire and MG nests.
- **Upgrades**: faction upgrades plus two upgrades for every unit. Tier I is bought at the building that makes the unit; tier II also needs tier I and the faction's advanced building. They change stats and add perks such as armour, reactive armour, active protection, detection and self-repair.
- **Powers, doctrines and late game**: each general has three researched powers and each faction three more, with command rank gating the stronger ones. One doctrine commitment per faction, superweapons, point defense and C-RAM magazines, counter-battery radar, SEAD and jamming, kill-chain marking, logistics strain and an optional strategic-points victory.
- **Autonomous units**: Fury wingmen, the F-35 Lightning, Altius hunters, Robot Wolves and the Jiu Tian carrier take a zone and a standing order (Escort, Raid, Hunt, Strike, Swarm) and draw on bandwidth from command buildings.
- **Battlefield**: garrisonable civilian buildings and strongpoints, Humvee and BTR riders, medics who revive, snipers, veterancy with named veterans, supply crates (cash, promotions, repairs, intel, reinforcements, ammunition and bonus Outpost buildings), field repair, haulers and oil derricks.
- **Bots**: Easy, Medium, Hard and Brutal, ported from the browser AI. Hard and Brutal play on the same income and build speed as you; the match option *AI bonus* gives them more of both. Easy and Medium get less. They pick openings, expand, defend, garrison, dig trenches, use powers, upgrades and autonomous units, and attack in growing waves.
- **3D view**: the browser game's models, terrain and textures drawn with wgpu (Direct3D 12 or Vulkan on Windows, Metal on macOS), with shadows, ambient occlusion, bloom, battle effects, fog of war and an x-ray outline for units behind buildings. Buildings can be turned while placing them.
- **Career**: command levels and titles, medals, contracts, records by faction and an after-action report with a battle timeline and MVP.
- **Options and audio**: fullscreen or windowed, interface size, unit size, battle effects, scroll speed and edge scrolling, and master, effects, interface, music and voice volumes (with mute in the background). Each nation has its own announcer (everything, warnings only, or off), and units speak from where they stand on the field, heard only when they are near the view (which can be turned off). Sound is mixed in stereo from recorded effects. The menus have their own theme. In a match each faction has its own score in three layers, calm, tension and battle, which come and go on the bar line as fighting near you or involving your forces rises and falls; a long quiet spell brings in the early game theme for a while. As the end gets close (your buildings lost, how much of the enemy is left, the strategic points meter) the losing or winning theme takes over, and after a short victory or defeat stinger it stays on through the after-action report.

### Menus

The main menu has **Campaign**, **Skirmish** (map, each slot's faction, general, team and difficulty, starting cash, speed, fog of war, supply drops and strategic points), **Quick 1v1** (you against a medium bot on a map from the 1v1 pool), **Multiplayer**, **Replays**, **How to play**, **Service record**, **Options** and **Photo credits**.

### Campaign

Six short missions as Task Force Kestrel, each introducing one system and then demanding it: **First Light** (build a base and capture oil), **The Crest** (take a hill and hold it against a larger force), **Spade and Wire** (dig a trench line, hold it, then break the enemy's), **Eyes Forward** (mark targets for artillery, lose the scouts, finish without them), **Tidewater** (build a fleet and sink theirs) and **Two Fronts** (an army past what its supply chain carries, against two enemies). Finishing a mission opens the next; progress is saved in `campaign.json` beside the career file. The scripts live in `rust/src/campaign.rs`; `cargo run --release --example campaignprobe [mission] [wrong]` plays them with an autopilot.

### Controls

- Left click selects, drag box-selects, double-click selects every unit of that type. Right click moves, attacks, gathers, captures, repairs or sets a rally point.
- Right-drag with units selected aims a formation: press where it should stand, drag the way it should face, release to deploy. Hold Ctrl on release for attack-move.
- Right-drag with nothing selected (or Alt + right-drag), the arrow keys or the screen edge scroll. Middle-drag or `[` `]` rotate, the wheel or `+` `-` zoom toward the cursor.
- `A` attack-move, `G` guard, `S` stop, `` ` `` every unit, `Ctrl+A` whole army, `.` next idle builder, `H` headquarters, `Space` last alert, `Esc` cancel or menu.
- `Q W E R T Y` and `Z X C V B N` are the command grid, `F1`–`F9` fire powers.
- `Ctrl` or `Shift` + `1-9` sets a control group, `1-9` recalls it, twice jumps to it.
- While placing a building: Shift queues it behind the builder's current job (up to four), hold the right button still to turn it.
- `F10` shows frame rate and game speed.

### Replays and observers

- Every match (skirmish, Quick 1v1, LAN or internet, hosting or joining) is recorded and saved when it ends or you leave it. **Replays** on the main menu lists them, newest first, with the map, players, length and winner; **Watch** plays one, **Delete** removes it. Files are `*.flreplay` in the game's data folder (`%APPDATA%\Faultline2030\replays` on Windows); `FL_REPLAY_DIR` points elsewhere.
- A replay is the starting state plus every order in the order it ran, so it rebuilds the match exactly. Checksums taken while recording flag a replay made by a different build (the timeline marks where it starts to differ).
- Replay controls: play/pause (`Space`), back and forward 10 seconds (`,` `.`, Shift for a minute), speed ½× to 16× (`+` `-`), and a timeline you click or drag to jump anywhere, back or forward.
- Observers (replays, all-bot skirmishes, a beaten player who keeps watching, and live observers) get a panel with each player's cash, army value, units, buildings and strategic points. Click a player (or press `1`-`8`) to see only what that player sees, with their fog of war; `0` or **All vision** shows everything.
- **Live observers**: paste a game's invite on the **Multiplayer** screen and press **Watch** instead of Join. Observers can join in the lobby or in the middle of a match, see every player, give no orders, and the match never waits for them (up to 8 per game).

### 1v1 map pool

The public 1v1 pool is Frostline, Serpent Pass, Tidewater Strait, and Slagworks played corner to corner (starts 1 and 3). Pool maps carry a **1v1 pool** tag in Skirmish setup, where **Set up the pool 1v1** fills in the two starts. The list lives in `rust/src/pool.rs`; `cargo run --release --example poolcheck` runs the bot balance lab over it (every pairing of the six nations from both starts) and checks that each match replays identically.

## Multiplayer

Up to 16 players (any mix of humans and bots) over LAN or the internet, with no account and no central server.

- **Host a game** on the **Multiplayer** screen: it opens straight into the lobby, which shows the map with every start on it and a row for each start. The host picks the map there, sets each start to an open seat, an AI (difficulty, faction, general, team) or closed, and sets the cash and rules. The next game you host opens with the same map and seats. Everyone can change their own name (click it and type) and move their own seat to another start by clicking it on the map (the host can move any seat; a computer seat on that start swaps), and guests press **Ready**: **Start match** unlocks once every guest is ready, and leaves out seats nobody took. The lobby shows one **invite** with a **Copy** button, like `FLK7QM2XPAAF8ZUQYNAQFK...`. Guests paste it into **Invite** and press **Join**, whether they are on your network or across the internet. Players on the same network can also click the game in the list (UDP broadcast on port `20301`).
- **Internet games need no setup and no server.** A guest tries every path at once and keeps the first that works:
  - The host's addresses in the invite: its network address, plus the port the game opens on the host's router (UPnP / NAT-PMP / PCP).
  - **Peer-to-peer UDP.** Each side asks public STUN servers (Google, Cloudflare) what address its router shows the internet. They trade those addresses on free public message boards (ntfy.sh, plus the HiveMQ and Mosquitto MQTT brokers, all tried at once). Then both sides send to each other, which opens both routers. IPv6 is used too when both players have it. Board messages go to a topic only invite holders can work out, signed with the join code.
  - The match service's relay, when the host has set one.
- A **match service** (optional) covers the networks peer-to-peer can't cross, such as both players behind strict or carrier NAT. It relays the game and lists public games for **Find public games**. Install one on any Linux server with a public address (a small VPS, or a free one like Oracle Cloud's free tier):
  `curl -fsSL https://raw.githubusercontent.com/smcconoughey/faultline-2030/main/tools/matchservice/install.sh | sudo sh`
  It prints the address to put in **Multiplayer > Internet play > Match service**. Only the host needs to set it, because the invite carries it. Allow UDP and TCP `20302` in the cloud provider's firewall. Run it with `PORT=443` to put the relay on TCP 443 and get through strict office or school firewalls. `menu::BUILT_IN_SERVICE` in the desktop code can make one service the default for everyone.
- On Windows, the Multiplayer screen checks Windows Defender Firewall and offers **Allow in Windows Firewall…** (one admin prompt) when incoming games are blocked. Only LAN and direct connections need it; punched and relayed internet games work without it.
- The host runs the authoritative lockstep simulation. Clients that drop reconnect by themselves and rejoin from a snapshot, a seat left empty for 60 seconds is taken over by a bot on every machine, and a checksum mismatch is repaired with one exact snapshot. Windows and macOS players can play together.
- Join codes stop accidental joins; they are not encryption. Traffic is plain TCP/UDP (a relayed game passes through the match service as is), so only play on networks you trust.

## Build from source

You need stable Rust (edition 2021) via [rustup](https://rustup.rs). From the repository root:

```sh
npm run desktop          # release build and run (same as below)
cargo run --manifest-path rust/desktop/Cargo.toml --release
npm run desktop:debug    # debug build
```

On Linux, install the ALSA headers first (`sudo apt-get install libasound2-dev`). Linux builds work but are not published.

**Steam builds.** Set `FL_STEAM=1` when building the copy that goes into a Steam depot (`FL_STEAM=1 cargo build --manifest-path rust/desktop/Cargo.toml --release`). A Steam copy never checks GitHub for updates or offers to install one, hides the Updates button, and shows "Version x.y.z" (from `rust/desktop/Cargo.toml`) on the main menu. Any copy started by the Steam client (which sets `SteamAppId`) behaves the same way, so a normal build launched from Steam is safe too.

The build embeds the photos in `art/`, rendered portraits in `rust/desktop/assets/portraits/`, textures in `tex/`, sounds in `audio/` and the exported models and maps in `rust/desktop/assets/` (see `rust/desktop/build.rs`). All of these are committed, so a plain `cargo run` needs nothing else.

### Regenerating data and assets

Only needed after changing the JavaScript reference in `src/`. Run from the repository root after `npm install`:

- `npm run catalog:rust` rewrites `rust/data/catalog.json` (factions, generals, units, buildings, powers, upgrades, maps) and the height and blocker grids in `rust/data/terrain/` from `src/data.js` and `src/maps.js`.
- `node tools/export-rust-assets.mjs` rewrites `rust/desktop/assets/models.bin.gz`, `maps/<id>.world.gz`, `maps/<id>.mini` and `tex/*.rgba.gz` using the browser game's own model and map code. It needs Playwright's Chromium for the canvas-painted textures. Do not pipe its output into `head`, which cuts the gzip files short.
- `node tools/portraits.cjs` renders the model portraits used when a unit has no photo. Gen. Hegseth's are press pictures standing in for the alpha: `rust/desktop/assets/portraits/PLACEHOLDERS.md` lists what to replace before release.

Rust-only content lives beside the catalog and is merged when it loads: `rust/data/unit_upgrades.json` (per-unit upgrades), `naval.json` (yards and ships), `logistics.json` (depot haulers), `autonomous.json` (Gen. Hegseth's force) and `bonus.json` (crate Outpost buildings).

## Tests

```sh
cd rust
cargo test --locked                                       # multiplayer sync, saves, replays, maps, networking, core match flow
cargo check --locked --manifest-path desktop/Cargo.toml   # desktop client compiles
```

Tests cover what breaks a match, not prices, damage or unit perks: those change with every balance pass. CI (`.github/workflows/rust.yml`) runs both when a pull request carries the `run-tests` label, or by hand. `.github/workflows/desktop-release.yml` builds the Windows and macOS packages on pull requests and publishes them to `desktop-latest` on pushes to `main`. GitHub Pages serves the browser version from `main`.

Headless tools in `rust/examples/` (run with `cargo run --release --example <name>` from `rust/`):

- `botmatch [map] [level]`: bot against bot for every faction pairing, with the winner.
- `poolcheck [maps] [level] [seeds]`: the balance lab for the 1v1 map pool (Markdown report: wins by start and nation, match length, replays identical). `FL_REPLAYS=<dir>` keeps every match's replay.
- `navalmatch [map] [level] [minutes] [pairing]`: bot matches with a naval report.
- `pace [map] [level] [minutes] [seed] [f0,f1]`: build-order timings, income, army value and milliseconds per tick (`node tools/pace.mjs` prints the same report from the browser sim).
- `pathscan [map] [minutes] [seed]`: how long ground units spend stuck or stacked.
- `netprobe`: LAN round-trip and throughput probe.
- `catalog`: lists the imported content.

## Project layout

- `rust/`: the `faultline-core` crate, a deterministic 30 Hz simulation with no rendering code.
  - `src/sim.rs` and `src/sim/`: the game rules, one module per system (`ai`, `naval`, `fieldworks`, `upgrades`, `elevation`, `vision`, `powers`, `defense`, `motion`, `garrison`, `logistics` and more).
  - `src/lan.rs`, `src/network.rs`: LAN host and client, lockstep frames, snapshots and discovery. `src/matchmaker.rs` (run by `src/bin/matchmaker.rs`) is the match service: directory, rendezvous and relay. `src/traversal.rs` races direct / hole-punched / relayed paths and reads invites, `src/signal.rs` is the no-server path (STUN, public boards, punching), `src/transport.rs` is the reliable UDP stream, `src/portmap.rs` asks the router for a port. `tools/natlab.sh` checks all of it through simulated NATs (`P2P=1` with no match service).
  - `src/data.rs`, `src/terrain.rs`, `src/career.rs`: catalog loading, height and blocker grids, career rules.
  - `data/`: the exported catalog, terrain grids and Rust-only JSON additions.
  - `tests/`: one integration test file per system. `examples/`: the headless tools above.
  - `desktop/`: the `faultline-desktop` client (eframe + wgpu). `main.rs` (app and screens), `menu.rs`, `hud.rs`, `world.rs` (camera and input), `view3d.rs`, `assets3d.rs`, `shader.wgsl` and `blit.wgsl` (3D renderer and post pass), `fx.rs`, `trenches.rs`, `audio.rs`, `soundtrack.rs` (which music a match plays), `prefs.rs`, `career.rs`. `assets/` holds the exported models, maps, textures, portraits, fonts and help text.
- `src/`: the original browser game (JavaScript ES modules), kept as the source of the catalog, maps, models and textures.
- `tools/`: the exporters (`export-rust-catalog.mjs`, `export-rust-assets.mjs`, `portraits.cjs`) and the preview scripts for models and maps (see `tools/README.md`).
- `art/`, `tex/`, `audio/`: unit photos, ground textures, sound effects and music. `CREDITS.md` lists photo sources and licenses, `AUDIO_CREDITS.md` those of the sound effects in `audio/fx/` (built by `tools/sfxbuild.py`), `MUSIC_CREDITS.md` the music's (rendered by `tools/score/`), `VOICE_CREDITS.md` the voices'. [`tools/voices/README.md`](tools/voices/README.md) is the guide to everything spoken in a match: when, how often, and how to change a line.

`rust/README.md` goes deeper into the simulation, data merging and the multiplayer protocol.
