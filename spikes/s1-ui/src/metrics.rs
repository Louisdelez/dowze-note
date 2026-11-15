//! Frame / latency statistics collected by the spike.

use web_time::Instant;

#[derive(Default)]
pub struct Series(Vec<f32>);

impl Series {
    pub fn push(&mut self, v: f32) {
        if self.0.len() > 200_000 {
            self.0.drain(..100_000);
        }
        self.0.push(v);
    }
    pub fn pct(&self, p: f32) -> f32 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut v = self.0.clone();
        v.sort_by(|a, b| a.total_cmp(b));
        v[((v.len() - 1) as f32 * p).round() as usize]
    }
    pub fn recent_mean(&self, n: usize) -> f32 {
        let k = self.0.len().min(n);
        if k == 0 {
            return 0.0;
        }
        self.0[self.0.len() - k..].iter().sum::<f32>() / k as f32
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn json(&self) -> String {
        format!(
            "{{\"n\": {}, \"p50\": {:.2}, \"p95\": {:.2}, \"p99\": {:.2}, \"max\": {:.2}}}",
            self.len(),
            self.pct(0.5),
            self.pct(0.95),
            self.pct(0.99),
            self.pct(1.0)
        )
    }
}

#[derive(Default)]
pub struct Metrics {
    /// Interval between two consecutive frames (ms).
    pub interval: Series,
    /// CPU time from Slint's BeforeRendering to AfterRendering (canvas + Slint UI encode), ms.
    pub frame_cpu: Series,
    /// CPU time spent in our canvas encode/submit (ms).
    pub canvas: Series,
    /// Raw input event (winit or injected) → end of the frame that shows it (ms).
    pub latency: Series,
    /// Raw input event → Slint `TouchArea` callback (ms).
    pub dispatch: Series,
    pub frames: u64,
    pub first_frame: Option<Instant>,
    last: Option<Instant>,
}

impl Metrics {
    /// Records a frame; returns true for the very first frame.
    pub fn frame(&mut self, now: Instant) -> bool {
        self.frames += 1;
        if let Some(l) = self.last {
            self.interval.push(now.duration_since(l).as_secs_f32() * 1000.0);
        }
        self.last = Some(now);
        if self.first_frame.is_none() {
            self.first_frame = Some(now);
            return true;
        }
        false
    }

    pub fn reset(&mut self) {
        let (frames, first) = (self.frames, self.first_frame);
        *self = Self { frames, first_frame: first, ..Default::default() };
    }

    pub fn overlay(&self, segments: usize) -> String {
        let iv = self.interval.recent_mean(60);
        format!(
            "{:5.1} i/s  trame {:5.2} ms  CPU {:4.2} ms (canevas {:4.2})\nentrée→trame {:5.2} ms  dispatch {:4.2} ms  segments {}",
            if iv > 0.0 { 1000.0 / iv } else { 0.0 },
            iv,
            self.frame_cpu.recent_mean(60),
            self.canvas.recent_mean(60),
            self.latency.recent_mean(30),
            self.dispatch.recent_mean(30),
            segments
        )
    }

    pub fn json(&self, segments: usize, scale: f32) -> String {
        let iv = self.interval.pct(0.5);
        format!(
            "{{\"segments\": {segments}, \"scale_factor\": {scale}, \"fps_median\": {:.1}, \"frame_interval_ms\": {}, \"frame_cpu_ms\": {}, \"canvas_cpu_ms\": {}, \"input_to_frame_ms\": {}, \"input_dispatch_ms\": {}}}",
            if iv > 0.0 { 1000.0 / iv } else { 0.0 },
            self.interval.json(),
            self.frame_cpu.json(),
            self.canvas.json(),
            self.latency.json(),
            self.dispatch.json()
        )
    }
}
