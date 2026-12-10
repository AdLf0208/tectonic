# Tectonic — a Horizon 26.3 port

> Tectonic shapes Minecraft's terrain into grander, more varied continents and
> caves. Upstream: <https://github.com/Apollounknowndev/tectonic> (Apollo, MIT).

This is a **clean-room Rust rewrite** of Tectonic for Horizon (Minecraft Java
26.3), pinned to SDK `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` and horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

## What this version implements

- Carries the base data pack's density functions (105), noise files (32),
  configured and placed features (5), tags (2) and the language file.
- Upgrades the configured features from 1.21.1's `worldgen/configured_feature/`
  to 26.3's `worldgen/feature/` and re-shapes their block states. The carried
  `tectonic:terralith_surface` tag's non-standard `_values` are promoted into
  `values` (recorded as an upstream defect fix).
- Registers the `tectonic:config_constant` **and `tectonic:config_noise`**
  density-function types. The latter uses a pure child-node decoder (including
  the `flat_cache` → `argument` shape) and a stateless seeded sampler built from
  the artefact's octave/amplitude values, with upstream's default config table.
- A `/tectonic density <id> <x> <y> <z>` readout samples every one of the seven
  carried `config_noise` nodes at seed 20261105 — `continents`, `erosion`,
  `ridge`, `island_a`, `island_b`, `temperature` and `vegetation`, the last two
  through the nested `flat_cache` wrapper — so each node's key/noise can be
  proved in game to resolve to a finite value distinct from both the `0.0`
  config fall-through and a carried constant control at the same point.
- The manifest records the upstream id/version/licence/url in `[properties]`
  `ported_from_*` (reviewer #1840: a literal `[ported_from]` table is refused by
  the pinned `cargo-horizon-mod`, verbatim error in `notes.md`).

## What it does **not** implement

- **Terrain replacement** — `blocked(level_reset:no-shippable-override-channel)`.
  Since pin `11cd443` the `levels_reset` hook exists and `[native] level_reset` is
  accepted (R11 is closed), but the `.hmod` package fence refuses
  `data/minecraft/worldgen/**` (only vanilla tags and atlases may use the
  `minecraft` namespace), so the 22 upgraded vanilla-override files cannot ship.
  They are kept in `carry-work/minecraft-overrides-26.3/` as evidence; this is
  not a biome hack.
- `tectonic:invert` and `tectonic:config_clamp` — still
  `blocked(no-nested-density-decode)`; the child-node helper now exists, but
  their reciprocal/clamp semantics are not carried by the artefact's active
  base-pack nodes.
- The `height_stabilized_count` placement modifier and Lithostitched worldgen
  modifiers — `blocked(no-placement-modifier-registrar)` /
  `blocked(no-lithostitched-registrar)`.
- The config screen, presets and the eight optional overlay packs.

## Install

Build against the pinned SDK (`cargo horizon-mod build`) and install the
resulting `tectonic.hmod` with a Horizon launcher that uses the same pin. A
data pack that cannot decode never rewrites an existing world's terrain here:
only the expressible families are carried. See `notes.md` for the full
inventory, the coverage table and the verification evidence.

## Layout

```
horizon-mod.toml       the flat SDK manifest (api = "0.2", [native] pins, ported_from_*)
Cargo.toml             SDK-only dependency (registry rule R9)
src/lib.rs             the one impl Hooks: two density types + the density readout
src/runtime.rs         pure config defaults, child decoder, noise sampler (unit tested)
data/tectonic/         the carried, upgraded data pack
assets/tectonic/lang/  the carried language file
tools/carry.py         jar -> 26.3 carry and its --check data contract
tools/e2e.sh           in-game, fail-capable assertions
```
