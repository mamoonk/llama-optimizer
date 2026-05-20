# LLM Optimizer - Implementation Plan

## Status: Phase 2 (Model Analyzer) - COMPLETE

### Completed
- [x] Phase 1: System Scanner (hardware detection, GPU/CPU/RAM/storage/OS)
- [x] Phase 2: Model Analyzer (GGUF parsing, VRAM estimation, resource prediction)
- [x] Project scaffolding (Tauri v2 + React + Vite + TypeScript)
- [x] Rust backend structure with modules
- [x] scanner/cpu.rs - CPU detection (raw-cpuid + sysinfo)
- [x] scanner/gpu.rs - GPU detection (nvml-wrapper + WMIC fallback)
- [x] scanner/memory.rs - RAM detection + bandwidth estimate
- [x] scanner/storage.rs - Storage type/speed detection
- [x] scanner/os.rs - OS/runtime detection (CUDA, ROCm, Vulkan, Metal)
- [x] analyzer/gguf.rs - GGUF model metadata extraction via gguf-rs
- [x] analyzer/estimate.rs - VRAM/RAM estimation + max context prediction
- [x] Tauri commands registered and wired to React (9 total)
- [x] React HardwarePanel UI with dark theme + sidebar navigation
- [x] React ModelAnalyzer UI with file input, model info grid, config sliders, resource estimate
- [x] Rust backend compiles (0 errors, 0 warnings)
- [x] Frontend builds (TypeScript + Vite: 0 errors)
- [x] 11 unit tests pass (analyzer + estimate)

### Project Structure
```
llama-optimizer/
  src/                          # React frontend
    App.tsx, App.css, main.tsx
    types.ts                    # Shared TypeScript types
    components/
      HardwarePanel.tsx          # Hardware dashboard UI
      ModelAnalyzer.tsx          # Model analyzer UI (file input, config, estimate)
  src-tauri/                    # Rust backend
    src/
      lib.rs                    # Tauri app setup + command registration
      main.rs                   # Entry point
      types/                    # Shared Rust types (Serializable)
        mod.rs, hardware.rs
      scanner/                  # Hardware detection modules
        mod.rs, cpu.rs, gpu.rs, memory.rs, storage.rs, os.rs
      analyzer/                 # Model analysis modules (Phase 2)
        mod.rs, gguf.rs, estimate.rs
      commands/                 # Tauri IPC commands
        mod.rs, scanner_cmds.rs, analyzer_cmds.rs
    Cargo.toml, tauri.conf.json
  package.json, vite.config.ts, tsconfig.json
```

### What Each Scanner Module Detects
| Module   | Detection Capabilities |
|----------|----------------------|
| cpu.rs   | Vendor, model name, physical/logical cores, L1/L2/L3 cache sizes, ISA features (AVX/AVX2/AVX512/AMX/FMA/SSE), base frequency, architecture |
| gpu.rs   | NVIDIA GPUs via NVML (name, VRAM, driver, compute capability), Other GPUs via WMIC (AMD, Intel), CPU-only fallback |
| memory.rs| Total/available RAM from sysinfo, estimated memory bandwidth via sequential read benchmark |
| storage.rs| Mount points, capacity, free space, SSD vs HDD, filesystem type |
| os.rs    | OS name/version/kernel/arch, CUDA detection via nvidia-smi, ROCm detection via hipconfig, Vulkan via DLL check, Metal via system_profiler |

### Tauri Commands Exposed
- scan_hardware() -> HardwareInfo
- scan_cpu() -> CpuInfo
- scan_gpus() -> Vec[GpuInfo]
- scan_memory() -> MemoryInfo
- scan_storage() -> Vec[StorageInfo]
- detect_runtimes() -> RuntimeInfo
- analyze_model(path) -> ModelInfo
- estimate_resources(model, config) -> ResourceEstimate
- find_max_context(model, vram_gb, ram_gb) -> u64

---

## Testing Strategy (Per Phase)

### Testing Principles
- Rust unit tests live in each module (inline `#[cfg(test)] mod tests`)
- Integration tests in `src-tauri/tests/` for cross-module scenarios
- Frontend tests via Vitest + React Testing Library
- Run `cargo test` before any Phase commit
- Run `npx vitest run` before any Phase commit
- Full CI: `cargo test && npx vitest run && cargo build && npx vite build`

---

### Phase 1: System Scanner — Testing

**Rust Unit Tests** (inline in each scanner module):
| Module   | What to Test |
|----------|-------------|
| cpu.rs   | detect_cpu() returns non-empty vendor/model, physical_cores >= 1, logical_cores >= physical_cores, features list is non-empty, l1/l2/l3 cache strings parse correctly, architecture is x86-64 or aarch64 |
| cpu.rs   | format_cache_size() returns "X.X MB" for >1e6 bytes, "X.X KB" for >1e3 bytes, "X B" for <1e3 |
| gpu.rs   | detect_gpus() returns Vec (at minimum CPU-only fallback), no duplicate GPU entries, VRAM >= 0 |
| memory.rs | detect_memory() returns total_gb > 0, available_gb <= total_gb, bandwidth_gbs is Some or None (both valid) |
| storage.rs | detect_storage() returns Vec with at least 1 entry, each entry has mount_point non-empty, total_bytes > 0 |
| os.rs    | detect_runtime() returns os.name non-empty, os.arch non-empty, cuda/rocm/vulkan/metal are valid (not panicking) |

**Integration Tests** (in `src-tauri/tests/`):
| Test | What It Validates |
|------|------------------|
| test_full_scan | scan_all() returns a complete HardwareInfo with all fields populated |
| test_scan_idempotent | Two consecutive scans return same cpu/gpu/memory/storage structure |
| test_machine_uid_not_empty | get_machine_uid() returns a non-empty, stable string |

**Run**: `cargo test -p llama-optimizer`

---

### Phase 2: Model Analyzer — Testing

**Rust Unit Tests** (in `analyzer/gguf.rs`):
| Test | What It Validates |
|------|------------------|
| test_parse_gguf_metadata | Parse a known GGUF file, verify architecture, param count, quantization type, context length match expected values |
| test_parse_corrupted_gguf | Graceful error on truncated/invalid files (returns Err, no panic) |
| test_estimate_vram | VRAM estimate for a known model + config is within 10% of expected value |
| test_kv_cache_size | KV cache calculation matches: 2 * n_batch * ctx * n_kv_heads * head_dim * bytes |
| test_max_context | max_context computation respects vram and ram limits, returns >= 512 |
| test_find_model_files | find_gguf_files() finds .gguf files, excludes non-.gguf, handles empty directories |

**Test Dependencies**: Bundle one small GGUF file in `tests/fixtures/` (e.g., a tiny 7M param Q4_K_M).

**Frontend Tests** (Vitest):
| Test | What It Validates |
|------|------------------|
| ModelSelector renders | Shows file picker, displays model info after selection |
| VRAMCalculator updates | Context size slider updates VRAM prediction in real-time |

**Run**: `cargo test -p llama-optimizer -- analyzer` && `npx vitest run src/components/ModelSelector.test.tsx`

---

### Phase 3: Benchmark Engine — Testing

**Rust Unit Tests** (in `benchmark/`):
| Module | What to Test |
|--------|-------------|
| runner.rs | Spawning llama-bench with valid args succeeds, spawning with invalid args returns error, timeout kills subprocess |
| runner.rs | Multiple concurrent benchmarks run without interfering (separate temp dirs) |
| parser.rs | Parse known-good JSON output -> correct pp_avg/tg_avg/vram_used values |
| parser.rs | Handle malformed JSON -> Err, not panic |
| parser.rs | Handle missing fields in JSON -> Err with descriptive message |
| parser.rs | Empty output -> Err, not hang |
| config.rs | Config generation for each mode (Turbo/Balanced/LowVRAM/LongContext/Server) produces valid params |
| config.rs | Generated config respects hardware limits (threads <= logical cores, GPU layers <= model layers) |
| synthetic.rs | STREAM benchmark returns bandwidth > 0 GB/s, matrix multiply returns GFLOPS > 0 |
| synthetic.rs | Sequential runs produce consistent results (within 5% variance) |

**Integration Tests**:
| Test | What It Validates |
|------|------------------|
| test_benchmark_lifecycle | Full cycle: config -> run -> parse -> store completes without error |
| test_cancel_benchmark | Cancelling in-flight benchmark cleans up subprocess and temp files |
| test_memory_cleanup | After benchmark, no leaked llama-bench processes remain |

**Run**: `cargo test -p llama-optimizer -- benchmark`

---

### Phase 4: Optimization Engine — Testing

**Rust Unit Tests** (in `optimizer/`):
| Module | What to Test |
|--------|-------------|
| search.rs | Grid search generates expected number of configs for a given space |
| search.rs | Configs are unique (no duplicates in search space) |
| search.rs | Pruning removes configs that exceed VRAM or underperform threshold |
| bayesian.rs | GP surrogate model produces higher EI for promising configs |
| bayesian.rs | Bayesian optimizer converges to known-good config in <20 iterations on synthetic data |
| bayesian.rs | Acquisition function (EI) returns valid float for all inputs |
| predict.rs | Predictor improves accuracy as more training data is added |
| predict.rs | Configs ranked by predicted TPS are monotonic with ground truth sorted order |

**Integration Tests**:
| Test | What It Validates |
|------|------------------|
| test_optimize_turbo | Turbo mode prefers high threads + max GPU layers + flash attention |
| test_optimize_low_vram | Low VRAM mode limits GPU layers, uses quantized KV cache |
| test_optimize_balanced | Balanced mode finds middle ground between TPS and VRAM usage |
| test_cached_result | Same (hardware, model, mode) returns same best config without re-running |

**Run**: `cargo test -p llama-optimizer -- optimizer`

---

### Phase 5: Command Generator — Testing

**Rust Unit Tests** (in `generator/command.rs`):
| Test | What It Validates |
|------|------------------|
| test_generate_server_command | Output contains --gpu-layers, --threads, --batch-size flags with correct values |
| test_generate_cli_command | Output uses llama-cli instead of llama-server, correct flag set |
| test_command_formatting | Multi-line output has proper flag-per-line format, one-liner has space-separated flags |
| test_copy_to_clipboard | Copy command returns Ok, clipboard contains expected text |
| test_compatibility_warnings | Flash attention with CPU-only backend generates warning, ctx-size > VRAM generates warning |
| test_backend_flag | CUDA backend generates --gpu-layers N, Metal backend generates same flag |
| test_rope_scaling | Long context mode includes --rope-scaling flag when needed |

**Run**: `cargo test -p llama-optimizer -- generator`

---

### Phase 6: Full GUI — Testing

**Frontend Tests** (Vitest + React Testing Library):
| Component | What to Test |
|-----------|-------------|
| HardwarePanel | Renders all cards, displays data from mocked invoke(), handles loading/error states |
| ModelSelector | Opens file dialog on click, displays model metadata, shows VRAM calculator |
| BenchmarkRunner | Shows progress bar during benchmark, displays results when complete, cancel button works |
| ComparisonChart | Renders Recharts bar chart, toggles between pp/tg metrics, handles empty data |
| OptimizerPanel | Mode selector switches config, run button disabled during optimization, results displayed |
| CommandOutput | Displays generated command, copy button copies to clipboard, shows warnings |
| HistoryView | Shows table of past runs, filter/search works, re-run button invokes benchmark |
| Navigation | Sidebar switches between pages, active page highlighted, deep linking works |

**Run**: `npx vitest run`

---

### Phase 7: SQLite Database — Testing

**Rust Unit Tests** (in `db/`):
| Test | What It Validates |
|------|------------------|
| schema.rs | Tables are created on init (query sqlite_master for tables) |
| schema.rs | Schema matches expected columns + types (query PRAGMA table_info) |
| queries.rs | Insert hardware profile, read it back, fields match |
| queries.rs | Insert benchmark run, read it back with JOIN to hardware profile |
| queries.rs | Insert optimization result, read it back |
| queries.rs | Update benchmark run (e.g., add notes), read back updated |
| queries.rs | Delete benchmark run, confirm cascade to related data |
| queries.rs | Dedup hardware profiles: same machine_uid reuses existing profile |
| queries.rs | Export all data as JSON, import JSON creates matching rows |
| queries.rs | Query by model name, date range, hardware type all return correct subsets |
| queries.rs | Multiple concurrent reads do not deadlock (WAL mode) |

**Integration Tests**:
| Test | What It Validates |
|------|------------------|
| test_benchmark_store_retrieve | Run benchmark -> store result -> retrieve from history -> fields match |
| test_optimization_persistence | Run optimizer -> store result -> close DB -> reopen -> result available |
| test_history_filtering | Store runs with different models/hardware, filter by model returns correct subset |

**Run**: `cargo test -p llama-optimizer -- db`

---

## Next Phases
- Phase 3: Benchmark Engine (llama-bench integration + synthetic benchmarks)
- Phase 4: Optimization Engine (grid search + Bayesian)
- Phase 5: Command Generator
- Phase 6: Full GUI with charts
- Phase 7: SQLite database with history

## Running Tests
```bash
# All Rust tests
cargo test -p llama-optimizer

# Specific module
cargo test -p llama-optimizer -- scanner

# All frontend tests
npx vitest run

# Full CI pipeline
cargo test -p llama-optimizer && npx vitest run && cargo build && npx vite build
```
