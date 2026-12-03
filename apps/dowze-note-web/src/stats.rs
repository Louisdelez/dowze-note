//! Histogrammes de latence et de temps d'image (repris de `spikes/s2-canvas/src/stats.rs`).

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
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "n": self.len(), "mean": self.mean(), "p50": self.percentile(50.0), "p95": self.percentile(95.0),
            "p99": self.percentile(99.0), "max": self.max(),
        })
    }
    pub fn short(&self) -> String {
        format!("p50 {:.1} · p95 {:.1} ms (n={})", self.percentile(50.0), self.percentile(95.0), self.len())
    }
}
