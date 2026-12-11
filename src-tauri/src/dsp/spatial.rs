use std::env;
use std::f32::consts::PI;
use std::ffi::{c_char, c_float, c_int, c_void, CString};
use std::path::{Path, PathBuf};

use super::dynamics::db_to_linear;

pub const DEFAULT_SOFA_PATH: &str = "/usr/share/libmysofa/default.sofa";
const MAX_IR_TAPS: usize = 256;
const FFT_SIZE: usize = 512;

#[link(name = "mysofa")]
unsafe extern "C" {
    fn mysofa_open(
        filename: *const c_char,
        samplerate: c_float,
        filterlength: *mut c_int,
        err: *mut c_int,
    ) -> *mut c_void;

    fn mysofa_getfilter_float(
        easy: *mut c_void,
        x: c_float,
        y: c_float,
        z: c_float,
        ir_left: *mut c_float,
        ir_right: *mut c_float,
        delay_left: *mut c_float,
        delay_right: *mut c_float,
    );

    fn mysofa_close(easy: *mut c_void);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpatialMode {
    Bypass,
    Stereo21,
    Surround51,
    Surround71,
}

pub const DEFAULT_ANGLES_71: [f32; 7] = [30.0, -30.0, 0.0, 135.0, -135.0, 90.0, -90.0];
const CHANNEL_MAP_71: [usize; 7] = [0, 1, 2, 4, 5, 6, 7];
const CHANNEL_MAP_51: [usize; 5] = [0, 1, 2, 4, 5];

#[derive(Clone, Copy, Default)]
struct Cpx {
    re: f32,
    im: f32,
}

impl Cpx {
    #[inline]
    fn add(self, o: Self) -> Self { Self { re: self.re + o.re, im: self.im + o.im } }
    #[inline]
    fn sub(self, o: Self) -> Self { Self { re: self.re - o.re, im: self.im - o.im } }
    #[inline]
    fn mul(self, o: Self) -> Self {
        Self { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
    #[inline]
    fn norm_sq(self) -> f32 { self.re * self.re + self.im * self.im }
}

fn fft(buf: &mut [Cpx], inverse: bool) {
    let n = buf.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let ang = 2.0 * PI / (len as f32) * if inverse { 1.0 } else { -1.0 };
        let wlen = Cpx { re: ang.cos(), im: ang.sin() };
        let half = len >> 1;
        let mut i = 0;
        while i < n {
            let mut w = Cpx { re: 1.0, im: 0.0 };
            for k in 0..half {
                let u = buf[i + k];
                let v = buf[i + k + half].mul(w);
                buf[i + k] = u.add(v);
                buf[i + k + half] = u.sub(v);
                w = w.mul(wlen);
            }
            i += len;
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / (n as f32);
        for c in buf.iter_mut() {
            c.re *= inv_n;
            c.im *= inv_n;
        }
    }
}

/// Calcula el filtro inverso de campo difuso de fase minima mediante cepstrum real.
/// Neutraliza el timbre nasal/acartonado del SOFA sin alterar ITD ni ILD.
fn compute_diffuse_field_inverse(
    handle: *mut c_void,
    sample_rate: f32,
    raw_len: usize,
) -> [Cpx; FFT_SIZE] {
    let mut raw_l = vec![0.0_f32; raw_len];
    let mut raw_r = vec![0.0_f32; raw_len];
    let mut power = [0.0_f32; FFT_SIZE];
    let mut buf = [Cpx::default(); FFT_SIZE];

    let distance = 1.5_f32;
    let steps = 12;
    for s in 0..steps {
        let az = ((s as f32) * 30.0).to_radians();
        let x = distance * az.cos();
        let y = distance * az.sin();
        let mut dl: c_float = 0.0;
        let mut dr: c_float = 0.0;
        unsafe {
            mysofa_getfilter_float(
                handle, x, y, 0.0,
                raw_l.as_mut_ptr(), raw_r.as_mut_ptr(),
                &mut dl, &mut dr,
            );
        }

        for raw in [&raw_l, &raw_r] {
            buf.fill(Cpx::default());
            for (i, &v) in raw.iter().take(FFT_SIZE).enumerate() {
                buf[i].re = v;
            }
            fft(&mut buf, false);
            for k in 0..FFT_SIZE {
                power[k] += buf[k].norm_sq();
            }
        }
    }

    let count = (steps * 2) as f32;
    let mut mag = [1.0_f32; FFT_SIZE];
    for k in 0..FFT_SIZE {
        mag[k] = (power[k] / count).sqrt().max(1e-6);
    }

    // Normaliza la referencia promedio en banda media (300 Hz - 2 kHz)
    let bin_hz = sample_rate / (FFT_SIZE as f32);
    let k_lo = ((300.0 / bin_hz).round() as usize).clamp(1, FFT_SIZE / 2 - 1);
    let k_hi = ((2000.0 / bin_hz).round() as usize).clamp(k_lo + 1, FFT_SIZE / 2);
    let mut ref_sum = 0.0_f32;
    for k in k_lo..=k_hi {
        ref_sum += mag[k];
    }
    let ref_mag = (ref_sum / ((k_hi - k_lo + 1) as f32)).max(1e-6);
    for m in &mut mag {
        *m /= ref_mag;
    }

    // Suavizado ligero de 3 bins para no exagerar micro-muescas estrechas
    let mut smooth = mag;
    for k in 1..(FFT_SIZE / 2) {
        smooth[k] = 0.25 * mag[k - 1] + 0.5 * mag[k] + 0.25 * mag[k + 1];
    }

    // Construye log-magnitud inversa simetrica con transicion limpia en subgraves y ultra-agudos
    let mut cep = [Cpx::default(); FFT_SIZE];
    for k in 0..=(FFT_SIZE / 2) {
        let freq = (k as f32) * bin_hz;
        let low_blend = ((freq - 80.0) / 140.0).clamp(0.0, 1.0);
        let high_blend = ((17500.0 - freq) / 3500.0).clamp(0.0, 1.0);
        let weight = low_blend * high_blend;

        let clamped = smooth[k].clamp(0.32, 3.2);
        let log_inv = -clamped.ln() * weight;
        cep[k] = Cpx { re: log_inv, im: 0.0 };
        if k > 0 && k < FFT_SIZE / 2 {
            cep[FFT_SIZE - k] = Cpx { re: log_inv, im: 0.0 };
        }
    }

    // Cepstrum real -> ventana causal -> espectro de fase minima
    fft(&mut cep, true);
    cep[0].im = 0.0;
    for k in 1..(FFT_SIZE / 2) {
        cep[k].re *= 2.0;
        cep[k].im = 0.0;
    }
    cep[FFT_SIZE / 2].im = 0.0;
    for k in (FFT_SIZE / 2 + 1)..FFT_SIZE {
        cep[k] = Cpx::default();
    }
    fft(&mut cep, false);

    let mut w_inv = [Cpx { re: 1.0, im: 0.0 }; FFT_SIZE];
    for k in 0..FFT_SIZE {
        let gain = cep[k].re.clamp(-2.5, 2.5).exp();
        w_inv[k] = Cpx {
            re: gain * cep[k].im.cos(),
            im: gain * cep[k].im.sin(),
        };
    }
    w_inv
}

fn apply_df_eq(raw: &[f32], w_inv: &[Cpx; FFT_SIZE], out_len: usize) -> Vec<f32> {
    let mut buf = [Cpx::default(); FFT_SIZE];
    for (i, &v) in raw.iter().take(FFT_SIZE).enumerate() {
        buf[i].re = v;
    }
    fft(&mut buf, false);
    for k in 0..FFT_SIZE {
        buf[k] = buf[k].mul(w_inv[k]);
    }
    fft(&mut buf, true);
    buf.iter().take(out_len).map(|c| c.re).collect()
}

#[inline]
pub fn downmix_71_to_stereo(ch: &[f32; 8]) -> (f32, f32) {
    const SQRT_HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let c = ch[2] * SQRT_HALF;
    let lfe = ch[3] * 0.5;
    let l = ch[0] + c + lfe + (ch[4] + ch[6]) * SQRT_HALF;
    let r = ch[1] + c + lfe + (ch[5] + ch[7]) * SQRT_HALF;
    (l, r)
}

fn resolve_sofa_path(custom_path: &str, fallback: &str) -> PathBuf {
    let trimmed = custom_path.trim();
    if !trimmed.is_empty() {
        let p = PathBuf::from(trimmed);
        if p.exists() {
            return p;
        }
    }
    if let Ok(home) = env::var("HOME") {
        let primary = PathBuf::from(&home).join(".config/trex-audio-spatial/studio.sofa");
        if primary.exists() {
            return primary;
        }
        let legacy = PathBuf::from(home).join(".config/spatial-audio/studio.sofa");
        if legacy.exists() {
            return legacy;
        }
    }
    PathBuf::from(fallback)
}

struct FirConvolver {
    channel_idx: usize,
    ir_l: Vec<f32>,
    ir_r: Vec<f32>,
    buf: Vec<f32>,
    pos: usize,
    taps: usize,
    silent_count: usize,
}

impl FirConvolver {
    fn new(channel_idx: usize, ir_l: Vec<f32>, ir_r: Vec<f32>) -> Self {
        let taps = ir_l.len();
        Self { channel_idx, ir_l, ir_r, buf: vec![0.0; taps * 2], pos: 0, taps, silent_count: taps }
    }

    #[inline]
    fn process(&mut self, sample: f32) -> (f32, f32) {
        if sample.abs() < 1e-8 {
            if self.silent_count >= self.taps { return (0.0, 0.0); }
            self.silent_count += 1;
        } else {
            self.silent_count = 0;
        }

        self.pos = if self.pos == 0 { self.taps - 1 } else { self.pos - 1 };
        self.buf[self.pos] = sample;
        self.buf[self.pos + self.taps] = sample;

        let slice = &self.buf[self.pos..self.pos + self.taps];
        let mut out_l = 0.0_f32;
        let mut out_r = 0.0_f32;
        for i in 0..self.taps {
            let s = slice[i];
            out_l += s * self.ir_l[i];
            out_r += s * self.ir_r[i];
        }
        (out_l, out_r)
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.pos = 0;
        self.silent_count = self.taps;
    }
}

/// Filtro All-Pass de magnitud estrictamente plana (0 dB): crea espacialidad sin tono hueco
struct AllPassDelay {
    buf: Vec<f32>,
    pos: usize,
    g: f32,
}

impl AllPassDelay {
    fn new(delay_samples: usize, g: f32) -> Self {
        Self { buf: vec![0.0; delay_samples.max(1)], pos: 0, g }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let delayed = self.buf[self.pos];
        let v = x - self.g * delayed;
        let y = delayed + self.g * v;
        self.buf[self.pos] = v;
        self.pos = (self.pos + 1) % self.buf.len();
        y
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.pos = 0;
    }
}

struct DelayLine {
    buf: Vec<f32>,
    pos: usize,
    delay: usize,
}

impl DelayLine {
    fn new(max_len: usize) -> Self {
        Self { buf: vec![0.0; max_len.max(2)], pos: 0, delay: 0 }
    }

    fn set_delay(&mut self, d: usize) {
        self.delay = d.min(self.buf.len() - 1);
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        self.buf[self.pos] = x;
        let read_pos = (self.pos + self.buf.len() - self.delay) % self.buf.len();
        let out = self.buf[read_pos];
        self.pos = (self.pos + 1) % self.buf.len();
        out
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.pos = 0;
    }
}

struct CrossfeedStage {
    lp_alpha: f32,
    lp_l: f32,
    lp_r: f32,
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    delay_pos: usize,
}

impl CrossfeedStage {
    fn new(sample_rate: f32) -> Self {
        let cutoff = 720.0;
        let lp_alpha = 1.0 - (-2.0 * PI * cutoff / sample_rate).exp();
        let delay_samples = ((0.00028 * sample_rate).round() as usize).max(1);
        Self {
            lp_alpha,
            lp_l: 0.0,
            lp_r: 0.0,
            delay_l: vec![0.0; delay_samples],
            delay_r: vec![0.0; delay_samples],
            delay_pos: 0,
        }
    }

    #[inline]
    fn process(&mut self, l: f32, r: f32, feed: f32) -> (f32, f32) {
        self.lp_l += self.lp_alpha * (l - self.lp_l);
        self.lp_r += self.lp_alpha * (r - self.lp_r);

        let cross_from_l = self.delay_l[self.delay_pos];
        let cross_from_r = self.delay_r[self.delay_pos];

        self.delay_l[self.delay_pos] = self.lp_l;
        self.delay_r[self.delay_pos] = self.lp_r;
        self.delay_pos = (self.delay_pos + 1) % self.delay_l.len();

        let norm = 1.0 / (1.0 + feed * 0.55);
        ((l + cross_from_r * feed) * norm, (r + cross_from_l * feed) * norm)
    }
}

fn bake_ir_with_delay(raw: &[f32], delay_samples: f32, max_taps: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; max_taps];
    let int_delay = delay_samples.floor().max(0.0) as usize;
    let frac = (delay_samples - int_delay as f32).clamp(0.0, 1.0);

    for (i, &sample) in raw.iter().enumerate() {
        let idx = i + int_delay;
        if idx < max_taps { out[idx] += sample * (1.0 - frac); }
        if idx + 1 < max_taps { out[idx + 1] += sample * frac; }
    }

    let fade = 16.min(max_taps);
    for k in 0..fade {
        let pos = max_taps - fade + k;
        let w = 0.5 * (1.0 + (PI * (k as f32 + 1.0) / fade as f32).cos());
        out[pos] *= w;
    }
    out
}

pub struct SpatialEngine {
    sample_rate: f32,
    pub mode: SpatialMode,
    pub intensity: f32,
    pub in_ear: bool,
    pub room_size: f32,
    pub speaker_gains_lin: [f32; 8],
    loaded_angles: [f32; 7],
    loaded_path: String,
    convolvers_71: Vec<FirConvolver>,
    convolvers_51: Vec<FirConvolver>,
    crossfeed: CrossfeedStage,
    dry_align_l: DelayLine,
    dry_align_r: DelayLine,
    ap_l1: AllPassDelay,
    ap_l2: AllPassDelay,
    ap_r1: AllPassDelay,
    ap_r2: AllPassDelay,
    lfe_lp_alpha: f32,
    lfe_state: f32,
    sub_21_state: f32,
    surround_env: f32,
    side_hp_alpha: f32,
    side_lp_state: f32,
    sofa_loaded: bool,
}

impl SpatialEngine {
    pub fn new(sample_rate: f32, sofa_path: &str) -> Self {
        let mut engine = Self {
            sample_rate,
            mode: SpatialMode::Surround71,
            intensity: 0.70,
            in_ear: false,
            room_size: 0.35,
            speaker_gains_lin: [1.0; 8],
            loaded_angles: DEFAULT_ANGLES_71,
            loaded_path: String::new(),
            convolvers_71: Vec::new(),
            convolvers_51: Vec::new(),
            crossfeed: CrossfeedStage::new(sample_rate),
            dry_align_l: DelayLine::new(128),
            dry_align_r: DelayLine::new(128),
            ap_l1: AllPassDelay::new(((0.0043 * sample_rate).round() as usize).max(1), 0.52),
            ap_l2: AllPassDelay::new(((0.0117 * sample_rate).round() as usize).max(1), 0.48),
            ap_r1: AllPassDelay::new(((0.0061 * sample_rate).round() as usize).max(1), 0.52),
            ap_r2: AllPassDelay::new(((0.0149 * sample_rate).round() as usize).max(1), 0.48),
            lfe_lp_alpha: 1.0 - (-2.0 * PI * 115.0 / sample_rate).exp(),
            lfe_state: 0.0,
            sub_21_state: 0.0,
            surround_env: 0.0,
            side_hp_alpha: 1.0 - (-2.0 * PI * 220.0 / sample_rate).exp(),
            side_lp_state: 0.0,
            sofa_loaded: false,
        };
        let resolved = resolve_sofa_path("", sofa_path);
        let chosen = resolved.to_string_lossy().to_string();
        let _ = engine.load_sofa_with_angles(&chosen, &DEFAULT_ANGLES_71);
        engine
    }

    pub fn is_sofa_loaded(&self) -> bool { self.sofa_loaded }

    pub fn set_speaker_gains_db(&mut self, gains_db: &[f32; 8]) {
        for i in 0..8 {
            self.speaker_gains_lin[i] = db_to_linear(gains_db[i].clamp(-12.0, 12.0));
        }
    }

    pub fn reconfigure_if_needed(&mut self, custom_path: &str, angles: &[f32; 7]) {
        let resolved = resolve_sofa_path(custom_path, DEFAULT_SOFA_PATH);
        let path_str = resolved.to_string_lossy().to_string();
        let angles_changed = self
            .loaded_angles
            .iter()
            .zip(angles.iter())
            .any(|(a, b)| (a - b).abs() > 0.25);

        if path_str != self.loaded_path || angles_changed {
            let _ = self.load_sofa_with_angles(&path_str, angles);
        }
    }

    fn build_speaker_bank(
        handle: *mut c_void,
        sample_rate: f32,
        raw_len: usize,
        taps: usize,
        w_inv: &[Cpx; FFT_SIZE],
        specs: &[(usize, f32)],
    ) -> Vec<(usize, Vec<f32>, Vec<f32>)> {
        let mut raw_l = vec![0.0_f32; raw_len];
        let mut raw_r = vec![0.0_f32; raw_len];
        let mut bank = Vec::with_capacity(specs.len());
        let distance = 1.5_f32;

        for &(ch_idx, az_deg) in specs {
            let az = az_deg.to_radians();
            let x = distance * az.cos();
            let y = distance * az.sin();
            let mut delay_l: c_float = 0.0;
            let mut delay_r: c_float = 0.0;

            unsafe {
                mysofa_getfilter_float(
                    handle, x, y, 0.0,
                    raw_l.as_mut_ptr(), raw_r.as_mut_ptr(),
                    &mut delay_l, &mut delay_r,
                );
            }

            let eq_l = apply_df_eq(&raw_l, w_inv, taps);
            let eq_r = apply_df_eq(&raw_r, w_inv, taps);

            let min_delay = delay_l.min(delay_r).max(0.0);
            let rel_l = (delay_l - min_delay).max(0.0) * sample_rate;
            let rel_r = (delay_r - min_delay).max(0.0) * sample_rate;

            let ir_l = bake_ir_with_delay(&eq_l, rel_l, taps);
            let ir_r = bake_ir_with_delay(&eq_r, rel_r, taps);
            bank.push((ch_idx, ir_l, ir_r));
        }
        bank
    }

    pub fn load_sofa_with_angles(&mut self, sofa_path: &str, angles: &[f32; 7]) -> Result<(), String> {
        if !Path::new(sofa_path).exists() {
            return Err(format!("No existe el archivo SOFA: {}", sofa_path));
        }
        let c_path = CString::new(sofa_path).map_err(|e| e.to_string())?;
        let mut filter_len: c_int = 0;
        let mut err: c_int = 0;

        let handle = unsafe {
            mysofa_open(c_path.as_ptr(), self.sample_rate as c_float, &mut filter_len, &mut err)
        };
        if handle.is_null() || err != 0 || filter_len <= 0 {
            return Err(format!("Error al abrir SOFA con libmysofa (codigo {})", err));
        }

        let raw_len = filter_len as usize;
        let taps = raw_len.min(MAX_IR_TAPS);
        let w_inv = compute_diffuse_field_inverse(handle, self.sample_rate, raw_len);

        let specs_71: Vec<(usize, f32)> = CHANNEL_MAP_71
            .iter()
            .enumerate()
            .map(|(i, &ch)| (ch, angles[i]))
            .collect();
        let specs_51: Vec<(usize, f32)> = vec![
            (CHANNEL_MAP_51[0], angles[0]),
            (CHANNEL_MAP_51[1], angles[1]),
            (CHANNEL_MAP_51[2], angles[2]),
            (CHANNEL_MAP_51[3], 110.0),
            (CHANNEL_MAP_51[4], -110.0),
        ];

        let bank_71 = Self::build_speaker_bank(handle, self.sample_rate, raw_len, taps, &w_inv, &specs_71);
        let bank_51 = Self::build_speaker_bank(handle, self.sample_rate, raw_len, taps, &w_inv, &specs_51);
        unsafe { mysofa_close(handle); }

        // Normaliza usando la energia frontal (FL) para mantener volumen consistente
        let ref_energy: f32 = bank_71[0].1.iter().chain(bank_71[0].2.iter()).map(|v| v * v).sum();
        let norm_gain = if ref_energy > 1e-6 { 1.0 / ref_energy.sqrt() } else { 1.0 };

        // Detecta el pico inicial del IR frontal para alinear en fase la mezcla dry/wet
        let mut peak_idx = 0usize;
        let mut peak_val = 0.0_f32;
        for (idx, &v) in bank_71[0].1.iter().take(64).enumerate() {
            if v.abs() > peak_val {
                peak_val = v.abs();
                peak_idx = idx;
            }
        }
        self.dry_align_l.set_delay(peak_idx);
        self.dry_align_r.set_delay(peak_idx);

        self.convolvers_71.clear();
        for (ch_idx, mut ir_l, mut ir_r) in bank_71 {
            for v in &mut ir_l { *v *= norm_gain; }
            for v in &mut ir_r { *v *= norm_gain; }
            self.convolvers_71.push(FirConvolver::new(ch_idx, ir_l, ir_r));
        }

        self.convolvers_51.clear();
        for (ch_idx, mut ir_l, mut ir_r) in bank_51 {
            for v in &mut ir_l { *v *= norm_gain; }
            for v in &mut ir_r { *v *= norm_gain; }
            self.convolvers_51.push(FirConvolver::new(ch_idx, ir_l, ir_r));
        }

        self.loaded_angles = *angles;
        self.loaded_path = sofa_path.to_string();
        self.sofa_loaded = true;
        Ok(())
    }

    #[inline]
    fn detect_discrete(&mut self, ch: &[f32; 8]) -> bool {
        let discrete_activity = ch[2].abs() + ch[4].abs() + ch[5].abs() + ch[6].abs() + ch[7].abs();
        let env_coeff = if discrete_activity > self.surround_env { 0.15 } else { 0.0004 };
        self.surround_env += env_coeff * (discrete_activity - self.surround_env);
        self.surround_env > 0.0025
    }

    /// Construye canales envolventes decorrelados con All-Pass (respuesta de frecuencia plana)
    #[inline]
    fn build_stereo_virtual_71(&mut self, ch: &[f32; 8], intensity: f32) -> [f32; 8] {
        let side = 0.5 * (ch[0] - ch[1]);
        self.side_lp_state += self.side_hp_alpha * (side - self.side_lp_state);
        let side_hp = side - self.side_lp_state;

        let iem_boost = if self.in_ear { 1.18 } else { 1.0 };
        let amt = (intensity * iem_boost).clamp(0.0, 1.2);
        let room = self.room_size.clamp(0.0, 1.0);

        let dec_l = self.ap_l2.process(self.ap_l1.process(side_hp));
        let dec_r = self.ap_r2.process(self.ap_r1.process(-side_hp));

        let mut out = [0.0_f32; 8];
        out[0] = ch[0];
        out[1] = ch[1];
        out[2] = 0.0;
        out[3] = ch[3];
        out[4] = dec_l * (0.28 + 0.25 * room) * amt;
        out[5] = dec_r * (0.28 + 0.25 * room) * amt;
        out[6] = side_hp * 0.58 * amt;
        out[7] = -side_hp * 0.58 * amt;
        out
    }

    #[inline]
    pub fn process_frame_71(&mut self, raw_ch: &[f32; 8]) -> (f32, f32) {
        let mut ch = *raw_ch;
        for i in 0..8 {
            ch[i] *= self.speaker_gains_lin[i];
        }

        let intensity = self.intensity.clamp(0.0, 1.0);
        match self.mode {
            SpatialMode::Bypass => downmix_71_to_stereo(&ch),
            SpatialMode::Stereo21 => {
                let c = ch[2] * 0.707;
                let base_l = ch[0] + c + ch[4] * 0.707 + ch[6] * 0.707;
                let base_r = ch[1] + c + ch[5] * 0.707 + ch[7] * 0.707;

                let mid = 0.5 * (base_l + base_r);
                let side = 0.5 * (base_l - base_r);
                let width = 1.0 + intensity * if self.in_ear { 0.45 } else { 0.32 };
                let wide_l = mid + side * width;
                let wide_r = mid - side * width;

                let feed = if self.in_ear { 0.28 } else { 0.16 } * (0.4 + 0.6 * intensity);
                let (cf_l, cf_r) = self.crossfeed.process(wide_l, wide_r, feed);

                self.sub_21_state += self.lfe_lp_alpha * ((mid + ch[3] * 0.8) - self.sub_21_state);
                let sub_punch = self.sub_21_state * (0.18 + 0.40 * intensity);
                (cf_l + sub_punch, cf_r + sub_punch)
            }
            SpatialMode::Surround51 => {
                if !self.sofa_loaded { return downmix_71_to_stereo(&ch); }
                let is_discrete = self.detect_discrete(&ch);
                let mut v = if is_discrete {
                    ch
                } else {
                    self.build_stereo_virtual_71(&ch, intensity)
                };
                v[4] += v[6] * 0.707;
                v[5] += v[7] * 0.707;

                let mut wet_l = 0.0_f32;
                let mut wet_r = 0.0_f32;
                for conv in &mut self.convolvers_51 {
                    let (ol, or) = conv.process(v[conv.channel_idx]);
                    wet_l += ol;
                    wet_r += or;
                }

                self.lfe_state += self.lfe_lp_alpha * (v[3] - self.lfe_state);
                let lfe_out = self.lfe_state * 0.707;

                if is_discrete {
                    (wet_l + lfe_out, wet_r + lfe_out)
                } else {
                    let dry_l = self.dry_align_l.process(ch[0]);
                    let dry_r = self.dry_align_r.process(ch[1]);
                    let wet_mix = 0.25 + 0.75 * intensity;
                    let dry_mix = 1.0 - wet_mix;
                    (dry_l * dry_mix + wet_l * wet_mix + lfe_out, dry_r * dry_mix + wet_r * wet_mix + lfe_out)
                }
            }
            SpatialMode::Surround71 => {
                if !self.sofa_loaded { return downmix_71_to_stereo(&ch); }
                let is_discrete = self.detect_discrete(&ch);
                let v = if is_discrete {
                    ch
                } else {
                    self.build_stereo_virtual_71(&ch, intensity)
                };

                let mut wet_l = 0.0_f32;
                let mut wet_r = 0.0_f32;
                for conv in &mut self.convolvers_71 {
                    let (ol, or) = conv.process(v[conv.channel_idx]);
                    wet_l += ol;
                    wet_r += or;
                }

                self.lfe_state += self.lfe_lp_alpha * (v[3] - self.lfe_state);
                let lfe_out = self.lfe_state * 0.707;

                if is_discrete {
                    (wet_l + lfe_out, wet_r + lfe_out)
                } else {
                    let dry_l = self.dry_align_l.process(ch[0]);
                    let dry_r = self.dry_align_r.process(ch[1]);
                    let wet_mix = 0.25 + 0.75 * intensity;
                    let dry_mix = 1.0 - wet_mix;
                    (dry_l * dry_mix + wet_l * wet_mix + lfe_out, dry_r * dry_mix + wet_r * wet_mix + lfe_out)
                }
            }
        }
    }

    pub fn reset(&mut self) {
        for c in &mut self.convolvers_71 { c.reset(); }
        for c in &mut self.convolvers_51 { c.reset(); }
        self.dry_align_l.reset();
        self.dry_align_r.reset();
        self.ap_l1.reset();
        self.ap_l2.reset();
        self.ap_r1.reset();
        self.ap_r2.reset();
        self.lfe_state = 0.0;
        self.sub_21_state = 0.0;
        self.surround_env = 0.0;
        self.side_lp_state = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_ifft_reconstruye_senal() {
        let mut buf = [Cpx::default(); FFT_SIZE];
        for i in 0..FFT_SIZE {
            buf[i].re = (i as f32 * 0.13).sin() + 0.5 * (i as f32 * 0.41).cos();
        }
        let orig = buf;
        fft(&mut buf, false);
        fft(&mut buf, true);
        for i in 0..FFT_SIZE {
            assert!((buf[i].re - orig[i].re).abs() < 1e-4);
            assert!(buf[i].im.abs() < 1e-4);
        }
    }

    #[test]
    fn carga_sofa_y_localiza_izquierda_en_71() {
        let mut eng = SpatialEngine::new(48_000.0, DEFAULT_SOFA_PATH);
        assert!(eng.is_sofa_loaded());
        let mut energy_l = 0.0_f32;
        let mut energy_r = 0.0_f32;
        for i in 0..MAX_IR_TAPS {
            let mut frame = [0.0_f32; 8];
            if i == 0 { frame[6] = 1.0; }
            let (l, r) = eng.process_frame_71(&frame);
            assert!(l.is_finite() && r.is_finite());
            energy_l += l * l;
            energy_r += r * r;
        }
        assert!(energy_l > 0.1);
        assert!(energy_l > energy_r * 1.4);
    }

    #[test]
    fn modo_51_localiza_trasero_derecho() {
        let mut eng = SpatialEngine::new(48_000.0, DEFAULT_SOFA_PATH);
        eng.mode = SpatialMode::Surround51;
        let mut energy_l = 0.0_f32;
        let mut energy_r = 0.0_f32;
        for i in 0..MAX_IR_TAPS {
            let mut frame = [0.0_f32; 8];
            if i == 0 { frame[5] = 1.0; }
            let (l, r) = eng.process_frame_71(&frame);
            energy_l += l * l;
            energy_r += r * r;
        }
        assert!(energy_r > energy_l * 1.3);
    }

    #[test]
    fn modo_21_genera_cuerpo_y_salida_limpia() {
        let mut eng = SpatialEngine::new(48_000.0, DEFAULT_SOFA_PATH);
        eng.mode = SpatialMode::Stereo21;
        eng.intensity = 0.8;
        let mut energy = 0.0_f32;
        for _ in 0..256 {
            let (l, r) = eng.process_frame_71(&[0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            energy += l * l + r * r;
        }
        assert!(energy > 10.0);
    }

    #[test]
    fn modo_bypass_deja_estereo_intacto() {
        let mut eng = SpatialEngine::new(48_000.0, DEFAULT_SOFA_PATH);
        eng.mode = SpatialMode::Bypass;
        let frame = [0.6, -0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let (l, r) = eng.process_frame_71(&frame);
        assert!((l - 0.6).abs() < 1e-5);
        assert!((r + 0.4).abs() < 1e-5);
    }
}

#[cfg(test)]
mod v101_spatial_tests {
    use super::*;

    #[test]
    fn fallback_sin_sofa_conserva_dialogos() {
        let mut eng = SpatialEngine::new(48000.0, "/ruta/inexistente/no_existe.sofa");
        assert!(!eng.is_sofa_loaded());
        let frame = [0.0, 0.0, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0];

        eng.mode = SpatialMode::Surround51;
        let (l51, r51) = eng.process_frame_71(&frame);
        assert!(l51 > 0.5 && r51 > 0.5);
        assert!((l51 - r51).abs() < 1e-5);

        eng.mode = SpatialMode::Surround71;
        let (l71, r71) = eng.process_frame_71(&frame);
        assert!(l71 > 0.5 && r71 > 0.5);
        assert!((l71 - r71).abs() < 1e-5);
    }
}
