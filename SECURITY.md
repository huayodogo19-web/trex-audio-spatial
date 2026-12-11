# Security Policy — T-Rex Audio Spatial

## Supported Versions
Only the latest stable release (`v1.0.x`) receives security updates.

## Architecture & Privacy
- T-Rex Audio Spatial (Linux / PipeWire) is strictly offline-first: all DSP audio processing runs locally with zero telemetry and no background network connections.
- Official builds do not embed API keys, telemetry tokens, or remote credentials.
- Never commit `.env` files, private keys, or signing credentials to this repository.

## Official Releases & Verification
- Download official Linux packages (`.deb`, `.rpm`, or Arch packages) exclusively from GitHub Releases, or build directly from source.
- Verify downloaded packages against the published `SHA256SUMS.txt` file when provided.
- Modified or repacked third-party builds are not supported.

## Reporting a Vulnerability
If you discover a security issue (for example in local Unix socket handling under `XDG_RUNTIME_DIR`, external command execution, or profile/SOFA file parsing), please report it privately via GitHub Security Advisories or contact the maintainer before public disclosure.
