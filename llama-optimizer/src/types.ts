export interface CpuInfo {
  vendor: string;
  brand: string;
  model_name: string;
  physical_cores: number;
  logical_cores: number;
  l1_cache: string;
  l2_cache: string;
  l3_cache: string;
  features: string[];
  architecture: string;
  base_frequency_mhz: number | null;
}

export interface GpuInfo {
  vendor: string;
  model: string;
  vram_bytes: number;
  driver_version: string;
  compute_capability: string | null;
  backend: string;
}

export interface MemoryInfo {
  total_bytes: number;
  available_bytes: number;
  used_bytes: number;
  total_gb: number;
  available_gb: number;
  bandwidth_gbs: number | null;
}

export interface StorageInfo {
  mount_point: string;
  total_bytes: number;
  available_bytes: number;
  total_gb: number;
  available_gb: number;
  is_ssd: boolean;
  file_system: string;
}

export interface OsInfo {
  name: string;
  version: string;
  kernel: string;
  arch: string;
}

export interface CudaInfo {
  version: string;
  device_count: number;
}

export interface RocmInfo {
  version: string;
  device_count: number;
}

export interface RuntimeInfo {
  os: OsInfo;
  cuda: CudaInfo | null;
  rocm: RocmInfo | null;
  vulkan: boolean;
  metal: boolean;
}

export interface HardwareInfo {
  cpu: CpuInfo;
  gpus: GpuInfo[];
  memory: MemoryInfo;
  storage: StorageInfo[];
  runtime: RuntimeInfo;
  machine_uid: string;
}

export interface ModelInfo {
  path: string;
  file_name: string;
  file_size_bytes: number;
  architecture: string;
  parameter_count: number;
  parameter_count_label: string;
  quantization: string;
  quantization_raw: number;
  block_count: number;
  embedding_length: number;
  head_count: number;
  head_count_kv: number;
  context_length: number;
  feed_forward_length: number;
  rope_freq_base: number | null;
  rope_scaling: string | null;
  tensor_count: number;
  gguf_version: string;
}

export interface InferenceConfig {
  context_size: number;
  batch_size: number;
  gpu_layers: number;
  flash_attention: boolean;
  kv_cache_quant: string;
}

export interface ResourceEstimate {
  model_weights_gb: number;
  kv_cache_gb: number;
  total_vram_gb: number;
  total_ram_gb: number;
  kv_cache_per_token_mb: number;
  max_context_possible_vram: number;
  max_context_possible_ram: number;
  fits_in_vram: boolean;
  warning: string | null;
}

// Phase 3: Benchmark Engine
export type BenchmarkMode = "Turbo" | "Balanced" | "LowVRAM" | "LongContext" | "Server";

export interface SingleBenchConfig {
  threads: number;
  threads_batch: number | null;
  gpu_layers: number;
  batch_size: number;
  ubatch_size: number;
  flash_attn: boolean;
  cache_type_k: string;
  cache_type_v: string;
  ctx_size: number;
  numa: boolean;
  cont_batching: boolean;
}

export interface BenchmarkOutput {
  pp_avg: number;
  pp_std: number;
  tg_avg: number;
  tg_std: number;
  n_prompt: number;
  n_gen: number;
  model_filename: string;
  model_size: string;
  model_param_count: string;
  backend: string;
  n_gpu_layers: number;
  main_gpu: string;
  cuda_cores: string | null;
  threads: number;
  flash_attn: boolean;
  batch_size: number;
  ubatch_size: number;
  ctx_size: number;
  cache_type_k: string;
  cache_type_v: string;
  timestamp: string;
}

export interface RunResult {
  config_label: string;
  success: boolean;
  output: BenchmarkOutput | null;
  error: string | null;
  duration_ms: number;
}

export interface SyntheticResults {
  memory_read_gbs: number;
  memory_write_gbs: number;
  memory_copy_gbs: number;
  memory_triad_gbs: number;
  matrix_mul_gflops: number;
  matrix_mul_single_gflops: number;
}

// Phase 4: Optimization Engine
export interface ScoredConfig {
  config: SingleBenchConfig;
  tg_avg: number;
  pp_avg: number;
  memory_gb: number;
  score: number;
  is_measured: boolean;
}

export interface OptimizationResult {
  best: ScoredConfig;
  ranked: ScoredConfig[];
  total_measured: number;
  total_candidates: number;
  mode_label: string;
}

// Phase 5: Command Generator
export interface GeneratedCommands {
  inference: string;
  server: string;
  benchmark: string;
  model_path: string;
}

// Hugging Face Model Hub
export interface HfModelSummary {
  id: string;
  model_id: string;
  last_modified: string;
  downloads: number;
  likes: number;
  size: number;
  pipeline_tag: string | null;
  library_name: string | null;
  gguf_files: number;
}

export interface HfModelFile {
  name: string;
  size_bytes: number;
  size_label: string;
}

export interface HfDownloadProgress {
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  speed_mbps: number;
}

// CLI Runner
export interface CliOutput {
  line: string;
  is_error: boolean;
}

export interface CliFinished {
  exit_code: number;
  elapsed_secs: number;
}

// Phase 7: Database
export interface SessionSummary {
  id: number;
  model_path: string;
  model_name: string;
  mode: string;
  result_count: number;
  success_count: number;
  created_at: string;
}

export interface FullSession {
  id: number;
  hardware_profile_id: number;
  model_path: string;
  model_json: string | null;
  mode: string;
  created_at: string;
  results: RunResult[];
  hardware: HardwareInfo | null;
  optimization: OptimizationResult | null;
}
