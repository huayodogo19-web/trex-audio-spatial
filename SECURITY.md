# Security Policy - T-Rex Audio Spatial

## Architecture & Zero-Token Policy
- T-Rex Audio Spatial (Linux / PipeWire) runs 100% locally for DSP audio processing.
- Official builds do NOT embed API keys, AI tokens, telemetry keys, or remote credentials.
- Never commit `.env`, signing keys (`.jks`, `.keystore`, `.pem`), or `keystore.properties` to this repository.

## Official Releases & Verification
- Download prebuilt binaries (`.deb`, `.AppImage`, `.apk`) exclusively from official GitHub Releases.
- Verify release files against the published `SHA256SUMS.txt` checksum before installing.
- Modified or repacked third-party builds are not supported.

## Reporting a Vulnerability
If you discover a security issue (command injection, unsafe file parsing, privilege escalation, or build-integrity issue), please report it privately via GitHub Security Advisories or contact the maintainer before public disclosure.
