#!/usr/bin/env bash
# In-game check for Tectonic slice 1 (the carried data, not terrain replacement).
#
# The game is built by `ports/tools/gh-slice.sh prepare (hosted) tectonic`, which compiles
# this port's flat .hmod (Rust + data) into a Nightly at the port's pin. `eval` its `env`
# for GAME, CTL, CONTROL_GAME, RES, SOCK and E2E_TMP.
#
# Default run (the modded game):
#   - the level opens with no worldgen/data-file refusal;
#   - `/place feature tectonic:underground_river/ice` places **minecraft:ice** at
#     a generated coordinate in The End (the carried 26.3 configured feature),
#     counted server-side with `fill … replace`; the vanilla oak feature is the
#     control that the command path itself works;
#   - `#tectonic:terralith_surface` matches blackstone at a coordinate, proving
#     the carried block tag (with the upstream `_values` defect corrected); an
#     unknown tag id is the differential;
#   - `/tectonic density continents 0 64 0` (the `word` alias resolves to the
#     carried tectonic:__constants/noise/continents node) samples -0.096022 at
#     seed 20261105, while the carried config_constant control deep_ocean_depth
#     reads -0.450000 at the same point; the exact values make it fail-capable;
#   - the other six carried config_noise nodes (erosion, ridge, island_a,
#     island_b, temperature, vegetation) resolve their word alias and sample a
#     finite value that is neither the 0.0 config fall-through nor the carried
#     constant control — this proves the nested flat_cache -> argument nodes
#     decode their key/noise at game time, not just in a unit test;
#   - `PASS` + EXIT:0.
#
# Fail-capable legs:
#   GAME=$CONTROL_GAME tools/e2e.sh   # unmodded game: the carried feature id is unknown -> FAIL EXIT:1
#   SELFTEST=1 tools/e2e.sh           # inverted feature assertion (expect no ice) -> FAIL EXIT:1
#   TAG_SELFTEST=1 tools/e2e.sh       # inverted tag assertion -> FAIL EXIT:1
#   SELFTEST=density tools/e2e.sh     # inverted density assertion (expect equal) -> FAIL EXIT:1
#   SELFTEST=density-nested tools/e2e.sh # inverted nested assertion (temperature must equal the constant) -> FAIL EXIT:1
#   SELFTEST=vanillatables tools/e2e.sh # inverted census assertion (the vanilla-copy
#                                     census must be green; inverting it fails) -> FAIL EXIT:1
# In the default run the vanillatables census (tools/census_vanilla.py against
# $RES/data/minecraft/worldgen, at the warnrecomp slice's lowered 120-byte
# threshold with trimmed-equal noises flagged) must pass, the four omitted
# exact-copy noise files must be absent, and all seven density readouts must
# equal their pinned exact values at seed 20261105: the five tectonic shapes
# unchanged since 0.1.3, and temperature/vegetation at their 0.1.6
# port-authored shapes (PR #1840 item (b): no copied vanilla parameters).
set -euo pipefail
export LC_ALL=C

CAMPAIGN=${CAMPAIGN:-$PWD}
PORT=${PORT:-$CAMPAIGN}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/tectonic-e2e.sock}
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SELFTEST=${SELFTEST:-0}
TAG_SELFTEST=${TAG_SELFTEST:-0}

[ -n "$CTL" ] && [ -n "$GAME" ] || { echo "missing CTL/GAME: eval \"\$(ports/tools/hosted workflow env (gh-slice.sh) tectonic)\"" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

say() { echo "== $* =="; }
fail() { echo "FAIL: $*" >&2; exit 1; }

SCRATCH=$(mktemp -d "$E2E_TMP/tectonic-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SCRATCH"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
end() { ctl command "execute in minecraft:the_end run $1"; }

# Read one carried node's readout. Every config_noise alias lives under
# tectonic:__constants/noise/, so the parsed reply names the exact node the
# `word` alias resolved to. Prints the six-decimal value on stdout.
read_density() {
    local alias=$1 line
    ctl chat "/tectonic density $alias 0 64 0" >/dev/null
    ctl wait 3 >/dev/null
    line=$(ctl messages 60 | jq -r '.chat[]' \
        | grep "density tectonic:__constants/noise/$alias \[0,64,0\] seed 20261105 = " \
        | tail -1 || true)
    echo "nested readout ($alias): $line" >&2
    [ -n "$line" ] || { echo "no readout for $alias" >&2; return 1; }
    printf '%s' "${line##* = }"
}

cleanup() {
    rc=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    echo "EXIT:$rc"
}
trap cleanup EXIT

say "launch (offscreen, creative, The End, seed 20261105)"
if ! "$CTL" --socket "$SOCK" launch \
    --game "$GAME" --world TectonicE2E --seed 20261105 --creative --offscreen --wait \
    --game-dir "$SCRATCH/game" --resources "$RES" \
    > "$SCRATCH/launch.json" 2> "$SCRATCH/launch.err"; then
    echo "launch reply: $(cat "$SCRATCH/launch.json" 2>/dev/null)" >&2
    tail -25 "$SCRATCH/game/logs/latest.log" >&2 || true
    fail "the game did not launch"
fi
jq -c '{dimension, creative, ok: .launch.ok}' "$SCRATCH/launch.json" || true
ctl wait-ready 180 || fail "the game did not become ready"

# A carried data pack that cannot decode must not become a silent warning: the
# level has to open cleanly. (Density functions themselves are inert at this
# pin because the terrain-replacement overrides are deliberately not packed.)
LOG=$(ctl logs --lines 8000 2>/dev/null || true)
for bad in "Couldn't parse data file" "invalid world generation field" "Unknown recipe type"; do
    if grep -qi "$bad" <<<"$LOG"; then
        grep -i "$bad" <<<"$LOG" >&2
        fail "the level opened with '$bad' in the log"
    fi
done
echo "the level opened without a data-file refusal"

say "The End arena (stone floor at y=79, air above)"
end "forceload add -16 -16 96 80" >/dev/null
end "tp @s 8.5 80 8.5" >/dev/null
ctl wait 40
end "fill -16 79 -16 80 79 80 minecraft:stone" >/dev/null
for y in 80 81 82 83 84 85 86 87 88 89 90; do end "fill -16 $y -16 80 $y 80 minecraft:air" >/dev/null; done
end "difficulty peaceful" >/dev/null
end "gamerule spawn_mobs false" >/dev/null
ctl wait 5

say "carried configured feature places minecraft:ice at a generated coordinate"
# The command path itself must work: vanilla's oak feature places oak_log.
ctl command "place feature minecraft:oak 20 83 20" >/dev/null \
    || fail "the vanilla oak control feature did not place"
ctl wait 5
vanilla_count=$(ctl command "fill 15 79 15 25 95 25 minecraft:air replace minecraft:oak_log" \
    | jq -r '.chat[0] // ""')
echo "vanilla control: /place feature minecraft:oak -> $vanilla_count"
grep -q 'Successfully filled' <<<"$vanilla_count" || fail "the vanilla control placed no oak_log"

reply=$(ctl command "place feature tectonic:underground_river/ice 40 83 40" 2>&1 || true)
echo "tectonic feature reply: $(echo "$reply" | jq -r '.chat[0] // .' 2>/dev/null | head -c 120)"
grep -qi 'Placed' <<<"$reply" || fail "the carried feature id did not place: $reply"
ctl wait 5
ice=$(ctl command "fill 30 79 30 50 95 50 minecraft:air replace minecraft:ice" \
    | jq -r '.chat[0] // ""')
echo "carried feature: minecraft:ice -> $ice"
if [ "$SELFTEST" = 1 ]; then
    # Inverted assertion: the ice MUST be absent. It is present, so this leg fails.
    grep -q 'Successfully filled' <<<"$ice" \
        && fail "SELFTEST: the ice is present; the inverted assertion expected none (selftest, must fail)"
    echo "SELFTEST: no ice (unexpected)"
else
    grep -q 'Successfully filled' <<<"$ice" || fail "the carried feature placed no minecraft:ice ($ice)"
fi

say "carried 26_1 lanterns feature places minecraft:iron_chain"
# The unconditional overlay.26_1 redefinition renames the chain layer's
# block from minecraft:chain (absent from 26.3) to minecraft:iron_chain.
# Placing the feature must put iron_chain blocks in the arena; on the
# 0.1.5 package (still minecraft:chain) this assertion fails — the
# mojangdata slice carries the 26_1 redefinition, so it must now pass.
reply=$(ctl command "place feature tectonic:underground_river/lanterns 60 90 40" 2>&1 || true)
echo "lanterns feature reply: $(echo "$reply" | jq -r '.chat[0] // .' 2>/dev/null | head -c 120)"
grep -qi 'Placed' <<<"$reply" || fail "the carried lanterns feature id did not place: $reply"
ctl wait 5
chains=$(ctl command "fill 55 79 35 65 95 45 minecraft:air replace minecraft:iron_chain" \
    | jq -r '.chat[0] // ""')
echo "carried lanterns feature: minecraft:iron_chain -> $chains"
grep -q 'Successfully filled' <<<"$chains" \
    || fail "the carried lanterns feature placed no minecraft:iron_chain ($chains)"

say "carried block tag #tectonic:terralith_surface matches blackstone"
end "setblock 50 80 50 minecraft:blackstone" >/dev/null
ctl wait 5
tag_reply=$(ctl command "execute if block 50 80 50 #tectonic:terralith_surface" 2>&1 || true)
echo "tag reply: $(echo "$tag_reply" | jq -c . 2>/dev/null | head -c 160)"
tag_chat=$(echo "$tag_reply" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
if [ "$TAG_SELFTEST" = 1 ]; then
    grep -q 'Test passed' <<<"$tag_chat" \
        && fail "TAG_SELFTEST: the tag matched; the inverted assertion expected no match (selftest: must fail)"
    echo "TAG_SELFTEST: no match (unexpected)"
else
    grep -q 'Test passed' <<<"$tag_chat" || fail "the carried tag did not match blackstone: $tag_reply"
fi
# Differential: an unknown tag id is refused by the registry. `ctl command`
# answers ok:true even for a refused command, so the chat text is the assertion.
unknown=$(ctl command "execute if block 50 80 50 #tectonic:no_such_tag" 2>&1 || true)
unknown_chat=$(echo "$unknown" | jq -r '.chat[0] // ""' 2>/dev/null || echo "")
echo "unknown tag differential: $unknown_chat"
grep -q 'Unknown block tag' <<<"$unknown_chat" \
    || fail "an unknown tag id was not refused by the registry: $unknown"

say "registered config_noise samples differently from a constant control"
# The readout is the port's own /tectonic density command. It uses the world's
# e2e seed (20261105) explicitly: the pin exposes no seed reader to a command.
ctl chat "/tectonic density continents 0 64 0" >/dev/null
ctl wait 3
echo "density chat tail: $(ctl messages 40 | jq -r '.chat[]' | tail -6 | tr '\n' '|')"
noise_line=$(ctl messages 40 | jq -r '.chat[]' \
    | grep 'density tectonic:__constants/noise/continents \[0,64,0\] seed 20261105 = ' \
    | tail -1 || true)
echo "noise readout: $noise_line"
grep -q 'seed 20261105 = ' <<<"$noise_line" \
    || fail "the registered config_noise readout did not answer: $noise_line"
noise_value=${noise_line##* = }

ctl chat "/tectonic density deep_ocean_depth 0 64 0" >/dev/null
ctl wait 3
const_line=$(ctl messages 40 | jq -r '.chat[]' \
    | grep 'density tectonic:__constants/deep_ocean_depth \[0,64,0\] seed 20261105 = ' \
    | tail -1 || true)
echo "constant readout: $const_line"
grep -q 'seed 20261105 = ' <<<"$const_line" \
    || fail "the config_constant control did not answer: $const_line"
const_value=${const_line##* = }

if [ "$SELFTEST" = density ]; then
    # Inverted assertion: require the noise node to equal the constant
    # control. It does not, so this leg is fail-capable and ends EXIT:1.
    [ "$noise_value" = "$const_value" ] \
        || fail "SELFTEST=density: noise $noise_value != constant $const_value (selftest: must fail)"
else
    # The exact value is pinned by the unit test; the constant is upstream's
    # deep_ocean_depth default. A sampler that fell through to 0.0 or to the
    # constant would fail both assertions.
    [ "$noise_value" != "0.000000" ] \
        || fail "the config_noise node fell through to the constant 0.0"
    [ "$noise_value" != "$const_value" ] \
        || fail "the config_noise node sampled the constant control ($const_value)"
    [ "$noise_value" = "-0.096022" ] \
        || fail "the carried sampler changed: got $noise_value"
    [ "$const_value" = "-0.450000" ] \
        || fail "the constant control changed: got $const_value"
fi

say "nested config_noise nodes resolve their key/noise at game time"
# The flat_cache -> argument shape is decoded by the same registrar. A value
# that stayed 0.000000 is the config_constant fall-through: the nested node's
# key/noise never resolved. A value equal to the constant control means the
# word alias resolved to the wrong node. Both are fail-capable assertions.
temperature_value=""
# Exact readouts at [0,64,0] seed 20261105 (slice-4 transcript in notes.md).
# The five tectonic shapes are unchanged since 0.1.3; temperature and
# vegetation carry the 0.1.6 port-authored shapes (temperature -0.203931,
# not the copied-vanilla -0.067224; vegetation 0.113098, not 0.051758) —
# the mojangdata slice changes exactly those two sampler shapes.
declare -A EXPECTED_DENSITY=(
    [erosion]=-0.009169 [ridge]=0.325439 [island_a]=0.033333
    [island_b]=0.023568 [temperature]=-0.203931 [vegetation]=0.113098
)
for alias in erosion ridge island_a island_b temperature vegetation; do
    value=$(read_density "$alias") || fail "the $alias alias did not resolve to a carried node"
    [[ "$value" =~ ^-?[0-9]+\.[0-9]{6}$ ]] \
        || fail "$alias did not answer a finite value: $value"
    [ "$value" != "0.000000" ] \
        || fail "$alias fell through to the config_constant 0.0"
    [ "$value" != "$const_value" ] \
        || fail "$alias sampled the carried constant control ($const_value)"
    [ "$value" = "${EXPECTED_DENSITY[$alias]}" ] \
        || fail "$alias changed vs its pinned readout: got $value, expected ${EXPECTED_DENSITY[$alias]}"
    echo "carried config_noise: $alias -> $value"
    if [ "$alias" = temperature ]; then temperature_value=$value; fi
done

if [ "$SELFTEST" = density-nested ]; then
    # Inverted assertion: require the nested temperature node to sample the
    # carried constant control. It does not, so this leg ends EXIT:1 and proves
    # the loop above can fail.
    [ "$temperature_value" = "$const_value" ] \
        || fail "SELFTEST=density-nested: temperature $temperature_value != constant $const_value (selftest: must fail)"
fi

ctl chat "/tectonic density no_such_node 0 64 0" >/dev/null
ctl wait 3
unknown_node=$(ctl messages 40 | jq -r '.chat[]' \
    | grep 'density no_such_node: unknown carried density node' | tail -1 || true)
echo "unknown-node differential: $unknown_node"
grep -q 'unknown carried density node' <<<"$unknown_node" \
    || fail "an unknown density node id was not refused: $unknown_node"

say "vanillatables census: packaged worldgen data vs prepared vanilla 26.3"
# Registry rule 4 (PR #1840): no packaged noise/spline/pillar table may
# reproduce a complete vanilla table. The census tool hashes every packaged
# worldgen file against $RES/data/minecraft/worldgen and exits 1 on any
# flagged copy; the default leg requires exit 0.
census_out=$(python3 "$PORT/tools/census_vanilla.py" \
    --vanilla "$RES/data/minecraft/worldgen" 2>&1) && census_rc=0 || census_rc=$?
echo "$census_out" | tail -3
if [ "$SELFTEST" = vanillatables ]; then
    # Inverted assertion: require flagged copies to exist. The census is
    # green, so this leg fails as designed.
    [ "$census_rc" != 0 ] \
        || fail "SELFTEST=vanillatables: census is green; the inverted assertion expected flagged vanilla copies (selftest: must fail)"
else
    [ "$census_rc" = 0 ] \
        || fail "vanillatables census flagged packaged copies (exit $census_rc)"
    # The four omitted exact-copy noises must be absent from the tree the
    # launcher package was built from.
    for gone in island/erosion island/ridge ocean2 region/heart/jungle_pillar; do
        [ ! -e "$PORT/data/tectonic/worldgen/noise/$gone.json" ] \
            || fail "omitted vanilla-copy noise $gone.json is still packaged"
    done
    echo "census green; omitted noises absent (island/erosion, island/ridge, ocean2, region/heart/jungle_pillar)"
fi

say "carried data summary"
echo "density_function=$(find "$PORT/data/tectonic/worldgen/density_function" -name '*.json' | wc -l) " \
     "noise=$(find "$PORT/data/tectonic/worldgen/noise" -name '*.json' | wc -l) " \
     "feature=$(find "$PORT/data/tectonic/worldgen/feature" -name '*.json' | wc -l) " \
     "placed_feature=$(find "$PORT/data/tectonic/worldgen/placed_feature" -name '*.json' | wc -l) " \
     "tags=$(find "$PORT/data/tectonic/tags" -name '*.json' | wc -l)"

echo "PASS: carried feature, carried tag and the registered config_noise readout all asserted"
