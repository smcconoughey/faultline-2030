# Faultline 2030 — Rust rewrite (in progress)

This directory is the **first independently testable Rust simulation slice**, not a complete port or a drop-in replacement for the browser game.

## Baseline

The authoritative existing implementation is in `src/` (JavaScript).
The game currently has 14 maps, three factions, 30 Hz deterministic
simulation, WebRTC lockstep multiplayer, a Three.js renderer, AI, a HUD,
career progression and a substantial suite of Node tests.

## Rust core implemented so far

- Cargo library with zero external dependencies
- Fixed 30 Hz, integer-coordinate simulation
- Three faction identifiers and typed unit/building models
- Seeded Mulberry32 random-number generator
- Atomic, owner-validated move, attack, attack-move, guard and stop orders
- Unit spawning and credits checks
- Basic movement, range checks, cooldowns, damage, deaths
- Stable state fingerprint and initial unit tests

**Important:** Unit stats are illustrative scaffolding, not data parity.
There is no Rust map generator, terrain collisions, complete weapons
system, production queues, bot AI, browser rendering, UI, audio, career
system, or multiplayer transport yet. The Rust fingerprint is not the
same algorithm as the JavaScript `G.hash()` checksum.

## Run tests

```sh
cd rust
cargo test
```

Toolchain: stable Rust, edition 2021.

## Porting roadmap

1. Port complete `data.js` and `maps.js` as data-driven definitions;
   ensure all 14 maps, units, buildings and powers load.
2. Port `sim.js` and `ai.js` mechanics and adopt golden-state and
   command-replay regression suites from `tools/test/`.
3. Expose simulation snapshots and command validation through a
   WASM-safe API, keeping render state separate.
4. Replace the Three.js renderer with a Rust renderer (such as wgpu),
   and rebuild menus/HUD, controls, 3D models, textures, sound and FX.
5. Port lockstep networking/signaling, bot takeover and drift checks.
6. Port career, persistence, performance options, accessibility,
   builds, CI and deployment; verify feature parity and playability.

The `main` branch is intentionally untouched while this work proceeds.
