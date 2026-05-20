# LLM Optimizer - Session State

## Project Root
`C:\Users\Default.DESKTOP-26RGC35\Desktop\llamaoptimal\llama-optimizer`

---

## Current Status: ALL PHASES COMPLETE

### Completed Phases
- [x] Phase 1: System Scanner
- [x] Phase 2: Model Analyzer (GGUF parsing + VRAM estimation)
- [x] Phase 3: Benchmark Engine
- [x] Phase 4: Optimization Engine
- [x] Phase 5: Command Generator
- [x] Phase 6: Full GUI with charts
- [x] Phase 7: SQLite database with history

---

## Build Commands (Windows)

### Environment Setup (required before any cargo command)
```powershell
$msvcRoot = "C:\Program Files (x86)\Microsoft Visual Studio\2019\BuildTools"
$vckit = "C:\Program Files (x86)\Windows Kits\10"
$msvcVer = "14.29.30133"
$winVer = "10.0.19041.0"
$env:INCLUDE = "$msvcRoot\VC\Tools\MSVC\$msvcVer\include;$vckit\include\$winVer\ucrt;$vckit\include\$winVer\shared;$vckit\include\$winVer\um;$vckit\include\$winVer\winrt;$vckit\include\$winVer\cppwinrt"
$env:LIB = "$msvcRoot\VC\Tools\MSVC\$msvcVer\lib\x64;$vckit\lib\$winVer\ucrt\x64;$vckit\lib\$winVer\um\x64"
$env:Path = "$env:USERPROFILE\.cargo\bin;$msvcRoot\VC\Tools\MSVC\$msvcVer\bin\HostX64\x64;$env:Path"
```

### Build & Test
```powershell
# Rust backend
cd src-tauri; cargo build
# Rust tests
cd src-tauri; cargo test
# Specific module tests
cd src-tauri; cargo test -p llama-optimizer -- analyzer
# Frontend
npx tsc --noEmit
npx vite build
# Full CI
cargo test && npx tsc --noEmit && cargo build && npx vite build
```

---

## Project Structure

```
llama-optimizer/
  src/                              # React frontend
    App.tsx                         # Main app with sidebar navigation
    App.css                         # Dark theme styles
    main.tsx                        # Entry point
    types.ts                        # Shared TypeScript types (HardwareInfo, ModelInfo, ResourceEstimate, etc.)
    components/
      HardwarePanel.tsx             # Hardware dashboard UI (Phase 1)
      ModelAnalyzer.tsx             # Model analyzer + VRAM estimator UI (Phase 2)
      optimizer/
        mod.rs, candidate.rs, surrogate.rs, search.rs, optimize.rs
  src-tauri/                        # Rust backend
    Cargo.toml                      # Dependencies
    tauri.conf.json                 # Window config (1200x800, resizable)
    src/
      main.rs                       # Entry point (calls lib::run)
      lib.rs                        # Tauri app setup, 22 command handlers + 2 plugins
      types/
        mod.rs                      # Re-exports hardware types + InferenceConfig
        hardware.rs                 # Rust structs: CpuInfo, GpuInfo, MemoryInfo, etc.
      scanner/
        mod.rs                      # scan_all() -> HardwareInfo
        cpu.rs                      # raw-cpuid + sysinfo CPU detection
        gpu.rs                      # nvml-wrapper + WMIC GPU detection
        memory.rs                   # sysinfo RAM + bandwidth estimate
        storage.rs                  # Disk type/capacity detection
        os.rs                       # OS version + CUDA/ROCm/Vulkan/Metal detection
      analyzer/
        mod.rs                      # Module exports
        gguf.rs                     # GGUF file parser (gguf-rs), ModelInfo struct
        estimate.rs                 # VRAM/RAM estimator, InferenceConfig, ResourceEstimate
      benchmark/
        mod.rs                      # Module exports
        config.rs                   # 5 optimization modes, config combination generator
        synthetic.rs                # STREAM memory + matrix multiply micro-benchmarks
        runner.rs                   # llama-bench subprocess with timeout/polling
        parser.rs                   # JSON output parser for llama-bench
        downloader.rs               # GitHub releases API, asset matcher, downloader
      commands/
        mod.rs                      # Module exports
        scanner_cmds.rs             # 6 hardware scan commands
        analyzer_cmds.rs            # 3 analyzer commands
        benchmark_cmds.rs           # 6 benchmark commands
        optimizer_cmds.rs           # 1 optimization command
        generator_cmds.rs           # 1 command generation command
        database_cmds.rs            # 5 database commands
      generator/
        mod.rs, generator.rs        # Command generation module
      database/
        mod.rs, schema.rs, queries.rs  # SQLite persistence
  PLAN.md                           # Full implementation plan + testing strategy
  SESSION.md                        # THIS FILE - session checkpoint
```

---

## Rust Dependencies (Cargo.toml)

```toml
tauri = "2"
tauri-plugin-opener = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sysinfo = "0.33"
raw-cpuid = "11"
nvml-wrapper = "0.10"
machine-uid = "0.4"
tokio = { version = "1", features = ["full"] }
gguf-rs = "0.1"         # GGUF file parsing (Phase 2)
reqwest = { version = "0.12", features = ["json"] }  # Phase 3: downloads
zip = "2"               # Phase 3: extract archives
chrono = { version = "0.4", features = ["serde"] }    # Phase 3: timestamps
```

---

## 22 Tauri Commands

| Command | Input | Output | Phase |
|---------|-------|--------|-------|
| scan_hardware | () | HardwareInfo | 1 |
| scan_cpu | () | CpuInfo | 1 |
| scan_gpus | () | Vec[GpuInfo] | 1 |
| scan_memory | () | MemoryInfo | 1 |
| scan_storage | () | Vec[StorageInfo] | 1 |
| detect_runtimes | () | RuntimeInfo | 1 |
| analyze_model | path: String | ModelInfo | 2 |
| estimate_resources | model, config | ResourceEstimate | 2 |
| find_max_context | model, vram_gb, ram_gb | u64 | 2 |
| get_benchmark_configs | mode: BenchmarkMode | Vec[SingleBenchConfig] | 3 |
| run_benchmark | bench_path, config, model_path, timeout | RunResult | 3 |
| download_llama_cpp | backend, dest_dir | DownloadProgress stream | 3 |
| check_llama_bench | path | bool | 3 |
| run_synthetic_benchmarks | () | SyntheticResult | 3 |
| check_latest_release | () | Option[ReleaseInfo] | 3 |
| run_optimization | mode, hardware, model, results | OptimizationResult | 4 |
| generate_startup_commands | config, model_path | GeneratedCommands | 5 |
| save_benchmark_session | hardware, model_path, model_json, mode, results | i64 | 7 |
| save_optimization_result | session_id, opt | () | 7 |
| list_benchmark_sessions | () | Vec[SessionSummary] | 7 |
| load_benchmark_session | session_id | FullSession | 7 |
| delete_benchmark_session | session_id | () | 7 |

---

## Key Types

### Rust (all Serialize + Deserialize)
- `HardwareInfo { cpu, gpus, memory, storage, runtime, machine_uid }`
- `CpuInfo { vendor, brand, model_name, physical_cores, logical_cores, l1/l2/l3_cache, features, architecture, base_frequency_mhz }`
- `GpuInfo { vendor, model, vram_bytes, driver_version, compute_capability, backend }`
- `MemoryInfo { total_bytes, available_bytes, used_bytes, total_gb, available_gb, bandwidth_gbs }`
- `StorageInfo { mount_point, total_bytes, available_bytes, total_gb, available_gb, is_ssd, file_system }`
- `RuntimeInfo { os, cuda, rocm, vulkan, metal }`
- `ModelInfo { path, file_name, file_size_bytes, architecture, parameter_count, quantization, block_count, embedding_length, head_count, head_count_kv, context_length, ... }`
- `InferenceConfig { context_size, batch_size, gpu_layers, flash_attention, kv_cache_quant }`
- `ResourceEstimate { model_weights_gb, kv_cache_gb, total_vram_gb, total_ram_gb, kv_cache_per_token_mb, max_context_possible_vram, max_context_possible_ram, fits_in_vram, warning }`

### TypeScript (mirrors Rust)
- Same types in `src/types.ts`

---

## Scanner Capabilities

| Module | What It Detects |
|--------|----------------|
| cpu.rs | Vendor, model, physical/logical cores, L1/L2/L3 cache, ISA features (AVX/AVX2/AVX512/AMX/FMA/SSE), base freq, arch |
| gpu.rs | NVIDIA via NVML (name, VRAM, compute cap, driver). Other via WMIC (AMD/Intel). CPU-only fallback. |
| memory.rs | Total/available RAM via sysinfo. Bandwidth via sequential read benchmark. |
| storage.rs | Mount points, capacity, free space, SSD vs HDD, filesystem. |
| os.rs | OS name/version/kernel/arch. CUDA via nvidia-smi. ROCm via hipconfig. Vulkan via DLL check. Metal via system_profiler. |

---

## Analyzer Capabilities

| Module | What It Does |
|--------|-------------|
| gguf.rs | Opens/decodes GGUF files via gguf-rs. Extracts architecture, param count, quantization, layer count, embedding dims, head counts, context length, RoPE config, tensor count. Handles missing keys with fallbacks. |
| estimate.rs | Estimates VRAM/RAM usage based on model metadata + inference config. Computes: model weights (from quant type), KV cache size (from ctx/batch/heads), max feasible context. Handles GPU layer offload ratio. |

---

## Test Status

```
cargo test: 25 passed, 0 failed, 0 warnings
  - analyzer::estimate::tests::test_bytes_per_quant_known ... ok
  - analyzer::estimate::tests::test_estimate_resources_default_config ... ok
  - analyzer::estimate::tests::test_estimate_resources_gpu_offload ... ok
  - analyzer::estimate::tests::test_inference_config_default ... ok
  - analyzer::estimate::tests::test_kv_cache_bytes_known ... ok
  - analyzer::gguf::tests::test_analyze_nonexistent_file ... ok
  - analyzer::gguf::tests::test_extract_u64_from_number ... ok
  - analyzer::gguf::tests::test_extract_u64_from_string ... ok
  - analyzer::gguf::tests::test_extract_u64_missing_key ... ok
  - analyzer::gguf::tests::test_infer_quantization_known ... ok
  - analyzer::gguf::tests::test_infer_quantization_unknown ... ok
  - benchmark::config::tests::test_args_include_model_path ... ok
  - benchmark::config::tests::test_combinations_are_unique ... ok
  - benchmark::config::tests::test_long_context_uses_quantized_cache ... ok
  - benchmark::config::tests::test_low_vram_limits_gpu_layers ... ok
  - benchmark::config::tests::test_server_has_cont_batching ... ok
  - benchmark::config::tests::test_turbo_mode_generates_configs ... ok
  - benchmark::parser::tests::test_parse_empty_output ... ok
  - benchmark::parser::tests::test_parse_invalid_json ... ok
  - benchmark::parser::tests::test_parse_minimal_entry ... ok
  - benchmark::parser::tests::test_parse_valid_entry ... ok
  - benchmark::runner::tests::test_find_llama_bench_nonexistent ... ok
  - benchmark::runner::tests::test_run_nonexistent_bench ... ok
  - benchmark::runner::tests::test_find_llama_bench_nonexistent ... ok
  - benchmark::synthetic::tests::test_synthetic_returns_positive ... ok
  - benchmark::synthetic::tests::test_triad_is_reasonable ... ok

Frontend: tsc 0 errors, vite build succeeds

### Phase 4 (completed)
- `optimizer/` — 5 modules (mod, candidate, surrogate, search, optimize)
- `optimizer_cmds.rs` — 1 Tauri command
- `OptimizerPanel.tsx` — mode selector, best config display, ranked table, score chart
- Optimization engine: GP surrogate with RBF kernel, Cholesky decomposition, mode-weighted scoring

### Phase 5 (completed)
- `generator/generator.rs` — generates llama-cli, llama-server, llama-bench commands from config
- `generator_cmds.rs` — 1 Tauri command
- `CommandGenPanel.tsx` — copy-to-clipboard command blocks with syntax highlighting

### Phase 6 (completed)
- HardwarePanel: GPU VRAM bar chart, Memory pie chart, Storage stacked bar chart
- ModelAnalyzer: Browse button (tauri-plugin-dialog), drag-and-drop .gguf zone, Resource pie chart (weights vs cache vs overhead)
- BenchmarkRunner: Scatter plot (tg_avg vs pp_avg), accumulated results across runs, clear button
- OptimizerPanel: Pareto scatter chart (score vs memory_gb) with measured/predicted overlay
- Added `tauri-plugin-dialog` for native file dialogs

### Phase 7 (completed)
- `database/` — 3 modules (mod, schema, queries): SQLite schema with 4 tables, CRUD operations
- `database_cmds.rs` — 5 Tauri commands: save/load/list/delete sessions + save optimization results
- `HistoryPanel.tsx` — session list with model/mode/results/date, detail view with results table + chart, optimization result display, delete capability
- Added `rusqlite` with bundled SQLite
```

---

## Project Complete — All 7 Phases Implemented

### What's built
- **Hardware Scanner**: CPU, GPU, memory, storage, OS/runtime detection (6 commands)
- **Model Analyzer**: GGUF parser, VRAM/RAM estimator (3 commands)
- **Benchmark Engine**: 5 optimization modes, synthetic benchmarks, llama-bench runner with timeout, JSON parser, GitHub release downloader (6 commands)
- **Optimization Engine**: GP surrogate with RBF kernel + Cholesky, grid search, mode-weighted scoring (1 command)
- **Command Generator**: 3 command variants (inference/server/benchmark) from best config (1 command)
- **Full GUI**: 6 sidebar panels, Recharts (bar/pie/scatter), native file dialogs, drag-and-drop, dark theme
- **Database History**: SQLite persistence with session management (5 commands) = **22 total Tauri commands**

### Build status
```powershell
cargo test   → 25 passed, 0 failed, 0 warnings
npx tsc      → 0 errors
npx vite build → ✓ built
cargo build  → 0 warnings
```
