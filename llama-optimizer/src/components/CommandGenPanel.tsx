import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { SingleBenchConfig, GeneratedCommands } from "../types";

function configLabel(c: SingleBenchConfig): string {
  return `t${c.threads}_g${c.gpu_layers}_b${c.batch_size}_fa${c.flash_attn ? 1 : 0}_${c.cache_type_k}_${c.cache_type_v}`;
}

interface CommandBlockProps {
  title: string;
  command: string;
}

function CommandBlock({ title, command }: CommandBlockProps) {
  const [copied, setCopied] = useState(false);
  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(command);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch { /* ignore */ }
  };

  return (
    <div className="cmd-block">
      <div className="cmd-header">
        <strong>{title}</strong>
        <button onClick={handleCopy} className="btn-copy">
          {copied ? "Copied!" : "Copy"}
        </button>
      </div>
      <pre className="cmd-text">{command}</pre>
    </div>
  );
}

export default function CommandGenPanel() {
  const [config, setConfig] = useState<SingleBenchConfig | null>(null);
  const [modelPath, setModelPath] = useState("");
  const [commands, setCommands] = useState<GeneratedCommands | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleGenerate = async () => {
    if (!config || !modelPath.trim()) return;
    setError(null);
    try {
      const result = await invoke<GeneratedCommands>("generate_startup_commands", {
        config,
        modelPath,
      });
      setCommands(result);
    } catch (err) {
      setError(String(err));
    }
  };

  const sampleConfig: SingleBenchConfig = {
    threads: 24, threads_batch: null, gpu_layers: 99, batch_size: 2048,
    ubatch_size: 512, flash_attn: true, cache_type_k: "f16", cache_type_v: "f16",
    ctx_size: 8192, numa: false, cont_batching: false,
  };

  return (
    <div className="command-gen-panel">
      <h1>Command Generator</h1>

      <section className="card">
        <h2>Configuration</h2>
        <p style={{ fontSize: 13, color: "var(--text-muted)", marginBottom: 12 }}>
          Paste a config from the Optimizer tab, or use the sample below.
        </p>
        <div className="config-grid">
          <label>
            Model Path
            <input
              type="text"
              value={modelPath}
              onChange={(e) => setModelPath(e.target.value)}
              placeholder="C:\Models\mistral.gguf"
              className="text-input"
            />
          </label>
        </div>
        <div style={{ marginTop: 12, display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button onClick={() => { setConfig(sampleConfig); }} className="btn-primary">
            Use Sample Config
          </button>
          <button
            onClick={handleGenerate}
            disabled={!config || !modelPath.trim()}
            className="btn-primary"
          >
            Generate Commands
          </button>
        </div>
        {config && (
          <p style={{ marginTop: 8, fontSize: 13, color: "var(--text-muted)" }}>
            Config: {configLabel(config)}
          </p>
        )}
        {error && <p className="error-text">{error}</p>}
      </section>

      {commands && (
        <section className="card">
          <h2>Generated Commands</h2>
          <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
            <CommandBlock title="Inference (llama-cli)" command={commands.inference} />
            <CommandBlock title="Server (llama-server)" command={commands.server} />
            <CommandBlock title="Benchmark (llama-bench)" command={commands.benchmark} />
          </div>
        </section>
      )}
    </div>
  );
}
