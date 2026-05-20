pub mod cpu;
pub mod gpu;
pub mod memory;
pub mod storage;
pub mod os;

use crate::types::HardwareInfo;

pub fn scan_all() -> HardwareInfo {
    let cpu = cpu::detect_cpu();
    let gpus = gpu::detect_gpus();
    let memory = memory::detect_memory();
    let storage = storage::detect_storage();
    let runtime = os::detect_runtime();
    let machine_uid = os::get_machine_uid();

    HardwareInfo {
        cpu,
        gpus,
        memory,
        storage,
        runtime,
        machine_uid,
    }
}
