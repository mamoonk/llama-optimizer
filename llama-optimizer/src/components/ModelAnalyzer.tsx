import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { PieChart, Pie, Cell, Tooltip, ResponsiveContainer, Legend } from "recharts";
import type { ModelInfo, InferenceConfig, ResourceEstimate } from "../types";
import { useAppContext } from "../AppContext";

const COLORS = ["var(--accent)", "var(--orange)", "var(--green)"];

export default function ModelAnalyzer() {
  const { setAnalyzedModel } = useAppContext();
  const [modelPath, setModelPath] = useState("");
  const [model, setModel] = useState<ModelInfo | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [dragOver, setDragOver] = useState(false);

  const [config, setConfig] = useState<InferenceConfig>({
    context_size: 4096, batch_size: 512, gpu_layers: 0,
    flash_attention: false, kv_cache_quant: "f16",
  });

  const [estimate, setEstimate] = useState<ResourceEstimate | null>(null);

  const handleBrowse = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "GGUF Models", extensions: ["gguf"] }],
      });
      if (selected) {
        setModelPath(selected);
        handleLoadModel(selected);
      }
    } catch { /* ignore */ }
  };

  const handleLoadModel = async (path?: string) => {
    const p = path ?? modelPath;
    if (!p.trim()) return;
    setLoading(true);
    setError(null);
    setModel(null);
    setEstimate(null);
    try {
      const result = await invoke<ModelInfo>("analyze_model", { path: p });
      setModel(result);
      setAnalyzedModel({
        path: p,
        name: result.file_name,
        context_length: result.context_length,
        gpu_layers: 0,
        batch_size: 512,
        embedding_dim: result.embedding_length,
        architecture: result.architecture,
      });
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleEstimate = async () => {
    if (!model) return;
    try {
      const result = await invoke<ResourceEstimate>("estimate_resources", { model, config });
      setEstimate(result);
      setAnalyzedModel({
        path: modelPath,
        name: model.file_name,
        context_length: config.context_size,
        gpu_layers: config.gpu_layers,
        batch_size: config.batch_size,
        embedding_dim: model.embedding_length,
        architecture: model.architecture,
      });
    } catch (err) {
      setError(String(err));
    }
  };

  const handleDrop = useCallback(async (e: React.DragEvent) => {
    e.preventDefault();
    setDragOver(false);
    const file = e.dataTransfer.files[0];
    if (file && file.name.endsWith(".gguf")) {
      const filePath = (file as any).path ?? file.name;
      setModelPath(filePath);
      handleLoadModel(filePath);
    }
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setDragOver(true);
  }, []);

  const handleDragLeave = useCallback(() => setDragOver(false), []);

  function formatBytes(bytes: number): string {
    return `${(bytes / 1_000_000_000).toFixed(2)} GB`;
  }

  const pieData = estimate ? [
    { name: "Model Weights", value: +estimate.model_weights_gb.toFixed(1) },
    { name: "KV Cache", value: +estimate.kv_cache_gb.toFixed(1) },
    { name: "Other Overhead", value: +(estimate.total_vram_gb - estimate.model_weights_gb - estimate.kv_cache_gb).toFixed(1) },
  ].filter((d) => d.value > 0) : [];

  return (
    <div className="model-analyzer">
      <h1>Model Analyzer</h1>

      <section className="card">
        <h2>Select Model</h2>
        <div className="input-row">
          <input
            type="text"
            value={modelPath}
            onChange={(e) => setModelPath(e.target.value)}
            placeholder="Path to .gguf file, e.g. C:\Models\mistral.gguf"
            className="text-input"
          />
          <button onClick={handleBrowse} className="btn-primary">
            Browse
          </button>
          <button onClick={() => handleLoadModel()} disabled={loading} className="btn-primary">
            {loading ? "Loading..." : "Analyze"}
          </button>
        </div>
        <div
          className={`drop-zone ${dragOver ? "drop-active" : ""}`}
          onDrop={handleDrop}
          onDragOver={handleDragOver}
          onDragLeave={handleDragLeave}
        >
          {dragOver ? "Drop .gguf file here" : "Drag & drop a .gguf file here"}
        </div>
        {error && <p className="error-text">{error}</p>}
      </section>

      {model && (
        <>
          <section className="card">
            <h2>Model Metadata</h2>
            <div className="grid-3col">
              <div><strong>File:</strong> {model.file_name}</div>
              <div><strong>Size:</strong> {formatBytes(model.file_size_bytes)}</div>
              <div><strong>Architecture:</strong> {model.architecture}</div>
              <div><strong>Parameters:</strong> {model.parameter_count_label}</div>
              <div><strong>Quantization:</strong> {model.quantization}</div>
              <div><strong>GGUF:</strong> {model.gguf_version}</div>
              <div><strong>Layers:</strong> {model.block_count}</div>
              <div><strong>Embedding:</strong> {model.embedding_length}</div>
              <div><strong>Heads:</strong> {model.head_count} (KV: {model.head_count_kv})</div>
              <div><strong>Context:</strong> {model.context_length}</div>
              <div><strong>FFN:</strong> {model.feed_forward_length}</div>
              <div><strong>Tensors:</strong> {model.tensor_count}</div>
              {model.rope_freq_base && <div><strong>RoPE base:</strong> {model.rope_freq_base}</div>}
              {model.rope_scaling && <div><strong>RoPE scaling:</strong> {model.rope_scaling}</div>}
            </div>
          </section>

          <section className="card">
            <h2>Inference Configuration</h2>
            <div className="config-grid">
              <label>
                Context Size
                <input type="number" value={config.context_size}
                  onChange={(e) => setConfig({ ...config, context_size: Math.max(512, Number(e.target.value)) })}
                  min={512} max={524288} step={1024} />
              </label>
              <label>
                Batch Size
                <input type="number" value={config.batch_size}
                  onChange={(e) => setConfig({ ...config, batch_size: Math.max(1, Number(e.target.value)) })}
                  min={1} max={8192} />
              </label>
              <label>
                GPU Layers
                <input type="number" value={config.gpu_layers}
                  onChange={(e) => setConfig({ ...config, gpu_layers: Math.max(0, Number(e.target.value)) })}
                  min={0} max={model.block_count || 999} />
              </label>
              <label>
                KV Cache Quant
                <select value={config.kv_cache_quant}
                  onChange={(e) => setConfig({ ...config, kv_cache_quant: e.target.value })}>
                  <option value="f16">F16 (default)</option>
                  <option value="q8_0">Q8_0</option>
                  <option value="q4_0">Q4_0</option>
                  <option value="f32">F32</option>
                </select>
              </label>
              <label className="checkbox-label">
                <input type="checkbox" checked={config.flash_attention}
                  onChange={(e) => setConfig({ ...config, flash_attention: e.target.checked })} />
                Flash Attention
              </label>
            </div>
            <button onClick={handleEstimate} className="btn-primary" style={{ marginTop: 12 }}>
              Estimate Resources
            </button>
          </section>

          {estimate && (
            <section className="card">
              <h2>Resource Estimate</h2>
              <div className="grid-2col">
                <div><strong>Model Weights:</strong> {estimate.model_weights_gb} GB</div>
                <div><strong>KV Cache:</strong> {estimate.kv_cache_gb} GB ({(estimate.kv_cache_per_token_mb * 1000).toFixed(1)} MB/token)</div>
                <div><strong>Total VRAM:</strong> {estimate.total_vram_gb} GB</div>
                <div><strong>Total RAM:</strong> {estimate.total_ram_gb} GB</div>
                <div><strong>Fits in VRAM:</strong> {estimate.fits_in_vram ? "Yes" : "No"}</div>
                <div><strong>Max Context (VRAM):</strong> {estimate.max_context_possible_vram.toLocaleString()}</div>
                <div><strong>Max Context (RAM):</strong> {estimate.max_context_possible_ram.toLocaleString()}</div>
              </div>
              {estimate.warning && <p className="warning-text">{estimate.warning}</p>}
              {pieData.length > 0 && (
                <div style={{ marginTop: 12 }}>
                  <ResponsiveContainer width="100%" height={220}>
                    <PieChart>
                      <Pie data={pieData} dataKey="value" nameKey="name" cx="50%" cy="50%" innerRadius={50} outerRadius={90} label={({ name, value }) => `${name}: ${value} GB`}>
                        {pieData.map((_, i) => <Cell key={i} fill={COLORS[i % COLORS.length]} />)}
                      </Pie>
                      <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6 }} />
                      <Legend wrapperStyle={{ fontSize: 12 }} />
                    </PieChart>
                  </ResponsiveContainer>
                </div>
              )}
            </section>
          )}
        </>
      )}
    </div>
  );
}
