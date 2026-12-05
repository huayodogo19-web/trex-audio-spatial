> **Idiomas / Languages:** [English](README.md) | **Español**
> *Este proyecto (interfaz y documentacion) esta disponible en ingles y español.*

# T-Rex Audio Spatial

Procesador de audio espacial y DSP en tiempo real para Linux sobre **PipeWire**, construido con **Rust + Tauri v2** y frontend modular en **ES Modules**.

## Caracteristicas principales
- Virtualizacion espacial multicanal (7.1, 5.1, 2.1 y bypass 2.0) con soporte de rutas `.sofa`.
- Ecualizador grafico de 10 bandas y ecualizador parametrico (PEQ) con importacion de perfiles **AutoEQ** (`.txt`).
- Auto-Preamp, control de dinamica, pruebas de canales 360 grados y perfiles personalizables.
- Gestor multimedia MPRIS, visualizador CAVA, mini-ventana para Waybar y temas dinamicos (ES/EN).

## Requisitos del sistema

**T-Rex Audio Spatial** incluye transparencia, temas dinamicos, gestor multimedia y visualizador en tiempo real (CAVA), por lo que requiere buena aceleracion grafica ademas del motor DSP.

| Componente | Minimo | Recomendado |
|---|---|---|
| **Sistema operativo** | Linux 64-bit con **PipeWire** (`pipewire-pulse`) | Distro moderna (Arch/CachyOS, Fedora, Debian/Ubuntu) en Wayland o X11 |
| **Procesador (CPU)** | Doble nucleo x86_64 (2.0 GHz+) | 4 nucleos o superior (Core i3/i5, Ryzen 3+) |
| **Memoria RAM** | 4 GB | 8 GB o mas |
| **Graficos** | Aceleracion grafica compatible con WebKitGTK | GPU integrada moderna o dedicada con compositor fluido |
| **Herramientas del sistema** | `pipewire`, `wireplumber`, `pactl`, `wpctl`, `xdg-open` | + `playerctl`, `cava` y `curl` (para multimedia y visualizador) |

> **¿Tu equipo no cumple estos requisitos o prefieres una interfaz mas ligera?**
> Usa [**Carnotaurus Audio**](https://github.com/huayodogo19-web/carnotaurus-audio): mantiene el mismo motor DSP espacial sobre PipeWire, pero con interfaz solida, sin visualizador CAVA ni sobrecarga grafica. Es la opcion recomendada para equipos modestos (CPU de bajo consumo o 4 GB de RAM) o si buscas una experiencia directa sin efectos visuales.

## Capturas de pantalla

### Vista General (Presets, Modo Espacial 2.1, Mejoras Dinamicas y Ecualizador de 10 Bandas)
![T-Rex Audio Spatial - Vista General](docs/screenshots/261205_14h47m15s_screenshot.png)

### Pruebas 360° (Radar Envolvente 7.1 y Generador Interno de Pruebas)
![T-Rex Audio Spatial - Pruebas 360](docs/screenshots/261205_14h49m41s_screenshot.png)

### Configuracion y Temas (Inicio Automatico, Idioma y Estilos Predefinidos)
![T-Rex Audio Spatial - Configuracion y Temas](docs/screenshots/261205_14h50m05s_screenshot.png)

## Arquitectura modular
- `src-tauri/src/`: backend Rust en 7 modulos (`state`, `ipc`, `autostart`, `media`, `outputs`, `visualizer`, `commands`) + motor `dsp/` y nodo `pw_node.rs`.
- `src/js/`: 10 modulos ES nativos sin bundler.
- `src/styles/`: 8 hojas CSS separadas por vista.

## Compilacion local (Linux)
```bash
npm install
npm run tauri dev      # Desarrollo
npm run tauri build    # Paquete release
```

## Seguridad y privacidad
- Procesamiento DSP **100% local**. No incluye API keys, tokens de IA ni telemetria.
- Validacion estricta de subprocesos (`curl`, `playerctl`, `pactl`), rutas `.sofa` y permisos minimos de Tauri (`core:default`).
- Consulta [SECURITY.md](SECURITY.md) para politica de reportes y verificacion `SHA256SUMS.txt`.

## Descargo de responsabilidad y licencia
El uso de ecualizacion y ganancia excesiva puede danar audifonos o audicion; manten activas las protecciones de Auto-Preamp y revisa [DISCLAIMER.md](DISCLAIMER.md).

Distribuido bajo licencia **MIT** ([LICENSE](LICENSE)) - tal cual (`AS IS`), sin garantias.

## Apoyar el proyecto
Si este software te resulta util y quieres apoyar su desarrollo independiente, puedes invitar un cafe en Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Las donaciones son estrictamente voluntarias y no constituyen una compra comercial, soporte garantizado ni garantia adicional (ver [DISCLAIMER.md](DISCLAIMER.md)).

## Familia DSP y descarga oficial

| Proyecto | Plataforma | Enfoque | Release |
|---|---|---|---|
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Completo: transparencia, temas dinamicos, multimedia y CAVA | [v1.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v1.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) | Ligero: interfaz solida, bajo consumo, sin CAVA | [v1.0.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.0.0) |
| **Raptor Spatial Audio** | Android | 100% offline, sin permiso `INTERNET`, `allowBackup=false` | [v1.0.0-snapshot.2](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0-snapshot.2) |

### Verificar integridad (`SHA256SUMS.txt`)

Descarga tu paquete y `SHA256SUMS.txt` desde **Releases** y verifica antes de instalar:

```bash
sha256sum -c SHA256SUMS.txt
```

### Instalacion en Linux

- **Arch / CachyOS / EndeavourOS (`.pkg.tar.zst`):** `sudo pacman -U trex-audio-spatial-1.0.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./trex-audio-spatial_1.0.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./trex-audio-spatial-1.0.0-1.x86_64.rpm`
