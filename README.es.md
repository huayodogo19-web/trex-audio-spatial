> **Languages / Idiomas:** [English](README.md) | **Español**
> *Este proyecto (interfaz y documentación) está disponible en inglés y español.*

# T-Rex Audio Spatial

Procesador de audio espacial en tiempo real y motor DSP libre de bloqueos para Linux sobre **PipeWire**, construido con **Rust + Tauri v2** y frontend modular en **ES Modules**.

## Novedades y Funciones Clave (v2.0.0)
- **Motor RT lock-free (`rtrb`):** hilo de audio sin bloqueos con carga de bancos HRTF `.sofa` en caliente.
- **6 Modos Espaciales y de Salida:** 7.1, 5.1, 2.1, **Bocinas (cancelación de diafonía RACE/XTC)**, **Monitor** y Directo (2.0 bypass).
- **Dinámica y Balance:** **Modo Noche** (compresión O(1) de picos), Loudness, Realce de Diálogos, Nivelador de Volumen, Auto-Preamp y **Balance L / R** (-6 dB a +6 dB).
- **Ecualización:** ecualizador gráfico de 10 bandas y paramétrico (PEQ) con importación de perfiles **AutoEQ** (`.txt`).
- **Integración nativa con PipeWire:** **Auto-Bypass pasivo en llamadas** (0% CPU en reposo vía `pactl subscribe` para Discord, Zoom, Teams y Meet), selector de **Quantum PipeWire** (`256 / 512 / 1024` frames) y pruebas 360°.
- **Suite completa de escritorio:** control multimedia MPRIS, visualizador CAVA, mini-ventana para Waybar, verificador opcional de actualizaciones y temas dinámicos (ES/EN).

## Requisitos del Sistema

**T-Rex Audio Spatial** está diseñado exclusivamente para **Linux / PipeWire** e incluye transparencias, temas dinámicos, controles multimedia y visualizador CAVA en tiempo real.

| Componente | Mínimo | Recomendado |
|---|---|---|
| **Sistema Operativo** | Linux 64-bit con **PipeWire** (`pipewire-pulse`) | Distro moderna (Arch/CachyOS, Fedora, Debian/Ubuntu) en Wayland o X11 |
| **Procesador (CPU)** | Dual-core x86_64 (2.0 GHz+) | Quad-core o superior (Core i3/i5, Ryzen 3+) |
| **RAM** | 4 GB | 8 GB o más |
| **Gráficos** | Aceleración por hardware compatible con WebKitGTK | GPU integrada o dedicada moderna con compositor fluido |
| **Herramientas del Sistema** | `pipewire`, `wireplumber`, `pactl`, `wpctl`, `xdg-open` | + `playerctl`, `cava` y `curl` (para controles multimedia y visualizador) |

> **¿Buscas una versión más ligera para hardware modesto o un ejecutable portable para Windows?**
> Usa [**Carnotaurus Audio**](https://github.com/huayodogo19-web/carnotaurus-audio): mantiene el motor DSP de PipeWire con interfaz sólida sin CAVA e incluye una vista previa `.exe` portable para Windows.

## Capturas de Pantalla

### Vista General (Perfiles, Modos Espaciales, Mejoras Dinámicas y Ecualizador de 10 Bandas)
![T-Rex Audio Spatial - Vista General](docs/screenshots/261205_14h47m15s_screenshot.png)

### Pruebas 360° (Radar Surround 7.1 y Generador de Señales Integrado)
![T-Rex Audio Spatial - Pruebas 360](docs/screenshots/261205_14h49m41s_screenshot.png)

### Configuración y Temas (Autoinicio, Auto-Bypass de Llamadas, Quantum, Idioma y Estilos)
![T-Rex Audio Spatial - Configuración y Temas](docs/screenshots/261205_14h50m05s_screenshot.png)

## Arquitectura Modular
- `src-tauri/src/`: backend Rust (`state`, `ipc`, `autostart`, `media`, `outputs`, `visualizer`, `updates`, `commands`), motor `dsp/` lock-free (`spatial`, `speakers`, `dynamics`, `biquad`, `chain`) y `pw_node.rs`.
- `src/js/`: módulos ES nativos sin bundler.
- `src/styles/`: 8 hojas CSS separadas por vista.

## Compilación Local (Linux)
```bash
npm ci
npm run tauri dev      # Desarrollo
npm run tauri build    # Paquete Release
```

## Seguridad y Privacidad
- **Procesamiento DSP 100% local.** Cero llaves de API, cero tokens y cero telemetría.
- Validación estricta de subprocesos (`curl`, `playerctl`, `pactl`), rutas `.sofa` y permisos mínimos de Tauri (`core:default`).
- Consulta [SECURITY.md](SECURITY.md) para la política de seguridad y verificación con `SHA256SUMS.txt`.

## Aviso Legal y Licencia
Una ecualización o ganancia excesiva puede dañar audífonos o la audición; mantén activo Auto-Preamp y revisa [DISCLAIMER.md](DISCLAIMER.md).

Distribuido bajo licencia **MIT** ([LICENSE](LICENSE)) — entregado `AS IS`, sin garantía.

## Apoya el Proyecto
Si este software te resulta útil y quieres apoyar su desarrollo independiente, puedes invitarme un café en Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Las donaciones son estrictamente voluntarias y no constituyen compra comercial, soporte garantizado ni garantía adicional (ver [DISCLAIMER.md](DISCLAIMER.md)).

## Familia DSP y Descargas Oficiales

| Proyecto | Plataforma | Enfoque | Release |
|---|---|---|---|
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Edición completa: DSP lock-free `rtrb`, XTC/Monitor, Modo Noche, temas dinámicos, media y CAVA | [v2.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v2.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) + Windows Portable | Edición ligera: interfaz sólida, bajo consumo, sin CAVA + `.exe` portable para Windows | [v1.2.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.2.0) |
| **Raptor Spatial Audio** | Android | EQ del sistema, dinámica multibanda y AutoEQ (`DynamicsProcessing`, 100% offline, sin permiso `INTERNET`) | [v1.0.0](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0) |

### Verificar Integridad (`SHA256SUMS.txt`)

Descarga tu paquete junto con `SHA256SUMS.txt` desde **Releases** y verifica antes de instalar:

```bash
sha256sum -c SHA256SUMS.txt
```

### Instalación en Linux

- **Arch / CachyOS / EndeavourOS (`PKGBUILD` / `.pkg.tar.zst`):** `sudo pacman -U trex-audio-spatial-2.0.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./trex-audio-spatial_2.0.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./trex-audio-spatial-2.0.0-1.x86_64.rpm`
