use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TestSignalType {
    Beep,
    Pulse,
    SubBass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "channel", rename_all = "lowercase")]
pub enum TestTarget {
    Off,
    Channel(u8),
    Orbit360,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestConfig {
    pub target: TestTarget,
    pub signal: TestSignalType,
    pub gain: f32,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            target: TestTarget::Off,
            signal: TestSignalType::Beep,
            gain: 0.28,
        }
    }
}

/// Orden circular en sentido horario mirando desde arriba: (indice 7.1, angulo en grados)
const RING_SPEAKERS: [(usize, f32); 7] = [
    (2, 0.0),    // FC
    (1, 30.0),   // FR
    (7, 90.0),   // SR
    (5, 135.0),  // RR
    (4, 225.0),  // RL
    (6, 270.0),  // SL
    (0, 330.0),  // FL
];

pub struct TestGenerator {
    sample_rate: f32,
    pulse_phase: usize,
    tone_phase: f32,
    orbit_deg: f32,
    current_gain: f32,
}

impl TestGenerator {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            pulse_phase: 0,
            tone_phase: 0.0,
            orbit_deg: 0.0,
            current_gain: 0.0,
        }
    }

    #[inline]
    fn next_sample(&mut self, signal: TestSignalType) -> f32 {
        match signal {
            TestSignalType::Beep => {
                // Beep calido (480 Hz) cada 0.58 s, 140 ms con fade-in/out suave sin estridencia
                let period = (self.sample_rate * 0.58) as usize;
                let beep_len = (self.sample_rate * 0.14) as usize;
                let fade_in = ((self.sample_rate * 0.024) as usize).max(1);
                let fade_out = ((self.sample_rate * 0.045) as usize).max(1);
                let idx = self.pulse_phase;
                self.pulse_phase = (self.pulse_phase + 1) % period.max(1);

                if idx >= beep_len {
                    self.tone_phase = 0.0;
                    return 0.0;
                }

                let env = if idx < fade_in {
                    0.5 * (1.0 - (PI * idx as f32 / fade_in as f32).cos())
                } else if idx > beep_len - fade_out {
                    let rem = beep_len - idx;
                    0.5 * (1.0 - (PI * rem as f32 / fade_out as f32).cos())
                } else {
                    1.0
                };

                self.tone_phase += 2.0 * PI * 480.0 / self.sample_rate;
                if self.tone_phase > 2.0 * PI {
                    self.tone_phase -= 2.0 * PI;
                }
                let tone = self.tone_phase.sin() * 0.86 + (self.tone_phase * 2.0).sin() * 0.14;
                tone * env * 0.55
            }
            TestSignalType::Pulse => {
                // Pulso percusivo suave tipo sonar sin ruido blanco ni brillo agresivo
                let period = (self.sample_rate * 0.48) as usize;
                let t = self.pulse_phase as f32 / self.sample_rate;
                self.pulse_phase = (self.pulse_phase + 1) % period.max(1);
                let attack = (t / 0.008).min(1.0);
                let decay = (-t * 22.0).exp();
                let ping = (2.0 * PI * 520.0 * t).sin() * 0.72
                    + (2.0 * PI * 780.0 * t).sin() * 0.28;
                ping * attack * decay * 0.60
            }
            TestSignalType::SubBass => {
                let period = (self.sample_rate * 0.62) as usize;
                let t = self.pulse_phase as f32 / self.sample_rate;
                self.pulse_phase = (self.pulse_phase + 1) % period.max(1);
                let env = if t < 0.34 {
                    (t * 24.0).min(1.0) * (-(t - 0.04).max(0.0) * 5.0).exp()
                } else {
                    0.0
                };
                self.tone_phase += 2.0 * PI * 55.0 / self.sample_rate;
                if self.tone_phase > 2.0 * PI {
                    self.tone_phase -= 2.0 * PI;
                }
                self.tone_phase.sin() * env * 0.75
            }
        }
    }

    #[inline]
    pub fn next_frame(&mut self, cfg: &TestConfig) -> Option<[f32; 8]> {
        if cfg.target == TestTarget::Off {
            self.current_gain = 0.0;
            return None;
        }

        // Curva perceptual suave (0..100%) segura para audifonos
        let norm = cfg.gain.clamp(0.0, 1.0);
        let target_gain = if norm <= 0.001 { 0.0 } else { norm * norm * 0.55 };
        self.current_gain += (target_gain - self.current_gain) * 0.004;

        let mut frame = [0.0_f32; 8];
        let g = self.current_gain;
        match cfg.target {
            TestTarget::Off => None,
            TestTarget::Channel(ch) => {
                let idx = (ch as usize).min(7);
                let sig = if idx == 3 { TestSignalType::SubBass } else { cfg.signal };
                frame[idx] = self.next_sample(sig) * g;
                Some(frame)
            }
            TestTarget::Orbit360 => {
                let s = self.next_sample(cfg.signal) * g;
                self.orbit_deg = (self.orbit_deg + 60.0 / self.sample_rate) % 360.0;
                let deg = self.orbit_deg;

                let n = RING_SPEAKERS.len();
                let mut pair = (0usize, 1usize, 0.0_f32);
                for i in 0..n {
                    let (ch_a, a_deg) = RING_SPEAKERS[i];
                    let (ch_b, mut b_deg) = RING_SPEAKERS[(i + 1) % n];
                    if b_deg <= a_deg {
                        b_deg += 360.0;
                    }
                    let d = if deg < a_deg { deg + 360.0 } else { deg };
                    if d >= a_deg && d <= b_deg {
                        let t = ((d - a_deg) / (b_deg - a_deg)).clamp(0.0, 1.0);
                        pair = (ch_a, ch_b, t);
                        break;
                    }
                }
                let angle = pair.2 * (PI * 0.5);
                frame[pair.0] = s * angle.cos();
                frame[pair.1] = s * angle.sin();
                Some(frame)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generador_beep_aisla_canal_individual() {
        let mut tgen = TestGenerator::new(48_000.0);
        let cfg = TestConfig {
            target: TestTarget::Channel(4),
            signal: TestSignalType::Beep,
            gain: 0.5,
        };
        let mut energy_4 = 0.0_f32;
        let mut energy_others = 0.0_f32;
        for _ in 0..3200 {
            let f = tgen.next_frame(&cfg).unwrap();
            energy_4 += f[4] * f[4];
            for (i, &val) in f.iter().enumerate() {
                if i != 4 { energy_others += val * val; }
            }
        }
        assert!(energy_4 > 0.01);
        assert!(energy_others < 1e-8);
    }

    #[test]
    fn volumen_cero_silencia_prueba() {
        let mut tgen = TestGenerator::new(48_000.0);
        let cfg = TestConfig {
            target: TestTarget::Channel(0),
            signal: TestSignalType::Beep,
            gain: 0.0,
        };
        for _ in 0..1024 {
            let f = tgen.next_frame(&cfg).unwrap();
            assert!(f[0].abs() < 1e-7);
        }
    }

    #[test]
    fn orbita_360_recorre_anillo_sin_nan() {
        let mut tgen = TestGenerator::new(48_000.0);
        let cfg = TestConfig {
            target: TestTarget::Orbit360,
            signal: TestSignalType::Pulse,
            gain: 0.5,
        };
        let mut total = 0.0_f32;
        for _ in 0..4800 {
            let f = tgen.next_frame(&cfg).unwrap();
            for &v in &f {
                assert!(v.is_finite());
                total += v * v;
            }
        }
        assert!(total > 0.005);
    }
}
