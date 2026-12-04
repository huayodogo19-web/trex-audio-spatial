use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const BAND_FREQS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const MAX_PARAMETRIC_BANDS: usize = 32;
const DEFAULT_Q: f32 = 1.41;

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
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Default for Biquad {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }
}

impl Biquad {
    pub fn set_peaking(&mut self, sample_rate: f32, freq: f32, q: f32, gain_db: f32) {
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

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_low_shelf(&mut self, sample_rate: f32, freq: f32, slope: f32, gain_db: f32) {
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

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_high_shelf(&mut self, sample_rate: f32, freq: f32, slope: f32, gain_db: f32) {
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

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_low_pass(&mut self, sample_rate: f32, freq: f32, q: f32) {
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

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_high_pass(&mut self, sample_rate: f32, freq: f32, q: f32) {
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

        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn configure(&mut self, sample_rate: f32, band: &ParametricBand) {
        let g = band.gain_db.clamp(-18.0, 18.0);
        match band.filter_type {
            EqFilterType::Peaking => self.set_peaking(sample_rate, band.freq, band.q, g),
            EqFilterType::LowShelf => self.set_low_shelf(sample_rate, band.freq, band.q.clamp(0.2, 1.0), g),
            EqFilterType::HighShelf => self.set_high_shelf(sample_rate, band.freq, band.q.clamp(0.2, 1.0), g),
            EqFilterType::LowPass => self.set_low_pass(sample_rate, band.freq, band.q),
            EqFilterType::HighPass => self.set_high_pass(sample_rate, band.freq, band.q),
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

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let out = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * out + self.z2;
        self.z2 = self.b2 * x - self.a2 * out;
        out
    }

    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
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
        };
        eq.recalculate_all();
        eq
    }

    pub fn set_band(&mut self, index: usize, gain_db: f32) {
        if index >= 10 { return; }
        let clamped = gain_db.clamp(-12.0, 12.0);
        self.gains_db[index] = clamped;
        let freq = BAND_FREQS[index];
        self.left[index].set_peaking(self.sample_rate, freq, DEFAULT_Q, clamped);
        self.right[index].set_peaking(self.sample_rate, freq, DEFAULT_Q, clamped);
        self.update_preamp();
    }

    pub fn set_all_bands(&mut self, gains: [f32; 10]) {
        for (i, &g) in gains.iter().enumerate() {
            self.set_band(i, g);
        }
    }

    pub fn gains(&self) -> [f32; 10] {
        self.gains_db
    }

    fn recalculate_all(&mut self) {
        for i in 0..10 {
            let freq = BAND_FREQS[i];
            let g = self.gains_db[i];
            self.left[i].set_peaking(self.sample_rate, freq, DEFAULT_Q, g);
            self.right[i].set_peaking(self.sample_rate, freq, DEFAULT_Q, g);
        }
        self.update_preamp();
    }

    fn update_preamp(&mut self) {
        if !self.auto_preamp {
            self.target_preamp = 1.0;
            return;
        }
        let max_boost = self.gains_db.iter().copied().fold(0.0_f32, f32::max);
        self.target_preamp = 10.0_f32.powf(-max_boost / 20.0);
    }

    #[inline]
    pub fn process_stereo(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        if !self.enabled { return (l, r); }
        self.current_preamp += (self.target_preamp - self.current_preamp) * 0.002;
        l *= self.current_preamp;
        r *= self.current_preamp;
        for i in 0..10 {
            l = self.left[i].process(l);
            r = self.right[i].process(r);
        }
        (l, r)
    }

    pub fn reset(&mut self) {
        for i in 0..10 {
            self.left[i].reset();
            self.right[i].reset();
        }
    }
}

/// Ecualizador parametrico de hasta 32 nodos para el modo Experto (sin asignaciones en audio RT)
pub struct ParametricEqualizer {
    sample_rate: f32,
    left: [Biquad; MAX_PARAMETRIC_BANDS],
    right: [Biquad; MAX_PARAMETRIC_BANDS],
    active_count: usize,
    pub enabled: bool,
    pub auto_preamp: bool,
    target_preamp: f32,
    current_preamp: f32,
}

impl ParametricEqualizer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            left: [Biquad::default(); MAX_PARAMETRIC_BANDS],
            right: [Biquad::default(); MAX_PARAMETRIC_BANDS],
            active_count: 0,
            enabled: true,
            auto_preamp: true,
            target_preamp: 1.0,
            current_preamp: 1.0,
        }
    }

    pub fn set_bands(&mut self, bands: &[ParametricBand]) {
        let mut count = 0;
        for band in bands.iter() {
            if count >= MAX_PARAMETRIC_BANDS {
                break;
            }
            if !band.enabled {
                continue;
            }
            self.left[count].configure(self.sample_rate, band);
            self.right[count].configure(self.sample_rate, band);
            count += 1;
        }
        if count < self.active_count {
            for i in count..self.active_count {
                self.left[i].reset();
                self.right[i].reset();
            }
        }
        self.active_count = count;
        self.update_preamp();
    }

    pub fn update_preamp(&mut self) {
        if !self.auto_preamp || self.active_count == 0 {
            self.target_preamp = 1.0;
            return;
        }
        // Evalua la curva real combinada en 48 frecuencias logaritmicas (25 Hz - 18 kHz)
        let mut max_db = 0.0_f32;
        for step in 0..48 {
            let t = step as f32 / 47.0;
            let freq = 25.0 * (18000.0_f32 / 25.0).powf(t);
            let mut total_db = 0.0_f32;
            for i in 0..self.active_count {
                total_db += self.left[i].magnitude_db(freq, self.sample_rate);
            }
            if total_db > max_db {
                max_db = total_db;
            }
        }
        self.target_preamp = 10.0_f32.powf(-max_db.min(24.0) / 20.0);
    }

    #[inline]
    pub fn process_stereo(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        if !self.enabled || self.active_count == 0 {
            return (l, r);
        }
        self.current_preamp += (self.target_preamp - self.current_preamp) * 0.002;
        l *= self.current_preamp;
        r *= self.current_preamp;
        for i in 0..self.active_count {
            l = self.left[i].process(l);
            r = self.right[i].process(r);
        }
        (l, r)
    }

    pub fn reset(&mut self) {
        for i in 0..MAX_PARAMETRIC_BANDS {
            self.left[i].reset();
            self.right[i].reset();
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
            ParametricBand { freq: 1000.0, gain_db: 6.0, q: 1.0, filter_type: EqFilterType::Peaking, enabled: true },
            ParametricBand { freq: 1000.0, gain_db: 3.0, q: 1.0, filter_type: EqFilterType::Peaking, enabled: true },
        ]);
        // Dos bandas superpuestas en 1 kHz suman ~9 dB -> preamp cercano a -9 dB (~0.355)
        assert!(peq.target_preamp < 0.40 && peq.target_preamp > 0.30);
    }
}
