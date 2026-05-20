export default function HelpPanel() {
  const sections = [
    {
      title: "Quick Start",
      items: [
        "1. Go to System Hardware and scan your machine to detect CPU, GPU, RAM, and storage.",
        "2. Load a GGUF model in Model Analyzer to see its architecture, context window, and resource estimates.",
        "3. Run benchmarks in Benchmark Runner to measure tokens/second across different configs.",
        "4. Use Optimizer to find the best inference settings for your hardware via grid search.",
        "5. Generate startup commands in Command Generator for llama-cli, llama-server, or llama-bench.",
        "6. Browse and download models directly from Hugging Face in Model Browser.",
      ],
    },
    {
      title: "System Hardware",
      items: [
        "Click 'Scan Hardware' to detect CPU features (AVX2, AVX512, etc.), GPU model/VRAM, system RAM, and disk speed.",
        "Hardware info is used to personalize model recommendations and benchmark configurations.",
        "ISA feature badges have tooltips — hover to see what each CPU feature means for LLM inference.",
      ],
    },
    {
      title: "Model Analyzer",
      items: [
        "Load a GGUF file via file dialog or drag-and-drop.",
        "Configure context length, batch size, and CPU/GPU layers to estimate VRAM/RAM usage.",
        "The resource pie chart shows how memory is distributed across model weights, KV cache, and activations.",
        "Use 'Find Max Context' to discover the largest context window your hardware can support.",
      ],
    },
    {
      title: "Benchmark Runner",
      items: [
        "Select from 5 optimization modes: Turbo (max speed), Balanced, Low VRAM, Long Context, or Server.",
        "Each mode defines a search space over context length, batch size, GPU layers, threads, and flash attention.",
        "Run synthetic benchmarks first (STREAM bandwidth + matrix multiply) to calibrate memory performance.",
        "Real benchmarks use llama-bench downloaded from GitHub releases automatically.",
        "Results are plotted as tokens/second vs. prompt processing speed for easy comparison.",
      ],
    },
    {
      title: "Optimizer",
      items: [
        "Uses a Gaussian Process surrogate model to predict performance for unseen configurations.",
        "The GP model uses an RBF kernel with automatic relevance determination (ARD).",
        "Cholesky decomposition ensures numerically stable matrix operations.",
        "Scroll through the Pareto chart to see measured vs. predicted performance.",
        "The best config is auto-selected based on mode-weighted scoring of TG, PP, and memory usage.",
      ],
    },
    {
      title: "Command Generator",
      items: [
        "Generate llama-cli commands for interactive chat sessions.",
        "Generate llama-server commands to start an OpenAI-compatible API endpoint.",
        "Generate llama-bench commands to re-run benchmarks with specific parameters.",
        "Copy commands to clipboard with one click.",
      ],
    },
    {
      title: "Model Browser",
      items: [
        "Search Hugging Face for GGUF models by name (e.g. Mistral, Llama, Phi).",
        "Results load progressively — first 20 appear immediately, more follow in the background.",
        "Click 'Suggestions' for hardware-aware model recommendations based on your system.",
        "Use 'Browse Popular Models' to browse curated GGUF models by category.",
        "Select a model to see available GGUF quantizations, then download to a local folder.",
      ],
    },
    {
      title: "FAQ",
      items: [
        "Q: Do I need an internet connection? A: Only for downloading models and llama.cpp binaries. All optimization runs fully offline.",
        "Q: What file formats are supported? A: GGUF format only. Use Model Analyzer to inspect your .gguf files.",
        "Q: How are settings optimized? A: Grid search over config space + Gaussian Process surrogate model to predict best settings.",
        "Q: Where are results stored? A: In a local SQLite database. View past sessions in the History tab.",
        "Q: Can I use this with any GGUF model? A: Yes. Load any GGUF file and the analyzer will parse its metadata automatically.",
      ],
    },
  ];

  return (
    <div className="help-panel">
      <h1>Help</h1>
      {sections.map((s) => (
        <section key={s.title} className="card">
          <h2>{s.title}</h2>
          <ul style={{ listStyle: "none", padding: 0 }}>
            {s.items.map((item, i) => (
              <li key={i} style={{ fontSize: 14, color: "var(--text)", padding: "4px 0", lineHeight: 1.6 }}>
                {item}
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}