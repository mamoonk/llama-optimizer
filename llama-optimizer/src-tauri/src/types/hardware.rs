use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub vendor: String,
    pub brand: String,
    pub model_name: String,
    pub physical_cores: u32,
    pub logical_cores: u32,
    pub l1_cache: String,
    pub l2_cache: String,
    pub l3_cache: String,
    pub features: Vec<String>,
    pub architecture: String,
    pub base_frequency_mhz: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub vendor: String,
    pub model: String,
    pub vram_bytes: u64,
    pub driver_version: String,
    pub compute_capability: Option<String>,
    pub backend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub total_gb: f64,
    pub available_gb: f64,
    pub bandwidth_gbs: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfo {
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub total_gb: f64,
    pub available_gb: f64,
    pub is_ssd: bool,
    pub file_system: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    pub os: OsInfo,
    pub cuda: Option<CudaInfo>,
    pub rocm: Option<RocmInfo>,
    pub vulkan: bool,
    pub metal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub kernel: String,
    pub arch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CudaInfo {
    pub version: String,
    pub device_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RocmInfo {
    pub version: String,
    pub device_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub cpu: CpuInfo,
    pub gpus: Vec<GpuInfo>,
    pub memory: MemoryInfo,
    pub storage: Vec<StorageInfo>,
    pub runtime: RuntimeInfo,
    pub machine_uid: String,
}
