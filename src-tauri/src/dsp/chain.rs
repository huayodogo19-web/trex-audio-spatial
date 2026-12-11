use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use super::biquad::{EqFilterType, Equalizer10Band, ParametricBand, ParametricEqualizer};
use super::dynamics::{
    db_to_linear, DialogueEnhancer, HeadphoneTuning, LoudnessBoost, StereoLimiter, VolumeLeveler,
};
use super::spatial::{downmix_71_to_stereo, SpatialEngine, SpatialMode, DEFAULT_ANGLES_71, DEFAULT_SOFA_PATH};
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
}

impl From<SpatialSetting> for SpatialMode {
    fn from(s: SpatialSetting) -> Self {
        match s {
            SpatialSetting::Bypass => SpatialMode::Bypass,
            SpatialSetting::Stereo21 => SpatialMode::Stereo21,
            SpatialSetting::Surround51 => SpatialMode::Surround51,
            SpatialSetting::Surround71 => SpatialMode::Surround71,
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
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            active: DspSettings::default(),
            saved_profiles: Vec::new(),
            theme: ThemeSettings::default(),
            language: default_language(),
            autostart: false,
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

use std::sync::atomic::{AtomicBool, AtomicU32};

pub struct SharedDspState {
    settings: Mutex<DspSettings>,
    version: AtomicU64,
    meter_peak_bits: AtomicU32,
    meter_clipped: AtomicBool,
    sofa_loaded: AtomicBool,
}

impl SharedDspState {
    pub fn new(initial: DspSettings) -> Self {
        Self {
            settings: Mutex::new(initial),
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
        guard.clone()
    }

    pub fn get(&self) -> DspSettings {
        self.settings.lock().unwrap().clone()
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    pub fn try_get(&self) -> Option<DspSettings> {
        self.settings.try_lock().ok().map(|g| g.clone())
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

pub struct DspChain {
    master_enabled: bool,
    eq_mode: EqMode,
    target_master_gain: f32,
    current_master_gain: f32,
    test_config: TestConfig,
    test_gen: TestGenerator,
    spatial: SpatialEngine,
    hp_tuning: HeadphoneTuning,
    loudness: LoudnessBoost,
    dialogue: DialogueEnhancer,
    leveler: VolumeLeveler,
    eq10: Equalizer10Band,
    peq: ParametricEqualizer,
    limiter: StereoLimiter,
    synced_version: u64,
    block_peak: f32,
    block_clipped: bool,
}

impl DspChain {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            master_enabled: true,
            eq_mode: EqMode::Graphic10,
            target_master_gain: 1.0,
            current_master_gain: 1.0,
            test_config: TestConfig::default(),
            test_gen: TestGenerator::new(sample_rate),
            spatial: SpatialEngine::new(sample_rate, DEFAULT_SOFA_PATH),
            hp_tuning: HeadphoneTuning::new(sample_rate),
            loudness: LoudnessBoost::new(sample_rate),
            dialogue: DialogueEnhancer::new(sample_rate),
            leveler: VolumeLeveler::new(sample_rate),
            eq10: Equalizer10Band::new(sample_rate),
            peq: ParametricEqualizer::new(sample_rate),
            limiter: StereoLimiter::new(sample_rate),
            synced_version: 0,
            block_peak: 0.0,
            block_clipped: false,
        }
    }

    pub fn sync_if_needed(&mut self, shared: &SharedDspState) {
        shared.report_meter(self.block_peak, self.block_clipped);
        shared.set_sofa_loaded(self.spatial.is_sofa_loaded());
        self.block_peak = 0.0;
        self.block_clipped = false;
        let ver = shared.version();
        if ver == self.synced_version { return; }
        if let Some(cfg) = shared.try_get() {
            let is_in_ear = cfg.headphone_type == HeadphoneType::InEar;
            self.master_enabled = cfg.master_enabled;
            self.eq_mode = cfg.eq_mode;
            self.target_master_gain = db_to_linear(cfg.master_volume_db.clamp(-36.0, 6.0));
            self.test_config = cfg.test_config;

            self.spatial.mode = cfg.spatial.into();
            self.spatial.intensity = cfg.spatial_intensity.clamp(0.0, 1.0);
            self.spatial.in_ear = is_in_ear;
            self.spatial.room_size = cfg.room_size.clamp(0.0, 1.0);
            self.spatial.set_speaker_gains_db(&cfg.speaker_gains_db);
            self.spatial.reconfigure_if_needed(&cfg.sofa_path, &cfg.speaker_angles);

            self.hp_tuning.in_ear = is_in_ear;
            self.loudness.enabled = cfg.loudness_boost;
            self.dialogue.enabled = cfg.dialogue_enhancer;
            self.leveler.enabled = cfg.volume_leveler;

            self.eq10.enabled = cfg.eq_enabled;
            self.eq10.auto_preamp = cfg.auto_preamp;
            self.eq10.set_all_bands(cfg.eq_bands);

            self.peq.enabled = cfg.eq_enabled;
            self.peq.auto_preamp = cfg.auto_preamp;
            self.peq.set_bands(&cfg.parametric_bands);

            self.synced_version = ver;
        }
    }

    #[inline]
    pub fn process_frame(&mut self, incoming: &[f32; 8]) -> (f32, f32) {
        let ch = if self.test_config.target != TestTarget::Off {
            self.test_gen.next_frame(&self.test_config).unwrap_or(*incoming)
        } else {
            *incoming
        };

        self.current_master_gain += (self.target_master_gain - self.current_master_gain) * 0.002;

        if !self.master_enabled {
            let (dl, dr) = downmix_71_to_stereo(&ch);
            let l = dl * self.current_master_gain;
            let r = dr * self.current_master_gain;
            let pk = l.abs().max(r.abs());
            if pk > self.block_peak { self.block_peak = pk; }
            if pk >= 0.995 { self.block_clipped = true; }
            return self.limiter.process_stereo(l, r);
        }

        let (l, r) = self.spatial.process_frame_71(&ch);
        let (l, r) = self.hp_tuning.process_stereo(l, r);
        let (l, r) = self.loudness.process_stereo(l, r);
        let (l, r) = self.dialogue.process_stereo(l, r);
        let (l, r) = self.leveler.process_stereo(l, r);
        let (l, r) = match self.eq_mode {
            EqMode::Graphic10 => self.eq10.process_stereo(l, r),
            EqMode::Parametric => self.peq.process_stereo(l, r),
        };
        let (l, r) = (l * self.current_master_gain, r * self.current_master_gain);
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
