# T-Rex Audio Spatial

Procesador de audio espacial y DSP en tiempo real para Linux sobre **PipeWire**, construido con **Rust + Tauri v2** y frontend modular en **ES Modules**.

## Caracteristicas principales
- Virtualizacion espacial multicanal (7.1, 5.1, 2.1 y bypass 2.0) con soporte de rutas `.sofa`.
- Ecualizador grafico de 10 bandas y ecualizador parametrico (PEQ) con importacion de perfiles **AutoEQ** (`.txt`).
- Auto-Preamp, control de dinamica, pruebas de canales 360 grados y perfiles personalizables.
- Gestor multimedia MPRIS, visualizador CAVA, mini-ventana para Waybar y temas dinamicos (ES/EN).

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
