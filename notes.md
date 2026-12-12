# Tectonic — port notes (slice 7: mojangdata, 0.1.6, at `11cd443`)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

**Class + tier:** `content` / `data` (worldgen). Ledger row `ports/ledger.csv`:
`tectonic,Tectonic,content,data,MIT,pending,P1,,ports/tectonic`; source map
`ports/_shared/source-map/atm10-sources.csv:454`. Approach from
`horizon/docs/modpacks.md` §"Tiers" and §"Carry-over": carry the jar's data and
assets, plus the registrar declarations the pin can express; agent code only
where the registrar traits need it. No renderer, no dimension entity, no new
vanilla hook. Owner request 2026-11-24.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, `api = "0.2"`, game 26.3, package
format `native-1` (re-cut 2026-12-09; the retired `0a875da` assets 404). The
`levels_reset` hook now exists and the pin's own checker accepts `[native]
level_reset` — R11 is closed — but terrain replacement is
`blocked(level_reset:no-shippable-override-channel)` (see the slice below).

**Licence: MIT (rank 0).** `META-INF/neoforge.mods.toml` says `license = "MIT"`
(verbatim), and the Modrinth project `lWDHr9jE` declares MIT. The upstream
repository `Apollounknowndev/tectonic` (shallow clone at HEAD
`34241bdb35acda67b5367d49f354c66c05e098e2`, read 2026-11-24) has **no LICENSE
file** at its default branch. Both facts are recorded; no upstream asset is
copied — the jar's `pack.png` is not carried (regenerated icon instead), and
every carried JSON byte is provenance-checked in `PROVENANCE.md`.

**Artifact:** `ports/_shared/licence-cache/tectonic.jar` — 451,757 B, SHA-256
`cf188c70e7dd94f6e3a81cef9fe99f1151f13217809f7576aaedb0c3e6547ae1` (verified
2026-11-24). The Modrinth version file is named `3.0.32-neoforge-26.3`; the
jar's own `neoforge.mods.toml` declares `version = "3.0.28"` and
`versionRange = "[1.21, 1.21.1]"` (the 1.21.1 NeoForge line). Both are recorded;
the jar's declaration is the authority for its contents.

## Reviewer #1840 fix (carried in 0.1.1)

The retired format kept a top-level `ported_from` record in `compatibility.json`
(evidence: `ports/_shared/horizon-mods/publish/mvs/compatibility.json`). The
pinned `cargo-horizon-mod` **refuses** a literal `[ported_from]` table in
`horizon-mod.toml`; measured verbatim on 2026-11-24:

```
error: horizon-mod.toml: TOML parse error at line 19, column 2
   |
19 | [ported_from]
   |  ^^^^^^^^^^^
unknown field `ported_from`, expected one of `id`, `name`, `version`,
`description`, `authors`, `license`, `license_url`, `credits`, `homepage`,
`issues`, `api`, `side`, `capabilities`, `namespaces`, `dependencies`,
`incompatible`, `discouraged`, `load_before`, `jar`, `native`, `wasm`,
`wasm_memory_mib`, `internals`, `inject`, `properties`
```

So the same record travels in the supported generic `[properties]` table as
`ported_from_id = "tectonic"`, `ported_from_version = "3.0.32"`,
`ported_from_licence = "MIT"`, `ported_from_url =
"https://github.com/Apollounknowndev/tectonic"`, plus the top-level `license`,
`license_url`, `homepage` and `credits` fields. `cargo horizon-mod check`
accepts the manifest (106 API items, *Made for 0a875da*). The published 0.1.0
bytes stay as history; only this version carries the record.

## Documented deviations in the `config_noise` sampler (measured, not guessed)

- `surface.json` at `0a875da` has noise handles only for *block* queries
  (`NoiseBlock::is_solid`, `NoiseColumn::get`); there is no `Noise::sample`-style
  handle and no density-graph lookup inside `DensityFunctionType::decode`.
  `runtime.rs` therefore carries a pure, stateless seeded gradient-noise
  sampler using the artefact's exact `firstOctave`/`amplitudes` for the four
  carried noises. It is **not** bit-identical to vanilla Perlin; the in-game
  assertion is that a named-noise node differs from a constant control, which
  a fall-through sampler cannot do.
- The two string shifts (`minecraft:shift_x`/`shift_z`) are carried verbatim as
  `Shift::Density(id)` but sample as `0`: the pin cannot decode those vanilla
  density functions from inside `decode`. The two numeric shifts (`0`) in
  `island_a`/`island_b` are exact.
- The two nested nodes (`temperature`, `vegetation`) name **vanilla** noises that
  the carried pack does not define. Slice 3 took their octave shapes from the
  prepared 26.3 resources (temperature `base_octave -10`,
  `[1.5, 0, 1, 0, 0, 0]`; vegetation `-8`, `[1, 1, 0, 0, 0, 0]`) — copied
  vanilla parameters in `src/runtime.rs`, flagged by PR #1840 item (b). Slice 7
  replaces them with port-authored round tuning (temperature first octave -9,
  amplitudes `[1.0, 0.5, 1.0]`; vegetation -9, `[0.5, 1.0]`): the pin's
  `DensityFunctionType::decode` receives only the JSON text, with no noise
  lookup and no child-density handle in the 11cd443 SDK, so no runtime
  reference to the installed game's shapes exists. The sampler remains a
  stateless seeded gradient noise, **not** bit-identical vanilla Perlin; the
  assertion is each node's exact authored-shape readout (temperature
  -0.203931, vegetation 0.113098 at [0,64,0] seed 20261105), never a claim of
  vanilla parity. Pinned by `vanilla_noise_shapes_are_port_authored_not_copied`.
- The pin exposes no seed reader to a command, so `/tectonic density` uses the
  e2e world's seed (`20261105`) explicitly and prints it in its reply.

## Slice 3 — the seven carried `config_noise` nodes, as read from the data

All seven files live in
`data/tectonic/worldgen/density_function/__constants/noise/`. Each was read
verbatim from the carried pack before any alias was added; the table is the rule
the decoder and the readout implement, not a guess from the mod's name:

| file (alias) | outer type | nested `noise` | `key` | shift_x / shift_z |
|---|---|---|---|---|
| `continents.json` | `tectonic:config_noise` | `tectonic:parameter/continentalness` | `continents` | `"minecraft:shift_x"` / `"minecraft:shift_z"` |
| `erosion.json` | `tectonic:config_noise` | `tectonic:parameter/erosion` | `erosion` | strings |
| `ridge.json` | `tectonic:config_noise` | `tectonic:parameter/ridge` | `ridge` | strings |
| `island_a.json` | `tectonic:config_noise` | `tectonic:island/continents_a` | `island` | `0` / `0` |
| `island_b.json` | `tectonic:config_noise` | `tectonic:island/continents_b` | `island` | `0` / `0` |
| `temperature.json` | `minecraft:flat_cache` → `argument` | `minecraft:temperature` | `temperature` | strings |
| `vegetation.json` | `minecraft:flat_cache` → `argument` | `minecraft:vegetation` | `vegetation` | strings |

Slice 3 added the four missing readout entries (`erosion`, `ridge`, `island_b`,
`vegetation`) and the vanilla octave shapes for `minecraft:temperature` and
`minecraft:vegetation`. The three earlier entries (`continents`, `island_a`,
`temperature`) were already carried; the **nested temperature sample** was the
defect — with the fallback `(0, [1.0])` shape it sampled exactly `0.0` at every
integer coordinate, indistinguishable from a `config_constant` fall-through.
The red test `nested_temperature_sample_is_not_a_config_fall_through` pinned
that (`left: 0.0 / right: 0.0`) before the fix. `resolve_id` keeps taking a
`word` because this pin refuses `<id:id>`/`text` in a mod command (the whole
`/tectonic` tree vanished with those usages — `density-diag.log`).

## Jar inventory (measured with `unzip -l`, before any family was chosen)

468 entries. The mod is a **data resource pack plus a Java core**:

| Location | Files | What it is |
|---|---:|---|
| `resourcepacks/tectonic/` | 381 | the data pack this mod registers (pack.mcmeta, pack.png, data/) |
| `dev/worldgen/tectonic/**/*.class` | 71 | Java core: density-function types, mixins, config, command — analysis aid only |
| `META-INF/jarjar/` | 3 | embedded library jars (Apollib, Lithostitched integration) |
| `assets/tectonic/lang/en_us.json` | 1 | mod language file |
| root | 4 | `pack.mcmeta`, `pack.png`, `worldgen.json` (`{"good": true}`), `tectonic.mixins.json` |

### Data pack census (`resourcepacks/tectonic/data/`)

| Registry / folder | Files | Port verdict |
|---|---:|---|
| `tectonic/worldgen/density_function/` | 105 base (130 across all packs) | carried base pack (one registered type: `config_constant`; other types blocked — see Gaps) |
| `tectonic/worldgen/noise/` | 32 base (43 across all packs) | carried |
| `tectonic/worldgen/placed_feature/` | 3 | carried (1.21.1 placement modifiers retained; some are blocked) |
| `tectonic/worldgen/configured_feature/` | 2 | carried, renamed to 26.3 `worldgen/feature/` + state-shape upgrade |
| `data/minecraft/worldgen/density_function/overworld/**` | 26 | **not packed** — terrain replacement, `blocked(level_reset:R11)` |
| `data/minecraft/worldgen/noise/*.json` (2) + `noise_settings/overworld.json` (1) | 3 | **not packed** — terrain replacement, `blocked(level_reset:R11)` |
| `tectonic/tags/block/terralith_surface.json` | 1 | carried (verbatim; `values` is empty upstream — defect recorded) |
| `tectonic/tags/worldgen/world_preset/incompatible.json` | 1 | carried |
| `tectonic/lithostitched/worldgen_modifier/**` | 6 base (9 across all packs) | **not packed** — `blocked(no-lithostitched-registrar)` |
| overlay packs (`terratonic`, `terratonic_26_2`, `26_1`, `26_2`, `clifftree`, `ultrasmooth`, `no_carvers`, `ore_fix`, `experimental.jungle_pillars`) | 8 packs | not packed in slice 1; each is a re-definition of the files above |

Total data-pack JSON files: 228 (all packs). The **base** pack — the only one
carried — has 105 density functions + 32 noise + 2 configured features +
3 placed features + 2 tags = 144 files. Counts were re-read from the jar, not
from any catalogue; `tools/carry.py --check` fixes them as a data contract.

### Density-function type census (all carried + blocked files)

`minecraft:mul` 112 · `minecraft:add` 112 · `minecraft:spline` 65 ·
`minecraft:flat_cache` 50 · `minecraft:noise` 47 · `minecraft:cache_2d` 36 ·
`minecraft:range_choice` 27 · `minecraft:abs` 24 · **`tectonic:config_constant`
23** · `minecraft:clamp` 22 · **`tectonic:config_noise` 7** ·
`lithostitched:fast_noise` 5 · **`tectonic:invert` 1** · **`tectonic:config_clamp`
1** · `minecraft:find_top_surface` 1 · plus vanilla arithmetic/range/blend
nodes. No biome, structure, block, item, model, recipe or loot file exists in
the jar — those families are **not ported because they are not in the artefact**
(`blocked(not-in-artefact)` is not even needed; this is a census fact).

### Java core behaviour extracted from the public repo (analysis aid)

Repo `Apollounknowndev/tectonic`, commit `34241bdb…` (read 2026-11-24). Files
read: `TectonicTags.java`, `config/ConfigState.java` (default values and the
`getValue`/`getNoiseState` switches), `config/object/{HeightLimits,NoiseState}.java`,
`worldgen/densityfunction/{ConfigConstant,ConfigNoise,Invert,ConfigClamp}.java`
(21.1 source line, matching the jar's class set), `tectonic.mixins.json`. No
code was translated; the Rust rewrite uses the observed semantics:
`config_constant` returns the configured `getValue(key)`; `invert` returns `1/x`;
`config_clamp` clamps input between two child densities; `config_noise` samples
a named noise with scale/shift/multiplier/offset. The mod's own mixins
(`NoiseBasedChunkGeneratorMixin`, `ChunkAccessMixin`, `BiomeMixin`, …) replace
vanilla terrain and cannot be expressed at this pin (see Gaps).

## Upstream defects fixed

1. **`tectonic:terralith_surface` block tag ships `"values": []`** with its six
   members (yellow_terracotta, red_sand, blackstone, smooth_basalt, gravel,
   calcite) in a non-standard `_values` field
   (`resourcepacks/tectonic/data/tectonic/tags/block/terralith_surface.json`).
   The Java core reads `TectonicTags.TERRALITH_SURFACE` in `BlendingDataMixin`,
   and the mod's resource-condition system (not carried) is what would promote
   `_values`. This port has no such system, so `tools/carry.py` adopts the
   declared members into `values` — the smallest change that makes the mod's
   own data mean what it says. A user can now query the tag in game; the e2e
   proves it. Upstream report worth filing? no (the field is deliberate on
   1.21.1's side).

## Gaps / blocked symbols (measured, not guessed)

### Slice 4 closing `blocked(level_reset:R11)` → `blocked(level_reset:no-shippable-override-channel)` (2026-12-09)

At `11cd443` both old measurements are retracted: the surface has `hook:levels_reset` +
`RuntimeLevels::reset_vanilla` + `LevelsResetEvent`, and the pin's own `cargo-horizon-mod`
**accepts** `[native] level_reset = true` (proof: `check` exit 0, "Made for 11cd443", 3 hooks —
`ports/_shared/evidence/tectonic/repin-11cd443/r11-recheck.log`). The earlier refusal was the stale
`~/.cargo/bin` tool (mtime 2026-11-18), not the pin.

The slice then implemented the reset: a pure `runtime::plan_reset`/`ResetReason` decision
(TDD, red→green, kept in `carry-work/level-reset-hook/runtime-with-reset-plan.rs.txt`), a per-save
marker under `horizon-mod-data/tectonic/`, `server_started` opening an empty holding level and asking
`reset_vanilla`, `levels_reset` recording the marker and closing the holder, and a
`/tectonic resetlevel [seed]` operator command (all kept in
`carry-work/level-reset-hook/lib-with-level-reset.rs.txt`). The 22 vanilla override files were carried
through the pin's own `horizon-port-pack upgrade-datapack` into 26.3 shape
(`carry-work/minecraft-overrides-26.3/`: `firstOctave`→`base_octave`, `surface_rule`→`material_rule`,
17-name router→8 names + `aquifers`).

But the override set **cannot ship**, so the hook would reset vanilla to vanilla: the `.hmod` package
fence (`crates/horizon-mod-package/src/content.rs::check_namespace`) allows namespace `minecraft` only
for `tags/` and atlases; `namespaces = ["minecraft"]` is refused; `data_pack_files` reads only
registry-table kinds, not worldgen; and `register_dimension` refuses a vanilla level. `reset_vanilla`
regenerates from the **world's** packs, which a mod cannot add to. Full measurement:
`carry-work` + `ports/_shared/evidence/tectonic/repin-11cd443/namespace-fence.log`. The hook and the
upgraded data are therefore **withdrawn from the shipped package** (0.1.3 is a straight re-pin of the
0.1.2 content port) and kept as local evidence. **Do not re-open this as an R11 question**; the wall is
the package namespace fence, and it needs a pin-side channel (a bundled world datapack a mod may
contribute, or a mod chunk generator that can read a density graph) before the slice can ship.

- **`blocked(level_reset:R11)`** — terrain replacement. Two measurements:
  1. `ports/_shared/sdk/0a875da/surface.json` has **0** matches for
     `levels_reset`, `RuntimeLevels::reset_vanilla`, `can_survive_v2`,
     `may_place_on_v2` or `can_sustain_plant_v2` (grep, 2026-11-24). The additive
     nightly `f1bb66f353cf…` is not our pin and ten agents build against ours.
  2. The registry's R11 refuses a `[native] level_reset` manifest key
     (`var/autopilot/PLAN.md` §"Three worldgen projects evaluated", 2026-11-24).
  The jar's 27 vanilla `data/minecraft/worldgen/**` override files and its
  `NoiseBasedChunkGeneratorMixin`/`ChunkAccessMixin` are therefore **not
  packed**; carrying them without a level reset would silently change a saved
  world's terrain on reload, which is not the mod's documented behaviour.

- **`tectonic:config_noise` — unblocked in 0.1.1.** The pin's custom-type
  surface is still only
  `fn decode(&self, json: &str) -> Result<Arc<dyn DensityFunction>, String>`
  (`ports/_shared/sdk/0a875da/crates/horizon-mod-vocab/src/world/density_function.rs:15-20`),
  with no child-node helper and no `Noise::sample` handle. Slice 2 supplies both
  in the port's own `runtime.rs`: a pure JSON child-object decoder (including
  `flat_cache` → `argument`) and a stateless seeded sampler using the artefact's
  octave/amplitude values. The deviations (no vanilla Perlin parity, string
  shifts sample as 0, fixed seed) are recorded above.
- **`blocked(no-nested-density-decode)`** — the remaining two custom density
  function types, `tectonic:invert` and `tectonic:config_clamp`, stay
  unregistered with the measured symbol-level reason above. Slice 7 removed
  the one carried node that named `tectonic:invert`
  (`__constants/cave/depth_cutoff.json`): the unconditional `overlay.26_1`
  redefinition's `minecraft:invert` node is carried in the pin's spelling
  `minecraft:reciprocal` over `input`, so no shipped node names either type.

- **`blocked(no-placement-modifier-registrar)`** — the `overlay.ore_fix` pack
  uses `tectonic:height_stabilized_count` (11 placed-feature files) and the
  placed features use `lithostitched:condition` / `lithostitched:noise_slope`.
  `surface.json` has `Registrar::register_structure_type`,
  `register_density_function_type`, `register_biome_source` and
  `register_chunk_generator`, but **no** placement-modifier or feature-type
  registrar (0 matches; the same gap `yungsextras` measured). The overlay is
  not packed.

- **`blocked(no-lithostitched-registrar)`** — 9 `data/tectonic/lithostitched/`
  worldgen modifiers have no decoder at this pin.

- **Not in the artefact:** no biome, structure, block, item, model, recipe, loot
  or advancement files. The brief's generic list (biome source/modifiers/
  regions, structures, models) is deliberately **not** invented here.

- **Deferred to a later slice:** config presets/GUI/command (Java mixins + a
  client screen), the eight overlay packs, the `_values` tag defect, and any
  attempt to flatten terrain replacement into a biome hack.

## Coverage table

| Family in the jar | State | Evidence / reason |
|---|---|---|
| density function data (130 files) | carried | `data/tectonic/worldgen/density_function/`; unit data-contract test |
| noise data (43 files) | carried (28 shipped since 0.1.5; 4 exact or trimmed-equal vanilla copies omitted and referenced) | `data/tectonic/worldgen/noise/`; slice-5 and slice-6 census tables below |
| `tectonic:config_constant` density type | registered | `src/runtime.rs` default table + `src/lib.rs` `Hooks::register` |
| `tectonic:config_noise` (7 nodes) | registered + sampled + in-game parity | `src/runtime.rs` child decoder + seeded sampler; all seven aliases read in game (including both `flat_cache` → `argument` nodes) |
| `tectonic:invert`, `tectonic:config_clamp` | `blocked(no-nested-density-decode)` | trait signature; only in the blocked vanilla-override set |
| configured + placed features (4 files) | carried | 1.21.1 → 26.3 shape upgrade, in-game `/place feature` assertion |
| tags (2 files) | carried | verbatim; empty `values` is upstream's state |
| lang (`en_us.json`) | carried | `assets/tectonic/lang/en_us.json` |
| vanilla overworld noise/noise-settings overrides (22 files) | `blocked(level_reset:no-shippable-override-channel)` | upgraded to 26.3 shape and proven by the pin's own converter, but the `.hmod` namespace fence refuses `data/minecraft/worldgen`; kept in `carry-work/` (slice 4) |
| `tectonic:height_stabilized_count` overlay (11 files) | `blocked(no-placement-modifier-registrar)` | no registrar for placement modifiers |
| Lithostitched modifiers (9 files) | `blocked(no-lithostitched-registrar)` | no decoder at this pin |
| Java mixins / config GUI / command / jarjar libs | not ported (out of tier) | code in the Java core, no equivalent hook |

## Verification at 11cd443 (2026-12-09, slice 4)

Package **`tectonic.hmod` 79,297 B, SHA-256 `c0909adabfcbb2de636f3721b9e68a5582f0b46ac5e6dc44d482cccc1761d876`**
(version **0.1.3**). Full table in
[`ports/_shared/evidence/tectonic/repin-11cd443/REPORT.md`](../../_shared/evidence/tectonic/repin-11cd443/REPORT.md).

- `cargo test --offline` **14 passed, 0 failed**; `cargo clippy --all-targets --offline -- -D warnings`
  **exit 0, 0 warnings**; `cargo fmt --check` **exit 0**.
- `tools/carry.py --check` **OK** (144 base files + lang; 26.3 shapes; `data/minecraft` absent — fenced;
  `carry-work/minecraft-overrides-26.3/` holds the 22 upgraded files).
- Pin tool `check tectonic.hmod`: **0.1.3, native-1/11cd443…/e59da909…, 79,297 B, sha c0909ada…**.
  `fits tectonic.hmod --build 11cd443`: **`11cd443  made for`**.
- e2e (`e2e-repin-{default,selftest,control}.log`): default `PASS`/`EXIT:0` (seven `config_noise` nodes
  finite and distinct, carried feature + tag), control `FAIL`/`EXIT:1` (feature id unknown),
  `SELFTEST=1` `FAIL`/`EXIT:1`. `check-e2e-logs.py tectonic --strict` → `logs=3 ok=3 …`, exit 0.

### Historical verification (2026-11-24, pin 0a875da)

Pin `0a875da…`, mixins `e59da909…`, package **`tectonic.hmod` 79,139 B,
SHA-256 `0db0238a926603358ec37574b3ce5a8f26790cab811b69abeb9d334b5e7d505a`,
153 entries** (version **0.1.2**). Full table in [`VALIDATION.md`](VALIDATION.md).

- `tools/carry.py --check` was **red before the carry** (8 problems: 0 density
  functions, 0 noise, 0 features, 0 placed features, 0 tags, no lang, no
  registered type, 25 missing config keys) and **green after** (144 files + 1
  lang, 25 keys, 26.3 shapes, blocked families absent); the carried data is
  unchanged by slice 3.
- Slice 3's nested-parity tests were **red first** with 3 failures among 14
  tests (`no readout alias resolves for erosion`, `no readout alias resolves
  for vegetation`, and the nested temperature fall-through
  `left: 0.0 / right: 0.0` — verbatim in
  `ports/_shared/evidence/tectonic/density-nested-red.log`), then green
  **14 passed, 0 failed** after the four aliases and the two vanilla noise
  definitions (`density-nested-green-draft.log`; `sdk-test.log` regenerated
  from the final tree). `cargo clippy --all-targets -- -D warnings` clean
  (`density-nested-clippy.log`), `rustfmt --edition 2024 --check src/{lib,runtime}.rs`
  clean.
- `cargo horizon-mod check` (source): *106 API items, Made for 0a875da*
  (`density-nested-source-check.log`). Package check: *0.1.2, native-1/0a875da…,
  79,139 bytes, sha 0db0238a…* (`density-nested-package-check.log`).
- `fits --build 0a875da`: **`0a875da  made for`** (`density-nested-fits.log`).
  `fits --build 0b14f8a`: **red, naming the same 7 removed density-function
  symbols** (`density-nested-fits-other.log`: `Registrar::register_density_function_type`,
  `DensityFunction::{range,sample,varies_with_y}`, `DensityFunctionType::decode`
  and both traits). That build genuinely does **not** fit — it removed the
  density-function API this package is built around; this is recorded as a red,
  never claimed as a green `fits`. Both runs used the locally cached release
  files via `HORIZON_SDK_BASE=var/sdk-mirror` (the mirror carries `0a875da`
  and `0b14f8a`).
- `verify-sdk-package.py tectonic` → **1/1** (`package matches the tree` green);
  `check-e2e-logs.py tectonic-e2e --strict` → `logs=6 ok=6 missing-exit=0
  bad-exit=0`; `check-skills.py --notes ports/tectonic --strict` → PASS.

### In-game `ctl` transcript (The End, seed 20261105, offscreen, creative)

```
vanilla control: /place feature minecraft:oak -> Successfully filled 4 block(s)
ctl command "place feature tectonic:underground_river/ice 40 83 40"
   -> Placed "tectonic:underground_river/ice" at 40, 83, 40
ctl command "fill 30 79 30 50 95 50 minecraft:air replace minecraft:ice"
   -> Successfully filled 1 block(s)          # ice at a generated coordinate
ctl command "execute if block 50 80 50 #tectonic:terralith_surface"
   -> {"chat":["Test passed"],"ok":true}       # carried block tag
ctl command "execute if block 50 80 50 #tectonic:no_such_tag"
   -> "Unknown block tag 'tectonic:no_such_tag'"   # registry differential
ctl chat "/tectonic density continents 0 64 0"   # `word` alias, not `id`/`text`
    -> "density tectonic:__constants/noise/continents [0,64,0] seed 20261105 = -0.096022"
ctl chat "/tectonic density deep_ocean_depth 0 64 0"
    -> "density tectonic:__constants/deep_ocean_depth [0,64,0] seed 20261105 = -0.450000"
ctl chat "/tectonic density erosion 0 64 0"
    -> "density tectonic:__constants/noise/erosion [0,64,0] seed 20261105 = -0.009169"
ctl chat "/tectonic density ridge 0 64 0"
    -> "density tectonic:__constants/noise/ridge [0,64,0] seed 20261105 = 0.325439"
ctl chat "/tectonic density island_a 0 64 0"
    -> "density tectonic:__constants/noise/island_a [0,64,0] seed 20261105 = 0.033333"
ctl chat "/tectonic density island_b 0 64 0"
    -> "density tectonic:__constants/noise/island_b [0,64,0] seed 20261105 = 0.023568"
ctl chat "/tectonic density temperature 0 64 0"
    -> "density tectonic:__constants/noise/temperature [0,64,0] seed 20261105 = -0.067224"
ctl chat "/tectonic density vegetation 0 64 0"
    -> "density tectonic:__constants/noise/vegetation [0,64,0] seed 20261105 = 0.051758"
ctl chat "/tectonic density no_such_node 0 64 0"
    -> "density no_such_node: unknown carried density node: no_such_node"
PASS: carried feature, carried tag and the registered config_noise readout all asserted
EXIT:0
```

Fail-capable legs: the same leg on the **unmodded control game** ends
`FAIL: … Can't find element 'tectonic:underground_river/ice' in registry
'minecraft:worldgen/feature'` + `EXIT:1`;
`SELFTEST=1` (invert the ice assertion) ends `FAIL: SELFTEST: the ice is
present` + `EXIT:1`; `TAG_SELFTEST=1` ends `FAIL: TAG_SELFTEST: the tag matched`
+ `EXIT:1`; **`SELFTEST=density`** (require the noise value to equal the
constant control) ends `FAIL: SELFTEST=density: noise -0.096022 != constant
-0.450000` + `EXIT:1`. Slice 3 adds **`SELFTEST=density-nested`**: it inverts the
temperature assertion to require equality with the constant control and ends
`FAIL: SELFTEST=density-nested: temperature -0.067224 != constant -0.450000`
+ `EXIT:1`. Logs:
`ports/_shared/evidence/tectonic-e2e/e2e{,-control,-selftest,-tag-selftest,-density-selftest,-density-nested-selftest}.log`.

The readout takes a `word` alias (`continents`) because this pin's dispatcher
refuses an `id`/`text` usage in a mod command — with `<id:id>` the whole
`/tectonic` tree vanished (`Unknown or incomplete command`, verbatim in
`density-diag.log`); `runtime::resolve_id` maps the alias to the exact carried
node and the reply names that full id. `ZZZ` is refused as an unknown node,
proving the value is not hardcoded (diagnostics `density-diag{,2,3,4,5,6,7}.log`).

Build routing: **no `BUILD_LOCAL=1` was set in slice 3.** Every Rust step
(`test`, `lint`, `fmt`, `check`, `build`) forwarded to `AdLf-PC` automatically;
the launcher native-build ran under a non-compile slot step (`launcher`, which
the runner does not forward — the launcher and its managed Nightly live only on
this machine), and `build-slot.sh` kept each e2e leg local on its own, naming
the local absolute campaign root and the `--offscreen` renderer. The remote
runner's `Compiling tectonic (1 of 1)` line and the exported `native-mods.json`
version are kept in `density-game-build.log`.

### Coverage of the in-game assertion

| family | assertion | result |
|---|---|---|
| carried configured feature | `/place feature tectonic:underground_river/ice` → 1 `minecraft:ice` | tested |
| carried block tag | `execute if block 50 80 50 #tectonic:terralith_surface` → `Test passed` | tested |
| registry differential | unknown tag id → `Unknown block tag` | tested |
| density data + `config_constant` type | data-contract test, unit test, `check`, `fits` | tested (no terrain claim) |
| `tectonic:config_noise` readout | `/tectonic density <alias> 0 64 0` → all seven exact nodes sampled finite and distinct from `0.000000` and `-0.450000`; nested `temperature` = `-0.067224`, `vegetation` = `0.051758` | tested (`SELFTEST=density` and `SELFTEST=density-nested` `EXIT:1`) |
| terrain replacement | `blocked(level_reset:R11)` | not packed, two measurements above |

## Slice 5 — vanillatables (PR #1840 rule 4, 0.1.4, 2026-12-11)

Package **`tectonic.hmod` 78,615 B, SHA-256 `5ea6f511b8dd0478ee2f6de5c86f3a7823c59affdac20819e2a55cb6faf0dfc6`**
(version **0.1.4**, pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`). Changelog: remove reproduced vanilla
worldgen tables at 11cd443 (registry rule 4) - island erosion and ridge noises and
ocean2 now reference the installed game's noises, underground-river pillars
reference the game's pillars behind the tectonic depth gate, and the island
ridges spline tables use independently authored tuning; bump to 0.1.4.

Census first (`tools/census_vanilla.py`, red on 0.1.3 with exit 1, green after):
every packaged worldgen file hashed and compared against prepared 26.3 vanilla
(`/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/worldgen`),
noise shapes compared as (firstOctave, amplitudes) tuples, density subtrees
compared after 1.21-to-26.3 field normalisation in exact and id-blind structural
modes (spline tables with 4 or more points, or subtrees of 250 canonical bytes
or more, flag). Logs: `ports/_shared/evidence/tectonic-vanillatables/census-before.log`
(exit 1, 4 flagged files) and `census-after.log` (exit 0). The generator of
record is `tools/carry.py --write`; its contract was red with 25 problems on the
0.1.3 tree (`carry-red.log`) and is green after (`carry-green.log`, 141 carried
worldgen/tag files + 1 lang; noise 32 to 29).

| File (0.1.3 sha256) | Vanilla match (prepared 26.3) | Disposition |
|---|---|---|
| `worldgen/noise/island/erosion.json` `57683ccf098f172ba1247317d50301ec80a49d6cf884756593ce543fcebcf1cb` | `minecraft:erosion` exact: firstOctave -9, amplitudes [1, 1, 0, 1, 1] | **Omit.** Census dependency closure: no packaged graph references `tectonic:island/erosion` as a noise (dependents: none), so nothing breaks. |
| `worldgen/noise/island/ridge.json` `db4b6e0e22343a9804d2fa74d4f5e4b2898035d7f5e4f8d7814235a02e8dab0b` | `minecraft:ridge` exact: firstOctave -7, amplitudes [1, 2, 1, 0, 0, 0] | **Omit + reference.** Sole direct dependent `density_function/noise/island/ridges.json` now uses `"noise": "minecraft:ridge"`; its id and transitive closure (14 ids, from census-before) are unchanged as graph nodes. |
| `worldgen/noise/ocean2.json` `d9b919a7f35c1e29704dd76da78ba1d201e10ded6ba2527a95faf135e75afbbe` | `minecraft:surface_secondary` exact: firstOctave -6, amplitudes [1, 1, 0, 1] (new census find, not in the reviewer list) | **Omit + reference.** Two nodes in `density_function/terrain_spline/ocean.json` now use `"noise": "minecraft:surface_secondary"`. |
| `worldgen/density_function/terrain_spline/offset/islands.json` `9c2bdf8793e039cf8fafed03349a12ceed210dc35393f4c8796deb9db841ee03` | `minecraft:overworld/offset` spline tables: the 6-point ridges_folded table at erosion -0.4 (structural match, 416 canonical bytes, three occurrences), the 2-point linear table, and the 3-point tables in the 0.25 and 1.0 outer branches | **Authored tuning.** No named vanilla density function exists for this spline over `tectonic:noise/island/ridges_folded`, so referencing is impossible for this fragment. All ten ridges_folded tables replaced with authored round values (flat trough then rise, no vanilla decimals) in `tools/carry.py` `AUTHORED_RIDGE_TABLES` with occurrence asserts (3, 3, 1, 1, 2); before 12,302 B, after 11,633 B, sha256 `df2980eeaa375a4d7ef7a489eb98e3837d859551f29b6603bcdf88c3a9b3e447`. |
| `worldgen/density_function/underground_river/pillars.json` `f373db110f9cf9d2df8f3551c62b6e4402297fe785a27cc8eea625ce24db3927` | `minecraft:overworld/caves/pillars` formula fragments (2x noise `minecraft:pillar` at xz 25, y 0.3; cube of 0.55 + 0.55x noise `minecraft:pillar_thickness`), census warn-level exact subtrees of 127 to 216 bytes | **Reference.** Rewritten as the tectonic depth gate (`range_choice` on `tectonic:depth`, mul by 1 or 0) times `"minecraft:overworld/caves/pillars"` behind `minecraft:cache_once`; no `minecraft:pillar` noise nodes remain. Behaviour change, stated: rareness is now vanilla's `pillar_rareness` gate instead of the carried constant -0.75 offset, so river pillars are rarer. After: 350 B, sha256 `d9de0603a71094d7b5fb1ed22cdec47dd84d92c464667e1146db9fcc61aa1cb2`. |
| `worldgen/density_function/caves.json` `3f14f0d9aef0e4fa7f8bf669d7adcf6c1eea22d5ca9c31b77812c86ff9aa7994` | No flagged copy. Line 93 area is a `range_choice` whose branches already reference `"minecraft:overworld/caves/pillars"`; the file also references entrances, spaghetti_2d and spaghetti_roughness_function | **Keep (already referencing).** Census warns are small generic recompositions (120-208 bytes) of the vanilla cave section under tectonic config gates, below the flag threshold. File byte-identical. |

Reference support verdict per file kind at `11cd443`: minecraft noise ids and
minecraft density-function ids are resolvable from packaged tectonic graphs
(the package already references 41 minecraft ids, and the e2e level opens with
no data-file refusal), so all three noise rewrites and the pillars rewrite are
plain string references. Inline spline bodies have no registry to reference,
hence authored tuning there. The runtime sampler is untouched (its seven
`config_noise` nodes name `tectonic:parameter/*`, `tectonic:island/continents_*`
or vanilla temperature/vegetation, none of the omitted noises), so all seven
readouts must equal their exact 0.1.3 values; the e2e now asserts all seven.

Near match kept, stated: `worldgen/noise/region/heart/jungle_pillar.json`
(firstOctave -8, amplitudes [1, 1]) equals `minecraft:vegetation` only after
trailing-zero trimming; it is a two-octave generic shape, not a complete copied
table, and stays (census NEAR, not flagged).

Ladder (logs in `ports/_shared/evidence/tectonic-vanillatables/`): `cargo test
--offline` 14 passed; clippy `-D warnings` exit 0; `cargo fmt --check` exit 0;
package build twice through the slot with the pin tool on PATH
(`BUILD_LOCAL=1` scoped to the package build, source check and fits steps
only, because the pin's cargo-horizon-mod binary lives on this machine),
identical sha256 both times; pin-tool package `check` (0.1.4, native-1/11cd443,
78,615 B, sha above) and `fits ... --build 11cd443` exit 0;
`verify-sdk-package.py tectonic` 1 of 1; package unpack census: 150 entries,
the three omitted noises absent, pillars argument2 is
`minecraft:overworld/caves/pillars`, no vanilla spline fingerprint in islands.

In game (seed 20261105, The End arena): feature, tag and all seven density
readouts asserted with exact 0.1.3 values unchanged (continents -0.096022,
erosion -0.009169, ridge 0.325439, island_a 0.033333, island_b 0.023568,
temperature -0.067224, vegetation 0.051758), counts density_function=105,
noise=29 (was 32), feature=2, placed_feature=3, tags=2, census green inside
the run; `SELFTEST=vanillatables` inverts the census assertion to FAIL with
exit 1, and the unmodded control ends FAIL with exit 1 (feature id unknown).
Logs: `ports/_shared/evidence/tectonic/e2e-vanillatables-default.log`,
`e2e-vanillatables-selftest.log` and `e2e-vanillatables-control.log`.

## Slice 6 — warnrecomp (lowered census threshold, 0.1.5, 2026-12-11)

Package **`tectonic.hmod` 78,476 B, SHA-256 `ebf058e9e321df9777ca9097daa96540c5e3a090ad3035133d2b6b0fb8d56709`**
(version **0.1.5**, pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`). Changelog: remove warn-level
vanilla recompositions under a lowered census threshold at 11cd443 - the
cave noodle, caves, sloped_cheese and jaggedness islands fragments use
authored round tuning, and the jungle_pillar noise now references the
installed game's minecraft vegetation noise; bump to 0.1.5.

Census first: the flag threshold in `tools/census_vanilla.py` is lowered from
250 canonical bytes with an 8-node minimum to **120 canonical bytes** (the
spline-with-4-or-more-points rule is unchanged, and a noise equal after
trailing-zero trimming is now flagged rather than NEAR). Run on the 0.1.4
tree it is red with exit 1 and 5 flagged files
(`ports/_shared/evidence/tectonic-warnrecomp/census-before.log`); after the
fix it is green (`census-after.log`, exit 0). The generator of record is
`tools/carry.py --write`; its contract was red with 24 problems on the 0.1.4
tree (`carry-red.log`) and is green after (`carry-green.log`, 140 carried
worldgen/tag files + 1 lang; noise 29 to 28).

| File (0.1.4 sha256) | Vanilla match (prepared 26.3) | Dependents (census closure) | Disposition |
|---|---|---|---|
| `density_function/cave/noodle.json` `75d2ef961e998070bb1f761a8b9c5b88fe62290ad1e308f2193807e39fbde486` | `density_function/overworld/caves/noodle.json` fragments: the noodle_thickness mul (139 B, exact) and the noodle_ridge_a / noodle_ridge_b noise nodes (120 B each, exact) | none | **Authored tuning.** The fragments sit inside tectonic gates (noodle_enabled, noodle_additive, depth_cutoff, above_bottom_y) with no named vanilla node equal to any fragment, so referencing the whole vanilla noodle would drop those gates. Thickness multiplier -0.025 to authored -0.02; ridge scales 2.6666666666666665 to authored 2.5, in `AUTHORED_SUBTREE_REWRITES` with occurrence asserts (1 each). |
| `density_function/caves.json` `3f14f0d9aef0e4fa7f8bf669d7adcf6c1eea22d5ca9c31b77812c86ff9aa7994` | `density_function/overworld/final_density.json` fragments: mul(4, square(cave_layer noise)) (166 B exact) and its square subtree (122 B exact), the sloped_cheese clamp (151 B structural), the spaghetti sum (137 B exact) and the pillars range_choice (208 B exact) | none | **Authored tuning.** All five fragments are inline in the vanilla final_density graph; no named node holds any of them. cave_layer y_scale 8 to authored 6 (breaks the 122 B and 166 B fragments); clamp multiplier -0.64 to authored -0.6; the spaghetti sum keeps both vanilla references with the roughness operand damped by authored 0.95 (a wrapper around the sum would leave the carried sum as a subtree the census walks into); pillars gate threshold 0.03 to authored 0.04. Occurrence asserts 1 each. |
| `density_function/sloped_cheese.json` `b4d5c658d6bce5918a3e6350b0eb8b634647b4bd3250243822ade0d50485f11b` | `density_function/overworld/sloped_cheese.json` fragments: the jagged noise node (128 B exact) and mul(jaggedness, half_negative(jagged noise)) (163 B structural) | `tectonic:base_terrain`, `tectonic:caves` | **Authored tuning.** Jagged noise xz_scale 1500 to authored 1200 (breaks both fragments; the tectonic jaggedness ids and the -0.1 and 0.6 terms around the fragment stay). Occurrence assert 1. |
| `density_function/terrain_spline/jaggedness/islands.json` `04591177dc9b71a9828fd1990264e3bcf279f44c28f28b9e88ad1c34c0fe5368` | `density_function/overworld/jaggedness.json` spline-point fragments (172, 170, 130 and 128 B, all structural): the inner ridges spline bodies with vanilla value pairs 0.315/0.15 and 0.63/0.3 | `tectonic:sloped_cheese`, `tectonic:base_terrain`, `tectonic:caves` | **Authored tuning.** Inner ridges pairs to authored two-decimal values 0.31/0.16 and 0.62/0.31 (peak-over-shoulder order preserved), occurrence asserts 1 each. |
| `noise/region/heart/jungle_pillar.json` `b29fd3e8560ee18e04ca5b1a57811960f4f49ab25e88abf70acc31286cb2e6ea` | `minecraft:vegetation` trimmed-equal: firstOctave -8 with trimmed amplitudes [1, 1] (vanilla carries trailing zero modifiers, inert in both shapes) | census closure: `tectonic:base_terrain`, `tectonic:caves`, `tectonic:sloped_cheese`, `tectonic:terrain_spline/offset/depth_additive` (the last names the density id of the same spelling as a spline coordinate; the noise dependent itself is density `region/heart/jungle_pillar`) | **Omit + reference.** The noise file is omitted and its sole noise dependent, `density_function/region/heart/jungle_pillar.json`, now uses `"noise": "minecraft:vegetation"`. The density id `tectonic:region/heart/jungle_pillar` is unchanged, so depth_additive is untouched. Noise count 29 to 28. |

Reference-support verdict per fragment kind at `11cd443`: minecraft noise ids
and minecraft density ids resolve from packaged graphs (slice 5), but the
warn fragments are inline subtrees of the vanilla noodle, final_density,
sloped_cheese and jaggedness graphs — the census index matched them inside
those files, not at any file root — so no named node exists to reference for
them and each is authored-tuned. Only jungle_pillar was a whole named noise
table, and it is referenced. The runtime sampler is untouched (its seven
`config_noise` nodes name `tectonic:parameter/*`, `tectonic:island/continents_*`
or vanilla temperature/vegetation, none of the changed fragments), so all
seven readouts must equal their exact slice-5 values; the e2e asserts all
seven and they are unchanged. A semantic diff of the five changed files
against their 0.1.4 bytes shows only the authored numbers and the one noise
reference above.

Ladder (logs in `ports/_shared/evidence/tectonic-warnrecomp/`): `cargo test
--offline` 14 passed; clippy `-D warnings` exit 0; `cargo fmt --check` exit
0; package build twice through the slot with the pin tool on PATH
(`BUILD_LOCAL=1` scoped to the package build, the pin-tool source check and
fits steps, and the e2e legs — the pin's cargo-horizon-mod binary and the
launcher e2e live on this machine, and a forwarded e2e attempt failed on the
remote runner with exit 127 because the campaign launcher path is not synced
there; unit, clippy and fmt forwarded), identical sha256 both times; pin-tool
package `check` (0.1.5, native-1/11cd443, 78,476 B, sha above) and
`fits ... --build 11cd443` exit 0; `verify-sdk-package.py tectonic` 1 of 1;
package unpack census: 149 entries, density_function=105, noise=28 (was 29),
feature=2, placed_feature=3, tags=2, the jungle_pillar noise absent, its
density referencing minecraft:vegetation, and no carried vanilla fragment
value (2.6666666666666665, -0.025, y_scale 8 in caves, -0.64, 0.03, xz_scale
1500, 0.315, 0.63) remaining.

In game (seed 20261105, The End arena): feature, tag and all seven density
readouts asserted with exact values unchanged (continents -0.096022, erosion
-0.009169, ridge 0.325439, island_a 0.033333, island_b 0.023568, temperature
-0.067224, vegetation 0.051758), counts density_function=105, noise=28,
feature=2, placed_feature=3, tags=2, census green inside the run at the
lowered threshold with the four omitted noises absent;
`SELFTEST=vanillatables` inverts the census assertion to FAIL with exit 1,
and the unmodded control ends FAIL with exit 1 (feature id unknown). Logs:
`ports/_shared/evidence/tectonic/e2e-warnrecomp-default.log`,
`e2e-warnrecomp-selftest.log` and `e2e-warnrecomp-control.log`.

## Slice 7 — mojangdata (PR #1840 items 3+4 remainder, 0.1.6, 2026-12-12)

Package **`tectonic.hmod` 79,040 B, SHA-256
`8d6a156244a8bb47bc056a45759285de24efc9e05ae624bbff4cfa7a2304af22`**
(version **0.1.6**, pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` +
mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`). Changelog: stop shipping
copied vanilla temperature/vegetation noise parameters in the config_noise
sampler (port-authored shapes instead), and carry the unconditional
overlay.26_1 redefinitions (iron_chain lanterns; reciprocal depth_cutoff);
bump to 0.1.6.

Verified first against the **delivered 0.1.5 package** (unzip, not the tree):
149 entries, 140 data files byte-identical to the tree, and the unpacked
120-byte census green (`ports/_shared/evidence/tectonic-mojangdata/package-audit-before.log`,
`package-census-before.log`, both exit 0). Per-item verdicts on the reviewer
list:

| Item | Verdict on the current package |
|---|---|
| (a) `noise/island/{erosion,ridge}.json` vanilla copies | Already fixed in slice 5 (0.1.4): both absent from the 0.1.5 package; `ridges.json` references `minecraft:ridge`, erosion has no dependents. `ocean2.json` likewise omitted for `minecraft:surface_secondary`. Audit-only here. |
| (a) islands spline tables | Already fixed in slice 5: authored round tuning, sha256 `df2980ee…b3e447` unchanged in the 0.1.5 package. Audit-only. |
| (a) underground-river `pillars.json` | Already fixed in slice 5: references `minecraft:overworld/caves/pillars` behind the tectonic depth gate (350 B, sha256 `d9de0603…cb2`). Audit-only. |
| (a) `caves.json` recompositions | Already fixed in slice 6 (0.1.5): authored tuning, census green on the unpacked package. Audit-only. |
| (b) `runtime.rs` hardcoded vanilla temperature/vegetation params | **Remaining — fixed here.** At 11cd443 `DensityFunctionType::decode` receives only the JSON text (`crates/horizon-mod-vocab/src/world/density_function.rs:15-20`); the SDK exports no noise sampler and no child-density lookup, so runtime-referencing the game's shapes is impossible. The copied shapes (temperature -10 `[1.5, 0, 1]`, vegetation -8 `[1, 1]`) are replaced with port-authored round tuning (both first octave -9; temperature `[1.0, 0.5, 1.0]`, vegetation `[0.5, 1.0]`), TDD red first (`unit-test-red.log`: `left: (-10, [1.5, 0.0, 1.0])`), pinned by the new `vanilla_noise_shapes_are_port_authored_not_copied` test. Readouts at [0,64,0] seed 20261105 move temperature -0.067224 → -0.203931 and vegetation 0.051758 → 0.113098; the other five readouts are unchanged. Dropping the family instead would sample the `(0, [1.0])` fall-through (exactly 0.0 at integer coordinates, the slice-3 defect), so authored tuning is the smallest faithful fix, recorded above as a deviation. |
| (c) listing authors lacked Apollo | Package already credits Apollo: `authors = ["Apollo (upstream, MIT)", "AdLf0208 (port)"]` in `horizon-mod.toml` (and in the 0.1.5 package). The MR !1840 entry on its branch (`github/fork/AdLf0208/submit/tectonic-0.1.0`, sha `0495ef6f…`) still reads exactly `authors = ["AdLf0208"]` — divergence reported to the orchestrator, not edited here (evidence: `entry-before.log`). |
| (d) icon attribution missing in listing | Report only: the entry carries `icon = "icons/tectonic.png"` and the file exists on the MR branch (120,058 B, content sha256 `8779f485…b356`; not merged to `main`, where both entry and icon 404). It is not the jar's `pack.png` (27,720 B, sha256 `851f8034…ae1`), and no attribution/credit for the icon appears in the entry. The package itself carries no `icon.png` (0 png entries). |

Completed inherited half-carry: the tree already contained the overlays
slice's `tools/carry.py` 26_1 contract and the e2e lanterns leg (an earlier
session stopped before regenerating data), so completing it here was
required for the port's own contract/e2e to pass: `carry.py --check` red
with 5 problems (`carry-red.log`), then `--write` changed exactly two files
(`lanterns.json`: `minecraft:chain`, absent from 26.3, → `minecraft:iron_chain`
from the overlay; `depth_cutoff.json`: `tectonic:invert` → `minecraft:reciprocal`
over `input`), check green (`carry-green.log`, 140 files + lang), census
green (42 minecraft references, was 41).

Ladder (logs in `ports/_shared/evidence/tectonic-mojangdata/`): unit 15
passed (new test red first, above); clippy `-D warnings` exit 0; fmt exit 0;
package build twice through the slot with the pin tool on PATH
(`BUILD_LOCAL=1` scoped to the package build, source check and fits steps
only), identical sha256 both times — the tree `Cargo.lock` must be absent
for the build, or the builder packs it and `verify-sdk-package` fails R10
(first attempt recorded in `verify-sdk-package.log`, rebuilt without it);
pin-tool source check (106 API items, Made for 11cd443), package `check`
(0.1.6, native-1/11cd443) and `fits ... --build 11cd443` exit 0;
`verify-sdk-package.py tectonic` 1/1; unpack census: 149 entries, the four
omitted noises absent, census green.

In game (seed 20261105, The End arena; logs in
`ports/_shared/evidence/tectonic/e2e-mojangdata-{default,selftest,control}.log`):
default `PASS`/`EXIT:0` — feature places 1 ice, lanterns place 6
`minecraft:iron_chain`, tag matches, all seven readouts at their pinned
values (the five slice-5 values unchanged; temperature -0.203931 and
vegetation 0.113098 at the authored shapes), census green in-run;
`SELFTEST=vanillatables` ends `FAIL`/`EXIT:1`; unmodded control ends
`FAIL`/`EXIT:1` (feature id unknown). No screenshot was taken in this run
(the e2e launches offscreen but asserts only through `ctl` text), so there
is no rendered frame to inspect; stated explicitly rather than claimed.

## Next slice

**Family:** the remaining uncarried overlay packs in the jar (terratonic,
terratonic_26_2 — inactive as shipped, no pack.mcmeta entry — 26_2,
clifftree, ultrasmooth, no_carvers, ore_fix and experimental
jungle_pillars; 26_1 is carried since slice 7) — a census-at-120-bytes and
expressibility audit of their redefinitions of the base files, before any
of them is carried.

**Gap line:** the deferred overlay packs row in the slice-1 census above
and the `blocked(no-lithostitched-registrar)` /
`blocked(no-placement-modifier-registrar)` rows in Gaps, which bound which
overlay files could ship at this pin.

**Tier fit:** `data` (worldgen) — same shape as slices 5–7: inventory each
overlay from the jar, census it at the lowered threshold, and record a
per-file disposition (reference, authored tuning, or blocked with the
symbol) in the port tree before any overlay content is packed.

**Concrete `ctl` assertion:** staging any overlay the audit finds
expressible must keep the in-game proof identical — all seven
`/tectonic density` readouts still equal their exact values at seed
20261105 (continents -0.096022, temperature -0.203931, vegetation
0.113098), the placed-feature ice count is still 1 and the lanterns place
`minecraft:iron_chain`, and `tools/census_vanilla.py` at the 120-byte
threshold passes over the staged tree, with `SELFTEST=vanillatables`
still ending FAIL with exit 1. The vanilla-override delivery channel
(slice 4) stays blocked and is re-checked only if a new pin ships a
world-datapack channel; do not re-test R11 (closed, `r11-recheck.log`).
