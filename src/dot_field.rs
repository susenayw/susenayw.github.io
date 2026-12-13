struct Ripple {
    x: f32,
    y: f32,
    t0: f64,
}

pub struct DotField {
    width: f32,
    height: f32,
    gap: f32,
    pointer_x: f32,
    pointer_y: f32,
    pointer_active: bool,
    ripples: Vec<Ripple>,
    out_buf: Vec<f32>,
}

impl DotField {
    pub fn new(width: f32, height: f32, gap: f32) -> Self {
        Self {
            width: width.max(1.0),
            height: height.max(1.0),
            gap: gap.max(12.0),
            pointer_x: -999.0,
            pointer_y: -999.0,
            pointer_active: false,
            ripples: Vec::with_capacity(6),
            out_buf: Vec::new(),
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width.max(1.0);
        self.height = height.max(1.0);
    }

    pub fn set_pointer(&mut self, x: f32, y: f32, active: bool) {
        self.pointer_x = x;
        self.pointer_y = y;
        self.pointer_active = active;
    }

    pub fn pulse(&mut self, x: f32, y: f32, now_ms: f64) {
        self.ripples.push(Ripple { x, y, t0: now_ms });
        if self.ripples.len() > 5 {
            self.ripples.remove(0);
        }
    }

    /// Computes all visible dot-matrix dots packed as
    /// [x, y, radius, alpha, pink_mix] (5 floats per dot).
    pub fn compute_frame(&mut self, now_ms: f64) -> &[f32] {
        self.ripples.retain(|r| now_ms - r.t0 <= 1750.0);

        let w = self.width;
        let h = self.height;
        let gap = self.gap;
        let half = gap * 0.5;
        let focus_x = w * 0.74;
        let focus_y = h * 0.32;
        let fade_r = (w * 0.62).max(600.0);

        self.out_buf.clear();
        let mut y = half;
        while y < h {
            let mut x = half;
            while x < w {
                let dx_f = x - focus_x;
                let dy_f = y - focus_y;
                let df = (dx_f * dx_f + dy_f * dy_f).sqrt();
                let falloff = (1.0 - df / fade_r).max(0.0);
                let mut alpha = 0.05 + falloff * falloff * 0.26;
                let mut r = 1.25_f32;
                let mut pink_mix = 0.0_f32;

                if self.pointer_active {
                    let dx = x - self.pointer_x;
                    let dy = y - self.pointer_y;
                    let dp = (dx * dx + dy * dy).sqrt();
                    if dp < 145.0 {
                        let k = 1.0 - dp / 145.0;
                        let s = k * k;
                        r += s * 1.95;
                        alpha = (alpha + s * 0.75).min(0.96);
                    }
                }

                for rp in &self.ripples {
                    let age = ((now_ms - rp.t0) / 1000.0) as f32;
                    let wave_r = age * 430.0;
                    let dx = x - rp.x;
                    let dy = y - rp.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let delta = (dist - wave_r) / 34.0;
                    let band = (-delta * delta).exp() * (1.0 - age / 1.65).max(0.0);
                    if band > 0.03 {
                        r += band * 2.4;
                        alpha = (alpha + band * 0.82).min(0.98);
                        let t = (age / 0.65).clamp(0.0, 1.0);
                        let ease = t * t * (3.0 - 2.0 * t);
                        pink_mix = pink_mix.max(ease * (0.35 + 0.65 * band).min(1.0));
                    }
                }

                self.out_buf.push(x);
                self.out_buf.push(y);
                self.out_buf.push(r);
                self.out_buf.push(alpha);
                self.out_buf.push(pink_mix);
                x += gap;
            }
            y += gap;
        }

        &self.out_buf
    }
}

pub fn fuzzy_match(text: &str, query: &str) -> Option<(i32, Vec<usize>)> {
    let q_trim = query.trim();
    if q_trim.is_empty() {
        return Some((1, Vec::new()));
    }
    let t_chars: Vec<char> = text.to_lowercase().chars().collect();
    let q_chars: Vec<char> = q_trim.to_lowercase().chars().collect();

    let mut indices = Vec::with_capacity(q_chars.len());
    let mut qi = 0usize;
    let mut score: i32 = 100;
    let mut prev: isize = -2;

    for (ti, &tc) in t_chars.iter().enumerate() {
        if qi < q_chars.len() && tc == q_chars[qi] {
            let idx = ti as isize;
            if idx == prev + 1 {
                score += 14;
            }
            if ti == 0 || matches!(t_chars[ti - 1], ' ' | '-' | '_' | '/' | '@') {
                score += 12;
            }
            indices.push(ti);
            prev = idx;
            qi += 1;
        }
    }

    if qi != q_chars.len() {
        return None;
    }
    score -= (t_chars.len() as i32 - q_chars.len() as i32).max(0);
    Some((score, indices))
}
