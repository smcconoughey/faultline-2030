# Faultline 2030 Rust rewrite

This crate is the simulation behind the Faultline 2030 desktop game: every
game rule, the bots and LAN multiplayer, with no rendering code. The desktop
client in `desktop/` draws it. The JavaScript game in `src/` is the
behavioral reference the port is checked against, and the catalog, maps and
3D assets are exported from it. The repository's root `README.md` covers
downloads, features and building the game.

## Imported game catalog

`data/catalog.json` is generated from `src/data.js` and `src/maps.js`. It
contains the authored definitions for six nations (United States, China,
Ashfall Front, United Kingdom, Russia, North Korea), eighteen generals, 136 units,
118 buildings, upgrades, powers, five biomes and all 15 map layouts.
Each faction also carries `force` (the named task force it sends) and
`answer` (its answer to the game's one sentence, `cat::PITCH` in the desktop),
shown on the setup screen and in the opening briefing.
Gen. Hegseth, a fourth American general with his own roster, orders and
buildings, comes from `data/autonomous.json`; roster lookups go through
`Game::force`, which is the faction's own entry for every other general.
`data::add_france` adds a hidden seventh: France, which surrenders at once
(`Faction::surrenders`, `GameEvent::Surrendered`) and counts as a loss. It is
not on the faction lists; typing "france" on a menu screen reveals it
(`cat::pickable`).
Faction rules are data: `traits` (kits, logi, dark, grid, rubble, scrap,
drones, droneshop) switch the older faction mechanics on, `mods` scale cost,
time, health and so on like a general's, and doctrine options carry `fx`. Rust exposes
lookups through `GameCatalog`, expands map symmetry into starting/objective
coordinates, and maps a catalog unit's base stats and first weapon into
`UnitSpec`. The combat resolver reads the original weapon-versus-armor damage
matrix. The exporter also runs the original seeded map builder and embeds each
map's exact f32 height grid and blocker grid; Rust uses these at runtime for
height queries, building placement and ground pathfinding.

After changing source data, regenerate the embedded snapshot from the repository
root:

```sh
npm run catalog:rust
```

## Unit upgrades and tech additions (Rust only)

`data/unit_upgrades.json` is merged into the catalog when it loads
(`data::merge_tech`). It holds two upgrades for every unit (`uu_<unit>_1`,
`uu_<unit>_2`), a few extra faction-wide upgrades, and `needs` chains for
existing ones. Tier I is bought at the building that makes the unit; tier II
also needs tier I and the faction's advanced building (Joint Ops Center,
Design Bureau, Black Market). Costs scale with the unit's cost unless given.
Besides stat multipliers (`hp`, `dmg`, `range`, `sight`, `speed`, `rof`,
`splash`, `vsInf`, `vsHeavy`, `vsBld`, `ammo`), upgrades can grant perks:
`armor`, `bullet`, `blast` (damage taken), `heal`, `det`, `cap`, `era`, `aps`
and `regen` (see `src/sim/upgrades.rs`). The JavaScript game does not use it.

## Simulation implemented so far

- Fixed 30 Hz simulation and seeded Mulberry32 random-number generator
- Integer coordinates with fractional movement accumulation
- Owner-validated move, attack, attack-move, guard, stop and spawn commands
- Map initialization with neutral derrick/refinery objectives
- Infantry capture orders and source-tuned capture times/income
- Faction headquarters and builder startup on authored maps
- Builder construction with authored costs/times, role prerequisites and
  footprint overlap checks
- Faction-validated production queues, authored build times, cancellation and
  queue refunds on building destruction
- Authored map supply piles, faction hauler capacities, load/unload timings,
  HQ and logistics depot delivery, and carried-resource credits
- Embedded height/blocker grids for all authored maps, with terrain sampling,
  obstacle-aware building placement and deterministic eight-way A* movement
- Authored primary and secondary weapons, anti-air/ground flags, burst damage,
  splash, minimum range, class bonuses, direct fire rules, EMP and burn effects
- Completed-building power generation/consumption, low-power state and idle
  powered defensive structures
- Initial special powers for field repair, airlift, scrap income, recon pulses,
  blackout, jamming and thermobaric damage
- Computer opponent ported from `src/ai.js` (`src/sim/ai.rs`): faction build
  orders, base layout search, depots by supply, builders and haulers, weighted
  army production, attack waves with retreat, base defence and derrick capture,
  plus powers, doctrines, upgrades, kits, garrisons, field works, trench
  lines, autonomous units and fleets, matching `src/ai.js`.
- Idle, attack-moving and guarding units pick up targets on their own and
  return to their order afterwards
- Fog of war per team (`src/sim/vision.rs`): 4-unit vision cells refreshed
  every 8 ticks, height sight bonus, explored memory; units only acquire
  visible targets and buildings need explored ground. `Game::set_fog(false)`
  turns it off. Jamming, stealth, detectors and timed reveals are included.
- Unit abilities that change combat and visibility (`src/sim/abilities.rs`):
  entrenching, last stand, hull down, evasion, reactive armour, Raider bonus
  damage, medic/engineer/BREM healing, and concealment for stealth,
  infiltrator, ghillie and camo units with detectors
- Match victory rules: a player with no builder, headquarters or production is
  defeated; the match ends when one team is left
- Transport-independent ordered lockstep command frames
- Versioned LAN backend with UDP session discovery and TCP command
  relay, deterministic lobby replay, ready/start barrier, keepalives on their
  own I/O threads, automatic reconnects from a state snapshot, computer
  takeover of abandoned seats and exact checksum recovery
- Naval warfare (Rust only, `data/naval.json` merged at load by
  `data::merge_naval`, rules in `src/sim/naval.rs`): every faction builds a
  naval yard on the coast (its pier must reach the sea) and trains four
  ships of its own (US Mark VI, Arleigh Burke, Virginia and Zumwalt;
  Chinese maritime militia trawler, Type 022, Type 055 and Type 052D;
  Ashfall Pirate Skiff, Flak Dhow, Drone Boat and Rocket Dhow, plus
  four each for the UK, Russia and North Korea). Ships path
  over connected water (A* with a shore penalty), ground units never enter
  it. Torpedoes and drone boats (`w.sea`) only hit ships, `w.ship` is an
  anti-ship damage bonus, ships with `w2` fire deck guns at shore targets,
  yards repair ships at their dock, militia trawlers swarm, and Pirate
  Skiffs board and capture damaged boats (ships under 50%, never
  submarines; a ship can't shoot a skiff alongside, its escorts can).
  Bots build a yard when both bases reach the same sea and send fleets.
  The two-island map Tidewater Strait (`tidewater`) is built for it.
  `cargo run --release --example navalmatch [map] [level] [minutes]
  [pairing]` plays bot matches with a naval report.
- Portable career levels, titles, match grades, XP and basic records
- State fingerprint includes unit stats, orders, cargo and fractional motion

Systems added since the first port, one module each under `src/sim/`:
veterancy, rally points, selling and supply crates (`field.rs`), doctrines
and field kits (`doctrine.rs`), field works and trench lines with wire belts
(`fieldworks.rs`), logistics strain and strategic points (`economy.rs`),
autonomous missions and bandwidth (`autonomy.rs`), transports and riders
(`cargo.rs`), garrisons and civilian buildings (`garrison.rs`, `civ.rs`),
medic revives and rubble rebuilds (`losses.rs`), point defense, C-RAM and
counter-battery (`defense.rs`), artillery rounds in flight (`rounds.rs`),
wrecks and salvage (`scrap.rs`), painting, jamming, smoke and power marks
(`tactics.rs`, `weapons.rs`, `tow.rs`), formations and steering
(`motion.rs`), fixed-wing flight (`aircraft.rs`), high ground
(`elevation.rs`), turnable building footprints (`footprint.rs`), per-unit
upgrades (`upgrades.rs`), crate bonus buildings (`bonus.rs`), depot haulers
(`logistics.rs`) and naval warfare (`naval.rs`). Each has an integration test
in `tests/`.

Lockstep is the deterministic command layer; the native LAN path below
supports up to 16 seats. The browser's WebRTC signaling is not ported, and
the Rust state fingerprint differs from JavaScript `G.hash()`, so the two
builds cannot play each other.

Run `cargo run --release --example botmatch [map] [level]` to play bot
against bot for every faction pairing and print who won.

Run `cargo run --release --example pace [map] [level] [minutes] [seed] [f0,f1]`
for a pace report of one bot match (build order times, second builder, first
attack, rank, income, hauler trips, army value and milliseconds per tick);
`node tools/pace.mjs` prints the same report from the browser sim so the two
can be compared. `cargo run --release --example strainprobe [map] [level]
[minutes] [seeds]` prints each nation's army value against its supply limit
minute by minute and when logistics strain first bites. `cargo run --release --example pathscan [map] [minutes]
[seed] [f0,f1,..]` reports how much time ground units spend stuck, under a
roof, on blocked ground or stacked. In the desktop app F10 shows frame rate
and how fast the game clock runs against the wall clock (`FL_PERF=<file>`
also logs it).

Run `cargo run --example catalog` to list imported content and expanded map
starts/objectives, then see a skirmish build a barracks and train a Raider.

## Build

```sh
cd rust
cargo check
```

Toolchain: stable Rust, edition 2021.

## Desktop client

`desktop/` is the game's desktop client, built on this crate with eframe and
wgpu (the high performance adapter; Direct3D 12, Vulkan or OpenGL on Windows,
Metal on macOS). Start it with:

```sh
cargo run --manifest-path desktop/Cargo.toml --release
```

It draws the browser game's 3D models, terrain, water and scenery with
shadows, a post pass (ambient occlusion, bloom, grading), battle effects, fog
of war and an x-ray outline for units behind buildings, and has the full
menus, HUD, career and after-action report, an options screen and mixed
stereo sound. Photos, portraits, textures, sounds, models and maps are
embedded in the binary by `desktop/build.rs`. The simulation advances at a
fixed 30 Hz while the UI renders independently; when it hosts a LAN game a
separate thread keeps the match ticking even if the window stalls. Options
has a Graphics High/Low switch (Low skips ambient occlusion and bloom), and if
the game did not exit cleanly last time it starts in Low and says so. Career,
options and LAN settings are saved atomically with a `.bak` copy, so a crash
mid-save cannot wipe them. CI publishes Windows and
macOS builds to the `desktop-latest` release.

Development hooks are read from environment variables in `desktop/src/main.rs`,
for example `FL_OBSERVE=<map>` (watch bots play), `FL_PLAY=<map>` (you
against a bot), `FL_SKIP=<seconds>`, `FL_CAM=x,z,dist[,yaw]`
(`FL_CAM=<id>,dist,yaw,tilt,height` for a portrait, see `tools/portraits.py`),
`FL_SHOW=<ids>` (unit parade), `FL_NOFOG=1` and `FL_LAN_HOST=<map>` (opens
a LAN lobby with you and one LAN seat).

## Multiplayer on LAN and the internet

Run the desktop client on each computer. The host selects a map and player
count, then shares the invite code. Other players pick the session from the
list of games found on the network, or enter the host's IP/DNS address (add `:port` if it is not the default
`20300`) with the invite code. Discovery uses UDP broadcast on port
`20301`; direct address joining works when broadcast is blocked. Allow the app
through the operating system's private-network firewall prompt. No router port
forwarding is needed for computers on the same reachable LAN.

The host sets up seats on the normal setup screen (seats marked "LAN player"
are filled by people who join, the rest are computer opponents), then presses
"Open LAN game". A lobby window shows every seat: each player picks their own
faction and general there, the host sets teams and the computer seats'
factions, and the host presses "Start match" once everyone is in. The lobby
supports up to 16 total players. Maps with fewer authored starts get
additional deterministic positions distributed across walkable terrain.

The host owns the authoritative simulation. TCP carries versioned newline JSON
commands and state checksums; UDP is limited to lobby discovery. Every
connection is pumped by its own reader and writer threads with Nagle's
algorithm off, batched writes and a 1-second keepalive, so a host that is
minimized, dragging its window or loading does not drop its players (and
the match goes on). The host waits for every remote seat to replay the lobby
and confirm its initial checksum (a client whose game data differs from the
host's is refused at join with a clear message), then begins the shared
fixed-tick simulation.

Fault recovery:

- A client that loses its connection reconnects by itself every 1.5 seconds
  for up to 55 seconds, with its seat's resume token. The host pauses the
  match meanwhile and sends the returning player a snapshot of the current
  state, not a replay from tick 0, so rejoining late in a match takes about a
  second.
- A seat whose player is gone for 60 seconds, or who quits the match, is
  played by a computer opponent from the same tick on every peer, and the match
  resumes. Defeated players who drop out are not waited for.
- A checksum mismatch makes the client ask for an authoritative snapshot
  (up to 24 MiB, compressed, sent in 8 KiB chunks). Snapshots restore the state exactly
  (`serde_json` `float_roundtrip`), so one transfer fixes a desync. Only the
  player who asked waits for it; the others see a short "syncing player"
  pause. A seat that asks more than 6 times a minute is dropped and handed to
  a computer opponent, so one client cannot hold the match.
- The host's ticks run on a thread of their own at 30 Hz, whatever its window
  is doing. A guest stays as many ticks behind (8 at most) as its line has
  lately been late, and catches up a quarter faster rather than in a jump.
  The checksum goes along every tenth tick. `cargo run --release --example
  laglab` plays three-player matches over poor lines and counts the freezes;
  `lagprobe` shows what a tick costs as a match grows.
- The state checksum covers the whole simulation (bots, drops, trenches,
  wrecks, rounds in flight, entity timers and flags), so a desync is caught
  within a third of a second.
- The host caps connections that have not joined yet (16 in total, 4 per
  address, 5 seconds to say hello), and each connection's inbox is bounded.
- Closing the host tells every client the match is over.
- A client that fell behind (a hitch, a slow frame) simulates up to 15 ticks
  per step until it reaches the host.
- Orders are rate limited (60 burst, 30 per second per player) and capped at
  12 KiB per frame; a refused order is reported, not treated as a desync.

The simulation avoids platform math (`f64::hypot`, `sin_cos`) whose rounding
differs between Windows, macOS and Linux C libraries, so mixed-OS matches
stay in step. Invite codes are intended for accidental-join protection, not
as encryption or protection against a malicious network participant. Game
traffic and directory publishes currently use unauthenticated plain TCP/UDP;
do not use this build on untrusted networks or send sensitive credentials.

### Internet play through NATs and firewalls

`src/bin/matchmaker.rs` runs the **match service** (`cargo run --bin
matchmaker --release -- [udp_port] [relay_tcp_port]`, both `20302` by
default; open UDP and TCP on the server's firewall). It is a directory, a
rendezvous and a relay in one process. Enter its address in the Multiplayer
screen's "Match service" box.

- A host registers a random **room** (`K7QM-2XPA`) there, listed publicly or
  not. Registration is only accepted after the host echoes a token sent to its
  own address, so nobody can register a game for someone else's address. With
  "Open the game port on my router" the host also asks the router for a port
  (PCP, then NAT-PMP, then UPnP IGD), renews it, and removes it on close.
- A guest types the room and the join code. The client
  (`traversal::dial`) races: direct TCP to the typed address, the router
  port, the host's public port and its LAN address (each checked with a
  "knock" the host answers with its room), then **UDP hole punching** after
  600 ms (`transport::UdpStream`: a reliable ordered stream with selective
  acks, RTT-based retransmit and an AIMD window, under the 1280-byte MTU), and
  the **TCP relay** after the punch fails or 2.5 s pass. The first path that
  connects carries the usual hello/welcome and lockstep. Reconnects take the
  same route again.
- Host firewalls (Windows Defender, macOS) only matter for direct
  connections: punched and relayed traffic always answers traffic the game
  sent first. The Windows client checks the firewall and offers to add an
  allow rule for all network profiles (one UAC prompt; it also removes the
  block rules Windows creates when the first prompt is cancelled).
- Abuse limits on the service: UDP answers are never larger than the request
  (no amplification); per-address rate limits on lists, introductions and
  punches; 30 introductions per room per minute (the host enforces the same);
  128-bit single-use relay tickets that expire after 30 s and are only valid
  from the two addresses the service introduced; 1 MiB/s per relay direction,
  60 s idle cut, 256 relays and 16 relay connections per address.
- `tools/natlab.sh <cone|symmetric|cgnat|pmp>` (Linux, root) builds two homes
  behind NAT routers with drop-everything host firewalls and plays a match
  between them. Expected: cone and carrier-grade NAT punch through, symmetric
  NAT on both ends is relayed, a NAT-PMP router gives a direct connection.

Join codes are only shown on LAN adverts if the host allows it. LAN discovery
answers only addresses on the local network. The protocol version is 7.

The authoritative host currently runs inside the desktop client rather than a
separate dedicated server, so the match ends if the host quits (there is no
host migration yet).
