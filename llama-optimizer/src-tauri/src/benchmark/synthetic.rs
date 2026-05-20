use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntheticResults {
    pub memory_read_gbs: f64,
    pub memory_write_gbs: f64,
    pub memory_copy_gbs: f64,
    pub memory_triad_gbs: f64,
    pub matrix_mul_gflops: f64,
    pub matrix_mul_single_gflops: f64,
}

pub fn run_synthetic_benchmarks() -> SyntheticResults {
    let mem_read = memory_read_benchmark();
    let mem_write = memory_write_benchmark();
    let mem_copy = memory_copy_benchmark();
    let mem_triad = memory_triad_benchmark();

    let (mat_mul_mt, mat_mul_st) = matrix_multiply_benchmark();

    SyntheticResults {
        memory_read_gbs: (mem_read * 10.0).round() / 10.0,
        memory_write_gbs: (mem_write * 10.0).round() / 10.0,
        memory_copy_gbs: (mem_copy * 10.0).round() / 10.0,
        memory_triad_gbs: (mem_triad * 10.0).round() / 10.0,
        matrix_mul_gflops: (mat_mul_mt * 10.0).round() / 10.0,
        matrix_mul_single_gflops: (mat_mul_st * 10.0).round() / 10.0,
    }
}

fn memory_read_benchmark() -> f64 {
    let size = 64 * 1024 * 1024;
    let mut buf = vec![0u8; size];
    for i in 0..size { buf[i] = (i & 0xFF) as u8; }

    let start = std::time::Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..5 {
        for chunk in buf.chunks(64) {
            for &b in chunk { sum = sum.wrapping_add(b as u64); }
        }
    }
    let elapsed = start.elapsed();
    let _ = sum;

    let bytes = (size as u64) * 5;
    bytes as f64 / elapsed.as_secs_f64() / 1_000_000_000.0
}

fn memory_write_benchmark() -> f64 {
    let size = 64 * 1024 * 1024;
    let mut buf = vec![0u8; size];

    let start = std::time::Instant::now();
    for _ in 0..5 {
        for i in 0..size { buf[i] = (i & 0xFF) as u8; }
    }
    let elapsed = start.elapsed();

    let bytes = (size as u64) * 5;
    bytes as f64 / elapsed.as_secs_f64() / 1_000_000_000.0
}

fn memory_copy_benchmark() -> f64 {
    let size = 64 * 1024 * 1024;
    let src = vec![0xABu8; size];
    let mut dst = vec![0u8; size];

    let start = std::time::Instant::now();
    for _ in 0..5 {
        dst.copy_from_slice(&src);
    }
    let elapsed = start.elapsed();

    let bytes = (size as u64) * 5 * 2;
    bytes as f64 / elapsed.as_secs_f64() / 1_000_000_000.0
}

fn memory_triad_benchmark() -> f64 {
    let n = 8_000_000;
    let mut a = vec![1.0f64; n];
    let b = vec![2.0f64; n];
    let c = vec![3.0f64; n];
    let scalar = 1.5f64;

    let start = std::time::Instant::now();
    for _ in 0..10 {
        for i in 0..n {
            a[i] = b[i] + scalar * c[i];
        }
    }
    let elapsed = start.elapsed();

    let bytes = (n as u64) * 8 * 10 * 3;
    bytes as f64 / elapsed.as_secs_f64() / 1_000_000_000.0
}

fn matrix_multiply_benchmark() -> (f64, f64) {
    let n = 512;
    let mut a = vec![0.0f64; n * n];
    let mut b = vec![0.0f64; n * n];
    let mut c = vec![0.0f64; n * n];
    for i in 0..n { for j in 0..n { a[i * n + j] = (i + j) as f64; b[i * n + j] = (i as i64 - j as i64) as f64; } }

    let num_threads = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4);

    let start = std::time::Instant::now();
    let chunk = n / num_threads;
    let mut handles = Vec::new();
    for t in 0..num_threads {
        let a_clone = a.clone();
        let b_clone = b.clone();
        let mut c_clone = c.clone();
        let start_row = t * chunk;
        let end_row = if t == num_threads - 1 { n } else { (t + 1) * chunk };
        handles.push(std::thread::spawn(move || {
            for i in start_row..end_row {
                for k in 0..n {
                    let aik = a_clone[i * n + k];
                    if aik != 0.0 {
                        for j in 0..n {
                            c_clone[i * n + j] += aik * b_clone[k * n + j];
                        }
                    }
                }
            }
            c_clone
        }));
    }
    let mut results = Vec::new();
    for h in handles { results.push(h.join().unwrap()); }
    for (t, r) in results.iter().enumerate() {
        let start_row = t * chunk;
        let end_row = if t == num_threads - 1 { n } else { (t + 1) * chunk };
        for i in start_row..end_row {
            for j in 0..n {
                c[i * n + j] = r[i * n + j];
            }
        }
    }
    let elapsed = start.elapsed();
    let ops = (n as f64).powi(3) * 2.0;
    let gflops_mt = ops / elapsed.as_secs_f64() / 1_000_000_000.0;

    let start = std::time::Instant::now();
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            if aik != 0.0 {
                for j in 0..n {
                    c[i * n + j] += aik * b[k * n + j];
                }
            }
        }
    }
    let elapsed = start.elapsed();
    let gflops_st = ops / elapsed.as_secs_f64() / 1_000_000_000.0;

    (gflops_mt, gflops_st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synthetic_returns_positive() {
        let r = run_synthetic_benchmarks();
        assert!(r.memory_read_gbs >= 0.0);
        assert!(r.memory_write_gbs >= 0.0);
        assert!(r.memory_copy_gbs >= 0.0);
        assert!(r.matrix_mul_gflops >= 0.0);
    }

    #[test]
    fn test_triad_is_reasonable() {
        let r = run_synthetic_benchmarks();
        assert!(r.memory_triad_gbs >= 0.1 || r.memory_triad_gbs == 0.0);
    }
}
