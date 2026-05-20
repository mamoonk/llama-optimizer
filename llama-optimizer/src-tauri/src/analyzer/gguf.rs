use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub path: String,
    pub file_name: String,
    pub file_size_bytes: u64,
    pub architecture: String,
    pub parameter_count: u64,
    pub parameter_count_label: String,
    pub quantization: String,
    pub quantization_raw: u32,
    pub block_count: u64,
    pub embedding_length: u64,
    pub head_count: u64,
    pub head_count_kv: u64,
    pub context_length: u64,
    pub feed_forward_length: u64,
    pub rope_freq_base: Option<f64>,
    pub rope_scaling: Option<String>,
    pub tensor_count: u64,
    pub gguf_version: String,
}

pub fn analyze_gguf(path: &str) -> Result<ModelInfo, String> {
    let file_path = std::path::Path::new(path);
    if !file_path.exists() {
        return Err(format!("File not found: {}", path));
    }

    let file_size = std::fs::metadata(path)
        .map_err(|e| format!("Failed to read file metadata: {}", e))?
        .len();

    let file_name = file_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let mut container = gguf_rs::get_gguf_container(path)
        .map_err(|e| format!("Failed to open GGUF file: {}", e))?;

    let model = container
        .decode()
        .map_err(|e| format!("Failed to decode GGUF file: {}", e))?;

    let gguf_version = model.get_version();
    let architecture = model.model_family();
    let tensor_count = model.num_tensor();
    let file_type_label = model.file_type();
    let param_label = model.model_parameters();

    let metadata = model.metadata();
    let parameter_count = extract_u64(metadata, "general.parameter_count")
        .or_else(|| {
            let raw_params: u64 = model.tensors().iter().map(|t| t.size as u64).sum();
            if raw_params > 0 { Some(raw_params) } else { None }
        })
        .unwrap_or(0);

    let block_count = extract_u64(metadata, "llama.block_count")
        .or_else(|| extract_u64(metadata, "bert.block_count"))
        .or_else(|| extract_u64(metadata, "n_expert"))
        .unwrap_or(0);

    let embedding_length = extract_u64(metadata, "llama.embedding_length")
        .or_else(|| extract_u64(metadata, "bert.embedding_length"))
        .or_else(|| extract_u64(metadata, "n_embd"))
        .unwrap_or(0);

    let head_count = extract_u64(metadata, "llama.attention.head_count")
        .or_else(|| extract_u64(metadata, "bert.attention.head_count"))
        .or_else(|| extract_u64(metadata, "n_head"))
        .unwrap_or(0);

    let head_count_kv = extract_u64(metadata, "llama.attention.head_count_kv")
        .or_else(|| extract_u64(metadata, "n_head_kv"))
        .unwrap_or(head_count);

    let context_length = extract_u64(metadata, "llama.context_length")
        .or_else(|| extract_u64(metadata, "bert.context_length"))
        .or_else(|| extract_u64(metadata, "n_ctx_train"))
        .unwrap_or(2048);

    let feed_forward_length = extract_u64(metadata, "llama.feed_forward_length")
        .or_else(|| extract_u64(metadata, "bert.feed_forward_length"))
        .or_else(|| extract_u64(metadata, "n_ff"))
        .unwrap_or(0);

    let rope_freq_base = metadata
        .get("llama.rope.freq_base")
        .and_then(|v| v.as_f64());

    let rope_scaling = metadata
        .get("llama.rope.scaling.type")
        .and_then(|v| v.as_str().map(|s| s.to_string()));

    let quantization_raw = metadata
        .get("general.file_type")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;

    let quantization = if !file_type_label.is_empty() && file_type_label != "unknown" {
        file_type_label
    } else {
        infer_quantization(quantization_raw)
    };

    Ok(ModelInfo {
        path: path.to_string(),
        file_name,
        file_size_bytes: file_size,
        architecture,
        parameter_count,
        parameter_count_label: param_label,
        quantization,
        quantization_raw,
        block_count,
        embedding_length,
        head_count,
        head_count_kv,
        context_length,
        feed_forward_length,
        rope_freq_base,
        rope_scaling,
        tensor_count,
        gguf_version,
    })
}

fn extract_u64(metadata: &std::collections::BTreeMap<String, Value>, key: &str) -> Option<u64> {
    metadata.get(key).and_then(|v| match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.parse::<u64>().ok(),
        _ => None,
    })
}

fn infer_quantization(raw: u32) -> String {
    match raw {
        0 => "F32".to_string(),
        1 => "F16".to_string(),
        2 => "Q4_0".to_string(),
        3 => "Q4_1".to_string(),
        4 => "Q4_2".to_string(),
        5 => "Q4_3".to_string(),
        6 => "Q5_0".to_string(),
        7 => "Q5_1".to_string(),
        8 => "Q8_0".to_string(),
        9 => "Q8_1".to_string(),
        10 => "Q2_K".to_string(),
        11 => "Q3_K".to_string(),
        12 => "Q4_K".to_string(),
        13 => "Q5_K".to_string(),
        14 => "Q6_K".to_string(),
        15 => "IQ2_XXS".to_string(),
        16 => "IQ2_XS".to_string(),
        17 => "IQ3_XXS".to_string(),
        18 => "IQ1_S".to_string(),
        19 => "IQ4_NL".to_string(),
        20 => "IQ3_S".to_string(),
        21 => "IQ2_S".to_string(),
        22 => "IQ4_XS".to_string(),
        23 => "IQ1_M".to_string(),
        24 => "BF16".to_string(),
        _ => format!("Unknown({})", raw),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_nonexistent_file() {
        let result = analyze_gguf("nonexistent.gguf");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not found"));
    }

    #[test]
    fn test_infer_quantization_known() {
        assert_eq!(infer_quantization(0), "F32");
        assert_eq!(infer_quantization(1), "F16");
        assert_eq!(infer_quantization(10), "Q2_K");
        assert_eq!(infer_quantization(12), "Q4_K");
        assert_eq!(infer_quantization(14), "Q6_K");
    }

    #[test]
    fn test_infer_quantization_unknown() {
        let result = infer_quantization(999);
        assert!(result.starts_with("Unknown"));
    }

    #[test]
    fn test_extract_u64_from_number() {
        let mut map = std::collections::BTreeMap::new();
        map.insert("test".to_string(), Value::from(42u64));
        assert_eq!(extract_u64(&map, "test"), Some(42));
    }

    #[test]
    fn test_extract_u64_from_string() {
        let mut map = std::collections::BTreeMap::new();
        map.insert("test".to_string(), Value::from("4096"));
        assert_eq!(extract_u64(&map, "test"), Some(4096));
    }

    #[test]
    fn test_extract_u64_missing_key() {
        let map = std::collections::BTreeMap::new();
        assert_eq!(extract_u64(&map, "nonexistent"), None);
    }
}
