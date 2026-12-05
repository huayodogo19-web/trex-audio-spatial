> **Languages / Idiomas:** **English** | [Español](README.es.md)
> *This project (interface and documentation) is available in both English and Spanish.*

# T-Rex Audio Spatial

Real-time spatial audio processor and DSP engine for Linux on **PipeWire**, built with **Rust + Tauri v2** and a modular **ES Modules** frontend.

## Key Features
- Multichannel spatial virtualization (7.1, 5.1, 2.1, and 2.0 bypass) with `.sofa` HRTF file support.
- 10-band graphic equalizer and parametric equalizer (PEQ) with **AutoEQ** (`.txt`) profile import.
- Auto-Preamp, dynamics control, 360-degree channel tests, and customizable presets.
- MPRIS media controller, CAVA visualizer, Waybar mini-window, and dynamic themes (EN/ES).

## System Requirements

**T-Rex Audio Spatial** includes transparency, dynamic themes, media controls, and a real-time audio visualizer (CAVA), so it benefits from hardware graphics acceleration in addition to the DSP engine.

| Component | Minimum | Recommended |
|---|---|---|
| **Operating System** | 64-bit Linux with **PipeWire** (`pipewire-pulse`) | Modern distro (Arch/CachyOS, Fedora, Debian/Ubuntu) on Wayland or X11 |
| **Processor (CPU)** | Dual-core x86_64 (2.0 GHz+) | Quad-core or higher (Core i3/i5, Ryzen 3+) |
| **RAM** | 4 GB | 8 GB or more |
| **Graphics** | Hardware acceleration compatible with WebKitGTK | Modern integrated or dedicated GPU with a smooth compositor |
| **System Tools** | `pipewire`, `wireplumber`, `pactl`, `wpctl`, `xdg-open` | + `playerctl`, `cava`, and `curl` (for media controls and visualizer) |

> **Does your machine fall below these requirements or do you prefer a lighter interface?**
> Use [**Carnotaurus Audio**](https://github.com/huayodogo19-web/carnotaurus-audio): it keeps the same PipeWire spatial DSP engine with a solid interface, no CAVA visualizer, and minimal GPU overhead. Recommended for modest hardware (low-power CPU or 4 GB RAM) or a distraction-free workflow.

## Screenshots

### General View (Presets, 2.1 Spatial Mode, Dynamics Enhancements, and 10-Band Equalizer)
![T-Rex Audio Spatial - General View](docs/screenshots/261205_14h47m15s_screenshot.png)

### 360° Tests (7.1 Surround Radar and Built-In Test Signal Generator)
![T-Rex Audio Spatial - 360 Tests](docs/screenshots/261205_14h49m41s_screenshot.png)

### Settings and Themes (Autostart, Interface Language, and Preset Styles)
![T-Rex Audio Spatial - Settings and Themes](docs/screenshots/261205_14h50m05s_screenshot.png)

## Modular Architecture
- `src-tauri/src/`: Rust backend split into 7 modules (`state`, `ipc`, `autostart`, `media`, `outputs`, `visualizer`, `commands`) + `dsp/` engine and `pw_node.rs` node.
- `src/js/`: 10 native ES modules with no bundler.
- `src/styles/`: 8 CSS stylesheets separated by view.

## Local Build (Linux)
```bash
npm install
npm run tauri dev      # Development
npm run tauri build    # Release package
```

## Security and Privacy
- **100% local DSP processing.** Includes zero API keys, zero AI tokens, and zero telemetry.
- Strict validation of subprocesses (`curl`, `playerctl`, `pactl`), `.sofa` paths, and minimal Tauri capabilities (`core:default`).
- See [SECURITY.md](SECURITY.md) for the security policy and `SHA256SUMS.txt` verification.

## Disclaimer and License
Excessive equalization and gain can damage headphones or hearing; keep Auto-Preamp protections enabled and review [DISCLAIMER.md](DISCLAIMER.md).

Distributed under the **MIT** License ([LICENSE](LICENSE)) — provided `AS IS`, without warranty.

## Support the Project
If you find this software useful and want to support independent development, you can buy me a coffee on Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Donations are strictly voluntary and do not constitute a commercial purchase, guaranteed support, or additional warranty (see [DISCLAIMER.md](DISCLAIMER.md)).

## DSP Family and Official Downloads

| Project | Platform | Focus | Release |
|---|---|---|---|
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Full edition: transparency, dynamic themes, media controls, and CAVA | [v1.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v1.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) | Lightweight: solid interface, low resource usage, no CAVA | [v1.0.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.0.0) |
| **Raptor Spatial Audio** | Android | 100% offline, no `INTERNET` permission, `allowBackup=false` | [v1.0.0-snapshot.2](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0-snapshot.2) |

### Verify Integrity (`SHA256SUMS.txt`)

Download your package and `SHA256SUMS.txt` from **Releases** and verify before installing:

```bash
sha256sum -c SHA256SUMS.txt
```

### Linux Installation

- **Arch / CachyOS / EndeavourOS (`.pkg.tar.zst`):** `sudo pacman -U trex-audio-spatial-1.0.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./trex-audio-spatial_1.0.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./trex-audio-spatial-1.0.0-1.x86_64.rpm`
