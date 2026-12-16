use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::biquad::{
    Eq10Snapshot, EqFilterType, Equalizer10Band, ParametricBand, ParametricEqualizer, PeqSnapshot,
};
use super::dynamics::{
    db_to_linear, DialogueEnhancer, HeadphoneTuning, LoudnessBoost, NightMode, StereoLimiter,
    VolumeLeveler,
};
use super::speakers::SpeakerProcessor;
use super::spatial::{
    downmix_71_to_stereo, resolve_sofa_path_str, SofaBank, SpatialEngine, SpatialMode,
    DEFAULT_ANGLES_71, DEFAULT_SOFA_PATH,
};
use super::test_gen::{TestConfig, TestGenerator, TestTarget};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Game,
    Movie,
    Music,
    Voice,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpatialSetting {
    Bypass,
    Stereo21,
    Surround51,
    Surround71,
    Speakers,
    Monitor,
}

impl From<SpatialSetting> for SpatialMode {
    fn from(s: SpatialSetting) -> Self {
        match s {
            SpatialSetting::Bypass => SpatialMode::Bypass,
            SpatialSetting::Stereo21 => SpatialMode::Stereo21,
            SpatialSetting::Surround51 => SpatialMode::Surround51,
            SpatialSetting::Surround71 => SpatialMode::Surround71,
            SpatialSetting::Speakers | SpatialSetting::Monitor => SpatialMode::Bypass,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HeadphoneType {
    OverEar,
    InEar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EqMode {
    Graphic10,
    Parametric,
}

fn default_headphone() -> HeadphoneType { HeadphoneType::OverEar }
fn default_intensity() -> f32 { 0.70 }
fn default_loudness() -> bool { true }
pub fn default_quantum_frames() -> u32 { 512 }
fn default_call_auto_bypass() -> bool { true }
fn default_eq_mode() -> EqMode { EqMode::Graphic10 }
fn default_room_size() -> f32 { 0.35 }
fn default_speaker_gains() -> [f32; 8] { [0.0; 8] }
fn default_speaker_angles() -> [f32; 7] { DEFAULT_ANGLES_71 }
fn default_parametric_bands() -> Vec<ParametricBand> {
    vec![
        ParametricBand { freq: 60.0, gain_db: 0.0, q: 0.75, filter_type: EqFilterType::LowShelf, enabled: true },
        ParametricBand { freq: 250.0, gain_db: 0.0, q: 1.2, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 1000.0, gain_db: 0.0, q: 1.4, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 3500.0, gain_db: 0.0, q: 1.4, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 10000.0, gain_db: 0.0, q: 0.75, filter_type: EqFilterType::HighShelf, enabled: true },
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DspSettings {
    pub master_enabled: bool,
    pub profile: Profile,
    pub spatial: SpatialSetting,
    #[serde(default = "default_headphone")]
    pub headphone_type: HeadphoneType,
    #[serde(default = "default_intensity")]
    pub spatial_intensity: f32,
    #[serde(default = "default_loudness")]
    pub loudness_boost: bool,
    pub dialogue_enhancer: bool,
    pub volume_leveler: bool,
    pub eq_enabled: bool,
    pub auto_preamp: bool,
    pub eq_bands: [f32; 10],
    #[serde(default = "default_eq_mode")]
    pub eq_mode: EqMode,
    #[serde(default = "default_parametric_bands")]
    pub parametric_bands: Vec<ParametricBand>,
    #[serde(default = "default_room_size")]
    pub room_size: f32,
    #[serde(default = "default_speaker_gains")]
    pub speaker_gains_db: [f32; 8],
    #[serde(default = "default_speaker_angles")]
    pub speaker_angles: [f32; 7],
    #[serde(default)]
    pub sofa_path: String,
    #[serde(default)]
    pub night_mode: bool,
    #[serde(default)]
    pub balance_db: f32,
    #[serde(default)]
    pub master_volume_db: f32,
    #[serde(skip)]
    pub test_config: TestConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedProfile {
    pub name: String,
    pub settings: DspSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeSettings {
    pub preset_id: String,
    pub accent: String,
    pub bg: String,
    pub panel: String,
    pub border: String,
    pub text: String,
    pub window_opacity: f32,
    pub panel_opacity: f32,
    pub glow_strength: f32,
    pub border_radius: u8,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            preset_id: "tron-red".to_string(),
            accent: "#ff1e38".to_string(),
            bg: "#050508".to_string(),
            panel: "#0d090c".to_string(),
            border: "#3d121a".to_string(),
            text: "#f8fafc".to_string(),
            window_opacity: 0.94,
            panel_opacity: 0.88,
            glow_strength: 0.75,
            border_radius: 14,
        }
    }
}

fn default_language() -> String {
    "es".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersistedConfig {
    pub active: DspSettings,
    #[serde(default)]
    pub saved_profiles: Vec<SavedProfile>,
    #[serde(default)]
    pub theme: ThemeSettings,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub update_check_enabled: bool,
    #[serde(default)]
    pub skipped_update_version: String,
    #[serde(default = "default_quantum_frames")]
    pub quantum_frames: u32,
    #[serde(default = "default_call_auto_bypass")]
    pub call_auto_bypass: bool,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            active: DspSettings::default(),
            saved_profiles: Vec::new(),
            theme: ThemeSettings::default(),
            language: default_language(),
            autostart: false,
            update_check_enabled: false,
            skipped_update_version: String::new(),
            quantum_frames: default_quantum_frames(),
            call_auto_bypass: true,
        }
    }
}

impl DspSettings {
    pub fn for_profile(profile: Profile) -> Self {
        let mut base = Self {
            master_enabled: true,
            profile,
            spatial: SpatialSetting::Stereo21,
            headphone_type: HeadphoneType::OverEar,
            spatial_intensity: 0.65,
            loudness_boost: true,
            dialogue_enhancer: false,
            volume_leveler: false,
            eq_enabled: true,
            auto_preamp: true,
            eq_bands: [0.0; 10],
            eq_mode: EqMode::Graphic10,
            parametric_bands: default_parametric_bands(),
            room_size: 0.35,
            speaker_gains_db: [0.0; 8],
            speaker_angles: DEFAULT_ANGLES_71,
            sofa_path: String::new(),
            night_mode: false,
            balance_db: 0.0,
            master_volume_db: 0.0,
            test_config: TestConfig::default(),
        };

        match profile {
            Profile::Game => {
                base.spatial = SpatialSetting::Surround71;
                base.spatial_intensity = 0.78;
                base.room_size = 0.25;
                base.eq_bands = [2.5, 1.5, 0.0, -1.0, 0.0, 1.0, 2.5, 3.5, 2.5, 1.5];
            }
            Profile::Movie => {
                base.spatial = SpatialSetting::Surround51;
                base.spatial_intensity = 0.80;
                base.room_size = 0.45;
                base.dialogue_enhancer = true;
                base.volume_leveler = true;
                base.eq_bands = [3.0, 2.0, 0.5, 0.0, 0.0, 1.0, 1.5, 1.5, 1.5, 1.0];
            }
            Profile::Music => {
                base.spatial = SpatialSetting::Stereo21;
                base.spatial_intensity = 0.60;
                base.room_size = 0.30;
                base.eq_bands = [2.0, 1.5, 0.5, 0.0, 0.0, 0.0, 0.5, 1.0, 1.5, 1.5];
            }
            Profile::Voice => {
                base.spatial = SpatialSetting::Bypass;
                base.spatial_intensity = 0.0;
                base.loudness_boost = false;
                base.dialogue_enhancer = true;
                base.volume_leveler = true;
                base.eq_bands = [-3.0, -2.0, -1.0, 0.0, 1.5, 2.5, 3.0, 2.0, 0.0, -1.0];
            }
            Profile::Custom => {
                base.spatial = SpatialSetting::Surround71;
                base.spatial_intensity = 0.70;
            }
        }
        base
    }
}

impl Default for DspSettings {
    fn default() -> Self {
        Self::for_profile(Profile::Music)
    }
}

pub struct SharedDspState {
    settings: Mutex<DspSettings>,
    notify: Condvar,
    version: AtomicU64,
    meter_peak_bits: AtomicU32,
    meter_clipped: AtomicBool,
    sofa_loaded: AtomicBool,
}

impl SharedDspState {
    pub fn new(initial: DspSettings) -> Self {
        Self {
            settings: Mutex::new(initial),
            notify: Condvar::new(),
            version: AtomicU64::new(1),
            meter_peak_bits: AtomicU32::new(0),
            meter_clipped: AtomicBool::new(false),
            sofa_loaded: AtomicBool::new(false),
        }
    }

    pub fn update<F: FnOnce(&mut DspSettings)>(&self, f: F) -> DspSettings {
        let mut guard = self.settings.lock().unwrap();
        f(&mut guard);
        self.version.fetch_add(1, Ordering::Release);
        let cloned = guard.clone();
        drop(guard);
        self.notify.notify_all();
        cloned
    }

    pub fn get(&self) -> DspSettings {
        self.settings.lock().unwrap().clone()
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    pub fn wait_for_change(&self, last_version: u64, timeout: Duration) -> Option<(u64, DspSettings)> {
        let guard = self.settings.lock().unwrap();
        let (guard, _) = self
            .notify
            .wait_timeout_while(guard, timeout, |_| {
                self.version.load(Ordering::Acquire) == last_version
            })
            .unwrap();
        let ver = self.version.load(Ordering::Acquire);
        if ver != last_version {
            Some((ver, guard.clone()))
        } else {
            None
        }
    }

    pub fn wake_control(&self) {
        self.notify.notify_all();
    }

    pub fn report_meter(&self, peak: f32, clipped: bool) {
        let prev = f32::from_bits(self.meter_peak_bits.load(Ordering::Relaxed));
        if peak > prev {
            self.meter_peak_bits.store(peak.to_bits(), Ordering::Relaxed);
        }
        if clipped {
            self.meter_clipped.store(true, Ordering::Release);
        }
    }

    pub fn take_meter(&self) -> (f32, bool) {
        let peak = f32::from_bits(self.meter_peak_bits.swap(0, Ordering::AcqRel));
        let clipped = self.meter_clipped.swap(false, Ordering::AcqRel);
        (peak, clipped)
    }

    pub fn set_sofa_loaded(&self, loaded: bool) {
        self.sofa_loaded.store(loaded, Ordering::Relaxed);
    }

    pub fn is_sofa_loaded(&self) -> bool {
        self.sofa_loaded.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ScalarParams {
    pub master_enabled: bool,
    pub eq_mode: EqMode,
    pub target_master_gain: f32,
    pub test_config: TestConfig,
    pub spatial_setting: SpatialSetting,
    pub spatial_mode: SpatialMode,
    pub spatial_intensity: f32,
    pub in_ear: bool,
    pub room_size: f32,
    pub speaker_gains_lin: [f32; 8],
    pub loudness_boost: bool,
    pub dialogue_enhancer: bool,
    pub volume_leveler: bool,
    pub night_mode: bool,
    pub target_balance_l: f32,
    pub target_balance_r: f32,
    pub eq10: Eq10Snapshot,
    pub peq: PeqSnapshot,
}

impl ScalarParams {
    pub fn from_settings(sample_rate: f32, cfg: &DspSettings) -> Self {
        let mut speaker_gains_lin = [1.0_f32; 8];
        let bal = cfg.balance_db.clamp(-6.0, 6.0);
        let target_balance_l = if bal > 0.0 { db_to_linear(-bal) } else { 1.0 };
        let target_balance_r = if bal < 0.0 { db_to_linear(bal) } else { 1.0 };
        for (slot, &db) in speaker_gains_lin.iter_mut().zip(cfg.speaker_gains_db.iter()) {
            *slot = db_to_linear(db.clamp(-12.0, 12.0));
        }
        Self {
            master_enabled: cfg.master_enabled,
            eq_mode: cfg.eq_mode,
            target_master_gain: db_to_linear(cfg.master_volume_db.clamp(-36.0, 6.0)),
            test_config: cfg.test_config,
            spatial_setting: cfg.spatial,
            spatial_mode: cfg.spatial.into(),
            spatial_intensity: cfg.spatial_intensity.clamp(0.0, 1.0),
            in_ear: cfg.headphone_type == HeadphoneType::InEar,
            room_size: cfg.room_size.clamp(0.0, 1.0),
            speaker_gains_lin,
            loudness_boost: cfg.loudness_boost,
            dialogue_enhancer: cfg.dialogue_enhancer,
            volume_leveler: cfg.volume_leveler,
            night_mode: cfg.night_mode,
            target_balance_l,
            target_balance_r,
            eq10: Eq10Snapshot::compute(sample_rate, cfg.eq_enabled, cfg.auto_preamp, cfg.eq_bands),
            peq: PeqSnapshot::compute(
                sample_rate,
                cfg.eq_enabled,
                cfg.auto_preamp,
                &cfg.parametric_bands,
            ),
        }
    }
}

#[allow(clippy::large_enum_variant)]
pub enum RtUpdate {
    Params(ScalarParams),
    SofaBank(Option<Box<SofaBank>>),
}

pub struct ControlWorker {
    stop: Arc<AtomicBool>,
    shared: Arc<SharedDspState>,
    thread: Option<JoinHandle<()>>,
}

impl ControlWorker {
    pub fn spawn(
        sample_rate: f32,
        shared: Arc<SharedDspState>,
    ) -> (
        Self,
        rtrb::Consumer<RtUpdate>,
        rtrb::Producer<Box<SofaBank>>,
    ) {
        let (mut update_tx, update_rx) = rtrb::RingBuffer::<RtUpdate>::new(32);
        let (recycle_tx, mut recycle_rx) = rtrb::RingBuffer::<Box<SofaBank>>::new(32);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = stop.clone();
        let shared_bg = shared.clone();

        let thread = thread::Builder::new()
            .name("trex-dsp-ctrl".to_string())
            .spawn(move || {
                let mut pending_params: Option<ScalarParams> = None;

                let mut last_ver = shared_bg.version();
                let initial = shared_bg.get();
                let init_params = ScalarParams::from_settings(sample_rate, &initial);
                if let Err(rtrb::PushError::Full(RtUpdate::Params(p))) =
                    update_tx.push(RtUpdate::Params(init_params))
                {
                    pending_params = Some(p);
                }

                let init_path = resolve_sofa_path_str(&initial.sofa_path);
                let init_bank = SpatialEngine::build_sofa_bank(
                    sample_rate,
                    &init_path,
                    &initial.speaker_angles,
                )
                .ok();
                let mut loaded_path = Some(init_path);
                let mut loaded_angles = initial.speaker_angles;
                let mut pending_bank = Some(init_bank);

                loop {
                    while let Ok(old_bank) = recycle_rx.pop() {
                        drop(old_bank);
                    }

                    if let Some(params) = pending_params.take()
                        && let Err(rtrb::PushError::Full(RtUpdate::Params(p))) =
                            update_tx.push(RtUpdate::Params(params))
                    {
                        pending_params = Some(p);
                    }

                    if let Some(bank) = pending_bank.take()
                        && let Err(rtrb::PushError::Full(RtUpdate::SofaBank(b))) =
                            update_tx.push(RtUpdate::SofaBank(bank))
                    {
                        pending_bank = Some(b);
                    }

                    if stop_flag.load(Ordering::Acquire) {
                        break;
                    }

                    if let Some((ver, cfg)) =
                        shared_bg.wait_for_change(last_ver, Duration::from_millis(50))
                    {
                        last_ver = ver;
                        pending_params = Some(ScalarParams::from_settings(sample_rate, &cfg));

                        let resolved = resolve_sofa_path_str(&cfg.sofa_path);
                        let angles_changed = loaded_angles
                            .iter()
                            .zip(cfg.speaker_angles.iter())
                            .any(|(a, b)| (a - b).abs() > 0.25);

                        if loaded_path.as_deref() != Some(resolved.as_str()) || angles_changed {
                            while let Ok(old_bank) = recycle_rx.pop() {
                                drop(old_bank);
                            }
                            let new_bank = SpatialEngine::build_sofa_bank(
                                sample_rate,
                                &resolved,
                                &cfg.speaker_angles,
                            )
                            .ok();
                            loaded_path = Some(resolved);
                            loaded_angles = cfg.speaker_angles;
                            pending_bank = Some(new_bank);
                        }
                    }
                }
            })
            .expect("No se pudo iniciar hilo de control DSP");

        (
            Self {
                stop,
                shared,
                thread: Some(thread),
            },
            update_rx,
            recycle_tx,
        )
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.shared.wake_control();
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ControlWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct DspChain {
    master_enabled: bool,
    eq_mode: EqMode,
    target_master_gain: f32,
    current_master_gain: f32,
    spatial_setting: SpatialSetting,
    target_balance_l: f32,
    target_balance_r: f32,
    current_balance_l: f32,
    current_balance_r: f32,
    test_config: TestConfig,
    test_gen: TestGenerator,
    spatial: SpatialEngine,
    speakers: SpeakerProcessor,
    hp_tuning: HeadphoneTuning,
    loudness: LoudnessBoost,
    dialogue: DialogueEnhancer,
    leveler: VolumeLeveler,
    night: NightMode,
    eq10: Equalizer10Band,
    peq: ParametricEqualizer,
    limiter: StereoLimiter,
    block_peak: f32,
    block_clipped: bool,
}

impl DspChain {
    pub fn new(sample_rate: f32) -> Self {
        Self::with_spatial(sample_rate, SpatialEngine::new(sample_rate, DEFAULT_SOFA_PATH))
    }

    pub fn new_rt(sample_rate: f32) -> Self {
        Self::with_spatial(sample_rate, SpatialEngine::new_rt(sample_rate))
    }

    fn with_spatial(sample_rate: f32, spatial: SpatialEngine) -> Self {
        Self {
            master_enabled: true,
            eq_mode: EqMode::Graphic10,
            target_master_gain: 1.0,
            current_master_gain: 1.0,
            spatial_setting: SpatialSetting::Stereo21,
            target_balance_l: 1.0,
            target_balance_r: 1.0,
            current_balance_l: 1.0,
            current_balance_r: 1.0,
            test_config: TestConfig::default(),
            test_gen: TestGenerator::new(sample_rate),
            spatial,
            speakers: SpeakerProcessor::new(sample_rate),
            hp_tuning: HeadphoneTuning::new(sample_rate),
            loudness: LoudnessBoost::new(sample_rate),
            dialogue: DialogueEnhancer::new(sample_rate),
            leveler: VolumeLeveler::new(sample_rate),
            night: NightMode::new(sample_rate),
            eq10: Equalizer10Band::new(sample_rate),
            peq: ParametricEqualizer::new(sample_rate),
            limiter: StereoLimiter::new(sample_rate),
            block_peak: 0.0,
            block_clipped: false,
        }
    }

    fn apply_scalar_params(&mut self, p: &ScalarParams) {
        self.master_enabled = p.master_enabled;
        self.eq_mode = p.eq_mode;
        self.target_master_gain = p.target_master_gain;
        self.spatial_setting = p.spatial_setting;
        self.target_balance_l = p.target_balance_l;
        self.target_balance_r = p.target_balance_r;
        self.test_config = p.test_config;

        self.spatial.mode = p.spatial_mode;
        self.spatial.intensity = p.spatial_intensity;
        self.spatial.in_ear = p.in_ear;
        self.spatial.room_size = p.room_size;
        self.spatial.speaker_gains_lin = p.speaker_gains_lin;

        self.hp_tuning.in_ear = p.in_ear;
        self.loudness.enabled = p.loudness_boost;
        self.dialogue.enabled = p.dialogue_enhancer;
        self.leveler.enabled = p.volume_leveler;
        self.night.enabled = p.night_mode;

        self.eq10.apply_snapshot(&p.eq10);
        self.peq.apply_snapshot(&p.peq);
    }

    /// Sincroniza parametros y bancos SOFA en el hilo RT sin bloqueos ni asignaciones.
    pub fn poll_rt_updates(
        &mut self,
        shared: &SharedDspState,
        rx: &mut rtrb::Consumer<RtUpdate>,
        recycle_tx: &mut rtrb::Producer<Box<SofaBank>>,
    ) {
        shared.report_meter(self.block_peak, self.block_clipped);
        self.block_peak = 0.0;
        self.block_clipped = false;

        if recycle_tx.slots() > 0
            && let Some(done) = self.spatial.take_recycled_bank()
        {
            let _ = recycle_tx.push(done);
        }

        while let Ok(msg) = rx.pop() {
            match msg {
                RtUpdate::Params(p) => self.apply_scalar_params(&p),
                RtUpdate::SofaBank(bank) => {
                    if let Some(old) = self.spatial.install_sofa_bank(bank) {
                        let _ = recycle_tx.push(old);
                    }
                }
            }
        }

        shared.set_sofa_loaded(self.spatial.is_sofa_loaded());
    }

    #[inline]
    pub fn process_frame(&mut self, incoming: &[f32; 8]) -> (f32, f32) {
        let ch = if self.test_config.target != TestTarget::Off {
            self.test_gen.next_frame(&self.test_config).unwrap_or(*incoming)
        } else {
            *incoming
        };

        self.current_master_gain += (self.target_master_gain - self.current_master_gain) * 0.002;
        self.current_balance_l += (self.target_balance_l - self.current_balance_l) * 0.002;
        self.current_balance_r += (self.target_balance_r - self.current_balance_r) * 0.002;

        if !self.master_enabled {
            let (dl, dr) = downmix_71_to_stereo(&ch);
            let l = dl * self.current_master_gain * self.current_balance_l;
            let r = dr * self.current_master_gain * self.current_balance_r;
            let pk = l.abs().max(r.abs());
            if pk > self.block_peak { self.block_peak = pk; }
            if pk >= 0.995 { self.block_clipped = true; }
            return self.limiter.process_stereo(l, r);
        }

        let (l, r) = match self.spatial_setting {
            SpatialSetting::Speakers => {
                self.speakers.process_speakers(&ch, self.spatial.intensity, self.dialogue.enabled)
            }
            SpatialSetting::Monitor => {
                self.speakers.process_monitor(&ch, self.spatial.intensity, self.dialogue.enabled)
            }
            _ => {
                let (sl, sr) = self.spatial.process_frame_71(&ch);
                self.hp_tuning.process_stereo(sl, sr)
            }
        };
        let (l, r) = self.loudness.process_stereo(l, r);
        let (l, r) = self.dialogue.process_stereo(l, r);
        let (l, r) = self.leveler.process_stereo(l, r);
        let (l, r) = self.night.process_stereo(l, r);
        let (l, r) = match self.eq_mode {
            EqMode::Graphic10 => self.eq10.process_stereo(l, r),
            EqMode::Parametric => self.peq.process_stereo(l, r),
        };
        let (l, r) = (
            l * self.current_master_gain * self.current_balance_l,
            r * self.current_master_gain * self.current_balance_r,
        );
        let pk = l.abs().max(r.abs());
        if pk > self.block_peak { self.block_peak = pk; }
        if pk >= 0.995 { self.block_clipped = true; }
        self.limiter.process_stereo(l, r)
    }
}

#[cfg(test)]
mod v101_chain_tests {
    use super::*;

    #[test]
    fn bypass_maestro_limita_downmix_71() {
        let mut chain = DspChain::new(48000.0);
        chain.master_enabled = false;
        let hot_71 = [1.0_f32; 8];
        let mut max_out = 0.0_f32;
        for _ in 0..128 {
            let (l, r) = chain.process_frame(&hot_71);
            max_out = max_out.max(l.abs()).max(r.abs());
        }
        assert!(max_out <= 1.0, "Downmix con DSP apagado saturo: {}", max_out);
    }
}

#[cfg(test)]
mod v11_rt_control_tests {
    use super::*;

    #[test]
    fn hilo_control_entrega_parametros_y_sofa_sin_bloqueos() {
        let shared = Arc::new(SharedDspState::new(DspSettings::default()));
        let (mut worker, mut rx, mut recycle_tx) = ControlWorker::spawn(48_000.0, shared.clone());
        let mut chain = DspChain::new_rt(48_000.0);

        for _ in 0..500 {
            chain.poll_rt_updates(&shared, &mut rx, &mut recycle_tx);
            if shared.is_sofa_loaded() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(
            shared.is_sofa_loaded(),
            "El hilo de control debe cargar el SOFA inicial (path={:?})",
            resolve_sofa_path_str(&DspSettings::default().sofa_path)
        );

        shared.update(|s| {
            s.master_volume_db = -6.0;
            s.eq_bands[5] = 4.5;
        });

        for _ in 0..200 {
            chain.poll_rt_updates(&shared, &mut rx, &mut recycle_tx);
            if (chain.target_master_gain - db_to_linear(-6.0)).abs() < 1e-3 {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }

        assert!(
            (chain.target_master_gain - db_to_linear(-6.0)).abs() < 1e-3,
            "No se recibio el nuevo volumen por canal lock-free"
        );
        worker.stop();
    }
}
