use crate::types::MemoryInfo;

pub fn detect_memory() -> MemoryInfo {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();

    let total_bytes = sys.total_memory();
    let available_bytes = sys.available_memory();
    let used_bytes = sys.used_memory();

    let total_gb = total_bytes as f64 / 1_000_000_000.0;
    let available_gb = available_bytes as f64 / 1_000_000_000.0;

    let bandwidth = estimate_memory_bandwidth();

    MemoryInfo {
        total_bytes,
        available_bytes,
        used_bytes,
        total_gb: (total_gb * 10.0).round() / 10.0,
        available_gb: (available_gb * 10.0).round() / 10.0,
        bandwidth_gbs: bandwidth,
    }
}

fn estimate_memory_bandwidth() -> Option<f64> {
    let buffer_size = 256 * 1024 * 1024;
    let buffer = vec![0u8; buffer_size];

    let start = std::time::Instant::now();
    let mut sum: u64 = 0;
    let chunk_size = 64;

    for _ in 0..10 {
        for chunk in buffer.chunks(chunk_size) {
            for &b in chunk {
                sum = sum.wrapping_add(b as u64);
            }
        }
    }

    let elapsed = start.elapsed();
    let total_bytes_read = (buffer_size as u64) * 10;
    let bw = total_bytes_read as f64 / elapsed.as_secs_f64();

    let _ = sum;

    Some((bw / 1_000_000_000.0 * 10.0).round() / 10.0)
}
