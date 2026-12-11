# Tectonic — validation record

## v0.1.4 — vanillatables (2026-12-11)

Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`**, mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
Removes reproduced vanilla worldgen tables (PR #1840 rule 4): three exact-copy
noise files omitted and referenced (`minecraft:erosion` orphan dropped,
`minecraft:ridge`, `minecraft:surface_secondary`), pillars rewritten as the
tectonic depth gate times `minecraft:overworld/caves/pillars`, island ridges
spline tables replaced with authored tuning in `tools/carry.py`. Census
(`tools/census_vanilla.py`) red on 0.1.3, green after; carry contract 141
worldgen/tag files (noise 29, was 32).

| | |
|---|---|
| package | `ports/tectonic/tectonic.hmod` |
| size | **78,615 B** |
| SHA-256 | `5ea6f511b8dd0478ee2f6de5c86f3a7823c59affdac20819e2a55cb6faf0dfc6` |
| version | **0.1.4** (manifest + `Cargo.toml`) |
| entries | **150** |
| check | pin tool `check`: *0.1.4, native-1/11cd443…/e59da909…*, 78,615 B |
| fits | pin tool `fits --build 11cd443`: **`11cd443  made for`** |
| unit / clippy / fmt | 14 passed; clippy exit 0; fmt exit 0 |
| e2e | see notes slice 5 (`e2e-vanillatables-*.log`) |

Logs: `ports/_shared/evidence/tectonic-vanillatables/` (census before/after,
carry red/green, unit, clippy, fmt, package build x2 with identical sha,
package check/fits, verify-sdk-package, unpack census). Package build, source
check and fits ran local through a slot (`BUILD_LOCAL=1` scoped to those steps;
the pin tool binary lives only here); unit/clippy/fmt forwarded to the remote
runner. Terrain replacement stays `blocked(level_reset:no-shippable-override-channel)`
as in v0.1.3.

## v0.1.3 — re-pin to `11cd443` (2026-12-09)

Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`**, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3 (Nightly
`nightly-2026-12-06-11cd443`). Straight re-pin of the 0.1.2 content port: the same 14 unit tests,
the same carried data and readout, rebuilt at the new pin.

| | |
|---|---|
| package | `ports/tectonic/tectonic.hmod` |
| size | **79,297 B** |
| SHA-256 | `c0909adabfcbb2de636f3721b9e68a5582f0b46ac5e6dc44d482cccc1761d876` |
| version | **0.1.3** (manifest + `Cargo.toml`) |
| check | pin tool `check`: *0.1.3, native-1/11cd443…/e59da909…* |
| fits | pin tool `fits --build 11cd443`: **`11cd443  made for`** |
| unit / clippy / fmt | 14 passed; clippy exit 0; fmt exit 0 |
| e2e | default `PASS`/`EXIT:0`, control `FAIL`/`EXIT:1`, `SELFTEST=1` `FAIL`/`EXIT:1`; `check-e2e-logs --strict` logs=3 ok=3 |

**Terrain replacement** stays blocked, now for a measured reason:
`blocked(level_reset:no-shippable-override-channel)`. R11 is **closed** (the pin's own checker accepts
`[native] level_reset`), but the `.hmod` package fence refuses `data/minecraft/worldgen`, so the
22 upgraded vanilla-override files cannot ship. The hook and the upgraded data are kept in
`carry-work/` as local evidence. Full reasoning:
`ports/_shared/evidence/tectonic/repin-11cd443/REPORT.md`.

## v0.1.2 — slice 3

Pin **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`**, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3 (Nightly
`nightly-2026-11-20-0a875da`), launcher 0.2.92, `api = "0.2"`.

**Version 0.1.2** — an Update of the entry staged on PR #1840 (0.1.0/0.1.1 stay
as published history; 0.1.1 was verified upstream but its release asset answered
404 from both machines, so no new registry/PR call was attempted in this slice;
the `[properties] ported_from_*` record from 0.1.1 is preserved verbatim).
Adds in-game parity for **all seven** carried `config_noise` nodes, including the
two `minecraft:flat_cache` → `argument` nodes (`temperature`, `vegetation`), and
replaces the fixed-seed sampler's fall-through shape for the two vanilla noises
with the 26.3 vanilla octave definitions.

## The deliverable

| | |
|---|---|
| package | `ports/tectonic/tectonic.hmod` |
| size | **79,139 B** |
| SHA-256 | `0db0238a926603358ec37574b3ce5a8f26790cab811b69abeb9d334b5e7d505a` |
| version | **0.1.2** (manifest + `Cargo.toml`) |
| entries | **153** |
| packed `Cargo.lock` | none |
| runtime | `src/runtime.rs` byte-identical in the tree and in the package (`7a16f56b3f4c`) |
| provenance | `[properties] ported_from_*` + `license_url`/`homepage`/`credits` |

## Gates (fresh, against the delivered bytes)

| gate | command | result | log |
|---|---|---|---|
| data contract | `python3 tools/carry.py --check` | green: 144 files + 1 lang, 25 keys, 26.3 shapes | `carry-contract.log` (unchanged from 0.1.1) |
| nested parity (red) | `cargo test --offline` before the aliases/noise definitions | **FAIL**, 3 failures of 14: `no readout alias resolves for erosion`, `no readout alias resolves for vegetation`, `the nested node fell through to config_constant 0.0` (`left: 0.0 / right: 0.0`) | `density-nested-red.log` |
| unit tests | `cargo test --offline` after the final build | **14 passed, 0 failed** | `sdk-test.log` (regenerated from the final tree) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `density-nested-clippy.log` |
| format | `rustfmt --edition 2024 --check src/{lib,runtime}.rs` | clean | `density-nested-fmt.log` |
| SDK check (source) | `cargo horizon-mod check` | *106 API items; Made for 0a875da* | `density-nested-source-check.log` |
| package check | `cargo horizon-mod check tectonic.hmod` | *0.1.2, native-1/0a875da…, 79,139 bytes, sha 0db0238a…* | `density-nested-package-check.log` |
| fits (pin) | `cargo horizon-mod fits tectonic.hmod --build 0a875da` | **`0a875da  made for`**, exit 0 | `density-nested-fits.log` |
| fits (other build) | `cargo horizon-mod fits tectonic.hmod --build 0b14f8a` | **exit 1, red naming the same 7 removed symbols** (`register_density_function_type`, `DensityFunction::{range,sample,varies_with_y}`, `DensityFunctionType::decode`, both traits) — that build genuinely removed the density-function API; recorded, never claimed as a green `fits` | `density-nested-fits-other.log` |
| package gate | `verify-sdk-package.py tectonic` | **1/1**, `package matches the tree` green | — |
| log gate | `check-e2e-logs.py tectonic-e2e --strict` | **logs=6 ok=6 missing-exit=0 bad-exit=0** | — |

Both `fits` invocations used the locally cached release files via
`HORIZON_SDK_BASE=var/sdk-mirror` (the mirror carries both `0a875da` and
`0b14f8a`; GitHub's release API answered 404 from both machines during 0.1.1).

Every compile/test/check/build step went through `ports/tools/build-slot.sh`
with `CARGO_INCREMENTAL=0`, no `--target-dir`, and forwarded automatically to
`AdLf-PC`. **No `BUILD_LOCAL=1` was used:** the launcher native-build ran under a
non-compile slot step (`launcher`, which the runner does not forward — the
launcher and managed Nightly are local), and each e2e leg stayed local on its
own (`--offscreen`, local absolute campaign root). The game build log confirms
`Compiling tectonic (1 of 1)`; the exported `native-mods.json` names
`[('tectonic', '0.1.2')]`. No stale tectonic `native-*` tag survived to be
reused (a concurrent native-build had pruned the 0.1.1 one).

## In-game legs (`ports/_shared/evidence/tectonic-e2e/`)

| leg | result | log |
|---|---|---|
| modded game (default) | **PASS** + `EXIT:0` — carried feature → 1 `minecraft:ice`; carried tag matched blackstone; `/tectonic density` read all seven nodes at seed 20261105: `continents -0.096022`, `erosion -0.009169`, `ridge 0.325439`, `island_a 0.033333`, `island_b 0.023568`, `temperature -0.067224`, `vegetation 0.051758`, each finite and distinct from `0.000000` and the constant control `-0.450000`; unknown node refused | `e2e.log` |
| control (same Nightly, no mod) | **FAIL** + `EXIT:1` — feature id unknown | `e2e-control.log` |
| feature selftest | **FAIL** + `EXIT:1` — inverted ice assertion | `e2e-selftest.log` |
| tag selftest | **FAIL** + `EXIT:1` — inverted tag assertion | `e2e-tag-selftest.log` |
| density selftest | **FAIL** + `EXIT:1` — inverted value assertion (`noise -0.096022 != constant -0.450000`) | `e2e-density-selftest.log` |
| **nested density selftest** | **FAIL** + `EXIT:1` — inverted nested assertion (`temperature -0.067224 != constant -0.450000`) | `e2e-density-nested-selftest.log` |

The readout takes a `word` alias because the pin's dispatcher refuses `id`/`text`
argument kinds in a mod command; the reply names the exact carried node id.
`E2E_TMP` came from `launcher-game.sh env` and stayed under
`~/.cache/horizon-e2e/scratch` (never `/tmp`).

## Re-run

```sh
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step test -- cargo test --offline
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step lint -- cargo clippy --all-targets --offline -- -D warnings
rustfmt --edition 2024 --check ports/tectonic/src/{lib,runtime}.rs
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step check -- cargo horizon-mod check
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step build -- bash -c 'rm -f Cargo.lock && cargo horizon-mod build && cp target/horizon-mod/tectonic.hmod tectonic.hmod'
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step check -- cargo horizon-mod check tectonic.hmod
HORIZON_SDK_BASE=var/sdk-mirror cargo horizon-mod fits tectonic.hmod --build 0a875da
HORIZON_SDK_BASE=var/sdk-mirror cargo horizon-mod fits tectonic.hmod --build 0b14f8a
python3 ports/tools/verify-sdk-package.py tectonic
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step launcher -- ports/tools/launcher-game.sh build tectonic
eval "$(ports/tools/launcher-game.sh env tectonic)"
ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step e2e -- bash ports/tectonic/tools/e2e.sh
SELFTEST=density-nested ports/tools/build-slot.sh run --job TECN --port ports/tectonic --step e2e -- bash ports/tectonic/tools/e2e.sh
python3 ports/tools/check-e2e-logs.py tectonic-e2e --strict
```
