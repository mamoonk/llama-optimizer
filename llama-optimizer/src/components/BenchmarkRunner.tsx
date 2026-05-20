import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  BarChart, Bar, XAxis, YAxis, Tooltip, Legend, ResponsiveContainer,
  ScatterChart, Scatter, CartesianGrid,
} from "recharts";
import type { BenchmarkMode, SingleBenchConfig, RunResult, SyntheticResults, HardwareInfo } from "../types";
import { useAppContext } from "../AppContext";

const MODES: BenchmarkMode[] = ["Turbo", "Balanced", "LowVRAM", "LongContext", "Server"];

export default function BenchmarkRunner() {
  const { analyzedModel } = useAppContext();
  const [mode, setMode] = useState<BenchmarkMode>("Turbo");
  const [hardware, setHardware] = useState<HardwareInfo | null>(null);
  const [configs, setConfigs] = useState<SingleBenchConfig[]>([]);
  const [modelPath, setModelPath] = useState("");
  const [benchPath, setBenchPath] = useState<string | null>(null);
  const [allResults, setAllResults] = useState<RunResult[]>([]);
  const [synthetic, setSynthetic] = useState<SyntheticResults | null>(null);
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState(0);
  const [status, setStatus] = useState("");
  const [error, setError] = useState<string | null>(null);
  const abortRef = useRef(false);

  useEffect(() => {
    invoke<HardwareInfo>("scan_hardware").then(setHardware).catch(() => {});
  }, []);

  useEffect(() => {
    if (analyzedModel?.path) {
      setModelPath(analyzedModel.path);
    }
  }, [analyzedModel?.path]);

  const generateConfigs = useCallback(async () => {
    if (!hardware) return;
    setError(null);
    try {
      const result = await invoke<SingleBenchConfig[]>("get_benchmark_configs", { mode, hardware, model: null });
      setConfigs(result);
    } catch (err) {
      setError(String(err));
    }
  }, [mode, hardware]);

  useEffect(() => { generateConfigs(); }, [generateConfigs]);

  const handleCheckBench = async () => {
    try {
      const result = await invoke<string | null>("check_llama_bench", {
        installDir: modelPath ? modelPath.substring(0, modelPath.lastIndexOf("\\")) : "",
      });
      setBenchPath(result);
    } catch { setBenchPath(null); }
  };

  const handleRunSynthetic = async () => {
    setError(null);
    setStatus("Running synthetic benchmarks...");
    try {
      const result = await invoke<SyntheticResults>("run_synthetic_benchmarks");
      setSynthetic(result);
      setStatus("");
    } catch (err) {
      setError(String(err));
      setStatus("");
    }
  };

  const handleRunAll = async () => {
    if (!benchPath || !modelPath || configs.length === 0) return;
    setRunning(true);
    setError(null);
    setProgress(0);
    setStatus("Running benchmarks...");
    abortRef.current = false;

    const unlisten = await listen<RunResult>("benchmark-done", (event) => {
      setAllResults((prev) => [...prev, event.payload]);
    });

    try {
      for (let i = 0; i < configs.length; i++) {
        if (abortRef.current) break;
        setProgress(Math.round((i / configs.length) * 100));
        setStatus(`Running config ${i + 1}/${configs.length}`);
        await invoke<RunResult>("run_benchmark", { benchPath, config: configs[i], modelPath });
      }
      setProgress(100);
      setStatus("Done");
    } catch (err) {
      setError(String(err));
    } finally {
      unlisten();
      setRunning(false);
    }
  };

  const handleClear = () => {
    setAllResults([]);
    setSynthetic(null);
  };

  const succeeded = allResults.filter((r) => r.success && r.output);
  const barData = succeeded.map((r) => ({
    name: r.config_label.slice(0, 20),
    tg_avg: r.output!.tg_avg,
    pp_avg: r.output!.pp_avg,
  }));

  const scatterData = succeeded.map((r) => ({
    x: +(r.output!.tg_avg).toFixed(1),
    y: +(r.output!.pp_avg).toFixed(1),
    label: r.duration_ms > 5000 ? r.config_label.slice(0, 12) : "",
  }));

  return (
    <div className="benchmark-runner">
      <h1>Benchmark Runner</h1>

      <section className="card">
        <h2>Synthetic Benchmarks</h2>
        <p style={{ fontSize: 13, color: "var(--text-muted)", marginBottom: 12 }}>
          Measure raw hardware performance
        </p>
        <button onClick={handleRunSynthetic} className="btn-primary">Run Synthetic Benchmarks</button>
        {synthetic && (
          <div className="grid-3col" style={{ marginTop: 14 }}>
            <div><strong>Read:</strong> {synthetic.memory_read_gbs.toFixed(1)} GB/s</div>
            <div><strong>Write:</strong> {synthetic.memory_write_gbs.toFixed(1)} GB/s</div>
            <div><strong>Copy:</strong> {synthetic.memory_copy_gbs.toFixed(1)} GB/s</div>
            <div><strong>Triad:</strong> {synthetic.memory_triad_gbs.toFixed(1)} GB/s</div>
            <div><strong>MatMul MT:</strong> {synthetic.matrix_mul_gflops.toFixed(1)} GFLOP/s</div>
            <div><strong>MatMul ST:</strong> {synthetic.matrix_mul_single_gflops.toFixed(1)} GFLOP/s</div>
          </div>
        )}
      </section>

      <section className="card">
        <h2>Configuration</h2>
        <div className="config-grid">
          <label>
            Mode
            <select value={mode} onChange={(e) => setMode(e.target.value as BenchmarkMode)}>
              {MODES.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
          </label>
          <label>
            Model Path
            <input type="text" value={modelPath} onChange={(e) => setModelPath(e.target.value)}
              placeholder="C:\Models\mistral.gguf" className="text-input" />
          </label>
        </div>
        <div style={{ marginTop: 10, display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button onClick={handleCheckBench} className="btn-primary">Check llama-bench</button>
        </div>
        {benchPath
          ? <p style={{ marginTop: 8, fontSize: 13, color: "var(--green)" }}>Found: {benchPath}</p>
          : <p style={{ marginTop: 8, fontSize: 13, color: "var(--text-muted)" }}>llama-bench not found</p>}
        {configs.length > 0 && <p style={{ marginTop: 8, fontSize: 13, color: "var(--text-muted)" }}>{configs.length} config(s) generated</p>}
      </section>

      <section className="card">
        <h2>Run</h2>
        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button onClick={handleRunAll} disabled={running || !benchPath || !modelPath || configs.length === 0} className="btn-primary">
            {running ? `Running... ${progress}%` : "Run All Configs"}
          </button>
          <button onClick={handleClear} className="btn-primary" style={{ background: "var(--orange)" }}>
            Clear Results
          </button>
        </div>
        {status && <p style={{ marginTop: 8, fontSize: 13, color: "var(--text-muted)" }}>{status}</p>}
        {running && <div className="bar-container" style={{ marginTop: 10 }}><div className="bar-fill mem-bar" style={{ width: `${progress}%` }} /></div>}
        {error && <p className="error-text">{error}</p>}
        {allResults.length > 0 && (
          <p style={{ marginTop: 8, fontSize: 13, color: "var(--text-muted)" }}>
            {allResults.filter((r) => r.success).length}/{allResults.length} succeeded (accumulated)
          </p>
        )}
      </section>

      {allResults.length > 0 && (
        <section className="card">
          <h2>Results ({allResults.filter((r) => r.success).length}/{allResults.length} passed)</h2>
          <table className="result-table">
            <thead>
              <tr>
                <th>Config</th>
                <th>Status</th>
                <th>tg_avg</th>
                <th>pp_avg</th>
                <th>Duration</th>
                <th>Error</th>
              </tr>
            </thead>
            <tbody>
              {allResults.map((r) => (
                <tr key={r.config_label + r.duration_ms}>
                  <td className="cell-mono">{r.config_label.slice(0, 24)}</td>
                  <td>{r.success ? <span style={{ color: "var(--green)" }}>OK</span> : <span style={{ color: "var(--red)" }}>FAIL</span>}</td>
                  <td>{r.output ? r.output.tg_avg.toFixed(1) : "—"}</td>
                  <td>{r.output ? r.output.pp_avg.toFixed(1) : "—"}</td>
                  <td>{(r.duration_ms / 1000).toFixed(1)}s</td>
                  <td className="cell-error">{r.error ? r.error.slice(0, 60) : ""}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}

      {barData.length > 1 && (
        <section className="card">
          <h2>Config Comparison</h2>
          <ResponsiveContainer width="100%" height={300}>
            <BarChart data={barData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
              <XAxis dataKey="name" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
              <YAxis tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
              <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} labelStyle={{ color: "var(--text)" }} />
              <Legend wrapperStyle={{ fontSize: 12 }} />
              <Bar dataKey="tg_avg" fill="var(--accent)" name="Token Generation (t/s)" />
              <Bar dataKey="pp_avg" fill="var(--green)" name="Prompt Processing (t/s)" />
            </BarChart>
          </ResponsiveContainer>
        </section>
      )}

      {scatterData.length > 1 && (
        <section className="card">
          <h2>TG vs PP Scatter</h2>
          <ResponsiveContainer width="100%" height={300}>
            <ScatterChart margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
              <CartesianGrid strokeDasharray="3 3" stroke="var(--border)" />
              <XAxis dataKey="x" name="tg_avg" unit=" t/s" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
              <YAxis dataKey="y" name="pp_avg" unit=" t/s" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
              <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} cursor={{ strokeDasharray: "3 3" }} />
              <Scatter data={scatterData} fill="var(--accent)" />
            </ScatterChart>
          </ResponsiveContainer>
        </section>
      )}
    </div>
  );
}
