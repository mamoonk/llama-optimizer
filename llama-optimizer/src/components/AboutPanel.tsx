export default function AboutPanel() {
  return (
    <div className="about-panel">
      <h1>About</h1>

      <section className="card" style={{ textAlign: "center", padding: 40 }}>
        <h2 style={{ fontSize: 28, textTransform: "none", letterSpacing: "normal", marginBottom: 8 }}>LLM Tune</h2>
        <p style={{ fontSize: 14, color: "var(--text-muted)", marginBottom: 4 }}>Version 0.1.0</p>
        <p style={{ fontSize: 14, color: "var(--text-muted)", marginBottom: 24 }}>
          Desktop optimization toolkit for GGUF language models
        </p>

        <div style={{ maxWidth: 500, margin: "0 auto", textAlign: "left" }}>
          <div className="grid-2col" style={{ marginBottom: 20 }}>
            <div style={{ fontWeight: 600 }}>Platform</div>
            <div>Windows (cross-platform architecture)</div>
            <div style={{ fontWeight: 600 }}>Framework</div>
            <div>Tauri v2 + React + Vite + TypeScript</div>
            <div style={{ fontWeight: 600 }}>Backend</div>
            <div>Rust with tokio async</div>
            <div style={{ fontWeight: 600 }}>Database</div>
            <div>SQLite via rusqlite (bundled)</div>
            <div style={{ fontWeight: 600 }}>Charts</div>
            <div>Recharts</div>
            <div style={{ fontWeight: 600 }}>GGUF Parsing</div>
            <div>gguf-rs</div>
            <div style={{ fontWeight: 600 }}>Model Hub</div>
            <div>Hugging Face API</div>
          </div>
        </div>
      </section>

      <section className="card">
        <h2>Features</h2>
        <ul style={{ fontSize: 14, lineHeight: 1.8, paddingLeft: 20 }}>
          <li>Hardware detection (CPU features, GPU/VRAM, RAM, storage speed)</li>
          <li>GGUF model analysis with resource estimation</li>
          <li>Synthetic + real llama.cpp benchmarking</li>
          <li>GP surrogate optimization with grid search</li>
          <li>Command generation for llama-cli, llama-server, llama-bench</li>
          <li>Hugging Face model browser with progressive loading</li>
          <li>SQLite history for all benchmark and optimization sessions</li>
          <li>5 optimization modes: Turbo, Balanced, Low VRAM, Long Context, Server</li>
        </ul>
      </section>

      <section className="card">
        <h2>Credits</h2>
        <p style={{ fontSize: 14, lineHeight: 1.8 }}>
          LLM Tune is built on open-source software. Special thanks to:
        </p>
        <ul style={{ fontSize: 14, lineHeight: 1.8, paddingLeft: 20 }}>
          <li><strong>llama.cpp</strong> — Georgi Gerganov and contributors for the incredible inference engine</li>
          <li><strong>Hugging Face</strong> — for model hosting and public API</li>
          <li><strong>Tauri</strong> — for the cross-platform desktop framework</li>
          <li><strong>Rust community</strong> — for the ecosystem that makes this possible</li>
        </ul>
      </section>

      <section className="card">
        <h2>License</h2>
        <p style={{ fontSize: 14, color: "var(--text-muted)" }}>
          MIT License &mdash; feel free to use, modify, and distribute.
        </p>
      </section>
    </div>
  );
}