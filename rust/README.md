# Faultline 2030 Rust rewrite

This crate is an incremental port of the browser game. The JavaScript version
in `src/` remains the behavioral reference; this is not yet a replacement app.

## Imported game catalog

`data/catalog.json` is generated from `src/data.js` and `src/maps.js`. It
contains the authored definitions for three factions, nine generals, 65 units,
68 buildings, upgrades, powers, five biomes and all 14 map layouts. Rust exposes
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
  army production, attack waves with retreat, base defence and derrick capture.
  Powers, upgrades, kits, garrisons and field works are not used yet.
- Idle, attack-moving and guarding units pick up targets on their own and
  return to their order afterwards
- Fog of war per team (`src/sim/vision.rs`): 4-unit vision cells refreshed
  every 8 ticks, height sight bonus, explored memory; units only acquire
  visible targets and buildings need explored ground. `Game::set_fog(false)`
  turns it off. Jamming, stealth and timed reveals are not ported yet.
- Unit abilities that change combat and visibility (`src/sim/abilities.rs`):
  entrenching, last stand, hull down, evasion, reactive armour, Raider bonus
  damage, medic/engineer/BREM healing, and concealment for stealth,
  infiltrator, ghillie and camo units with detectors
- Match victory rules: a player with no builder, headquarters or production is
  defeated; the match ends when one team is left
- Transport-independent ordered lockstep command frames
- Versioned LAN backend with UDP session discovery and TCP command
  relay, deterministic replay, ready/start barrier, heartbeat timeout, reserved
  seats, replay-based reconnects and bounded checksum recovery
- Naval warfare (Rust only, `data/naval.json` merged at load by
  `data::merge_naval`, rules in `src/sim/naval.rs`): every faction builds a
  naval yard on the coast (its pier must reach the sea) and trains four
  ships of its own: Coalition Mark VI, Arleigh Burke, Virginia and Zumwalt;
  Meridian maritime militia trawler, Type 022, Type 055 and Buyan-M;
  Ashfall Pirate Skiff, Flak Dhow, Drone Boat and Rocket Dhow. Ships path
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

This is not yet a complete replacement. Many special unit abilities,
upgrades, general modifiers, individual power effects, garrisons, supply
crates, stealth and the bot's use of powers and upgrades remain. The
career module does not yet port contracts, medals or persistence. Lockstep is
only the deterministic command layer. The native LAN path below supports up to
16 total seats; the original WebRTC signaling path is not ported. The original
Three.js renderer, browser interface and audio remain in
JavaScript and have not been rewritten in Rust. The Rust fingerprint also
differs from JavaScript `G.hash()`.

Run `cargo run --release --example botmatch [map] [level]` to play bot
against bot for every faction pairing and print who won.

Run `cargo run --example catalog` to list imported content and expanded map
starts/objectives, then see a skirmish build a barracks and train a Raider.

## Build

```sh
cd rust
cargo check
```

Toolchain: stable Rust, edition 2021.

## Native frontend prototype

`desktop/` contains a native tactical UI prototype backed by this shared
simulation crate. It uses eframe's wgpu renderer, requesting the high
performance adapter, Direct3D 12 or Vulkan on Windows, and Metal on macOS.
Start it with:

```sh
cargo run --manifest-path desktop/Cargo.toml --release
```

The local verification was done on the Windows target. Metal compilation and
runtime behavior still need a macOS machine for verification.

The current client is a 2D command map (terrain shaded by height, under fog
of war) with skirmish launch, camera controls,
selection, movement orders, force status and inspection panels. It is the
first step in replacing the browser surface; 3D terrain, procedural units,
full input/command panels, audio, settings and a centrally operated public
lobby directory are still pending. The simulation advances at fixed 30 Hz
while the UI renders independently.

## Multiplayer on LAN and the internet

Run the desktop client on each computer. The host selects a map and player
count, then shares the invite code. Other players can use **SCAN LAN** and
select a discovered session, or enter the host's IP/DNS address and TCP port
(default `20300`) with the invite code. Discovery uses UDP broadcast on port
`20301`; direct address joining works when broadcast is blocked. Allow the app
through the operating system's private-network firewall prompt. No router port
forwarding is needed for computers on the same reachable LAN. The self-hosted
internet directory uses UDP `20302` by default.

The lobby supports up to 16 total players. Maps with fewer authored starts get
additional deterministic positions distributed across walkable terrain. The
default setup alternates players across two teams while cycling the three
factions.

The host owns the authoritative simulation. TCP carries versioned newline JSON
commands and state checksums; UDP is limited to lobby discovery. The host waits
for every remote seat to replay the match setup and confirm its initial
checksum, then begins the shared fixed-tick simulation. A lost connection
pauses the host and reserves that seat for 60 seconds. Reconnecting with the
same live client session replays accepted commands to the frozen host tick and
resumes only after another checksum check. The session command history is
bounded to 3 MiB; matches exceeding the replay limit reject additional orders
instead of growing memory without limit. Authoritative recovery snapshots are
bounded to 8 MiB. Reconnecting clients resume their host-assigned command
sequence, and recovery retries after replay or snapshot checksum failures. The
session directory paginates stable lobby listings. Invite codes are intended
for accidental-join protection, not as encryption or protection against a
malicious network participant. Game traffic and directory publishes currently
use unauthenticated plain TCP/UDP; do not use this build on untrusted networks
or send sensitive credentials.

For internet play, forward the host's TCP port (default `20300`) through its
router/firewall, then have invitees enter a public IPv4 address or DNS name,
the port and invite code. UDP discovery remains LAN-only. For a public session
list, run the included directory service on a reachable server and enter its
`host:20302` address before hosting or selecting **FIND INTERNET MATCHES**.
The directory shares public session metadata only; players still exchange the
invite code separately and connect directly to the host. The directory does
not relay traffic or traverse NAT, so internet connections need a reachable
host endpoint.

Start the self-hosted directory with `cargo run --bin matchmaker --release`
from `rust/`. It listens on UDP port `20302` by default and can take a custom
port as its first argument. Keep that port reachable from the internet.

The authoritative host currently runs inside the desktop client rather than a
separate dedicated server. Checksum mismatches trigger a bounded authoritative
snapshot transfer to connected peers, followed by a ready barrier before the
simulation resumes. Reconnection is available through the live client object's
**RECONNECT** control rather than a persisted reconnect screen.
