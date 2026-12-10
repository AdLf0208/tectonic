//! Tectonic for Horizon 26.3 — the one `impl Hooks` at the crate root.
//!
//! The carried data (density functions, noise, features, tags, lang) is packed
//! verbatim. The glue registers the two density-function types the pin can
//! decode faithfully — `tectonic:config_constant` and `tectonic:config_noise`
//! (with a child-node decoder in [`runtime`]) — and adds the `/tectonic density`
//! readout so a sampled node can be proved in game. All values and parsing live
//! in [`runtime`]; this file is only the typed SDK surface.

use std::sync::Arc;

use mod_api::{
    self, Command, CommandArgumentValue, CommandSource, DensityFunction, DensityFunctionType, Flow,
    Hooks, RegisterCommandsEvent, Registrar, RegistrationContext, RunModCommandEvent, ServerHost,
    Text,
};

mod runtime;

use runtime::ConfigNoiseSpec;

/// The seed of the e2e world. The pin exposes no seed reader to a command, so
/// the diagnostic readout states this seed explicitly and uses it for every
/// sample (recorded in `notes.md`).
const READOUT_SEED: i64 = 20261105;

/// A density function whose value does not depend on position: exactly what
/// upstream's `ConfigConstant` returns (`compute`/`fillArray` both write the
/// configured value, `minValue`/`maxValue` are that value).
struct Constant(f64);

impl DensityFunction for Constant {
    fn range(&self) -> [f32; 2] {
        let v = self.0 as f32;
        [v, v]
    }

    fn varies_with_y(&self) -> bool {
        false
    }

    fn sample(&self, _position: [i32; 3], _seed: i64) -> f32 {
        self.0 as f32
    }
}

/// Reads one `{"type": "tectonic:config_constant", "key": "…"}` node.
struct ConfigConstantType;

impl DensityFunctionType for ConfigConstantType {
    fn decode(&self, json: &str) -> Result<Arc<dyn DensityFunction>, String> {
        let key = runtime::string_field(json, "key")
            .ok_or_else(|| "tectonic:config_constant has no string `key`".to_string())?;
        Ok(Arc::new(Constant(runtime::config_value(key))))
    }
}

/// One decoded `tectonic:config_noise`: a named noise sampled at the block
/// position with the carried shift fields and the configured key's value.
struct NoiseDensity {
    spec: ConfigNoiseSpec,
}

impl DensityFunction for NoiseDensity {
    fn range(&self) -> [f32; 2] {
        runtime::config_noise_range(&self.spec)
    }

    fn sample(&self, position: [i32; 3], seed: i64) -> f32 {
        runtime::sample_config_noise(&self.spec, position, seed) as f32
    }
}

/// Reads a `{"type": "tectonic:config_noise", "noise": …, "key": …,
/// "shift_x": 0|id, "shift_z": 0|id}` node, including the `flat_cache`-wrapped
/// shape the artefact carries for temperature and vegetation.
struct ConfigNoiseType;

impl DensityFunctionType for ConfigNoiseType {
    fn decode(&self, json: &str) -> Result<Arc<dyn DensityFunction>, String> {
        let spec = runtime::decode_config_noise(json)?;
        Ok(Arc::new(NoiseDensity { spec }))
    }
}

#[derive(Default)]
struct Mod;

impl Mod {
    /// `/tectonic density <node> <x> <y> <z>` samples one embedded carried node.
    fn density_reply(alias: &str, position: [i32; 3]) -> String {
        let Some(id) = runtime::resolve_id(alias) else {
            return format!("density {alias}: unknown carried density node: {alias}");
        };
        match runtime::sample_carried(&id, position, READOUT_SEED) {
            Ok(value) => format!(
                "density {id} [{},{},{}] seed {READOUT_SEED} = {value:.6}",
                position[0], position[1], position[2]
            ),
            Err(reason) => format!("density {id}: {reason}"),
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        // The id is namespace-qualified by the registrar to `tectonic:<name>`.
        registrar.register_density_function_type("config_constant", ConfigConstantType);
        registrar.register_density_function_type("config_noise", ConfigNoiseType);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        // A `word` argument: the dispatcher at this pin refuses `id`/`text`
        // usages (measured: the whole command tree vanished with `<id:id>`).
        // `continents` resolves to the carried
        // `tectonic:__constants/noise/continents` node in `runtime`.
        event.commands.push(Command::op(
            "tectonic density <node:word> <x:integer> <y:integer> <z:integer>",
            2,
        ));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("tectonic") {
            return Flow::Continue;
        }
        let Some(CommandArgumentValue::String(id)) = event.command.argument("node") else {
            return Flow::Continue;
        };
        let coordinate = |name: &str| match event.command.argument(name) {
            Some(CommandArgumentValue::Integer(value)) => Some(*value),
            _ => None,
        };
        let (Some(x), Some(y), Some(z)) = (coordinate("x"), coordinate("y"), coordinate("z"))
        else {
            return Flow::Continue;
        };
        let line = Self::density_reply(id, [x, y, z]);
        match event.source {
            CommandSource::Player { player, .. } => {
                let _ = player.tell(host, Text::literal(line));
            }
            _ => {
                let _ = host.messages().broadcast(Text::literal(line));
            }
        }
        Flow::Cancel
    }
}
