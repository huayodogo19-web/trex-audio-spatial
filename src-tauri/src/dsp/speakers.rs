use std::f32::consts::{FRAC_1_SQRT_2, PI};

#[derive(Clone, Copy, Debug)]
struct Biq {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biq {

    fn highpass(sr: f32, freq: f32, q: f32) -> Self {
        let f = freq.clamp(20.0, sr * 0.45);
        let w0 = 2.0 * PI * f / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w0) * 0.5) / a0,
            b1: -(1.0 + cos_w0) / a0,
            b2: ((1.0 + cos_w0) * 0.5) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn lowpass(sr: f32, freq: f32, q: f32) -> Self {
        let f = freq.clamp(20.0, sr * 0.45);
        let w0 = 2.0 * PI * f / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos_w0) * 0.5) / a0,
            b1: (1.0 - cos_w0) / a0,
            b2: ((1.0 - cos_w0) * 0.5) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn bandpass(sr: f32, freq: f32, q: f32) -> Self {
        let f = freq.clamp(20.0, sr * 0.45);
        let w0 = 2.0 * PI * f / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b1: 0.0,
            b2: -alpha / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn peaking(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let f = freq.clamp(20.0, sr * 0.45);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos_w0) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha / a) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        if y.is_finite() { y } else { 0.0 }
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}


/// Cancelacion recursiva de crosstalk (XTC / RACE) para bocinas cercanas:
/// inyecta pulso inverso cruzado con retardo interaural fraccional (~75 us)
/// acotado a 240 Hz - 6 kHz para ampliar la escena 3D sin inflar graves ni agudos.
struct RaceCrosstalkCanceller {
    buf_l: [f32; 32],
    buf_r: [f32; 32],
    pos: usize,
    delay_samples: f32,
    hp_l: Biq,
    hp_r: Biq,
    fb_lp_alpha: f32,
    fb_l_state: f32,
    fb_r_state: f32,
    att_smooth: f32,
    att_coeff: f32,
}

impl RaceCrosstalkCanceller {
    fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        // 75 us: angulo dipolo tipico de escritorio/laptop (~15-20 grados)
        let delay_samples = (0.000_075 * sr).clamp(1.0, 29.0);
        Self {
            buf_l: [0.0; 32],
            buf_r: [0.0; 32],
            pos: 0,
            delay_samples,
            hp_l: Biq::highpass(sr, 240.0, FRAC_1_SQRT_2),
            hp_r: Biq::highpass(sr, 240.0, FRAC_1_SQRT_2),
            fb_lp_alpha: 1.0 - (-2.0 * PI * 6_000.0 / sr).exp(),
            fb_l_state: 0.0,
            fb_r_state: 0.0,
            att_smooth: 0.0,
            att_coeff: 1.0 - (-1.0 / (0.004 * sr)).exp(),
        }
    }

    fn reset(&mut self) {
        self.buf_l.fill(0.0);
        self.buf_r.fill(0.0);
        self.pos = 0;
        self.hp_l.reset();
        self.hp_r.reset();
        self.fb_l_state = 0.0;
        self.fb_r_state = 0.0;
        self.att_smooth = 0.0;
    }

    #[inline]
    fn process(&mut self, hi_l: f32, hi_r: f32, intensity: f32) -> (f32, f32) {
        let target_att = (intensity.clamp(0.0, 1.5) * 0.48).clamp(0.0, 0.54);
        self.att_smooth += self.att_coeff * (target_att - self.att_smooth);

        let band_l = self.hp_l.process(hi_l);
        let band_r = self.hp_r.process(hi_r);
        let warm_l = hi_l - band_l;
        let warm_r = hi_r - band_r;

        let d_int = self.delay_samples as usize;
        let frac = self.delay_samples - (d_int as f32);
        let i0 = (self.pos + 32 - d_int) & 31;
        let i1 = (self.pos + 32 - d_int - 1) & 31;

        let del_l = self.buf_l[i0] + (self.buf_l[i1] - self.buf_l[i0]) * frac;
        let del_r = self.buf_r[i0] + (self.buf_r[i1] - self.buf_r[i0]) * frac;

        self.fb_l_state += self.fb_lp_alpha * (del_l - self.fb_l_state);
        self.fb_r_state += self.fb_lp_alpha * (del_r - self.fb_r_state);

        let att = self.att_smooth;
        let y_l = (band_l - att * self.fb_r_state).clamp(-4.0, 4.0);
        let y_r = (band_r - att * self.fb_l_state).clamp(-4.0, 4.0);

        self.buf_l[self.pos] = y_l;
        self.buf_r[self.pos] = y_r;
        self.pos = (self.pos + 1) & 31;

        // Compensacion leve de nivel percibido manteniendo la fase cruzada intacta
        let makeup = 1.0 + 0.14 * att;
        (warm_l + y_l * makeup, warm_r + y_r * makeup)
    }
}

pub struct SpeakerProcessor {
    // Modo Bocinas: divisor de graves en mono (140 Hz)
    spk_low_l: Biq,
    spk_low_r: Biq,
    // Modo Bocinas: cancelacion de crosstalk (XTC / RACE)
    spk_race: RaceCrosstalkCanceller,

    // Modo Monitor: HPF Butterworth 4to orden (24 dB/oct a 125 Hz)
    mon_hp1_l: Biq,
    mon_hp2_l: Biq,
    mon_hp1_r: Biq,
    mon_hp2_r: Biq,

    // Modo Monitor: bajos psicoacusticos (extraccion 50-125 Hz -> armonicos 140-320 Hz)
    mon_sub_bpf: Biq,
    mon_harm_bpf: Biq,

    // Modo Monitor: limpieza de resonancia de caja (400 Hz) y claridad vocal (2.8 kHz)
    mon_box_l: Biq,
    mon_box_r: Biq,
    mon_clar_l: Biq,
    mon_clar_r: Biq,

    // Nivelador suave para bocinas integradas
    mon_env: f32,
    mon_gain: f32,
    env_attack: f32,
    env_release: f32,
    gain_smooth: f32,
}

impl SpeakerProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        // Butterworth 4to orden: Q1 = 0.541196, Q2 = 1.306563
        let q1 = 0.541_196_1_f32;
        let q2 = 1.306_563_f32;

        Self {
            spk_low_l: Biq::lowpass(sr, 140.0, FRAC_1_SQRT_2),
            spk_low_r: Biq::lowpass(sr, 140.0, FRAC_1_SQRT_2),
            spk_race: RaceCrosstalkCanceller::new(sr),
            mon_hp1_l: Biq::highpass(sr, 125.0, q1),
            mon_hp2_l: Biq::highpass(sr, 125.0, q2),
            mon_hp1_r: Biq::highpass(sr, 125.0, q1),
            mon_hp2_r: Biq::highpass(sr, 125.0, q2),
            mon_sub_bpf: Biq::bandpass(sr, 82.0, 0.85),
            mon_harm_bpf: Biq::bandpass(sr, 195.0, 0.80),
            mon_box_l: Biq::peaking(sr, 400.0, 1.4, -3.5),
            mon_box_r: Biq::peaking(sr, 400.0, 1.4, -3.5),
            mon_clar_l: Biq::peaking(sr, 2_800.0, 1.1, 2.2),
            mon_clar_r: Biq::peaking(sr, 2_800.0, 1.1, 2.2),
            mon_env: 0.0,
            mon_gain: 1.0,
            env_attack: (-1.0 / (0.012 * sr)).exp(),
            env_release: (-1.0 / (0.180 * sr)).exp(),
            gain_smooth: (-1.0 / (0.025 * sr)).exp(),
        }
    }

    pub fn reset(&mut self) {
        self.spk_low_l.reset();
        self.spk_low_r.reset();
        self.spk_race.reset();
        self.mon_hp1_l.reset();
        self.mon_hp2_l.reset();
        self.mon_hp1_r.reset();
        self.mon_hp2_r.reset();
        self.mon_sub_bpf.reset();
        self.mon_harm_bpf.reset();
        self.mon_box_l.reset();
        self.mon_box_r.reset();
        self.mon_clar_l.reset();
        self.mon_clar_r.reset();
        self.mon_env = 0.0;
        self.mon_gain = 1.0;
    }

    /// Modo Bocinas (2.0/2.1): downmix 7.1 limpio con graves (< 140 Hz) en mono
    /// y cancelacion de crosstalk XTC / RACE (240 Hz - 6 kHz) para escena 3D en altavoces cercanos.
    #[inline]
    pub fn process_speakers(
        &mut self,
        frame: &[f32; 8],
        intensity: f32,
        dialogue_focus: bool,
    ) -> (f32, f32) {
        let fc_gain = if dialogue_focus { 0.86 } else { 0.707 };
        let l_in = frame[0]
            + frame[2] * fc_gain
            + frame[3] * 0.50
            + frame[4] * 0.65
            + frame[6] * 0.72;
        let r_in = frame[1]
            + frame[2] * fc_gain
            + frame[3] * 0.50
            + frame[5] * 0.65
            + frame[7] * 0.72;

        let low_l = self.spk_low_l.process(l_in);
        let low_r = self.spk_low_r.process(r_in);
        let low_mono = 0.5 * (low_l + low_r);

        let hi_l = l_in - low_l;
        let hi_r = r_in - low_r;
        let (xtc_l, xtc_r) = self.spk_race.process(hi_l, hi_r, intensity);

        if dialogue_focus {
            let mid = 0.5 * (xtc_l + xtc_r);
            let side = 0.5 * (xtc_l - xtc_r);
            (low_mono + mid * 1.08 + side, low_mono + mid * 1.08 - side)
        } else {
            (low_mono + xtc_l, low_mono + xtc_r)
        }
    }

    /// Modo Monitor: paso-altos protector (125 Hz, 24 dB/oct), bajos psicoacusticos,
    /// limpieza de resonancia de caja (400 Hz), claridad vocal y nivelador suave.
    #[inline]
    pub fn process_monitor(
        &mut self,
        frame: &[f32; 8],
        intensity: f32,
        dialogue_focus: bool,
    ) -> (f32, f32) {
        let fc_gain = if dialogue_focus { 0.92 } else { 0.78 };
        let l_raw = frame[0]
            + frame[2] * fc_gain
            + frame[3] * 0.45
            + frame[4] * 0.58
            + frame[6] * 0.62;
        let r_raw = frame[1]
            + frame[2] * fc_gain
            + frame[3] * 0.45
            + frame[5] * 0.58
            + frame[7] * 0.62;

        // 1) Sintesis psicoacustica de bajos (2do armonico puro via rectificacion + 3ro via tanh)
        let mono_raw = 0.5 * (l_raw + r_raw);
        let sub = self.mon_sub_bpf.process(mono_raw);
        let even_harm = sub.abs();
        let odd_harm = (sub * 2.5).tanh();
        let harm = self.mon_harm_bpf.process(even_harm * 0.90 + odd_harm * 0.35);
        let bass_mix = 0.42 + intensity.clamp(0.0, 1.5) * 0.35;

        // 2) Mezclar armonicos ANTES del paso-altos protector (24 dB/oct a 125 Hz) para que
        //    ningun residuo de fundamental < 125 Hz llegue a las bocinas del monitor
        let mut l = self.mon_hp2_l.process(self.mon_hp1_l.process(l_raw + harm * bass_mix));
        let mut r = self.mon_hp2_r.process(self.mon_hp1_r.process(r_raw + harm * bass_mix));

        l = self.mon_clar_l.process(self.mon_box_l.process(l));
        r = self.mon_clar_r.process(self.mon_box_r.process(r));

        // 4) Apertura Mid-Side moderada para monitores con altavoces muy juntos
        let mid = 0.5 * (l + r);
        let side = 0.5 * (l - r);
        let width = 1.0 + intensity.clamp(0.0, 1.5) * 0.25;
        l = mid + side * width;
        r = mid - side * width;

        // 5) Nivelador suave integrado (evita voces bajas y picos molestos en monitor)
        let peak = l.abs().max(r.abs());
        let env_coeff = if peak > self.mon_env {
            self.env_attack
        } else {
            self.env_release
        };
        self.mon_env = env_coeff * self.mon_env + (1.0 - env_coeff) * peak;

        let target_gain = if self.mon_env < 0.002 {
            1.0
        } else if self.mon_env < 0.14 {
            (0.14 / self.mon_env).powf(0.28).min(1.55)
        } else if self.mon_env > 0.45 {
            (0.45 / self.mon_env).powf(0.45).max(0.55)
        } else {
            1.0
        };
        self.mon_gain =
            self.gain_smooth * self.mon_gain + (1.0 - self.gain_smooth) * target_gain;

        (l * self.mon_gain, r * self.mon_gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(samples: &[f32]) -> f32 {
        let sum: f32 = samples.iter().map(|s| s * s).sum();
        (sum / samples.len().max(1) as f32).sqrt()
    }

    #[test]
    fn modo_bocinas_amplia_escena_mid_side_y_conserva_graves_en_mono() {
        let sr = 48_000.0;
        let mut proc = SpeakerProcessor::new(sr);

        // 1) Tono de 1 kHz solo en FL -> con intensity=1.0 debe ensanchar diferencia L-R
        let mut side_wide = Vec::new();
        for i in 0..4096 {
            let x = (2.0 * PI * 1000.0 * (i as f32) / sr).sin() * 0.4;
            let frame = [x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let (l, r) = proc.process_speakers(&frame, 1.0, false);
            if i >= 1024 {
                side_wide.push(0.5 * (l - r));
            }
        }

        proc.reset();
        let mut side_flat = Vec::new();
        for i in 0..4096 {
            let x = (2.0 * PI * 1000.0 * (i as f32) / sr).sin() * 0.4;
            let frame = [x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let (l, r) = proc.process_speakers(&frame, 0.0, false);
            if i >= 1024 {
                side_flat.push(0.5 * (l - r));
            }
        }
        assert!(rms(&side_wide) > rms(&side_flat) * 1.3);

        // 2) Grave de 50 Hz solo en FL -> debe quedar casi en mono (baja diferencia L-R)
        proc.reset();
        let mut low_l = Vec::new();
        let mut low_r = Vec::new();
        for i in 0..8192 {
            let x = (2.0 * PI * 50.0 * (i as f32) / sr).sin() * 0.4;
            let frame = [x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let (l, r) = proc.process_speakers(&frame, 1.0, false);
            if i >= 4096 {
                low_l.push(l);
                low_r.push(r);
            }
        }
        assert!(rms(&low_r) > rms(&low_l) * 0.65);
    }

    #[test]
    fn modo_monitor_corta_subgraves_y_genera_armonicos_psicoacusticos() {
        let sr = 48_000.0;
        let mut proc = SpeakerProcessor::new(sr);
        let mut out_l = Vec::new();
        for i in 0..8192 {
            let x = (2.0 * PI * 65.0 * (i as f32) / sr).sin() * 0.5;
            let frame = [x, x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let (l, _r) = proc.process_monitor(&frame, 0.8, false);
            if i >= 2048 {
                out_l.push(l);
            }
        }

        // Medir energia de fundamental (65 Hz) vs 2do+3er armonico (130 Hz + 195 Hz) via DFT puntual
        let tone_amp = |freq: f32| -> f32 {
            let n = out_l.len() as f32;
            let (mut re, mut im) = (0.0_f32, 0.0_f32);
            for (k, &s) in out_l.iter().enumerate() {
                let ph = 2.0 * PI * freq * (k as f32) / sr;
                re += s * ph.cos();
                im -= s * ph.sin();
            }
            (re * re + im * im).sqrt() * 2.0 / n
        };

        let amp_65 = tone_amp(65.0);
        let amp_harm = tone_amp(130.0) + tone_amp(195.0);
        // La fundamental de 65 Hz queda fuertemente atenuada respecto a la entrada (0.5)
        assert!(amp_65 < 0.08, "Fundamental 65 Hz demasiado alta: {}", amp_65);
        // Los armonicos sintetizados (130 + 195 Hz) superan claramente a la fundamental residual
        assert!(
            amp_harm > amp_65 * 1.5,
            "Faltan armonicos psicoacusticos: harm={} vs fund={}",
            amp_harm,
            amp_65
        );
    }

    #[test]
    fn modo_monitor_limpia_resonancia_de_caja_en_400hz() {
        let sr = 48_000.0;
        let measure = |freq: f32| -> f32 {
            let mut proc = SpeakerProcessor::new(sr);
            let mut out = Vec::new();
            for i in 0..6000 {
                let x = (2.0 * PI * freq * (i as f32) / sr).sin() * 0.25;
                let frame = [x, x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
                let (l, _) = proc.process_monitor(&frame, 0.5, false);
                if i >= 2000 {
                    out.push(l);
                }
            }
            rms(&out)
        };

        let rms_400 = measure(400.0);
        let rms_2800 = measure(2800.0);
        assert!(
            rms_2800 > rms_400 * 1.35,
            "Se esperaba recorte en 400 Hz y realce en 2.8 kHz (400={}, 2800={})",
            rms_400,
            rms_2800
        );
    }

    #[test]
    fn xtc_race_inyecta_pulso_inverso_cruzado_alrededor_de_75us() {
        let sr = 48_000.0;
        let mut proc = SpeakerProcessor::new(sr);
        let zero = [0.0_f32; 8];
        // Estabilizar suavizado de atenuacion en intensity = 1.0
        for _ in 0..2000 {
            proc.process_speakers(&zero, 1.0, false);
        }

        let imp = [0.8_f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let mut out_l = Vec::with_capacity(64);
        let mut out_r = Vec::with_capacity(64);
        for i in 0..64 {
            let frame = if i == 0 { &imp } else { &zero };
            let (l, r) = proc.process_speakers(frame, 1.0, false);
            assert!(l.is_finite() && r.is_finite());
            out_l.push(l);
            out_r.push(r);
        }

        assert!(out_l[0] > 0.65, "Pulso directo en L demasiado bajo: {}", out_l[0]);
        assert!(out_r[0].abs() < 0.02, "No debe haber fuga instantanea en R en t=0: {}", out_r[0]);

        // Retardo interaural ~75 us (3.6 muestras @ 48 kHz): el pulso de cancelacion llega invertido en R
        let min_r_window = out_r[3..=7].iter().copied().fold(0.0_f32, f32::min);
        assert!(
            min_r_window < -0.14,
            "Falto pulso inverso XTC/RACE en el canal opuesto (~75 us): min_r={min_r_window}"
        );
    }

    #[test]
    fn xtc_race_es_estable_y_transparente_en_intensidad_cero() {
        let sr = 48_000.0;
        let mut proc = SpeakerProcessor::new(sr);

        // 1) Intensidad 0.0: sin pulso cruzado en R para impulso en L
        let imp = [0.8_f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let zero = [0.0_f32; 8];
        let mut max_r_off = 0.0_f32;
        for i in 0..64 {
            let frame = if i == 0 { &imp } else { &zero };
            let (_, r) = proc.process_speakers(frame, 0.0, false);
            max_r_off = max_r_off.max(r.abs());
        }
        assert!(max_r_off < 0.02, "Con intensidad 0 no debe inyectar crosstalk: {max_r_off}");

        // 2) Estabilidad con intensidad maxima (1.5) y ruido energetico
        proc.reset();
        let mut seed: u32 = 0x51a7_9921;
        let mut max_abs = 0.0_f32;
        for _ in 0..12_000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let a = (((seed >> 8) as f32) / ((1u32 << 24) as f32)) * 2.0 - 1.0;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let b = (((seed >> 8) as f32) / ((1u32 << 24) as f32)) * 2.0 - 1.0;
            let frame = [a * 0.5, b * 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let (l, r) = proc.process_speakers(&frame, 1.5, false);
            assert!(l.is_finite() && r.is_finite());
            max_abs = max_abs.max(l.abs()).max(r.abs());
        }
        assert!(max_abs < 3.5, "RACE divergio o saturo demasiado: {max_abs}");
    }
}
