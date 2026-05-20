use crate::benchmark::config::SingleBenchConfig;

#[derive(Debug, Clone)]
pub struct GaussianProcess {
    xs: Vec<Vec<f64>>,
    ys: Vec<f64>,
    sigma_f: f64,
    length_scale: f64,
    sigma_n: f64,
}

fn rbf_kernel(x1: &[f64], x2: &[f64], sigma_f: f64, l: f64) -> f64 {
    let mut sq_dist = 0.0;
    for (a, b) in x1.iter().zip(x2.iter()) {
        let d = a - b;
        sq_dist += d * d;
    }
    sigma_f * sigma_f * (-sq_dist / (2.0 * l * l)).exp()
}

fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut l = vec![vec![0.0f64; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = 0.0;
            for k in 0..j {
                sum += l[i][k] * l[j][k];
            }
            if i == j {
                let val = a[i][i] - sum;
                if val <= 0.0 {
                    return None;
                }
                l[i][i] = val.sqrt();
            } else {
                l[i][j] = (a[i][j] - sum) / l[j][j];
            }
        }
    }
    Some(l)
}

fn solve_lower(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = l.len();
    let mut x = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..i {
            sum += l[i][j] * x[j];
        }
        x[i] = (b[i] - sum) / l[i][i];
    }
    x
}

fn solve_upper(lt: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = lt.len();
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = 0.0;
        for j in (i + 1)..n {
            sum += lt[j][i] * x[j];
        }
        x[i] = (b[i] - sum) / lt[i][i];
    }
    x
}

impl GaussianProcess {
    pub fn new(sigma_f: f64, length_scale: f64, sigma_n: f64) -> Self {
        GaussianProcess { xs: Vec::new(), ys: Vec::new(), sigma_f, length_scale, sigma_n }
    }

    pub fn add_observation(&mut self, x: Vec<f64>, y: f64) {
        self.xs.push(x);
        self.ys.push(y);
    }

    pub fn fit(&mut self) -> Option<Vec<Vec<f64>>> {
        if self.xs.is_empty() {
            return None;
        }
        let n = self.xs.len();
        let mut k = vec![vec![0.0f64; n]; n];
        for i in 0..n {
            for j in 0..n {
                k[i][j] = rbf_kernel(&self.xs[i], &self.xs[j], self.sigma_f, self.length_scale);
                if i == j {
                    k[i][j] += self.sigma_n * self.sigma_n;
                }
            }
        }
        cholesky(&k)
    }

    pub fn predict(&self, l: &[Vec<f64>], x_star: &[f64]) -> (f64, f64) {
        let n = self.xs.len();
        let mut k_star = vec![0.0; n];
        for i in 0..n {
            k_star[i] = rbf_kernel(&self.xs[i], x_star, self.sigma_f, self.length_scale);
        }

        let alpha = solve_lower(l, &self.ys);
        let alpha = solve_upper(l, &alpha);

        let mean: f64 = k_star.iter().zip(alpha.iter()).map(|(k, a)| k * a).sum();

        let v = solve_lower(l, &k_star);
        let k_self = rbf_kernel(x_star, x_star, self.sigma_f, self.length_scale);
        let variance = k_self - v.iter().zip(v.iter()).map(|(a, b)| a * b).sum::<f64>();

        (mean, variance.max(0.0))
    }
}

pub fn encode_config(c: &SingleBenchConfig, max_threads: u32, max_layers: u32, max_batch: u32) -> Vec<f64> {
    let cache_val = |s: &str| -> f64 {
        match s {
            "f32" => 3.0,
            "f16" => 2.0,
            "q8_0" => 1.0,
            _ => 0.0,
        }
    };
    vec![
        c.threads as f64 / max_threads.max(1) as f64,
        c.gpu_layers as f64 / max_layers.max(1) as f64,
        c.batch_size as f64 / max_batch.max(1) as f64,
        if c.flash_attn { 1.0 } else { 0.0 },
        cache_val(&c.cache_type_k) / 3.0,
        cache_val(&c.cache_type_v) / 3.0,
        c.ctx_size as f64 / 131072.0,
    ]
}
