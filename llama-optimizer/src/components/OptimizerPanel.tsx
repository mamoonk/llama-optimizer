import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer,
  ScatterChart, Scatter, CartesianGrid, Legend,
} from "recharts";
import type { BenchmarkMode, HardwareInfo, ModelInfo, RunResult, OptimizationResult, SingleBenchConfig } from "../types";
import { useAppContext } from "../AppContext";

function configLabel(c: SingleBenchConfig): string {
  return `t${c.threads}_g${c.gpu_layers}_b${c.batch_size}_fa${c.flash_attn ? 1 : 0}_${c.cache_type_k}_${c.cache_type_v}`;
}

const MODES: BenchmarkMode[] = ["Turbo", "Balanced", "LowVRAM", "LongContext", "Server"];

export default function OptimizerPanel() {
  const { analyzedModel } = useAppContext();
  const [mode, setMode] = useState<BenchmarkMode>("Turbo");
  const [hardware, setHardware] = useState<HardwareInfo | null>(null);
  const [model, setModel] = useState<ModelInfo | null>(null);
  const [results, _setResults] = useState<RunResult[]>([]);
  const [optimized, setOptimized] = useState<OptimizationResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<HardwareInfo>("scan_hardware").then(setHardware).catch(() => {});
  }, []);

  useEffect(() => {
    if (analyzedModel?.path && !model) {
      invoke<ModelInfo>("analyze_model", { path: analyzedModel.path })
        .then(setModel)
        .catch(() => {});
    }
  }, [analyzedModel]);

  const handleOptimize = useCallback(async () => {
    if (!hardware || !model) return;
    setLoading(true);
    setError(null);
    setOptimized(null);
    try {
      const result = await invoke<OptimizationResult>("run_optimization", { mode, hardware, model, results });
      setOptimized(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, [mode, hardware, model, results]);

  const barData = (optimized?.ranked ?? []).slice(0, 15).map((sc) => ({
    name: configLabel(sc.config).slice(0, 16),
    score: +(sc.score * 100).toFixed(1),
    measured: sc.is_measured,
  }));

  const scatterData = (optimized?.ranked ?? []).map((sc) => ({
    memory_gb: +sc.memory_gb.toFixed(1),
    score: +(sc.score * 100).toFixed(1),
    measured: sc.is_measured,
    label: configLabel(sc.config).slice(0, 10),
  }));

  return (
    <div className="optimizer-panel">
      <h1>Optimization Engine</h1>

      <section className="card">
        <h2>Inputs</h2>
        <div className="config-grid">
          <label>
            Mode
            <select value={mode} onChange={(e) => setMode(e.target.value as BenchmarkMode)}>
              {MODES.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
          </label>
          <label>
            Model
            <input type="text" value={model?.file_name ?? ""} placeholder="Analyze a model first" className="text-input" disabled />
          </label>
        </div>
        {model && <p style={{ fontSize: 13, color: "var(--text-muted)", marginTop: 8 }}>{model.file_name} &mdash; {model.parameter_count_label} &mdash; {model.quantization}</p>}
        {results.length > 0 && <p style={{ fontSize: 13, color: "var(--text-muted)", marginTop: 4 }}>{results.length} benchmark result(s) loaded</p>}
        <div style={{ marginTop: 12, display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button onClick={handleOptimize} disabled={loading || !model} className="btn-primary">
            {loading ? "Optimizing..." : "Run Optimization"}
          </button>
        </div>
        {error && <p className="error-text">{error}</p>}
      </section>

      {optimized && (
        <>
          <section className="card">
            <h2>Best Configuration</h2>
            <div className="grid-2col">
              <div><strong>Score:</strong> {(optimized.best.score * 100).toFixed(1)}%</div>
              <div><strong>Measured:</strong> {optimized.total_measured}/{optimized.total_candidates} configs</div>
            </div>
            <div className="config-grid" style={{ marginTop: 12 }}>
              <label>Threads <input type="text" value={optimized.best.config.threads} className="text-input" readOnly /></label>
              <label>GPU Layers <input type="text" value={optimized.best.config.gpu_layers} className="text-input" readOnly /></label>
              <label>Batch Size <input type="text" value={optimized.best.config.batch_size} className="text-input" readOnly /></label>
              <label>UBatch Size <input type="text" value={optimized.best.config.ubatch_size} className="text-input" readOnly /></label>
              <label>Flash Attn <input type="text" value={optimized.best.config.flash_attn ? "Yes" : "No"} className="text-input" readOnly /></label>
              <label>Cache K/V <input type="text" value={`${optimized.best.config.cache_type_k} / ${optimized.best.config.cache_type_v}`} className="text-input" readOnly /></label>
            </div>
          </section>

          <section className="card">
            <h2>Ranked Configs (Top 15)</h2>
            <table className="result-table">
              <thead>
                <tr><th>#</th><th>Config</th><th>Score</th><th>Measured</th></tr>
              </thead>
              <tbody>
                {optimized.ranked.slice(0, 15).map((sc, i) => (
                  <tr key={configLabel(sc.config)}>
                    <td>{i + 1}</td>
                    <td className="cell-mono">{configLabel(sc.config).slice(0, 22)}</td>
                    <td>{(sc.score * 100).toFixed(1)}%</td>
                    <td>{sc.is_measured ? <span style={{ color: "var(--green)" }}>Yes</span> : "No"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>

          {barData.length > 0 && (
            <section className="card">
              <h2>Score Comparison (Top 15)</h2>
              <ResponsiveContainer width="100%" height={300}>
                <BarChart data={barData} margin={{ top: 20, right: 30, left: 20, bottom: 60 }}>
                  <XAxis dataKey="name" tick={{ fontSize: 10, fill: "var(--text-muted)" }} angle={-30} textAnchor="end" />
                  <YAxis tick={{ fontSize: 11, fill: "var(--text-muted)" }} unit="%" />
                  <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} labelStyle={{ color: "var(--text)" }} />
                  <Bar dataKey="score" fill="var(--accent)" name="Score (%)" />
                </BarChart>
              </ResponsiveContainer>
            </section>
          )}

          {scatterData.length > 1 && (
            <section className="card">
              <h2>Score vs Memory (Pareto View)</h2>
              <ResponsiveContainer width="100%" height={300}>
                <ScatterChart margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                  <CartesianGrid strokeDasharray="3 3" stroke="var(--border)" />
                  <XAxis dataKey="memory_gb" name="Memory" unit=" GB" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
                  <YAxis dataKey="score" name="Score" unit="%" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
                  <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} cursor={{ strokeDasharray: "3 3" }} />
                  <Legend wrapperStyle={{ fontSize: 12 }} />
                  <Scatter data={scatterData.filter((d) => d.measured)} fill="var(--green)" name="Measured" />
                  <Scatter data={scatterData.filter((d) => !d.measured)} fill="var(--accent)" name="Predicted" />
                </ScatterChart>
              </ResponsiveContainer>
            </section>
          )}
        </>
      )}
    </div>
  );
}
