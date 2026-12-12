//! Pure logic for the Tectonic port: the default config table the carried
//! `tectonic:config_constant` density functions read, and the tiny JSON field
//! extractor that names a key. No `mod_api` or game types live here, so the
//! numbers are testable with `cargo test` alone.

/// The value a `tectonic:config_constant` node returns for one config key.
///
/// Upstream's `ConfigState.getValue(String)` switches on the key and returns
/// the default state's field; keys that belong to the noise-state table fall
/// through to `default -> 0`. The values below are the upstream defaults read
/// from `config/ConfigState.java` at commit `34241bdb…` (the 1.21.1 source line
/// that matches the cached jar), not invented tuning values. The port has no
/// config file or GUI at this pin, so the defaults are fixed.
pub const CONFIG_DEFAULTS: &[(&str, f64)] = &[
    // GlobalTerrain
    ("vertical_scale", 1.125),
    ("elevation_boost", 0.0),
    ("min_y", -64.0),
    ("max_y", 320.0),
    ("lava_tunnels", 1.0), // upstream boolean `true` -> 1
    // Continents
    ("ocean_offset", -0.8),
    ("underground_rivers", -1.0), // upstream boolean `true` -> -1
    ("flat_terrain_skew", 0.1),
    ("rolling_hills", 1.0),
    ("jungle_pillars", 1.0),
    // Oceans
    ("ocean_depth", -0.22),
    ("deep_ocean_depth", -0.45),
    // Caves
    ("depth_cutoff_start", 0.1),
    ("depth_cutoff_size", 0.1),
    ("cheese_enabled", 1.0),
    ("cheese_additive", 0.27),
    ("noodle_enabled", 1.0),
    ("noodle_additive", -0.075),
    // Noise-state keys: upstream `getValue` has no case, so it returns 0.
    ("continents", 0.0),
    ("erosion", 0.0),
    ("ridge", 0.0),
    ("temperature", 0.0),
    ("vegetation", 0.0),
    ("island", 0.0),
    // Upstream `test("ore_fix")` is not a `getValue` key either.
    ("spaghetti_enabled", 0.0),
];

/// Every custom density-function type named by the carried data.
#[cfg(test)]
pub const NAMED_CUSTOM_TYPES: &[&str] = &[
    "tectonic:config_constant",
    "tectonic:config_noise",
    "tectonic:invert",
    "tectonic:config_clamp",
];

/// The types this slice actually registers at the pin.
#[cfg(test)]
pub const REGISTERED_TYPES: &[&str] = &["tectonic:config_constant", "tectonic:config_noise"];

/// Look up one config key, mirroring upstream's fall-through to `0.0`.
#[must_use]
pub fn config_value(key: &str) -> f64 {
    CONFIG_DEFAULTS
        .iter()
        .find(|(name, _)| *name == key)
        .map_or(0.0, |(_, value)| *value)
}

/// Extract the value of a simple string field from a density JSON object.
///
/// The SDK hands a `DensityFunctionType` the whole `{"type": …, "key": …}`
/// object as text and exports no JSON parser (and R9 forbids `serde_json`).
/// A config key is a plain identifier, so a small scoped scan is enough and
/// needs no dependency. Returns `None` when the field is absent, malformed or
/// carries an escape (upstream keys never do).
#[must_use]
pub fn string_field<'a>(json: &'a str, field: &str) -> Option<&'a str> {
    let needle = format!("\"{field}\"");
    let start = json.find(&needle)? + needle.len();
    let rest = json.get(start..)?.trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let body = rest.strip_prefix('"')?;
    let end = body.find(['"', '\\'])?;
    (body.as_bytes()[end] == b'"').then(|| &body[..end])
}

// ---- slice 2: carried config_noise nodes, child decode, deterministic sampler ----

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/continents.json`.
pub const CARRIED_NOISE_CONTINENTS: &str = r#"{
  "type": "tectonic:config_noise",
  "noise": "tectonic:parameter/continentalness",
  "key": "continents",
  "shift_x": "minecraft:shift_x",
  "shift_z": "minecraft:shift_z"
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/island_a.json`
/// (the two numeric-shift node shape).
pub const CARRIED_NOISE_ISLAND_A: &str = r#"{
  "type": "tectonic:config_noise",
  "noise": "tectonic:island/continents_a",
  "key": "island",
  "shift_x": 0,
  "shift_z": 0
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/erosion.json`.
pub const CARRIED_NOISE_EROSION: &str = r#"{
  "type": "tectonic:config_noise",
  "noise": "tectonic:parameter/erosion",
  "key": "erosion",
  "shift_x": "minecraft:shift_x",
  "shift_z": "minecraft:shift_z"
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/ridge.json`.
pub const CARRIED_NOISE_RIDGE: &str = r#"{
  "type": "tectonic:config_noise",
  "noise": "tectonic:parameter/ridge",
  "key": "ridge",
  "shift_x": "minecraft:shift_x",
  "shift_z": "minecraft:shift_z"
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/island_b.json`.
pub const CARRIED_NOISE_ISLAND_B: &str = r#"{
  "type": "tectonic:config_noise",
  "noise": "tectonic:island/continents_b",
  "key": "island",
  "shift_x": 0,
  "shift_z": 0
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/temperature.json`:
/// the `minecraft:flat_cache` wrapper whose `argument` is the child config_noise node.
pub const CARRIED_NOISE_TEMPERATURE: &str = r#"{
  "type": "minecraft:flat_cache",
  "argument": {
    "type": "tectonic:config_noise",
    "noise": "minecraft:temperature",
    "key": "temperature",
    "shift_x": "minecraft:shift_x",
    "shift_z": "minecraft:shift_z"
  }
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/noise/vegetation.json`:
/// the second `minecraft:flat_cache` wrapper the readout must resolve.
pub const CARRIED_NOISE_VEGETATION: &str = r#"{
  "type": "minecraft:flat_cache",
  "argument": {
    "type": "tectonic:config_noise",
    "noise": "minecraft:vegetation",
    "key": "vegetation",
    "shift_x": "minecraft:shift_x",
    "shift_z": "minecraft:shift_z"
  }
}"#;

/// Verbatim `data/tectonic/worldgen/density_function/__constants/deep_ocean_depth.json`,
/// the constant control sampled by the diagnostic command at the same coordinate.
pub const CARRIED_CONSTANT_DEEP_OCEAN_DEPTH: &str =
    r#"{ "type": "tectonic:config_constant", "key": "deep_ocean_depth" }"#;

/// One `shift_x`/`shift_z` value: the artefact uses either a literal `0` or a
/// density-function id (`"minecraft:shift_x"`). An id is carried verbatim; the
/// pin exposes no density-graph lookup inside `decode`, so it samples as zero
/// (recorded as a deviation in `notes.md`, never presented as vanilla parity).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shift {
    Constant(i32),
    Density(String),
}

/// The exact fields of one decoded `tectonic:config_noise` node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigNoiseSpec {
    pub noise: String,
    pub key: String,
    pub shift_x: Shift,
    pub shift_z: Shift,
}

/// Where a JSON value ends, respecting quoted strings and nested objects.
fn value_end(bytes: &[u8], start: usize) -> Option<usize> {
    match bytes.get(start) {
        Some(b'"') => {
            let mut i = start + 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i += 2,
                    b'"' => return Some(i + 1),
                    _ => i += 1,
                }
            }
            None
        }
        Some(b'{') | Some(b'[') => {
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            for (i, byte) in bytes.iter().enumerate().skip(start) {
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if *byte == b'\\' {
                        escaped = true;
                    } else if *byte == b'"' {
                        in_string = false;
                    }
                } else {
                    match byte {
                        b'"' => in_string = true,
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth = depth.checked_sub(1)?;
                            if depth == 0 {
                                return Some(i + 1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            None
        }
        Some(_) => {
            let mut i = start;
            while i < bytes.len()
                && !matches!(bytes[i], b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t')
            {
                i += 1;
            }
            (i > start).then_some(i)
        }
        None => None,
    }
}

/// The raw JSON value of a top-level field, without a JSON dependency (R9).
fn field_value<'a>(json: &'a str, field: &str) -> Option<&'a str> {
    let needle = format!("\"{field}\"");
    let start = json.find(&needle)? + needle.len();
    let bytes = json.as_bytes();
    let mut i = start;
    while bytes.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
        i += 1;
    }
    if bytes.get(i) != Some(&b':') {
        return None;
    }
    i += 1;
    while bytes.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
        i += 1;
    }
    let end = value_end(bytes, i)?;
    json.get(i..end)
}

/// The child-node decode helper: the raw `{…}` object a wrapper hands to a
/// nested density function (`minecraft:flat_cache` → `argument`).
#[must_use]
pub fn child_object<'a>(json: &'a str, field: &str) -> Option<&'a str> {
    let value = field_value(json, field)?;
    value.starts_with('{').then_some(value)
}

fn decode_shift(json: &str, field: &str) -> Result<Shift, String> {
    let value =
        field_value(json, field).ok_or_else(|| format!("tectonic:config_noise has no {field}"))?;
    if value.starts_with('"') {
        let name = string_field(json, field)
            .ok_or_else(|| format!("tectonic:config_noise {field} is not a plain id"))?;
        Ok(Shift::Density(name.to_owned()))
    } else {
        let number = value
            .trim()
            .parse::<i32>()
            .map_err(|_| format!("tectonic:config_noise {field} is not a number or id: {value}"))?;
        Ok(Shift::Constant(number))
    }
}

/// Decode one carried node, walking through the wrappers the artefact uses.
pub fn decode_config_noise(json: &str) -> Result<ConfigNoiseSpec, String> {
    let mut node = json;
    for depth in 0..4 {
        match string_field(node, "type") {
            Some("tectonic:config_noise") => break,
            Some("minecraft:flat_cache" | "minecraft:cache_2d" | "minecraft:cache_3d") => {
                node = child_object(node, "argument")
                    .ok_or_else(|| format!("wrapper at depth {depth} has no object `argument`"))?;
            }
            Some(other) => {
                return Err(format!("not a tectonic:config_noise node: {other}"));
            }
            None => return Err("density node has no `type`".to_owned()),
        }
        if depth == 3 {
            return Err("density node wrapper chain is too deep".to_owned());
        }
    }
    let noise = string_field(node, "noise")
        .ok_or_else(|| "tectonic:config_noise has no string `noise`".to_owned())?;
    let key = string_field(node, "key")
        .ok_or_else(|| "tectonic:config_noise has no string `key`".to_owned())?;
    Ok(ConfigNoiseSpec {
        noise: noise.to_owned(),
        key: key.to_owned(),
        shift_x: decode_shift(node, "shift_x")?,
        shift_z: decode_shift(node, "shift_z")?,
    })
}

// Amplitudes and first octaves are copied verbatim from the carried noise JSON
// files. A noise id the artefact does not define falls back to one octave.
const CONTINENTALNESS_FIRST: i32 = -10;
const CONTINENTALNESS_AMPLITUDES: &[f64] = &[1.75, 1.0, 2.0, 3.0, 2.0, 2.0, 1.0, 1.0, 1.0];
const EROSION_FIRST: i32 = -10;
const EROSION_AMPLITUDES: &[f64] = &[2.0, 1.75, 1.5, 1.5, 1.3, 1.0, 1.0, 1.0, 1.0];
const RIDGE_FIRST: i32 = -8;
const RIDGE_AMPLITUDES: &[f64] = &[1.0, 2.0, 1.0];
const ISLAND_FIRST: i32 = -8;
const ISLAND_AMPLITUDES: &[f64] = &[2.0, 1.0, 2.0, 3.0, 2.0, 2.0, 1.0, 1.0, 1.0];

// The two nested nodes name vanilla noises. The carried pack has no
// definition for them, and the pin exposes no noise lookup inside `decode`
// (it hands over only the JSON text), so there is no runtime reference to
// the installed game's shapes either. Copying vanilla's prepared-26.3
// tables here shipped reproduced Mojang data (PR #1840 item (b)); the
// shapes below are port-authored round tuning instead, pinned by
// `vanilla_noise_shapes_are_port_authored_not_copied`. This is recorded as
// a deviation in notes.md — the sampler is a stateless seeded gradient
// noise, never bit-identical vanilla Perlin, and these two nodes now
// differ from vanilla in frequency and amplitude mix as well.
const TEMPERATURE_FIRST: i32 = -9;
const TEMPERATURE_AMPLITUDES: &[f64] = &[1.0, 0.5, 1.0];
const VEGETATION_FIRST: i32 = -9;
const VEGETATION_AMPLITUDES: &[f64] = &[0.5, 1.0];

fn noise_definition(noise: &str) -> (i32, &'static [f64]) {
    match noise {
        "tectonic:parameter/continentalness" => (CONTINENTALNESS_FIRST, CONTINENTALNESS_AMPLITUDES),
        "tectonic:parameter/erosion" => (EROSION_FIRST, EROSION_AMPLITUDES),
        "tectonic:parameter/ridge" => (RIDGE_FIRST, RIDGE_AMPLITUDES),
        "tectonic:island/continents_a" | "tectonic:island/continents_b" => {
            (ISLAND_FIRST, ISLAND_AMPLITUDES)
        }
        "minecraft:temperature" => (TEMPERATURE_FIRST, TEMPERATURE_AMPLITUDES),
        "minecraft:vegetation" => (VEGETATION_FIRST, VEGETATION_AMPLITUDES),
        // No other noise is named by a carried node; a fall-through still
        // exists so an unknown id cannot crash a worldgen worker.
        _ => (0, &[1.0]),
    }
}

fn noise_salt(noise: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in noise.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn shift_offset(shift: &Shift) -> f64 {
    match shift {
        Shift::Constant(value) => f64::from(*value),
        Shift::Density(_) => 0.0,
    }
}

fn lattice(seed: i64, salt: u64, x: i32, y: i32, z: i32) -> u64 {
    let mut hash = (seed as u64).wrapping_add(salt);
    hash ^= (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash ^= (y as u64)
        .rotate_left(17)
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash ^= (z as u64)
        .rotate_left(31)
        .wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^= hash >> 30;
    hash = hash.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash ^= hash >> 27;
    hash = hash.wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

const GRADIENTS: [[f64; 3]; 12] = [
    [1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
    [1.0, -1.0, 0.0],
    [-1.0, -1.0, 0.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0],
    [0.0, -1.0, 1.0],
    [0.0, 1.0, -1.0],
    [0.0, -1.0, -1.0],
];

fn corner(seed: i64, salt: u64, cell: [i32; 3], delta: [f64; 3]) -> f64 {
    let gradient = GRADIENTS[(lattice(seed, salt, cell[0], cell[1], cell[2]) & 0xf) as usize % 12];
    gradient[0] * delta[0] + gradient[1] * delta[1] + gradient[2] * delta[2]
}

/// A seeded, stateless gradient noise: the same seed and position always give
/// the same value on every worldgen worker thread.
fn perlin(x: f64, y: f64, z: f64, seed: i64, salt: u64) -> f64 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - f64::from(xi);
    let yf = y - f64::from(yi);
    let zf = z - f64::from(zi);
    let u = fade(xf);
    let v = fade(yf);
    let w = fade(zf);
    let c000 = corner(seed, salt, [xi, yi, zi], [xf, yf, zf]);
    let c100 = corner(seed, salt, [xi + 1, yi, zi], [xf - 1.0, yf, zf]);
    let c010 = corner(seed, salt, [xi, yi + 1, zi], [xf, yf - 1.0, zf]);
    let c110 = corner(seed, salt, [xi + 1, yi + 1, zi], [xf - 1.0, yf - 1.0, zf]);
    let c001 = corner(seed, salt, [xi, yi, zi + 1], [xf, yf, zf - 1.0]);
    let c101 = corner(seed, salt, [xi + 1, yi, zi + 1], [xf - 1.0, yf, zf - 1.0]);
    let c011 = corner(seed, salt, [xi, yi + 1, zi + 1], [xf, yf - 1.0, zf - 1.0]);
    let c111 = corner(
        seed,
        salt,
        [xi + 1, yi + 1, zi + 1],
        [xf - 1.0, yf - 1.0, zf - 1.0],
    );
    let x00 = lerp(c000, c100, u);
    let x10 = lerp(c010, c110, u);
    let x01 = lerp(c001, c101, u);
    let x11 = lerp(c011, c111, u);
    lerp(lerp(x00, x10, v), lerp(x01, x11, v), w)
}

/// Sample a decoded `config_noise` node at one block position and world seed.
#[must_use]
pub fn sample_config_noise(spec: &ConfigNoiseSpec, position: [i32; 3], seed: i64) -> f64 {
    let (first, amplitudes) = noise_definition(&spec.noise);
    let salt = noise_salt(&spec.noise);
    let x = f64::from(position[0]) + shift_offset(&spec.shift_x);
    let y = f64::from(position[1]);
    let z = f64::from(position[2]) + shift_offset(&spec.shift_z);
    let mut sum = 0.0;
    let mut norm = 0.0;
    for (octave, amplitude) in amplitudes.iter().enumerate() {
        let frequency = 2f64.powi(first + octave as i32);
        sum += amplitude
            * perlin(
                x * frequency,
                y * frequency,
                z * frequency,
                seed,
                salt.wrapping_add(octave as u64),
            );
        norm += amplitude;
    }
    let noise = if norm == 0.0 { 0.0 } else { sum / norm };
    noise + config_value(&spec.key)
}

/// The declared `[min, max]` of a decoded noise node, bounded by every sample.
#[must_use]
pub fn config_noise_range(spec: &ConfigNoiseSpec) -> [f32; 2] {
    let centre = config_value(&spec.key);
    [(centre - 2.0) as f32, (centre + 2.0) as f32]
}

/// Resolve a short `word` argument to a carried node id. The dispatcher at
/// this pin refuses `:`/`/` in a `word`, so the readout takes a bare alias and
/// names the exact carried node in its reply. All seven `config_noise` nodes
/// have an alias (plus the `deep_ocean_depth` constant control).
#[must_use]
pub fn resolve_id(alias: &str) -> Option<String> {
    ["", "tectonic:__constants/noise/", "tectonic:__constants/"]
        .into_iter()
        .map(|prefix| format!("{prefix}{alias}"))
        .find(|candidate| carried_node(candidate).is_some())
}

/// The embedded carried nodes the diagnostic command can sample: every one of
/// the seven `config_noise` files in `__constants/noise/` plus the constant
/// control. Each JSON string is verbatim from the carried data pack.
#[must_use]
pub fn carried_node(id: &str) -> Option<&'static str> {
    match id {
        "tectonic:__constants/noise/continents" => Some(CARRIED_NOISE_CONTINENTS),
        "tectonic:__constants/noise/erosion" => Some(CARRIED_NOISE_EROSION),
        "tectonic:__constants/noise/ridge" => Some(CARRIED_NOISE_RIDGE),
        "tectonic:__constants/noise/island_a" => Some(CARRIED_NOISE_ISLAND_A),
        "tectonic:__constants/noise/island_b" => Some(CARRIED_NOISE_ISLAND_B),
        "tectonic:__constants/noise/temperature" => Some(CARRIED_NOISE_TEMPERATURE),
        "tectonic:__constants/noise/vegetation" => Some(CARRIED_NOISE_VEGETATION),
        "tectonic:__constants/deep_ocean_depth" => Some(CARRIED_CONSTANT_DEEP_OCEAN_DEPTH),
        _ => None,
    }
}

/// Sample one embedded carried node by id, for the `/tectonic density` readout.
pub fn sample_carried(id: &str, position: [i32; 3], seed: i64) -> Result<f64, String> {
    let json = carried_node(id).ok_or_else(|| format!("unknown carried density node: {id}"))?;
    match string_field(json, "type") {
        Some("tectonic:config_constant") => {
            let key = string_field(json, "key")
                .ok_or_else(|| "config_constant node has no `key`".to_owned())?;
            Ok(config_value(key))
        }
        Some("tectonic:config_noise" | "minecraft:flat_cache") => Ok(sample_config_noise(
            &decode_config_noise(json)?,
            position,
            seed,
        )),
        Some(other) => Err(format!("unsupported carried density type: {other}")),
        None => Err("carried density node has no `type`".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_named_by_the_carried_data_has_a_default() {
        // The 25 keys the data-contract tool extracted from the jar. A typo or
        // a dropped default must fail here, not silently sample 0 in game.
        let keys = [
            "cheese_additive",
            "cheese_enabled",
            "continents",
            "deep_ocean_depth",
            "depth_cutoff_size",
            "depth_cutoff_start",
            "elevation_boost",
            "erosion",
            "flat_terrain_skew",
            "island",
            "jungle_pillars",
            "lava_tunnels",
            "max_y",
            "min_y",
            "noodle_additive",
            "noodle_enabled",
            "ocean_depth",
            "ocean_offset",
            "ridge",
            "rolling_hills",
            "spaghetti_enabled",
            "temperature",
            "underground_rivers",
            "vegetation",
            "vertical_scale",
        ];
        for key in keys {
            assert!(
                CONFIG_DEFAULTS.iter().any(|(name, _)| *name == key),
                "config default for {key} is missing"
            );
        }
        assert_eq!(
            CONFIG_DEFAULTS.len(),
            keys.len(),
            "table has an unexpected key"
        );
    }

    #[test]
    fn defaults_match_the_upstream_config_state() {
        let cases = [
            ("vertical_scale", 1.125),
            ("ocean_offset", -0.8),
            ("underground_rivers", -1.0),
            ("ocean_depth", -0.22),
            ("deep_ocean_depth", -0.45),
            ("cheese_additive", 0.27),
            ("noodle_additive", -0.075),
            ("min_y", -64.0),
            ("max_y", 320.0),
        ];
        for (key, want) in cases {
            assert_eq!(config_value(key), want, "wrong default for {key}");
        }
    }

    #[test]
    fn unknown_key_falls_through_to_zero() {
        assert_eq!(config_value("not_a_tectonic_key"), 0.0);
    }

    #[test]
    fn string_field_reads_a_density_function_key() {
        let json = r#"{"type": "tectonic:config_constant", "key": "ocean_depth"}"#;
        assert_eq!(string_field(json, "key"), Some("ocean_depth"));
        assert_eq!(string_field(json, "type"), Some("tectonic:config_constant"));
        assert_eq!(string_field(json, "absent"), None);
    }

    #[test]
    fn every_named_type_is_registered_or_known_blocked() {
        // Keeps the Rust declaration and the data-contract census in sync.
        let blocked = ["tectonic:invert", "tectonic:config_clamp"];
        for name in NAMED_CUSTOM_TYPES {
            assert!(
                REGISTERED_TYPES.contains(name) || blocked.contains(name),
                "{name} is neither registered nor recorded as blocked"
            );
        }
    }

    // ---- slice 2: child-node decode + deterministic noise sampling --------

    #[test]
    fn config_noise_decodes_the_carried_continents_node() {
        let spec = decode_config_noise(CARRIED_NOISE_CONTINENTS).expect("continents node");
        assert_eq!(spec.noise, "tectonic:parameter/continentalness");
        assert_eq!(spec.key, "continents");
        assert_eq!(
            spec.shift_x,
            Shift::Density("minecraft:shift_x".to_owned()),
            "the carried string shift_x must survive decoding"
        );
        assert_eq!(
            spec.shift_z,
            Shift::Density("minecraft:shift_z".to_owned()),
            "the carried string shift_z must survive decoding"
        );
    }

    #[test]
    fn child_node_helper_reaches_the_flat_cache_argument() {
        let argument = child_object(CARRIED_NOISE_TEMPERATURE, "argument")
            .expect("the carried flat_cache node has an argument child");
        assert_eq!(
            string_field(argument, "type"),
            Some("tectonic:config_noise")
        );
        let spec = decode_config_noise(CARRIED_NOISE_TEMPERATURE).expect("nested node");
        assert_eq!(spec.noise, "minecraft:temperature");
        assert_eq!(spec.key, "temperature");
    }

    #[test]
    fn carried_island_noise_keeps_the_zero_shift_values() {
        let spec = decode_config_noise(CARRIED_NOISE_ISLAND_A).expect("island_a node");
        assert_eq!(spec.shift_x, Shift::Constant(0));
        assert_eq!(spec.shift_z, Shift::Constant(0));
        assert_eq!(spec.noise, "tectonic:island/continents_a");
    }

    #[test]
    fn carried_continents_noise_differs_from_a_constant_control() {
        let spec = decode_config_noise(CARRIED_NOISE_CONTINENTS).expect("continents node");
        let sampled = sample_config_noise(&spec, [0, 64, 0], 20261105);
        let constant = config_value("deep_ocean_depth");
        assert!(
            (sampled - -0.096022).abs() < 1e-6,
            "the carried sampler changed: [0,64,0] seed 20261105 gave {sampled}"
        );
        assert!(
            sampled != 0.0,
            "the noise node fell through to the config_constant value 0.0"
        );
        assert!(
            (sampled - constant).abs() > 1e-6,
            "the noise node sampled the constant control value {constant}"
        );
        assert!(
            sampled.is_finite() && (-1.5..=1.5).contains(&sampled),
            "the sampler left the carried amplitude range: {sampled}"
        );
    }

    #[test]
    fn readout_aliases_resolve_to_carried_node_ids() {
        assert_eq!(
            resolve_id("continents").as_deref(),
            Some("tectonic:__constants/noise/continents")
        );
        assert_eq!(
            resolve_id("deep_ocean_depth").as_deref(),
            Some("tectonic:__constants/deep_ocean_depth")
        );
        assert_eq!(resolve_id("no_such_node"), None);
    }

    #[test]
    fn sampling_is_pure_at_the_fixed_seed() {
        let spec = decode_config_noise(CARRIED_NOISE_CONTINENTS).expect("continents node");
        let a = sample_config_noise(&spec, [0, 64, 0], 20261105);
        let b = sample_config_noise(&spec, [0, 64, 0], 20261105);
        let other = sample_config_noise(&spec, [3, 64, 0], 20261105);
        assert_eq!(a, b, "the same seed and position must give the same value");
        assert_ne!(a, other, "a different x must give a different value");
    }

    // ---- slice 3: nested (flat_cache) node parity for every carried noise ----

    #[test]
    fn nested_config_noise_aliases_decode_the_carried_key_and_noise() {
        // The two aliases whose carried node is a flat_cache wrapper. They must
        // resolve to the exact nested node and decode its argument's key/noise;
        // the previous package carried only temperature's raw JSON, not a
        // readout alias for vegetation.
        for (alias, noise, key) in [
            ("temperature", "minecraft:temperature", "temperature"),
            ("vegetation", "minecraft:vegetation", "vegetation"),
        ] {
            let id = resolve_id(alias)
                .unwrap_or_else(|| panic!("no readout alias resolves for {alias}"));
            assert_eq!(
                id,
                format!("tectonic:__constants/noise/{alias}"),
                "wrong carried id for {alias}"
            );
            let spec = decode_config_noise(
                carried_node(&id).unwrap_or_else(|| panic!("no carried node for {id}")),
            )
            .unwrap_or_else(|e| panic!("{id} did not decode: {e}"));
            assert_eq!(spec.noise, noise, "wrong nested noise for {alias}");
            assert_eq!(spec.key, key, "wrong nested key for {alias}");
        }
    }

    #[test]
    fn nested_temperature_sample_is_not_a_config_fall_through() {
        // The flat_cache wrapper must decode to its argument's
        // `minecraft:temperature` noise, not fall through to the key's 0.0
        // default. Before the vanilla noise definition was added, the sampler
        // returned exactly 0.000000 at this point.
        let value = sample_carried(
            "tectonic:__constants/noise/temperature",
            [0, 64, 0],
            20261105,
        )
        .expect("the nested temperature node resolves and samples");
        assert!(
            value.is_finite(),
            "the nested temperature sample is not finite"
        );
        assert_ne!(
            value, 0.0,
            "the nested node fell through to config_constant 0.0"
        );
        assert_ne!(
            value,
            config_value("deep_ocean_depth"),
            "the nested node sampled the constant control"
        );
    }

    #[test]
    fn vanilla_noise_shapes_are_port_authored_not_copied() {
        // PR #1840 item (b): the sampler named vanilla noises
        // `minecraft:temperature` / `minecraft:vegetation`, whose carried pack
        // defines no shape. The pin exposes no noise lookup inside `decode`
        // (only the JSON text), so copying vanilla's (base_octave,
        // amplitudes) tables into this file shipped reproduced vanilla data.
        // The shapes are port-authored round tuning instead; these exact
        // readouts at [0, 64, 0] seed 20261105 pin them.
        assert_eq!(
            noise_definition("minecraft:temperature"),
            (-9, &[1.0, 0.5, 1.0][..]),
            "temperature shape must be the authored (-9, [1.0, 0.5, 1.0]), \
             not the copied vanilla (-10, [1.5, 0, 1])"
        );
        assert_eq!(
            noise_definition("minecraft:vegetation"),
            (-9, &[0.5, 1.0][..]),
            "vegetation shape must be the authored (-9, [0.5, 1.0]), \
             not the copied vanilla (-8, [1, 1])"
        );
        let temperature = sample_carried(
            "tectonic:__constants/noise/temperature",
            [0, 64, 0],
            20261105,
        )
        .expect("the nested temperature node samples");
        assert!(
            (temperature - -0.203931).abs() < 1e-6,
            "authored temperature shape samples {temperature} at [0,64,0] seed 20261105"
        );
        let vegetation = sample_carried(
            "tectonic:__constants/noise/vegetation",
            [0, 64, 0],
            20261105,
        )
        .expect("the nested vegetation node samples");
        assert!(
            (vegetation - 0.113098).abs() < 1e-6,
            "authored vegetation shape samples {vegetation} at [0,64,0] seed 20261105"
        );
    }

    #[test]
    fn all_seven_carried_noise_nodes_sample_non_constant_values() {
        // The in-game parity leg reads all seven aliases at [0,64,0] seed
        // 20261105. Each must answer a finite value that is neither the
        // config_constant fall-through (0.0) nor the carried constant control
        // (-0.45); a node that does not resolve or samples 0 fails here first.
        let constant = config_value("deep_ocean_depth");
        for alias in [
            "continents",
            "erosion",
            "ridge",
            "island_a",
            "island_b",
            "temperature",
            "vegetation",
        ] {
            let id = resolve_id(alias)
                .unwrap_or_else(|| panic!("no readout alias resolves for {alias}"));
            let value = sample_carried(&id, [0, 64, 0], 20261105)
                .unwrap_or_else(|e| panic!("{alias} did not sample: {e}"));
            assert!(value.is_finite(), "{alias} sampled a non-finite value");
            assert_ne!(
                value, 0.0,
                "{alias} fell through to the config_constant 0.0"
            );
            assert_ne!(
                value, constant,
                "{alias} sampled the constant control {constant}"
            );
        }
    }
}
