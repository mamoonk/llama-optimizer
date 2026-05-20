use crate::types::GpuInfo;

pub fn detect_gpus() -> Vec<GpuInfo> {
    let mut gpus = Vec::new();

    detect_nvidia_gpus(&mut gpus);
    detect_other_gpus(&mut gpus);

    if gpus.is_empty() {
        gpus.push(GpuInfo {
            vendor: "CPU".to_string(),
            model: "No GPU detected (CPU-only)".to_string(),
            vram_bytes: 0,
            driver_version: "N/A".to_string(),
            compute_capability: None,
            backend: "CPU".to_string(),
        });
    }

    gpus
}

fn detect_nvidia_gpus(gpus: &mut Vec<GpuInfo>) {
    match nvml_wrapper::Nvml::init() {
        Ok(nvml) => {
            let count = match nvml.device_count() {
                Ok(c) => c,
                Err(_) => return,
            };

            for i in 0..count {
                if let Ok(device) = nvml.device_by_index(i) {
                    let model = device.name().unwrap_or_else(|_| "Unknown NVIDIA GPU".to_string());
                    let mem = device.memory_info().unwrap_or(nvml_wrapper::struct_wrappers::device::MemoryInfo {
                        total: 0,
                        free: 0,
                        used: 0,
                    });
                    let driver_ver = nvml.sys_driver_version().unwrap_or_else(|_| "Unknown".to_string());
                    
                    let compute_cap = device.cuda_compute_capability().ok().map(|cc| {
                        format!("{}.{}", cc.major, cc.minor)
                    });

                    gpus.push(GpuInfo {
                        vendor: "NVIDIA".to_string(),
                        model,
                        vram_bytes: mem.total,
                        driver_version: driver_ver,
                        compute_capability: compute_cap,
                        backend: "CUDA".to_string(),
                    });
                }
            }
        }
        Err(nvml_wrapper::error::NvmlError::LibraryNotFound) => {}
        Err(_) => {}
    }
}

fn detect_other_gpus(gpus: &mut Vec<GpuInfo>) {
    #[cfg(target_os = "macos")]
    {
        gpus.push(GpuInfo {
            vendor: "Apple".to_string(),
            model: "Apple Silicon (Metal)".to_string(),
            vram_bytes: 0,
            driver_version: "System".to_string(),
            compute_capability: None,
            backend: "Metal".to_string(),
        });
    }

    #[cfg(windows)]
    {
        if let Ok(output) = std::process::Command::new("wmic")
            .args(["path", "win32_VideoController", "get", "Name,AdapterRAM,DriverVersion", "/format:csv"])
            .output()
        {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                for line in stdout.lines().skip(1) {
                    if line.trim().is_empty() || !line.contains(',') {
                        continue;
                    }
                    let parts: Vec<&str> = line.split(',').collect();
                    if parts.len() >= 4 {
                        let name = parts[2].trim().to_string();
                        let driver = parts[3].trim().to_string();
                        let vram_str = parts[1].trim();

                        let vram = vram_str.parse::<u64>().unwrap_or(0);

                        let known_nvidia = name.to_uppercase().contains("NVIDIA");
                        let known_amd = name.to_uppercase().contains("AMD") 
                            || name.to_uppercase().contains("RADEON")
                            || name.to_uppercase().contains("ADVANCED MICRO");

                        if known_nvidia {
                            continue;
                        }

                        let vendor = if known_amd {
                            "AMD"
                        } else if name.to_uppercase().contains("INTEL") {
                            "Intel"
                        } else {
                            "Unknown"
                        };

                        if !gpus.iter().any(|g| g.model == name) {
                            gpus.push(GpuInfo {
                                vendor: vendor.to_string(),
                                model: name,
                                vram_bytes: vram,
                                driver_version: driver,
                                compute_capability: None,
                                backend: "Vulkan".to_string(),
                            });
                        }
                    }
                }
            }
        }
    }
}
