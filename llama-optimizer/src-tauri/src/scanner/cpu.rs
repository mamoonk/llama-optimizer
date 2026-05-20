use crate::types::CpuInfo;

pub fn detect_cpu() -> CpuInfo {
    let (vendor, brand, model_name, features, architecture) = detect_cpu_features();
    let (physical_cores, logical_cores) = detect_core_counts();
    let (l1, l2, l3) = detect_cache_sizes();
    let base_freq = detect_base_frequency();

    CpuInfo {
        vendor,
        brand,
        model_name,
        physical_cores,
        logical_cores,
        l1_cache: l1,
        l2_cache: l2,
        l3_cache: l3,
        features,
        architecture,
        base_frequency_mhz: base_freq,
    }
}

fn detect_cpu_features() -> (String, String, String, Vec<String>, String) {
    let mut vendor = "Unknown".to_string();
    let mut brand = "Unknown".to_string();
    let mut model_name = "Unknown".to_string();
    let mut features = Vec::new();
    let mut architecture = std::env::consts::ARCH.to_string();

    let cpuid = raw_cpuid::CpuId::new();
    if let Some(vf) = cpuid.get_vendor_info() {
            vendor = vf.to_string();
        }

        if let Some(bif) = cpuid.get_processor_brand_string() {
            let raw = bif.as_str().to_string();
            let trimmed = raw.trim().to_string();
            if !trimmed.is_empty() {
                brand = trimmed.clone();
                model_name = trimmed;
            }
        }

        if let Some(signature) = cpuid.get_feature_info() {
            if signature.has_avx() { features.push("AVX".to_string()); }
            if signature.has_fma() { features.push("FMA".to_string()); }
            if signature.has_sse() { features.push("SSE".to_string()); }
            if signature.has_sse2() { features.push("SSE2".to_string()); }
            if signature.has_sse3() { features.push("SSE3".to_string()); }
            if signature.has_ssse3() { features.push("SSSE3".to_string()); }
            if signature.has_sse41() { features.push("SSE4.1".to_string()); }
            if signature.has_sse42() { features.push("SSE4.2".to_string()); }
        }

        if let Some(ext) = cpuid.get_extended_feature_info() {
            if ext.has_avx2() { features.push("AVX2".to_string()); }
            if ext.has_avx512f() { features.push("AVX512F".to_string()); }
            if ext.has_avx512bw() { features.push("AVX512BW".to_string()); }
            if ext.has_avx512cd() { features.push("AVX512CD".to_string()); }
            if ext.has_avx512dq() { features.push("AVX512DQ".to_string()); }
            if ext.has_avx512vl() { features.push("AVX512VL".to_string()); }
            if ext.has_avx512vnni() { features.push("AVX512VNNI".to_string()); }
            if ext.has_avx512_bf16() { features.push("AVX512BF16".to_string()); }
            if ext.has_avx512_fp16() { features.push("AVX512FP16".to_string()); }
            if ext.has_amx_bf16() { features.push("AMX-BF16".to_string()); }
            if ext.has_amx_int8() { features.push("AMX-INT8".to_string()); }
            if ext.has_amx_tile() { features.push("AMX-TILE".to_string()); }
        }

        if let Some(ext) = cpuid.get_extended_processor_and_feature_identifiers() {
            if ext.has_lahf_sahf() { features.push("LAHF-SAHF".to_string()); }
            if ext.has_syscall_sysret() { features.push("SYSCALL".to_string()); }
        }

        let _ = cpuid.get_cache_parameters();
        if let Some(tm) = cpuid.get_thermal_power_info() {
            if tm.has_turbo_boost() { features.push("TurboBoost".to_string()); }
        }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("sysctl").args(["-n", "machdep.cpu.brand_string"]).output() {
            if let Ok(s) = String::from_utf8(output.stdout) {
                let s = s.trim().to_string();
                if !s.is_empty() {
                    brand = s.clone();
                    model_name = s;
                }
            }
        }
    }

    if architecture == "x86_64" {
        architecture = "x86-64".to_string();
    }

    (vendor, brand, model_name, features, architecture)
}

fn detect_core_counts() -> (u32, u32) {
    let sys = sysinfo::System::new();
    let physical = sys.physical_core_count().unwrap_or(0) as u32;
    let logical = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(0);

    let physical = if physical > 0 { physical } else { logical / 2 };
    let logical = if logical > 0 { logical } else { physical };

    (physical, logical)
}

fn detect_cache_sizes() -> (String, String, String) {
    let mut l1 = String::new();
    let mut l2 = String::new();
    let mut l3 = String::new();

    let cpuid = raw_cpuid::CpuId::new();
    let mut l1_total: u64 = 0;
    let mut l2_total: u64 = 0;
    let mut l3_total: u64 = 0;

    if let Some(cache) = cpuid.get_cache_parameters() {
        for cache_info in cache {
            let size = cache_info.associativity() as u64
                * cache_info.coherency_line_size() as u64
                * cache_info.physical_line_partitions() as u64
                * cache_info.sets() as u64;

            match cache_info.cache_type() {
                raw_cpuid::CacheType::Data => {
                    l1_total += size;
                }
                raw_cpuid::CacheType::Unified => {
                    if size > 1_000_000 {
                        l3_total = l3_total.max(size);
                    } else if size > 100_000 {
                        l2_total = l2_total.max(size);
                    } else {
                        l1_total += size;
                    }
                }
                raw_cpuid::CacheType::Instruction => {}
                _ => {}
            }
        }
    }

    if l3_total > 0 { l3 = format_cache_size(l3_total); }
    if l2_total > 0 { l2 = format_cache_size(l2_total); }
    if l1_total > 0 { l1 = format_cache_size(l1_total); }

    (l1, l2, l3)
}

fn format_cache_size(bytes: u64) -> String {
    if bytes >= 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else if bytes >= 1_000 {
        format!("{:.1} KB", bytes as f64 / 1_000.0)
    } else {
        format!("{} B", bytes)
    }
}

fn detect_base_frequency() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        use std::fs;
        if let Ok(content) = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/base_frequency") {
            if let Ok(freq) = content.trim().parse::<u64>() {
                return Some(freq);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("sysctl").args(["-n", "hw.cpufrequency"]).output() {
            if let Ok(s) = String::from_utf8(output.stdout) {
                if let Ok(freq) = s.trim().parse::<u64>() {
                    return Some(freq / 1_000_000);
                }
            }
        }
    }

    None
}
