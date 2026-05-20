use crate::scanner;
use crate::types::*;

#[tauri::command]
pub fn scan_hardware() -> HardwareInfo {
    scanner::scan_all()
}

#[tauri::command]
pub fn scan_cpu() -> CpuInfo {
    scanner::cpu::detect_cpu()
}

#[tauri::command]
pub fn scan_gpus() -> Vec<GpuInfo> {
    scanner::gpu::detect_gpus()
}

#[tauri::command]
pub fn scan_memory() -> MemoryInfo {
    scanner::memory::detect_memory()
}

#[tauri::command]
pub fn scan_storage() -> Vec<StorageInfo> {
    scanner::storage::detect_storage()
}

#[tauri::command]
pub fn detect_runtimes() -> RuntimeInfo {
    scanner::os::detect_runtime()
}
