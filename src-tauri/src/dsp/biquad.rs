use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const BAND_FREQS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const MAX_PARAMETRIC_BANDS: usize = 32;
const DEFAULT_Q: f32 = 1.41;
const EQ_SMOOTH_SUBBLOCK: usize = 32;
const EQ_SMOOTH_TAU_SEC: f32 = 0.012;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EqFilterType {
    Peaking,
    LowShelf,
    HighShelf,
    LowPass,
    HighPass,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParametricBand {
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub filter_type: EqFilterType,
    pub enabled: bool,
}

impl Default for ParametricBand {
    fn default() -> Self {
        Self {
            freq: 1000.0,
            gain_db: 0.0,
            q: 1.41,
            filter_type: EqFilterType::Peaking,
            enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

impl Default for BiquadCoeffs {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }
}

impl BiquadCoeffs {
    pub fn peaking(sample_rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let safe_freq = freq.clamp(15.0, sample_rate * 0.45);
        let safe_q = q.clamp(0.1, 18.0);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * safe_freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * safe_q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn low_shelf(sample_rate: f32, freq: f32, slope: f32, gain_db: f32) -> Self {
        let safe_freq = freq.clamp(15.0, sample_rate * 0.45);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * safe_freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let s = slope.clamp(0.1, 1.0);
        let alpha = (sin_w0 * 0.5) * ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn high_shelf(sample_rate: f32, freq: f32, slope: f32, gain_db: f32) -> Self {
        let safe_freq = freq.clamp(15.0, sample_rate * 0.45);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * safe_freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let s = slope.clamp(0.1, 1.0);
        let alpha = (sin_w0 * 0.5) * ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn low_pass(sample_rate: f32, freq: f32, q: f32) -> Self {
        let safe_freq = freq.clamp(20.0, sample_rate * 0.45);
        let safe_q = q.clamp(0.2, 12.0);
        let w0 = 2.0 * PI * safe_freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * safe_q);

        let b0 = (1.0 - cos_w0) * 0.5;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn high_pass(sample_rate: f32, freq: f32, q: f32) -> Self {
        let safe_freq = freq.clamp(15.0, sample_rate * 0.45);
        let safe_q = q.clamp(0.2, 12.0);
        let w0 = 2.0 * PI * safe_freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * safe_q);

        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn from_band(sample_rate: f32, band: &ParametricBand) -> Self {
        let g = band.gain_db.clamp(-18.0, 18.0);
        match band.filter_type {
            EqFilterType::Peaking => Self::peaking(sample_rate, band.freq, band.q, g),
            EqFilterType::LowShelf => Self::low_shelf(sample_rate, band.freq, band.q.clamp(0.2, 1.0), g),
            EqFilterType::HighShelf => Self::high_shelf(sample_rate, band.freq, band.q.clamp(0.2, 1.0), g),
            EqFilterType::LowPass => Self::low_pass(sample_rate, band.freq, band.q),
            EqFilterType::HighPass => Self::high_pass(sample_rate, band.freq, band.q),
        }
    }

    pub fn magnitude_db(&self, freq: f32, sample_rate: f32) -> f32 {
        let w = 2.0 * PI * freq / sample_rate;
        let cw = w.cos();
        let sw = w.sin();
        let c2w = (2.0 * w).cos();
        let s2w = (2.0 * w).sin();

        let num_re = self.b0 + self.b1 * cw + self.b2 * c2w;
        let num_im = -(self.b1 * sw + self.b2 * s2w);
        let den_re = 1.0 + self.a1 * cw + self.a2 * c2w;
        let den_im = -(self.a1 * sw + self.a2 * s2w);

        let num_sq = num_re * num_re + num_im * num_im;
        let den_sq = (den_re * den_re + den_im * den_im).max(1e-12);
        10.0 * (num_sq / den_sq).max(1e-12).log10()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Eq10Snapshot {
    pub enabled: bool,
    pub auto_preamp: bool,
    pub gains_db: [f32; 10],
    pub coeffs: [BiquadCoeffs; 10],
    pub target_preamp: f32,
}

impl Eq10Snapshot {
    pub fn compute(sample_rate: f32, enabled: bool, auto_preamp: bool, raw_gains: [f32; 10]) -> Self {
        let mut gains_db = [0.0_f32; 10];
        let mut coeffs = [BiquadCoeffs::default(); 10];
        for i in 0..10 {
            let clamped = raw_gains[i].clamp(-12.0, 12.0);
            gains_db[i] = clamped;
            coeffs[i] = BiquadCoeffs::peaking(sample_rate, BAND_FREQS[i], DEFAULT_Q, clamped);
        }
        let target_preamp = if auto_preamp {
            let max_boost = gains_db.iter().copied().fold(0.0_f32, f32::max);
            10.0_f32.powf(-max_boost / 20.0)
        } else {
            1.0
        };
        Self {
            enabled,
            auto_preamp,
            gains_db,
            coeffs,
            target_preamp,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PeqSnapshot {
    pub enabled: bool,
    pub auto_preamp: bool,
    pub coeffs: [BiquadCoeffs; MAX_PARAMETRIC_BANDS],
    pub active_count: usize,
    pub target_preamp: f32,
}

impl PeqSnapshot {
    pub fn compute(
        sample_rate: f32,
        enabled: bool,
        auto_preamp: bool,
        bands: &[ParametricBand],
    ) -> Self {
        let mut coeffs = [BiquadCoeffs::default(); MAX_PARAMETRIC_BANDS];
        let mut count = 0usize;
        for band in bands {
            if count >= MAX_PARAMETRIC_BANDS {
                break;
            }
            if !band.enabled {
                continue;
            }
            coeffs[count] = BiquadCoeffs::from_band(sample_rate, band);
            count += 1;
        }
        let target_preamp = if !auto_preamp || count == 0 {
            1.0
        } else {
            let mut max_db = 0.0_f32;
            for step in 0..48 {
                let t = step as f32 / 47.0;
                let freq = 25.0 * (18000.0_f32 / 25.0).powf(t);
                let mut total_db = 0.0_f32;
                for c in coeffs.iter().take(count) {
                    total_db += c.magnitude_db(freq, sample_rate);
                }
                if total_db > max_db {
                    max_db = total_db;
                }
            }
            10.0_f32.powf(-max_db.min(24.0) / 20.0)
        };
        Self {
            enabled,
            auto_preamp,
            coeffs,
            active_count: count,
            target_preamp,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    curr: BiquadCoeffs,
    target: BiquadCoeffs,
    z1: f32,
    z2: f32,
}

impl Biquad {
    pub fn set_coeffs_immediate(&mut self, c: BiquadCoeffs) {
        self.curr = c;
        self.target = c;
    }

    pub fn set_target_coeffs(&mut self, c: BiquadCoeffs) {
        self.target = c;
    }

    #[inline]
    pub fn step_smooth(&mut self, alpha: f32) -> bool {
        let db0 = self.target.b0 - self.curr.b0;
        let db1 = self.target.b1 - self.curr.b1;
        let db2 = self.target.b2 - self.curr.b2;
        let da1 = self.target.a1 - self.curr.a1;
        let da2 = self.target.a2 - self.curr.a2;
        let max_diff = db0
            .abs()
            .max(db1.abs())
            .max(db2.abs())
            .max(da1.abs())
            .max(da2.abs());
        if max_diff < 1e-5 {
            self.curr = self.target;
            return false;
        }
        let next_b0 = self.curr.b0 + db0 * alpha;
        let next_b1 = self.curr.b1 + db1 * alpha;
        let next_b2 = self.curr.b2 + db2 * alpha;
        let next_a1 = self.curr.a1 + da1 * alpha;
        let next_a2 = self.curr.a2 + da2 * alpha;
        let progressed = next_b0 != self.curr.b0
            || next_b1 != self.curr.b1
            || next_b2 != self.curr.b2
            || next_a1 != self.curr.a1
            || next_a2 != self.curr.a2;
        if !progressed {
            self.curr = self.target;
            return false;
        }
        self.curr.b0 = next_b0;
        self.curr.b1 = next_b1;
        self.curr.b2 = next_b2;
        self.curr.a1 = next_a1;
        self.curr.a2 = next_a2;
        true
    }

    pub fn set_peaking(&mut self, sample_rate: f32, freq: f32, q: f32, gain_db: f32) {
        self.set_coeffs_immediate(BiquadCoeffs::peaking(sample_rate, freq, q, gain_db));
    }

    pub fn set_low_shelf(&mut self, sample_rate: f32, freq: f32, slope: f32, gain_db: f32) {
        self.set_coeffs_immediate(BiquadCoeffs::low_shelf(sample_rate, freq, slope, gain_db));
    }

    pub fn set_high_shelf(&mut self, sample_rate: f32, freq: f32, slope: f32, gain_db: f32) {
        self.set_coeffs_immediate(BiquadCoeffs::high_shelf(sample_rate, freq, slope, gain_db));
    }

    pub fn set_low_pass(&mut self, sample_rate: f32, freq: f32, q: f32) {
        self.set_coeffs_immediate(BiquadCoeffs::low_pass(sample_rate, freq, q));
    }

    pub fn set_high_pass(&mut self, sample_rate: f32, freq: f32, q: f32) {
        self.set_coeffs_immediate(BiquadCoeffs::high_pass(sample_rate, freq, q));
    }

    pub fn configure(&mut self, sample_rate: f32, band: &ParametricBand) {
        self.set_coeffs_immediate(BiquadCoeffs::from_band(sample_rate, band));
    }

    pub fn magnitude_db(&self, freq: f32, sample_rate: f32) -> f32 {
        self.target.magnitude_db(freq, sample_rate)
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let out = self.curr.b0 * x + self.z1;
        self.z1 = self.curr.b1 * x - self.curr.a1 * out + self.z2;
        self.z2 = self.curr.b2 * x - self.curr.a2 * out;
        out
    }

    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

fn subblock_smooth_alpha(sample_rate: f32) -> f32 {
    let tau_samples = (EQ_SMOOTH_TAU_SEC * sample_rate.max(8_000.0)).max(1.0);
    1.0 - (-(EQ_SMOOTH_SUBBLOCK as f32) / tau_samples).exp()
}

pub struct Equalizer10Band {
    sample_rate: f32,
    gains_db: [f32; 10],
    left: [Biquad; 10],
    right: [Biquad; 10],
    pub enabled: bool,
    pub auto_preamp: bool,
    target_preamp: f32,
    current_preamp: f32,
    smooth_alpha: f32,
    smooth_counter: usize,
    smoothing: bool,
}

impl Equalizer10Band {
    pub fn new(sample_rate: f32) -> Self {
        let mut eq = Self {
            sample_rate,
            gains_db: [0.0; 10],
            left: [Biquad::default(); 10],
            right: [Biquad::default(); 10],
            enabled: true,
            auto_preamp: true,
            target_preamp: 1.0,
            current_preamp: 1.0,
            smooth_alpha: subblock_smooth_alpha(sample_rate),
            smooth_counter: 0,
            smoothing: false,
        };
        eq.recalculate_all();
        eq
    }

    pub fn apply_snapshot(&mut self, snap: &Eq10Snapshot) {
        self.enabled = snap.enabled;
        self.auto_preamp = snap.auto_preamp;
        self.gains_db = snap.gains_db;
        self.target_preamp = snap.target_preamp;
        for ((l, r), &c) in self
            .left
            .iter_mut()
            .zip(self.right.iter_mut())
            .zip(snap.coeffs.iter())
        {
            l.set_target_coeffs(c);
            r.set_target_coeffs(c);
        }
        self.smoothing = true;
        self.smooth_counter = 0;
    }

    pub fn set_band(&mut self, index: usize, gain_db: f32) {
        if index >= 10 {
            return;
        }
        self.gains_db[index] = gain_db.clamp(-12.0, 12.0);
        let snap = Eq10Snapshot::compute(
            self.sample_rate,
            self.enabled,
            self.auto_preamp,
            self.gains_db,
        );
        self.apply_snapshot(&snap);
    }

    pub fn set_all_bands(&mut self, gains: [f32; 10]) {
        let snap = Eq10Snapshot::compute(self.sample_rate, self.enabled, self.auto_preamp, gains);
        self.apply_snapshot(&snap);
    }

    pub fn gains(&self) -> [f32; 10] {
        self.gains_db
    }

    fn recalculate_all(&mut self) {
        let snap = Eq10Snapshot::compute(
            self.sample_rate,
            self.enabled,
            self.auto_preamp,
            self.gains_db,
        );
        self.target_preamp = snap.target_preamp;
        self.current_preamp = snap.target_preamp;
        for ((l, r), &c) in self
            .left
            .iter_mut()
            .zip(self.right.iter_mut())
            .zip(snap.coeffs.iter())
        {
            l.set_coeffs_immediate(c);
            r.set_coeffs_immediate(c);
        }
        self.smoothing = false;
    }

    #[inline]
    pub fn process_stereo(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        if !self.enabled {
            return (l, r);
        }
        if self.smoothing {
            if self.smooth_counter == 0 {
                let mut still_active = false;
                for (bl, br) in self.left.iter_mut().zip(self.right.iter_mut()) {
                    still_active |= bl.step_smooth(self.smooth_alpha);
                    still_active |= br.step_smooth(self.smooth_alpha);
                }
                self.smoothing = still_active;
            }
            self.smooth_counter = (self.smooth_counter + 1) % EQ_SMOOTH_SUBBLOCK;
        }
        self.current_preamp += (self.target_preamp - self.current_preamp) * 0.002;
        l *= self.current_preamp;
        r *= self.current_preamp;
        for (bl, br) in self.left.iter_mut().zip(self.right.iter_mut()) {
            l = bl.process(l);
            r = br.process(r);
        }
        (l, r)
    }

    pub fn reset(&mut self) {
        for (bl, br) in self.left.iter_mut().zip(self.right.iter_mut()) {
            bl.reset();
            br.reset();
        }
    }
}

/// Ecualizador parametrico de hasta 32 nodos para el modo Experto (sin asignaciones en audio RT)
pub struct ParametricEqualizer {
    sample_rate: f32,
    left: [Biquad; MAX_PARAMETRIC_BANDS],
    right: [Biquad; MAX_PARAMETRIC_BANDS],
    active_count: usize,
    processing_count: usize,
    pub enabled: bool,
    pub auto_preamp: bool,
    target_preamp: f32,
    current_preamp: f32,
    smooth_alpha: f32,
    smooth_counter: usize,
    smoothing: bool,
}

impl ParametricEqualizer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            left: [Biquad::default(); MAX_PARAMETRIC_BANDS],
            right: [Biquad::default(); MAX_PARAMETRIC_BANDS],
            active_count: 0,
            processing_count: 0,
            enabled: true,
            auto_preamp: true,
            target_preamp: 1.0,
            current_preamp: 1.0,
            smooth_alpha: subblock_smooth_alpha(sample_rate),
            smooth_counter: 0,
            smoothing: false,
        }
    }

    pub fn apply_snapshot(&mut self, snap: &PeqSnapshot) {
        self.enabled = snap.enabled;
        self.auto_preamp = snap.auto_preamp;
        self.target_preamp = snap.target_preamp;
        self.active_count = snap.active_count.min(MAX_PARAMETRIC_BANDS);
        let new_proc = self.processing_count.max(self.active_count);
        for i in 0..self.active_count {
            self.left[i].set_target_coeffs(snap.coeffs[i]);
            self.right[i].set_target_coeffs(snap.coeffs[i]);
        }
        for i in self.active_count..new_proc {
            let flat = BiquadCoeffs::default();
            self.left[i].set_target_coeffs(flat);
            self.right[i].set_target_coeffs(flat);
        }
        self.processing_count = new_proc;
        if self.processing_count > 0 {
            self.smoothing = true;
            self.smooth_counter = 0;
        }
    }

    pub fn set_bands(&mut self, bands: &[ParametricBand]) {
        let snap = PeqSnapshot::compute(self.sample_rate, self.enabled, self.auto_preamp, bands);
        self.apply_snapshot(&snap);
    }

    pub fn update_preamp(&mut self) {
        if !self.auto_preamp || self.active_count == 0 {
            self.target_preamp = 1.0;
            return;
        }
        let mut max_db = 0.0_f32;
        for step in 0..48 {
            let t = step as f32 / 47.0;
            let freq = 25.0 * (18000.0_f32 / 25.0).powf(t);
            let mut total_db = 0.0_f32;
            for b in self.left.iter().take(self.active_count) {
                total_db += b.magnitude_db(freq, self.sample_rate);
            }
            if total_db > max_db {
                max_db = total_db;
            }
        }
        self.target_preamp = 10.0_f32.powf(-max_db.min(24.0) / 20.0);
    }

    #[inline]
    pub fn process_stereo(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        if !self.enabled || self.processing_count == 0 {
            return (l, r);
        }
        if self.smoothing {
            if self.smooth_counter == 0 {
                let mut still_active = false;
                for (bl, br) in self
                    .left
                    .iter_mut()
                    .zip(self.right.iter_mut())
                    .take(self.processing_count)
                {
                    still_active |= bl.step_smooth(self.smooth_alpha);
                    still_active |= br.step_smooth(self.smooth_alpha);
                }
                self.smoothing = still_active;
                if !still_active && self.processing_count > self.active_count {
                    for (bl, br) in self
                        .left
                        .iter_mut()
                        .zip(self.right.iter_mut())
                        .take(self.processing_count)
                        .skip(self.active_count)
                    {
                        bl.reset();
                        br.reset();
                    }
                    self.processing_count = self.active_count;
                }
            }
            self.smooth_counter = (self.smooth_counter + 1) % EQ_SMOOTH_SUBBLOCK;
        }
        self.current_preamp += (self.target_preamp - self.current_preamp) * 0.002;
        l *= self.current_preamp;
        r *= self.current_preamp;
        for (bl, br) in self
            .left
            .iter_mut()
            .zip(self.right.iter_mut())
            .take(self.processing_count)
        {
            l = bl.process(l);
            r = br.process(r);
        }
        (l, r)
    }

    pub fn reset(&mut self) {
        for (bl, br) in self.left.iter_mut().zip(self.right.iter_mut()) {
            bl.reset();
            br.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_plano_mantiene_senal_intacta() {
        let mut eq = Equalizer10Band::new(48_000.0);
        let (l, r) = eq.process_stereo(0.5, -0.25);
        assert!((l - 0.5).abs() < 1e-5);
        assert!((r + 0.25).abs() < 1e-5);
    }

    #[test]
    fn auto_preamp_compensa_boost_positivo() {
        let mut eq = Equalizer10Band::new(48_000.0);
        eq.set_band(0, 6.0);
        assert!((eq.target_preamp - 0.5012).abs() < 0.01);
    }

    #[test]
    fn eq_parametrico_calcula_preamp_exacto() {
        let mut peq = ParametricEqualizer::new(48_000.0);
        peq.set_bands(&[
            ParametricBand {
                freq: 1000.0,
                gain_db: 6.0,
                q: 1.0,
                filter_type: EqFilterType::Peaking,
                enabled: true,
            },
            ParametricBand {
                freq: 1000.0,
                gain_db: 3.0,
                q: 1.0,
                filter_type: EqFilterType::Peaking,
                enabled: true,
            },
        ]);
        assert!(peq.target_preamp < 0.40 && peq.target_preamp > 0.30);
    }

    #[test]
    fn suavizado_eq10_evita_salto_brusco_y_converge() {
        let sr = 48_000.0_f32;
        let mut eq = Equalizer10Band::new(sr);
        eq.auto_preamp = false;
        let mut prev = 0.0_f32;
        for i in 0..256 {
            let x = 0.25 * (2.0 * PI * 1000.0 * i as f32 / sr).sin();
            let (l, _) = eq.process_stereo(x, x);
            prev = l;
        }
        eq.set_band(5, 12.0);
        let mut max_delta = 0.0_f32;
        for i in 256..4096 {
            let x = 0.25 * (2.0 * PI * 1000.0 * i as f32 / sr).sin();
            let (l, _) = eq.process_stereo(x, x);
            assert!(l.is_finite());
            max_delta = max_delta.max((l - prev).abs());
            prev = l;
        }
        assert!(max_delta < 0.25, "Salto brusco detectado en EQ10: {}", max_delta);
    }

    #[test]
    fn suavizado_peq_retira_bandas_sin_chasquido() {
        let sr = 48_000.0_f32;
        let mut peq = ParametricEqualizer::new(sr);
        peq.set_bands(&[ParametricBand {
            freq: 1000.0,
            gain_db: 9.0,
            q: 1.5,
            filter_type: EqFilterType::Peaking,
            enabled: true,
        }]);
        for i in 0..4000 {
            let x = 0.2 * (2.0 * PI * 1000.0 * i as f32 / sr).sin();
            let (l, r) = peq.process_stereo(x, x);
            assert!(l.is_finite() && r.is_finite());
        }
        peq.set_bands(&[]);
        assert!(peq.processing_count > 0);
        for i in 4000..16000 {
            let x = 0.2 * (2.0 * PI * 1000.0 * i as f32 / sr).sin();
            let (l, r) = peq.process_stereo(x, x);
            assert!(l.is_finite() && r.is_finite());
        }
        assert_eq!(peq.processing_count, 0);
    }
}
