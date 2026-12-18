> **Languages / Idiomas:** **English** | [Español](README.es.md)
> *This project (interface and documentation) is available in both English and Spanish.*

# T-Rex Audio Spatial

Real-time spatial audio processor and lock-free DSP engine for Linux on **PipeWire**, built with **Rust + Tauri v2** and a modular **ES Modules** frontend.

## Key Features (v2.0.0)
- **Lock-free real-time engine (`rtrb`):** zero-lock audio thread with hot-swappable `.sofa` HRTF banks.
- **6 Spatial & Output Modes:** 7.1, 5.1, 2.1, **Speakers (RACE/XTC crosstalk cancellation)**, **Monitor**, and Direct (2.0 bypass).
- **Dynamics & Balance:** **Night Mode** (O(1) peak compression), Loudness, Dialogue Enhancer, Volume Leveler, Auto-Preamp, and **L/R Balance** (-6 dB to +6 dB).
- **Equalization:** 10-band graphic EQ and parametric EQ (PEQ) with **AutoEQ** (`.txt`) profile import.
- **PipeWire System Integration:** **Passive Call Auto-Bypass** (0% idle CPU via `pactl subscribe` for Discord, Zoom, Teams, Meet), selectable **PipeWire Quantum** (`256 / 512 / 1024` frames), and 360-degree channel tests.
- **Full Desktop Suite:** MPRIS media controller, CAVA visualizer, Waybar mini-window, optional update checker, and dynamic themes (EN/ES).

## System Requirements

**T-Rex Audio Spatial** is built exclusively for **Linux / PipeWire** and includes transparency, dynamic themes, media controls, and a real-time CAVA audio visualizer.

| Component | Minimum | Recommended |
|---|---|---|
| **Operating System** | 64-bit Linux with **PipeWire** (`pipewire-pulse`) | Modern distro (Arch/CachyOS, Fedora, Debian/Ubuntu) on Wayland or X11 |
| **Processor (CPU)** | Dual-core x86_64 (2.0 GHz+) | Quad-core or higher (Core i3/i5, Ryzen 3+) |
| **RAM** | 4 GB | 8 GB or more |
| **Graphics** | Hardware acceleration compatible with WebKitGTK | Modern integrated or dedicated GPU with a smooth compositor |
| **System Tools** | `pipewire`, `wireplumber`, `pactl`, `wpctl`, `xdg-open` | + `playerctl`, `cava`, and `curl` (for media controls and visualizer) |

> **Want a lighter interface for modest hardware or a Windows portable build?**
> Use [**Carnotaurus Audio**](https://github.com/huayodogo19-web/carnotaurus-audio): same core PipeWire DSP features with a solid UI, zero CAVA overhead, and a lightweight portable `.exe` preview for Windows.

## Screenshots

### General View (Presets, Spatial Modes, Dynamics Enhancements, and 10-Band Equalizer)
![T-Rex Audio Spatial - General View](docs/screenshots/261205_14h47m15s_screenshot.png)

### 360° Tests (7.1 Surround Radar and Built-In Test Signal Generator)
![T-Rex Audio Spatial - 360 Tests](docs/screenshots/261205_14h49m41s_screenshot.png)

### Settings and Themes (Autostart, Call Auto-Bypass, Quantum, Language, and Styles)
![T-Rex Audio Spatial - Settings and Themes](docs/screenshots/261205_14h50m05s_screenshot.png)

## Modular Architecture
- `src-tauri/src/`: Rust backend (`state`, `ipc`, `autostart`, `media`, `outputs`, `visualizer`, `updates`, `commands`), lock-free `dsp/` engine (`spatial`, `speakers`, `dynamics`, `biquad`, `chain`), and `pw_node.rs`.
- `src/js/`: Native ES modules with no bundler.
- `src/styles/`: 8 CSS stylesheets separated by view.

## Local Build (Linux)
```bash
npm ci
npm run tauri dev      # Development
npm run tauri build    # Release package
```

## Security and Privacy
- **100% local DSP processing.** Zero API keys, zero AI tokens, and zero telemetry.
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
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Full edition: lock-free `rtrb` DSP, XTC/Monitor, Night Mode, dynamic themes, media controls, and CAVA | [v2.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v2.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) + Windows Portable | Lightweight: solid UI, low resource usage, no CAVA, plus portable `.exe` preview for Windows | [v1.2.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.2.0) |
| **Raptor Spatial Audio** | Android | System EQ, multiband dynamics & AutoEQ (`DynamicsProcessing`, 100% offline, no `INTERNET` permission) | [v1.0.0](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0) |

### Verify Integrity (`SHA256SUMS.txt`)

Download your package and `SHA256SUMS.txt` from **Releases** and verify before installing:

```bash
sha256sum -c SHA256SUMS.txt
```

### Linux Installation

- **Arch / CachyOS / EndeavourOS (`PKGBUILD` / `.pkg.tar.zst`):** `sudo pacman -U trex-audio-spatial-2.0.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./trex-audio-spatial_2.0.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./trex-audio-spatial-2.0.0-1.x86_64.rpm`
