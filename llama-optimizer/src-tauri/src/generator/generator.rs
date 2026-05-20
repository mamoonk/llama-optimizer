use serde::{Deserialize, Serialize};
use crate::benchmark::config::SingleBenchConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedCommands {
    pub inference: String,
    pub server: String,
    pub benchmark: String,
    pub model_path: String,
}

fn flag(config: &SingleBenchConfig) -> Vec<String> {
    let mut f = Vec::new();
    f.push(format!("-t {}", config.threads));
    f.push(format!("-ngl {}", config.gpu_layers));
    f.push(format!("-b {}", config.batch_size));
    f.push(format!("-ub {}", config.ubatch_size));
    f.push(format!("-c {}", config.ctx_size));
    f.push(format!("--cache-type-k {}", config.cache_type_k));
    f.push(format!("--cache-type-v {}", config.cache_type_v));
    if config.flash_attn {
        f.push("-fa".to_string());
    }
    if config.numa {
        f.push("--numa".to_string());
    }
    f
}

pub fn generate_commands(config: &SingleBenchConfig, model_path: &str) -> GeneratedCommands {
    let flags = flag(config);
    let mf = format!("-m \"{}\"", model_path);
    let inference = format!("llama-cli {} {} -p \"Hello\" -n 256", mf, flags.join(" "));
    let server = format!("llama-server {} {} --host 0.0.0.0 --port 8080{}",
        mf, flags.join(" "),
        if config.cont_batching { " -cb" } else { "" });
    let benchmark = format!("llama-bench {} {} -p 512 -n 128 -r 2 -o json", mf, flags.join(" "));
    GeneratedCommands { inference, server, benchmark, model_path: model_path.to_string() }
}
