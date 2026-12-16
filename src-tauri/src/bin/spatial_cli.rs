use std::io::{self, Write};
use std::sync::Arc;

use tauri_app_lib::dsp::chain::{
    DspSettings, HeadphoneType, Profile, SharedDspState, SpatialSetting,
};
use tauri_app_lib::pw_node::AudioEngineHandle;

fn main() {
    let shared = Arc::new(SharedDspState::new(DspSettings::for_profile(Profile::Music)));
    let mut engine = AudioEngineHandle::start(shared.clone());

    println!("=== Spatial Audio v2 ACTIVO ===");
    println!("Comandos: game | movie | music | voice | 71 | 51 | 21 | speakers | monitor | bypass | night-on | night-off | diadema | inear | off | on | quit");

    let stdin = io::stdin();
    let mut line = String::new();
    loop {
        print!("spatial> ");
        let _ = io::stdout().flush();
        line.clear();
        if stdin.read_line(&mut line).is_err() { break; }
        match line.trim() {
            "game" => { shared.update(|s| *s = DspSettings::for_profile(Profile::Game)); println!("Perfil: JUEGO (7.1)"); }
            "movie" => { shared.update(|s| *s = DspSettings::for_profile(Profile::Movie)); println!("Perfil: PELICULA (5.1)"); }
            "music" => { shared.update(|s| *s = DspSettings::for_profile(Profile::Music)); println!("Perfil: MUSICA (2.1)"); }
            "voice" => { shared.update(|s| *s = DspSettings::for_profile(Profile::Voice)); println!("Perfil: VOZ"); }
            "71" => { shared.update(|s| s.spatial = SpatialSetting::Surround71); println!("Modo: 7.1"); }
            "51" => { shared.update(|s| s.spatial = SpatialSetting::Surround51); println!("Modo: 5.1"); }
            "21" => { shared.update(|s| s.spatial = SpatialSetting::Stereo21); println!("Modo: 2.1"); }
            "speakers" => { shared.update(|s| s.spatial = SpatialSetting::Speakers); println!("Modo: Bocinas (XTC)"); }
            "monitor" => { shared.update(|s| s.spatial = SpatialSetting::Monitor); println!("Modo: Monitor"); }
            "bypass" => { shared.update(|s| s.spatial = SpatialSetting::Bypass); println!("Modo: Directo"); }
            "night-on" => { shared.update(|s| s.night_mode = true); println!("Modo Noche: ON"); }
            "night-off" => { shared.update(|s| s.night_mode = false); println!("Modo Noche: OFF"); }
            "diadema" => { shared.update(|s| s.headphone_type = HeadphoneType::OverEar); println!("Audifonos: Diadema"); }
            "inear" => { shared.update(|s| s.headphone_type = HeadphoneType::InEar); println!("Audifonos: In-Ear"); }
            "off" => { shared.update(|s| s.master_enabled = false); println!("DSP: APAGADO"); }
            "on" => { shared.update(|s| s.master_enabled = true); println!("DSP: ENCENDIDO"); }
            "quit" | "exit" | "q" => break,
            "" => {}
            other => println!("Comando desconocido: {}", other),
        }
    }
    engine.stop();
}
