use crate::types::*;

pub fn detect_runtime() -> RuntimeInfo {
    RuntimeInfo {
        os: detect_os(),
        cuda: detect_cuda(),
        rocm: detect_rocm(),
        vulkan: detect_vulkan(),
        metal: detect_metal(),
    }
}

pub fn get_machine_uid() -> String {
    machine_uid::get().unwrap_or_else(|_| "unknown".to_string())
}

fn detect_os() -> OsInfo {
    let name = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();

    let (version, kernel) = detect_os_version(&name);

    OsInfo {
        name,
        version,
        kernel,
        arch,
    }
}

fn detect_os_version(name: &str) -> (String, String) {
    match name {
        "windows" => {
            let version = std::process::Command::new("cmd")
                .args(["/c", "ver"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            let kernel = std::process::Command::new("wmic")
                .args(["os", "get", "Version", "/value"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|s| {
                    s.lines().find_map(|l| {
                        if l.starts_with("Version=") {
                            Some(l.trim_start_matches("Version=").to_string())
                        } else {
                            None
                        }
                    })
                })
                .unwrap_or_else(|| "Unknown".to_string());

            (version, kernel)
        }
        "linux" => {
            let version = std::process::Command::new("lsb_release")
                .args(["-d"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().trim_start_matches("Description:\t").to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            let kernel = std::process::Command::new("uname")
                .args(["-r"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            (version, kernel)
        }
        "macos" => {
            let version = std::process::Command::new("sw_vers")
                .args(["-productVersion"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            let kernel = std::process::Command::new("uname")
                .args(["-r"])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            (version, kernel)
        }
        _ => ("Unknown".to_string(), "Unknown".to_string()),
    }
}

fn detect_cuda() -> Option<CudaInfo> {
    let output = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=driver_version,count", "--format=csv,noheader"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8(output.stdout).ok()?;
    let first_line = stdout.lines().next()?;
    let parts: Vec<&str> = first_line.split(',').collect();

    if parts.len() < 2 {
        return None;
    }

    let version = parts[0].trim().to_string();
    let device_count = parts.get(1).and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0);

    Some(CudaInfo {
        version,
        device_count,
    })
}

fn detect_rocm() -> Option<RocmInfo> {
    let rocm_path = std::env::var("ROCM_PATH")
        .unwrap_or_else(|_| "C:\\Program Files\\AMD\\ROCm".to_string());

    let version = std::process::Command::new("hipconfig")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .or_else(|| {
            let ver_path = format!("{}/.info/version", rocm_path);
            std::fs::read_to_string(ver_path).ok().map(|s| s.trim().to_string())
        });

    let device_count = std::process::Command::new("rocm_agent_enumerator")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count() as u32);

    version.map(|v| RocmInfo {
        version: v,
        device_count: device_count.unwrap_or(0),
    })
}

fn detect_vulkan() -> bool {
    let has_vulkan_loader = std::process::Command::new("vulkaninfo")
        .arg("--summary")
        .output()
        .ok()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if has_vulkan_loader {
        return true;
    }

    #[cfg(windows)]
    {
        let paths = [
            "C:\\Windows\\System32\\vulkan-1.dll",
            "C:\\Windows\\SysWOW64\\vulkan-1.dll",
        ];
        if paths.iter().any(|p| std::path::Path::new(p).exists()) {
            return true;
        }
    }

    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/usr/lib/x86_64-linux-gnu/libvulkan.so.1").exists()
            || std::path::Path::new("/usr/lib/libvulkan.so.1").exists()
        {
            return true;
        }
    }

    false
}

fn detect_metal() -> bool {
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("system_profiler")
            .args(["SPDisplaysDataType"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.contains("Metal"))
            .unwrap_or(false);
    }

    #[cfg(not(target_os = "macos"))]
    false
}
