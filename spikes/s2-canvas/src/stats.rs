//! Histogrammes de latence et de temps d'image.

#[derive(Clone, Debug, Default)]
pub struct Histogram {
    values: Vec<f32>,
    cap: usize,
}

impl Histogram {
    pub fn new(cap: usize) -> Self {
        Self { values: Vec::with_capacity(cap.min(4096)), cap }
    }
    pub fn record(&mut self, v: f32) {
        if self.values.len() >= self.cap {
            self.values.remove(0);
        }
        self.values.push(v);
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
    pub fn values(&self) -> &[f32] {
        &self.values
    }
    pub fn percentile(&self, p: f32) -> f32 {
        if self.values.is_empty() {
            return 0.0;
        }
        let mut v = self.values.clone();
        v.sort_by(f32::total_cmp);
        let i = ((p / 100.0) * (v.len() - 1) as f32).round() as usize;
        v[i.min(v.len() - 1)]
    }
    pub fn mean(&self) -> f32 {
        if self.values.is_empty() {
            return 0.0;
        }
        self.values.iter().sum::<f32>() / self.values.len() as f32
    }
    pub fn max(&self) -> f32 {
        self.values.iter().copied().fold(0.0, f32::max)
    }
    /// Résumé « moy / p50 / p95 / p99 / max ».
    pub fn summary(&self) -> String {
        format!(
            "n={} moy {:.2} · p50 {:.2} · p95 {:.2} · p99 {:.2} · max {:.2} ms",
            self.len(),
            self.mean(),
            self.percentile(50.0),
            self.percentile(95.0),
            self.percentile(99.0),
            self.max()
        )
    }
    /// Histogramme texte par tranches de `bucket` ms.
    pub fn ascii(&self, bucket: f32, buckets: usize) -> String {
        let mut counts = vec![0usize; buckets];
        for v in &self.values {
            let i = ((v / bucket) as usize).min(buckets - 1);
            counts[i] += 1;
        }
        let max = counts.iter().copied().max().unwrap_or(1).max(1);
        let mut s = String::new();
        for (i, c) in counts.iter().enumerate() {
            let label = if i == buckets - 1 { format!("≥{:>5.1}", i as f32 * bucket) } else { format!("{:>6.1}", i as f32 * bucket) };
            s.push_str(&format!("{label} ms | {:<40} {c}\n", "#".repeat(c * 40 / max)));
        }
        s
    }
}
