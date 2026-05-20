import { useState, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { HfModelSummary, HfModelFile, HfDownloadProgress, HardwareInfo } from "../types";

interface ModelSuggestion {
  name: string;
  modelId: string;
  sizeGb: string;
  description: string;
  tier: string;
}

interface PopularCategory {
  category: string;
  models: ModelSuggestion[];
}

const POPULAR_MODELS: PopularCategory[] = [
  {
    category: "General Chat (Top Picks)",
    models: [
      { name: "Llama 3.1 70B IQ4", modelId: "bartowski/Meta-Llama-3.1-70B-Instruct-GGUF", sizeGb: "~40 GB", description: "Best quality 70B, needs 48GB+", tier: "High-end" },
      { name: "Llama 3.1 8B Q4_K_M", modelId: "lmstudio-community/Meta-Llama-3.1-8B-Instruct-GGUF", sizeGb: "~4.9 GB", description: "Popular 8B, great general chat", tier: "Mid-range" },
      { name: "Mistral 7B Q4_K_M", modelId: "TheBloke/Mistral-7B-Instruct-v0.3-GGUF", sizeGb: "~4.1 GB", description: "Fast 7B, wide hardware support", tier: "Mid-range" },
      { name: "Phi-3 Mini 3.8B Q4", modelId: "microsoft/Phi-3-mini-4k-instruct-gguf", sizeGb: "~2.2 GB", description: "Excellent small model, runs on 8GB", tier: "Entry" },
    ],
  },
  {
    category: "Coding & Technical",
    models: [
      { name: "CodeLlama 34B Q4", modelId: "TheBloke/CodeLlama-34B-Instruct-GGUF", sizeGb: "~19 GB", description: "Strong code generation, needs 24GB+", tier: "High-end" },
      { name: "DeepSeek Coder 6.7B Q4", modelId: "TheBloke/deepseek-coder-6.7B-instruct-GGUF", sizeGb: "~3.9 GB", description: "Top coding model for its size", tier: "Mid-range" },
      { name: "CodeGemma 7B Q4", modelId: "google/codegemma-7b-it-GGUF", sizeGb: "~4.2 GB", description: "Google code model, solid perf", tier: "Mid-range" },
      { name: "Qwen 2.5 Coder 7B Q4", modelId: "Qwen/Qwen2.5-Coder-7B-Instruct-GGUF", sizeGb: "~4.4 GB", description: "Strong Chinese+English coding", tier: "Mid-range" },
    ],
  },
  {
    category: "Math & Reasoning",
    models: [
      { name: "Qwen 2.5 32B Q4", modelId: "Qwen/Qwen2.5-32B-Instruct-GGUF", sizeGb: "~18 GB", description: "Top math/reasoning, needs 24GB+", tier: "High-end" },
      { name: "Phi-3 Medium 14B Q4", modelId: "microsoft/Phi-3-medium-4k-instruct-gguf", sizeGb: "~7.8 GB", description: "Strong reasoning for 14B", tier: "Mid-range" },
      { name: "Llama 3.2 3B Q8", modelId: "lmstudio-community/Llama-3.2-3B-Instruct-GGUF", sizeGb: "~3.3 GB", description: "Small model, solid reasoning", tier: "Entry" },
    ],
  },
  {
    category: "Multilingual",
    models: [
      { name: "Qwen 2.5 72B Q4", modelId: "Qwen/Qwen2.5-72B-Instruct-GGUF", sizeGb: "~41 GB", description: "Best multilingual, needs 48GB+", tier: "High-end" },
      { name: "Mistral Nemo 12B Q4", modelId: "bartowski/Mistral-Nemo-Instruct-2407-GGUF", sizeGb: "~7 GB", description: "Great multilingual 12B", tier: "Mid-range" },
      { name: "Aya 23 8B Q4", modelId: "CohereForAI/aya-23-8B-GGUF", sizeGb: "~4.8 GB", description: "Cohere multilingual, 23 languages", tier: "Mid-range" },
    ],
  },
  {
    category: "Small & Fast (8GB or less)",
    models: [
      { name: "Gemma 2 2B Q4", modelId: "google/gemma-2-2b-it-GGUF", sizeGb: "~1.5 GB", description: "Lightweight, runs on anything", tier: "Entry" },
      { name: "Phi-3 Mini 3.8B Q4", modelId: "microsoft/Phi-3-mini-4k-instruct-gguf", sizeGb: "~2.2 GB", description: "Best quality per GB", tier: "Entry" },
      { name: "TinyLlama 1.1B Q4", modelId: "TheBloke/TinyLlama-1.1B-Chat-v1.0-GGUF", sizeGb: "~0.7 GB", description: "Ultra-light for testing", tier: "Entry" },
      { name: "Llama 3.2 3B Q4_K_M", modelId: "lmstudio-community/Llama-3.2-3B-Instruct-GGUF", sizeGb: "~1.9 GB", description: "Small but capable 3B", tier: "Entry" },
    ],
  },
];

function getSuggestions(hw: HardwareInfo | null): ModelSuggestion[] {
  const totalRam = hw?.memory.total_gb ?? 16;
  const vram = Math.max(...(hw?.gpus.map((g) => g.vram_bytes / 1_000_000_000) ?? [0]));
  const suggestions: ModelSuggestion[] = [];

  if (vram >= 24 || totalRam >= 32) {
    suggestions.push(
      { name: "Llama 3.1 70B IQ4", modelId: "bartowski/Meta-Llama-3.1-70B-Instruct-GGUF", sizeGb: "~40 GB", description: "Best quality 70B quantized for large RAM/VRAM", tier: "High-end" },
      { name: "Mistral Large 2 (123B) Q2", modelId: "bartowski/Mistral-Large-Instruct-2407-GGUF", sizeGb: "~45 GB", description: "Top-tier 123B model for powerful systems", tier: "High-end" },
    );
  }
  if (vram >= 16 || totalRam >= 24) {
    suggestions.push(
      { name: "Mistral 7B Q4_K_M", modelId: "TheBloke/Mistral-7B-Instruct-v0.3-GGUF", sizeGb: "~4.1 GB", description: "Fast 7B with good quality, wide hardware support", tier: "Mid-range" },
      { name: "Llama 3.2 8B Q4_K_M", modelId: "lmstudio-community/Meta-Llama-3.1-8B-Instruct-GGUF", sizeGb: "~4.9 GB", description: "Popular 8B model in balanced quantization", tier: "Mid-range" },
    );
  }
  if (vram >= 12 || totalRam >= 16) {
    suggestions.push(
      { name: "Phi-3 Medium 14B Q4", modelId: "microsoft/Phi-3-medium-4k-instruct-gguf", sizeGb: "~7.8 GB", description: "Compact 14B with strong reasoning", tier: "Mid-range" },
      { name: "Qwen 2.5 7B Q4_K_M", modelId: "Qwen/Qwen2.5-7B-Instruct-GGUF", sizeGb: "~4.5 GB", description: "Strong multilingual 7B model", tier: "Mid-range" },
    );
  }
  if (vram >= 8 || totalRam >= 8) {
    suggestions.push(
      { name: "Phi-3 Mini 3.8B Q4", modelId: "microsoft/Phi-3-mini-4k-instruct-gguf", sizeGb: "~2.2 GB", description: "Excellent small model for limited hardware", tier: "Entry" },
      { name: "Gemma 2 2B Q4", modelId: "google/gemma-2-2b-it-GGUF", sizeGb: "~1.5 GB", description: "Lightweight Google model, runs on almost anything", tier: "Entry" },
      { name: "TinyLlama 1.1B Q4", modelId: "TheBloke/TinyLlama-1.1B-Chat-v1.0-GGUF", sizeGb: "~0.7 GB", description: "Ultra-light model for testing and low-resource use", tier: "Entry" },
    );
  }

  return suggestions.slice(0, 10);
}

function formatSize(bytes: number): string {
  if (bytes > 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
  if (bytes > 1_000_000) return `${(bytes / 1_000_000).toFixed(1)} MB`;
  if (bytes > 1_000) return `${(bytes / 1_000).toFixed(1)} KB`;
  return `${bytes} B`;
}

export default function ModelBrowser() {
  const [filterQuery, setFilterQuery] = useState("");
  const [cachedModels, setCachedModels] = useState<HfModelSummary[]>([]);
  const [selectedModel, setSelectedModel] = useState<HfModelSummary | null>(null);
  const [files, setFiles] = useState<HfModelFile[]>([]);
  const [downloadProgress, setDownloadProgress] = useState<Record<string, HfDownloadProgress>>({});
  const [destDir, setDestDir] = useState("");
  const [loading, setLoading] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [hardware, setHardware] = useState<HardwareInfo | null>(null);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [suggestionView, setSuggestionView] = useState<"list" | "panel">("panel");
  const [showPopular, setShowPopular] = useState(false);
  const [categoryFilter, setCategoryFilter] = useState("");
  const [hasFetched, setHasFetched] = useState(false);
  const [downloadedModels, setDownloadedModels] = useState<Record<string, string>>(() => {
    try { return JSON.parse(localStorage.getItem("llm-tune-downloads") || "{}"); } catch { return {}; }
  });
  const unlistenRef = useRef<(() => void) | null>(null);
  const abortRef = useRef(false);
  const progressBatchRef = useRef<Record<string, HfDownloadProgress>>({});
  const batchTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    invoke<HardwareInfo>("scan_hardware").then(setHardware).catch(() => {});
  }, []);

  useEffect(() => {
    localStorage.setItem("llm-tune-downloads", JSON.stringify(downloadedModels));
  }, [downloadedModels]);

  const suggestions = getSuggestions(hardware);

  const filteredModels = cachedModels.filter((m) => {
    if (!filterQuery.trim()) return true;
    const q = filterQuery.toLowerCase();
    return m.id.toLowerCase().includes(q) || m.model_id.toLowerCase().includes(q);
  });

  const getModels = async () => {
    setLoading(true);
    setError(null);
    setSelectedModel(null);
    setFiles([]);
    setCachedModels([]);
    abortRef.current = false;

    try {
      const first = await invoke<HfModelSummary[]>("search_hf_gguf_models", { query: "", offset: 0, limit: 20 });
      if (abortRef.current) return;
      setCachedModels(first);
      setHasFetched(true);
      setLoading(false);

      if (first.length < 20) return;

      setLoadingMore(true);
      const pageSize = 20;
      let offset = 20;
      for (let page = 0; page < 50; page++) {
        if (abortRef.current) break;
        const batch = await invoke<HfModelSummary[]>("search_hf_gguf_models", { query: "", offset, limit: pageSize });
        if (abortRef.current) break;
        offset += pageSize;
        setCachedModels((prev) => {
          const existing = new Set(prev.map((m) => m.model_id));
          const newOnes = batch.filter((m) => !existing.has(m.model_id));
          return [...prev, ...newOnes];
        });
        if (batch.length < pageSize) break;
      }
    } catch (err) {
      if (!abortRef.current) setError(String(err));
    } finally {
      setLoading(false);
      setLoadingMore(false);
    }
  };

  const handleSelect = async (model: HfModelSummary) => {
    setSelectedModel(model);
    setFiles([]);
    setError(null);
    try {
      const fileList = await invoke<HfModelFile[]>("get_hf_model_files", { modelId: model.model_id });
      setFiles(fileList);
    } catch (err) {
      setError(String(err));
    }
  };

  const handleBrowseDest = async () => {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (selected) setDestDir(selected);
    } catch (err) {
      setError(String(err));
    }
  };

  const handleDownload = async (file: HfModelFile) => {
    if (!selectedModel || !destDir) return;
    const fileKey = file.name;
    setError(null);

    if (unlistenRef.current) { unlistenRef.current(); unlistenRef.current = null; }

    const unlisten = await listen<HfDownloadProgress>("hf-download-progress", (event) => {
      progressBatchRef.current[fileKey] = event.payload;
      if (!batchTimerRef.current) {
        batchTimerRef.current = setTimeout(() => {
          setDownloadProgress((prev) => ({ ...prev, ...progressBatchRef.current }));
          progressBatchRef.current = {};
          batchTimerRef.current = null;
        }, 100);
      }
    });
    unlistenRef.current = unlisten;

    try {
      const result = await invoke<string>("download_hf_model_file", {
        modelId: selectedModel.model_id,
        fileName: file.name,
        destDir,
      });
      setDownloadedModels((prev) => ({ ...prev, [selectedModel.model_id]: result }));
      setDownloadProgress((prev) => {
        const next = { ...prev };
        delete next[fileKey];
        return next;
      });
    } catch (err) {
      setError(String(err));
    } finally {
      if (unlistenRef.current) { unlistenRef.current(); unlistenRef.current = null; }
      if (batchTimerRef.current) { clearTimeout(batchTimerRef.current); batchTimerRef.current = null; }
    }
  };

  const isDownloaded = (modelId: string) => downloadedModels[modelId];

  return (
    <div className="model-browser">
      <h1>Model Browser</h1>

      <section className="card">
        <div style={{ display: "flex", alignItems: "center", gap: 12, marginBottom: 8, flexWrap: "wrap" }}>
          <h2 style={{ margin: 0 }}>Suggestions</h2>
          <button onClick={() => { if (hardware) setShowSuggestions((v) => !v); }} className="btn-primary" disabled={!hardware}>
            {showSuggestions ? "Hide" : "Suggestions"}
          </button>
          {!hardware && <p style={{ fontSize: 13, color: "var(--text-muted)", margin: 0 }}>Scan hardware first.</p>}
          {showSuggestions && hardware && (
            <div style={{ marginLeft: "auto", display: "flex", gap: 4 }}>
              <button className={`btn-sm ${suggestionView === "list" ? "btn-active" : ""}`} onClick={() => setSuggestionView("list")}>List</button>
              <button className={`btn-sm ${suggestionView === "panel" ? "btn-active" : ""}`} onClick={() => setSuggestionView("panel")}>Panels</button>
            </div>
          )}
        </div>
        {showSuggestions && hardware && suggestionView === "list" && (
          <table className="result-table">
            <thead>
              <tr><th>Model</th><th>Tier</th><th>Size</th><th>Description</th><th>Action</th></tr>
            </thead>
            <tbody>
              {suggestions.map((s) => (
                <tr key={s.modelId}>
                  <td className="cell-mono">{s.name}</td>
                  <td><span className="suggestion-tier">{s.tier}</span></td>
                  <td>{s.sizeGb}</td>
                  <td style={{ fontSize: 13, color: "var(--text-muted)" }}>{s.description}</td>
                  <td><button className="btn-sm" onClick={() => { setFilterQuery(s.modelId); getModels(); }}>Get Models</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {showSuggestions && hardware && suggestionView === "panel" && (
          <div className="suggestion-grid">
            {suggestions.map((s) => (
              <div key={s.modelId} className="suggestion-card" onClick={() => { setFilterQuery(s.modelId); getModels(); }}>
                <div className="suggestion-tier">{s.tier}</div>
                <div className="suggestion-name">{s.name}</div>
                <div className="suggestion-desc">{s.description}</div>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginTop: 8 }}>
                  <span style={{ fontSize: 12, color: "var(--text-muted)" }}>{s.sizeGb}</span>
                  <span className="btn-sm">Get Models</span>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="card">
        <div style={{ display: "flex", alignItems: "center", gap: 12, flexWrap: "wrap" }}>
          <h2 style={{ margin: 0 }}>Hugging Face Models</h2>
          <button onClick={getModels} disabled={loading} className="btn-primary">
            {loading ? "Fetching..." : "Get Models"}
          </button>
          {loadingMore && <span style={{ fontSize: 13, color: "var(--text-muted)" }}>Loading more...</span>}
        </div>
        {error && <p className="error-text" style={{ marginTop: 8 }}>{error}</p>}
        {!hasFetched && !loading && (
          <p style={{ fontSize: 13, color: "var(--text-muted)", marginTop: 12 }}>Click "Get Models" to fetch the latest GGUF models from Hugging Face.</p>
        )}
        {hasFetched && (
          <div className="input-row" style={{ marginTop: 12 }}>
            <input
              type="text"
              value={filterQuery}
              onChange={(e) => setFilterQuery(e.target.value)}
              placeholder="Filter models locally..."
              className="text-input"
            />
            <button className="btn-primary" onClick={() => {}}>Search</button>
          </div>
        )}
        <button onClick={() => setShowPopular((v) => !v)} className="btn-primary" style={{ marginTop: 12 }}>
          {showPopular ? "Hide Popular Models" : "Browse Popular Models"}
        </button>
      </section>

      {showPopular && (
        <section className="card">
          <h2>Popular GGUF Models</h2>
          <div style={{ marginBottom: 12 }}>
            <select value={categoryFilter} onChange={(e) => setCategoryFilter(e.target.value)} className="text-input" style={{ maxWidth: 300 }}>
              <option value="">All Categories</option>
              {POPULAR_MODELS.map((cat) => (
                <option key={cat.category} value={cat.category}>{cat.category}</option>
              ))}
            </select>
          </div>
          <table className="result-table">
            <thead>
              <tr><th>Model</th><th>Category</th><th>Size</th><th>Description</th><th>Downloaded</th></tr>
            </thead>
            <tbody>
              {POPULAR_MODELS.flatMap((cat) =>
                cat.models
                  .filter(() => !categoryFilter || cat.category === categoryFilter)
                  .map((m) => ({ ...m, category: cat.category }))
              ).map((m) => (
                <tr key={m.modelId}>
                  <td className="cell-mono">{m.name}</td>
                  <td>{m.category}</td>
                  <td>{m.sizeGb}</td>
                  <td style={{ fontSize: 13, color: "var(--text-muted)" }}>{m.description}</td>
                  <td>{isDownloaded(m.modelId) ? "Yes" : ""}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}

      {hasFetched && filteredModels.length > 0 && !selectedModel && (
        <section className="card">
          <h2>Models ({filteredModels.length})</h2>
          <table className="result-table">
            <thead>
              <tr><th>Model</th><th>Size</th><th>GGUF</th><th>Downloads</th><th>Likes</th><th>Type</th><th>Status</th><th>Action</th></tr>
            </thead>
            <tbody>
              {filteredModels.map((m) => {
                const dl = isDownloaded(m.model_id);
                return (
                  <tr key={m.model_id} style={dl ? { background: "var(--hover-bg)" } : undefined}>
                    <td className="cell-mono">{m.id}</td>
                    <td style={{ fontSize: 12, whiteSpace: "nowrap" }}>{m.size ? formatSize(m.size) : "—"}</td>
                    <td>{m.gguf_files}</td>
                    <td>{m.downloads.toLocaleString()}</td>
                    <td>{m.likes}</td>
                    <td>{m.pipeline_tag ?? m.library_name ?? ""}</td>
                    <td>
                      {dl ? (
                        <span style={{ fontSize: 12, color: "var(--green)" }}>Downloaded</span>
                      ) : (
                        <span style={{ fontSize: 12, color: "var(--text-muted)" }}>—</span>
                      )}
                    </td>
                    <td><button className="btn-sm" onClick={() => handleSelect(m)}>Select</button></td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </section>
      )}

      {selectedModel && (
        <section className="card">
          <h2>{selectedModel.id}</h2>
          <p style={{ fontSize: 13, color: "var(--text-muted)", marginBottom: 8 }}>
            {selectedModel.model_id} &mdash; {selectedModel.downloads.toLocaleString()} downloads
            {selectedModel.size > 0 && ` — ${formatSize(selectedModel.size)}`}
          </p>
          {downloadedModels[selectedModel.model_id] && (
            <p style={{ fontSize: 13, color: "var(--green)", marginBottom: 8 }}>
              Downloaded at: {downloadedModels[selectedModel.model_id]}
            </p>
          )}
          {error && <p className="error-text" style={{ marginBottom: 8 }}>{error}</p>}
          <div style={{ display: "flex", gap: 8, alignItems: "center", marginBottom: 12 }}>
            <input type="text" value={destDir} onChange={(e) => setDestDir(e.target.value)}
              placeholder="Download destination folder" className="text-input" />
            <button onClick={handleBrowseDest} className="btn-sm">Browse</button>
          </div>
          {files.length === 0 ? (
            <p style={{ fontSize: 13, color: "var(--text-muted)" }}>No GGUF files found for this model.</p>
          ) : (
            <table className="result-table">
              <thead>
                <tr><th>File</th><th>Size</th><th>Progress</th><th>Action</th></tr>
              </thead>
              <tbody>
                {files.map((f) => {
                  const prog = downloadProgress[f.name];
                  const dling = prog && prog.percent < 100;
                  return (
                    <tr key={f.name}>
                      <td className="cell-mono">{f.name.replace("models/", "").replace(".gguf", "")}</td>
                      <td>{f.size_label}</td>
                      <td style={{ minWidth: 140 }}>
                        {dling ? (
                          <div>
                            <div className="bar-container" style={{ marginTop: 0 }}>
                              <div className="bar-fill mem-bar" style={{ width: `${prog.percent}%` }} />
                            </div>
                            <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                              {prog.speed_mbps.toFixed(1)} MB/s — {(prog.downloaded_bytes / 1_000_000).toFixed(1)} MB / {(prog.total_bytes / 1_000_000).toFixed(1)} MB
                            </span>
                          </div>
                        ) : prog ? (
                          <span style={{ fontSize: 12, color: "var(--green)" }}>Complete</span>
                        ) : (
                          <span style={{ fontSize: 12, color: "var(--text-muted)" }}>—</span>
                        )}
                      </td>
                      <td>
                        <button className="btn-sm" onClick={() => handleDownload(f)}
                          disabled={!destDir || !!dling}>
                          {dling ? "..." : "Download"}
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </section>
      )}
    </div>
  );
}