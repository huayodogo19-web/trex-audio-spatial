use super::biquad::Biquad;

#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[inline]
fn linear_to_db(lin: f32) -> f32 {
    20.0 * lin.max(1e-7).log10()
}

#[inline]
fn time_coeff(sample_rate: f32, time_ms: f32) -> f32 {
    let tau = (time_ms * 0.001).max(0.0001);
    1.0 - (-1.0 / (tau * sample_rate)).exp()
}

pub struct HeadphoneTuning {
    pub in_ear: bool,
    iem_mix: f32,
    oe_low_l: Biquad,
    oe_low_r: Biquad,
    oe_air_l: Biquad,
    oe_air_r: Biquad,
    ie_warm_l: Biquad,
    ie_warm_r: Biquad,
    ie_pinna_l: Biquad,
    ie_pinna_r: Biquad,
    ie_tame_l: Biquad,
    ie_tame_r: Biquad,
}

impl HeadphoneTuning {
    pub fn new(sample_rate: f32) -> Self {
        let mut oe_low_l = Biquad::default();
        let mut oe_low_r = Biquad::default();
        let mut oe_air_l = Biquad::default();
        let mut oe_air_r = Biquad::default();

        oe_low_l.set_low_shelf(sample_rate, 65.0, 0.75, 1.2);
        oe_low_r.set_low_shelf(sample_rate, 65.0, 0.75, 1.2);
        oe_air_l.set_high_shelf(sample_rate, 8500.0, 0.75, 0.8);
        oe_air_r.set_high_shelf(sample_rate, 8500.0, 0.75, 0.8);

        let mut ie_warm_l = Biquad::default();
        let mut ie_warm_r = Biquad::default();
        let mut ie_pinna_l = Biquad::default();
        let mut ie_pinna_r = Biquad::default();
        let mut ie_tame_l = Biquad::default();
        let mut ie_tame_r = Biquad::default();

        ie_warm_l.set_low_shelf(sample_rate, 95.0, 0.75, 1.6);
        ie_warm_r.set_low_shelf(sample_rate, 95.0, 0.75, 1.6);
        ie_pinna_l.set_peaking(sample_rate, 2800.0, 1.0, 1.3);
        ie_pinna_r.set_peaking(sample_rate, 2800.0, 1.0, 1.3);
        ie_tame_l.set_peaking(sample_rate, 7500.0, 2.0, -1.8);
        ie_tame_r.set_peaking(sample_rate, 7500.0, 2.0, -1.8);

        Self {
            in_ear: false,
            iem_mix: 0.0,
            oe_low_l, oe_low_r, oe_air_l, oe_air_r,
            ie_warm_l, ie_warm_r, ie_pinna_l, ie_pinna_r, ie_tame_l, ie_tame_r,
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let target = if self.in_ear { 1.0 } else { 0.0 };
        self.iem_mix += (target - self.iem_mix) * 0.002;

        let oe_l = self.oe_air_l.process(self.oe_low_l.process(l));
        let oe_r = self.oe_air_r.process(self.oe_low_r.process(r));

        let ie_l = self.ie_tame_l.process(self.ie_pinna_l.process(self.ie_warm_l.process(l)));
        let ie_r = self.ie_tame_r.process(self.ie_pinna_r.process(self.ie_warm_r.process(r)));

        (oe_l + (ie_l - oe_l) * self.iem_mix, oe_r + (ie_r - oe_r) * self.iem_mix)
    }
}

pub struct LoudnessBoost {
    pub enabled: bool,
    low_l: Biquad,
    low_r: Biquad,
    high_l: Biquad,
    high_r: Biquad,
    mix: f32,
}

impl LoudnessBoost {
    pub fn new(sample_rate: f32) -> Self {
        let mut low_l = Biquad::default();
        let mut low_r = Biquad::default();
        let mut high_l = Biquad::default();
        let mut high_r = Biquad::default();

        low_l.set_low_shelf(sample_rate, 90.0, 0.75, 4.2);
        low_r.set_low_shelf(sample_rate, 90.0, 0.75, 4.2);
        high_l.set_high_shelf(sample_rate, 9500.0, 0.75, 2.8);
        high_r.set_high_shelf(sample_rate, 9500.0, 0.75, 2.8);

        Self { enabled: true, low_l, low_r, high_l, high_r, mix: 1.0 }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let target = if self.enabled { 1.0 } else { 0.0 };
        self.mix += (target - self.mix) * 0.002;
        if self.mix < 1e-4 { return (l, r); }
        let wet_l = self.high_l.process(self.low_l.process(l));
        let wet_r = self.high_r.process(self.low_r.process(r));
        (l + (wet_l - l) * self.mix, r + (wet_r - r) * self.mix)
    }
}

pub struct DialogueEnhancer {
    pub enabled: bool,
    presence_l: Biquad,
    presence_r: Biquad,
    mud_l: Biquad,
    mud_r: Biquad,
    mix: f32,
}

impl DialogueEnhancer {
    pub fn new(sample_rate: f32) -> Self {
        let mut presence_l = Biquad::default();
        let mut presence_r = Biquad::default();
        let mut mud_l = Biquad::default();
        let mut mud_r = Biquad::default();

        presence_l.set_peaking(sample_rate, 2400.0, 0.8, 3.6);
        presence_r.set_peaking(sample_rate, 2400.0, 0.8, 3.6);
        mud_l.set_peaking(sample_rate, 300.0, 1.0, -1.5);
        mud_r.set_peaking(sample_rate, 300.0, 1.0, -1.5);

        Self { enabled: false, presence_l, presence_r, mud_l, mud_r, mix: 0.0 }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let target_mix = if self.enabled { 1.0 } else { 0.0 };
        self.mix += (target_mix - self.mix) * 0.002;
        if self.mix < 1e-4 { return (l, r); }
        let wet_l = self.presence_l.process(self.mud_l.process(l));
        let wet_r = self.presence_r.process(self.mud_r.process(r));
        (l + (wet_l - l) * self.mix, r + (wet_r - r) * self.mix)
    }
}

/// Nivelador automatico v3 con curva soft-knee, retencion (hold) en pausas y retorno suave
pub struct VolumeLeveler {
    pub enabled: bool,
    rms_sq: f32,
    rms_coeff: f32,
    attack_coeff: f32,
    release_coeff: f32,
    idle_coeff: f32,
    current_gain: f32,
    target_db: f32,
    noise_floor_db: f32,
    hold_samples: usize,
    hold_counter: usize,
}

impl VolumeLeveler {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            enabled: false,
            rms_sq: 0.0,
            rms_coeff: time_coeff(sample_rate, 240.0),
            attack_coeff: time_coeff(sample_rate, 75.0),
            release_coeff: time_coeff(sample_rate, 1100.0),
            idle_coeff: time_coeff(sample_rate, 3500.0),
            current_gain: 1.0,
            target_db: -18.0,
            noise_floor_db: -52.0,
            hold_samples: (sample_rate * 0.45) as usize,
            hold_counter: 0,
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let power = 0.5 * (l * l + r * r);
        self.rms_sq += self.rms_coeff * (power - self.rms_sq);

        if !self.enabled {
            self.current_gain += self.attack_coeff * (1.0 - self.current_gain);
            return (l * self.current_gain, r * self.current_gain);
        }

        let rms_db = linear_to_db(self.rms_sq.sqrt());
        if rms_db < self.noise_floor_db {
            // Congela la ganancia en pausas cortas y regresa muy despacio en silencio largo
            if self.hold_counter < self.hold_samples {
                self.hold_counter += 1;
            } else {
                self.current_gain += self.idle_coeff * (1.0 - self.current_gain);
            }
        } else {
            self.hold_counter = 0;
            // Transicion suave (soft-knee) entre -52 dB y -40 dB sin escalones bruscos
            let t = ((rms_db - self.noise_floor_db) / 12.0).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);

            let error_db = self.target_db - rms_db;
            let gain_db = if error_db > 0.0 {
                (error_db * 0.42 * smooth).clamp(0.0, 5.5)
            } else {
                (error_db * 0.60).clamp(-12.0, 0.0)
            };
            let desired_gain = db_to_linear(gain_db);

            let coeff = if desired_gain < self.current_gain {
                self.attack_coeff
            } else {
                self.release_coeff
            };
            self.current_gain += coeff * (desired_gain - self.current_gain);
        }

        (l * self.current_gain, r * self.current_gain)
    }
}

pub struct StereoLimiter {
    ceiling: f32,
    gain: f32,
    release_coeff: f32,
}

impl StereoLimiter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            ceiling: db_to_linear(-0.5),
            gain: 1.0,
            release_coeff: time_coeff(sample_rate, 80.0),
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        let needed_gain = if peak > self.ceiling { self.ceiling / peak } else { 1.0 };
        if needed_gain < self.gain {
            self.gain = needed_gain;
        } else {
            self.gain += self.release_coeff * (1.0 - self.gain);
        }
        (l * self.gain, r * self.gain)
    }
}

/// Modo Noche ligero O(1): comprime picos bruscos y levanta pasajes suaves
/// para escuchar peliculas o videos a volumen bajo sin sobresaltos.
pub struct NightMode {
    pub enabled: bool,
    env: f32,
    gain: f32,
    attack: f32,
    release: f32,
    smooth: f32,
}

impl NightMode {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        Self {
            enabled: false,
            env: 0.0,
            gain: 1.0,
            attack: (-1.0 / (0.008 * sr)).exp(),
            release: (-1.0 / (0.220 * sr)).exp(),
            smooth: (-1.0 / (0.020 * sr)).exp(),
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        if !self.enabled {
            self.gain += (1.0 - self.gain) * 0.01;
            return (l * self.gain, r * self.gain);
        }
        let peak = l.abs().max(r.abs());
        let coeff = if peak > self.env { self.attack } else { self.release };
        self.env = coeff * self.env + (1.0 - coeff) * peak;

        let target = if self.env < 0.003 {
            1.0
        } else if self.env < 0.09 {
            (0.09 / self.env).powf(0.32).min(1.85)
        } else if self.env > 0.28 {
            (0.28 / self.env).powf(0.62).max(0.35)
        } else {
            1.0
        };
        self.gain = self.smooth * self.gain + (1.0 - self.smooth) * target;
        (l * self.gain, r * self.gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limitador_evita_clipping_sobre_techo() {
        let mut lim = StereoLimiter::new(48_000.0);
        let (l, r) = lim.process_stereo(2.5, -1.8);
        assert!(l.abs() <= 0.95);
        assert!(r.abs() <= 0.95);
    }

    #[test]
    fn nivelador_no_amplifica_silencio() {
        let mut lev = VolumeLeveler::new(48_000.0);
        lev.enabled = true;
        for _ in 0..4800 {
            let (l, r) = lev.process_stereo(0.0001, -0.0001);
            assert!(l.abs() <= 0.0002);
            assert!(r.abs() <= 0.0002);
        }
    }

    #[test]
    fn nivelador_no_cae_de_golpe_en_pausa() {
        let mut lev = VolumeLeveler::new(48_000.0);
        lev.enabled = true;
        // Alimenta audio moderadamente bajo (~-36 dB) para que suba ganancia
        for _ in 0..48_000 {
            lev.process_stereo(0.015, 0.015);
        }
        let gain_before = lev.current_gain;
        assert!(gain_before > 1.25);

        // Simula una pausa de 200 ms en silencio total: no debe desplomar el volumen
        for _ in 0..9600 {
            lev.process_stereo(0.0, 0.0);
        }
        let gain_after = lev.current_gain;
        assert!((gain_before - gain_after).abs() < 0.08);
    }

    #[test]
    fn dialogo_apagado_deja_audio_intacto() {
        let mut dlg = DialogueEnhancer::new(48_000.0);
        let (l, r) = dlg.process_stereo(0.4, -0.3);
        assert!((l - 0.4).abs() < 1e-5);
        assert!((r + 0.3).abs() < 1e-5);
    }
}
