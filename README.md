# VIctoryUnified

**A performance-focused Xbox Series X|S compatibility layer for Windows, combining the best of VIctory and its community forks.**

[![Latest Release](https://img.shields.io/github/v/release/Keel62155/VIctoryUnified?style=flat-square&color=brightgreen)](https://github.com/Keel62155/VIctoryUnified/releases/latest)
[![GitHub Stars](https://img.shields.io/github/stars/Keel62155/VIctoryUnified?style=flat-square)](https://github.com/Keel62155/VIctoryUnified/stargazers)
[![GitHub Downloads](https://img.shields.io/github/downloads/Keel62155/VIctoryUnified/total?style=flat-square)](https://github.com/Keel62155/VIctoryUnified/releases)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-blue?style=flat-square)](#system-requirements)
[![Language](https://img.shields.io/badge/Language-Rust-orange?style=flat-square)](https://www.rust-lang.org/)

VIctoryUnified is an experimental compatibility layer designed to run Grand Theft Auto VI on Windows using compatible Xbox Series game files supplied by the user.

The project combines performance optimizations, advanced shader translation, improved memory management, NVIDIA DLSS integration and rendering improvements from multiple community projects into a single, accessible package.

Our primary goal is to improve **real gameplay performance, stability and compatibility**, particularly on mid-range gaming PCs.

**[Download](https://github.com/Keel62155/VIctoryUnified/releases/latest) · [Documentation](docs/) · [Report an Issue](https://github.com/Keel62155/VIctoryUnified/issues) · [Build Instructions](BUILD.md)**

---

## What's New in 4.0.0

VIctoryUnified 4.0.0 introduces a redesigned configuration system, functional native DLSS upscaling and important stability improvements.

- Completely redesigned Game Options section.
- Real-time, bidirectional environment variable editor.
- 55 documented configuration variables.
- Custom configuration profiles.
- Configuration importing, exporting and validation.
- Functional native NVIDIA DLSS upscaling.
- Native DLSS without requiring an external PC FSR DLL.
- Automatic built-in upscaler fallback.
- Fixes for FSR-related divide-by-zero crashes.
- Improved mouse capture and input configuration.
- Live runtime logs directly inside the launcher.
- Hidden external console window.
- Copyable runtime messages for troubleshooting.
- Isolated launcher installation support.
- Removal of the legacy F1 settings menu.
- Updated documentation and build instructions.

All game options are now managed directly through the launcher.

---

## Features

### Graphics & Rendering

- Native NVIDIA DLSS Super Resolution through Streamline.
- Native NVIDIA DLSS Frame Generation.
- Multiple DLSS quality modes and model presets.
- Optional DLSS integration through OptiScaler.
- AMD FidelityFX Super Resolution support.
- Built-in game upscaling fallback.
- Xbox Series S and Series X rendering profiles.
- Adjustable internal rendering resolution.
- Configurable lighting and fog.
- Experimental ray tracing.
- Configurable VSync and frame-rate limits.
- Borderless fullscreen support.
- Packed HDR render targets.
- Improved shader translation.

### Performance

- Performance optimizations targeting mid-range hardware.
- Particular focus on NVIDIA GPUs with 8GB of VRAM.
- Asynchronous command submission.
- Multithreaded graphics command translation.
- Optimized descriptor synchronization.
- Improved CPU and GPU memory synchronization.
- Texture streaming optimizations.
- Configurable CPU worker pools.
- Shader and pipeline caching.
- Resizable BAR support.
- Configurable memory-management strategies.
- Experimental renderer optimizations.
- Shader cache preparation using exactly six workers.

### Frame Generation

VIctoryUnified provides several optional Frame Generation technologies:

| Technology | Compatibility |
|---|---|
| NVIDIA DLSS Frame Generation | Supported RTX 40 and 50 series GPUs |
| OptiScaler Frame Generation | Compatible hardware and dependencies |
| NVIDIA Smooth Motion | Supported NVIDIA drivers; experimental |
| Frame Generation Off | All supported configurations |

Native 2× DLSS Frame Generation is recommended for compatible RTX 40 series GPUs.

Higher multipliers require supported hardware.

Frame Generation increases displayed frame rates by inserting generated frames between rendered frames. It does not directly increase the underlying game simulation rate.

---

## Unified Launcher

VIctoryUnified includes a dedicated graphical launcher with three primary sections.

### Play

- Automatic game directory validation.
- Max Performance, Balanced and Quality presets.
- Configuration summary.
- Automatic dependency preparation.
- One-click game launching.
- Integrated runtime messages.

### Game Options

The Game Options page replaces the previous F1 in-game settings menu.

All supported settings are organized into expandable categories:

- Graphics and rendering.
- DLSS and upscaling.
- Frame Generation.
- Display and resolution.
- Controls.
- Lighting and visual effects.
- Performance optimizations.
- CPU and GPU synchronization.
- Memory management.
- Texture streaming.
- Advanced and experimental settings.

Each option includes a description explaining its purpose and potential effect on performance, image quality or stability.

Settings are saved automatically and applied when the game launches.

### Tools

- Shader cache preparation.
- Save importing.
- Automatic save backups before importing.
- Resizable BAR detection.
- Access to runtime logs.
- Access to save files.
- Access to the installation directory.

---

## Environment Variables Editor

VIctoryUnified 4.0.0 introduces a centralized configuration system with a built-in environment variables editor.

The graphical controls and raw environment variables are synchronized in real time.

Changing a graphical option immediately updates its corresponding environment variable. Editing a recognized environment variable immediately updates the corresponding graphical control.

For example:

```ini
VICTORY_CONSOLE=series-s
VICTORY_RENDER_SCALE=0.5
VICTORY_FRAME_INTERVAL_MS=16.667
VICTORY_SYNC_FINE=1
VICTORY_SYNC_IN_PLACE=1
VICTORY_JOIN_PARTS=8
```

### Configuration Management

- Edit variables directly.
- Paste entire performance configurations.
- Copy all environment variables.
- Import and export configurations.
- Create and save custom profiles.
- Load or delete saved profiles.
- Reset settings to their defaults.
- Undo configuration changes.
- Automatically preserve settings between sessions.

### Configuration Validation

The launcher detects and reports:

- Invalid variable values.
- Duplicate variables.
- Unknown variables.
- Experimental settings.
- Deprecated settings.
- Settings that have no effect in the current build.

Invalid configurations are prevented from launching until corrected.

Manually entered variables without graphical controls are preserved, allowing advanced users to experiment with additional runtime settings.

The launcher uses a centralized configuration state to prevent old settings files, inherited environment variables and hidden launcher defaults from silently overriding the selected configuration.

For the full configuration reference, see [Renderer Settings](docs/renderer-settings.md).

---

## Native NVIDIA DLSS

Unlike previous VIctoryUnified versions, 4.0.0 includes a functional native DLSS upscaling implementation.

The implementation uses a FidelityFX interposition layer adapted from VIctory-NVIDIA to redirect supported upscaling operations through NVIDIA Streamline.

Benefits include:

- Functional native DLSS upscaling.
- No external PC FSR DLL required for native DLSS.
- Support for configurable rendering resolutions.
- Improved upscaler initialization.
- Automatic fallback when an appropriate FSR implementation is unavailable.
- Fixes for previously encountered FSR initialization crashes.

During development testing, native DLSS successfully upscaled gameplay frames from 960×540 to 1920×1080 without reported upscale failures.

Performance improvements depend on hardware, rendering workload and existing CPU or memory bottlenecks.

---

## System Requirements

VIctoryUnified remains experimental. Meeting the recommended specifications does not guarantee stable or consistently high frame rates.

| Component | Recommended |
|---|---|
| Operating System | Windows 11 x64 |
| Processor | Modern Intel Core or AMD Ryzen CPU with AVX2 |
| Graphics API | Direct3D 12 |
| GPU Features | Shader Model 6.6 and mesh shader support |
| VRAM | 8GB or more |
| System RAM | 32GB or more |
| Storage | SSD or NVMe SSD |
| Resizable BAR | Enabled where supported |
| GPU Drivers | Recent compatible drivers |
| Game Files | User-supplied compatible Xbox Series game files |

Windows 10 support is experimental and may require the Direct3D 12 Agility SDK.

Systems with limited RAM or VRAM may experience significantly worse performance, texture streaming delays or crashes.

### Primary Development Hardware

VIctoryUnified is primarily developed and tested on:

| Component | Specification |
|---|---|
| CPU | Intel Core i7-14700F |
| GPU | NVIDIA GeForce RTX 4060 8GB |
| RAM | 32GB |
| Operating System | Windows 11 |
| Resizable BAR | Enabled |

The project aims to make gameplay more accessible on mainstream hardware rather than requiring high-end GPUs.

---

## Installation

### Precompiled Windows Release

1. Download the latest Windows x64 release from the [Releases page](https://github.com/Keel62155/VIctoryUnified/releases/latest).
2. Extract the ZIP into a folder of your choice.
3. Keep both executables and the accompanying files together.
4. Open `VIctoryUnified.exe`.
5. Select your compatible game directory.
6. Open **Game Options** and configure your settings.
7. Return to **Play** and launch the game.

### Release Structure

```text
VIctoryUnified-4.0.0.zip
├── VIctoryUnified.exe
├── victory.exe
└── License and third-party notice files
```

Do not separate the two executables.

The first launch may take considerably longer while shaders and graphics pipelines are prepared.

Shader preparation uses six workers and is cached for subsequent launches.

Ensure sufficient free disk space is available for shader caches, logs, dependencies and save backups.

---

## Recommended Settings

### NVIDIA GPUs with 8GB of VRAM

| Setting | Recommended Starting Value |
|---|---|
| Preset | Max Performance |
| Console profile | Series S |
| Render scale | 0.5 |
| Upscaler | NVIDIA DLSS (native) |
| DLSS quality | Performance |
| DLSS model | K, if available |
| Frame Generation | Native DLSS 2× |
| Frame-rate limit | 60 FPS |
| VSync | Off |
| Ray tracing | Off |
| Borderless fullscreen | On |
| Resizable BAR | Enabled |

Disable Frame Generation when benchmarking real rendering performance.

Native DLSS Frame Generation requires appropriate depth and motion-vector inputs. Using Frame Generation with the built-in upscaler or an unavailable FSR implementation may prevent generated frames from being produced.

### AMD GPUs

| Setting | Recommended Starting Value |
|---|---|
| Preset | Max Performance |
| Console profile | Series S |
| Render scale | 0.5 |
| Upscaler | AMD FSR or built-in fallback |
| Frame Generation | Off initially |
| Ray tracing | Off |
| Resizable BAR / Smart Access Memory | Enabled where supported |

AMD compatibility is still under active development. Additional community testing is appreciated.

These configurations are starting points, not guaranteed optimal settings for every system.

---

## Keyboard Shortcuts

| Key | Function |
|---|---|
| F3 | Performance statistics overlay |
| F4 | Optional VctoryTrainer menu |

The legacy F1 menu has been removed in version 4.0.0.

All previous supported configuration options are now managed through **Game Options** in the launcher.

Keyboard bindings can also be configured through `bindings.ini`.

---

## Performance Monitoring

Press **F3** during gameplay to access runtime performance statistics.

Available statistics include:

- Real rendered FPS.
- Displayed FPS with Frame Generation.
- Frame times.
- CPU submission performance.
- GPU processing and synchronization times.
- Draw-call statistics.
- Memory-transfer activity.
- Dedicated and shared GPU memory usage.

The launcher also provides integrated runtime messages and access to detailed log files.

When comparing performance between builds, use the same save, location, graphics settings and gameplay route.

Disable Frame Generation when measuring actual rendering improvements.

---

## Optional Single-Player Trainer

VIctoryUnified supports optional ScriptHook VI integration through VctoryTrainer.

When correctly installed and enabled, press **F4** to open the trainer.

Features include:

- Single-player Story Mode integration.
- Native game function support.
- In-game trainer interface.
- Hosted integration without an external DLL injector.
- Separation from original game files.

**[VctoryTrainer Repository](https://github.com/Keel62155/VctoryTrainer)**

Trainer components are optional and must be obtained separately where required by their licensing terms.

Trainer functionality is intended exclusively for offline, single-player gameplay.

---

## Building From Source

### Build Requirements

- Git.
- Rust using the pinned repository toolchain.
- Microsoft Visual Studio C++ Build Tools.
- Windows SDK.
- Sufficient available storage for compilation.

Clone the repository:

```bash
git clone https://github.com/Keel62155/VIctoryUnified.git
cd VIctoryUnified
```

Build the runtime:

```bash
cargo build --release --locked -p victory
```

The compiled runtime will be located at:

```text
target/release/victory.exe
```

Check the runtime version:

```powershell
.\target\release\victory.exe --version
```

For complete launcher compilation, dependency setup, development workflows and release packaging instructions, see [BUILD.md](BUILD.md).

---

## Development Status

VIctoryUnified is under active development and is not a finished compatibility solution.

### Completed Features

- [x] Dedicated graphical Windows launcher.
- [x] Native NVIDIA DLSS upscaling.
- [x] Native DLSS Frame Generation integration.
- [x] Centralized Game Options page.
- [x] Real-time environment variable editor.
- [x] Custom configuration profiles.
- [x] Configuration import and export.
- [x] Automatic configuration validation.
- [x] Integrated runtime logs.
- [x] Save importing and backups.
- [x] Optional ScriptHook VI integration.
- [x] FSR initialization crash fixes.
- [x] Built-in upscaler fallback.
- [x] Isolated launcher installation support.
- [x] Consistent 4.0.0 workspace versioning.

### Development Goals

- [ ] Sustained 20–25 real FPS during demanding free-roam gameplay on primary development hardware.
- [ ] Improved performance while driving through populated areas.
- [ ] Reduced open-world streaming stutters.
- [ ] More efficient Xbox unified memory translation.
- [ ] Reduced RAM-to-VRAM memory transfers.
- [ ] Demand-driven memory synchronization.
- [ ] Further CPU submission optimizations.
- [ ] Reduced VRAM and system RAM consumption.
- [ ] Improved Frame Generation stability and overhead.
- [ ] Expanded AMD and NVIDIA hardware compatibility.
- [ ] Improved rendering accuracy.
- [ ] More extensive controller compatibility testing.

Development progress and technical findings are available in [PROGRESS.md](PROGRESS.md).

---

## Known Issues

Current limitations may include:

- Low frame rates in demanding open-world locations.
- Severe frame-time spikes during texture streaming.
- Delayed or missing textures.
- Shader and graphics pipeline compilation stutters.
- Occasional graphical artifacts.
- High system RAM and GPU memory usage.
- Hardware-specific initialization failures.
- Incomplete controller compatibility.
- Frame Generation limitations when suitable upscaler inputs are unavailable.
- Experimental settings causing instability or incorrect rendering.

The FSR-related crash reported in GitHub Issues #3 and #5 has an implemented fix. The NVIDIA reproduction passed local testing; confirmation on the affected AMD hardware is still needed.

The separate intro crash reported in Issue #2 remains under investigation.

Do not assume that high FPS in menus, cutscenes or stationary scenes represents actual open-world performance.

---

## Troubleshooting

If you experience crashes, graphical corruption or poor performance:

1. Reset to a standard performance preset.
2. Use the Series S console profile.
3. Disable Frame Generation.
4. Disable experimental settings.
5. Confirm that sufficient disk space is available.
6. Allow shader preparation to complete.
7. Check available RAM and VRAM.
8. Verify that your GPU drivers are compatible.
9. Review the launcher messages and runtime logs.

### Reporting Issues

When opening a GitHub issue, please include:

- VIctoryUnified version.
- CPU and GPU specifications.
- System RAM and dedicated VRAM.
- Windows version.
- GPU driver version.
- Console rendering profile.
- Upscaler and Frame Generation settings.
- Environment variable configuration.
- Relevant runtime logs.
- Steps to reproduce the problem.

Remove personal information from logs before uploading them.

Do not attach proprietary game files or personal save data.

**[Report an Issue](https://github.com/Keel62155/VIctoryUnified/issues/new)**

---

## Contributing

Contributions, technical research, compatibility reports and performance testing are welcome.

Areas of particular interest include:

- Direct3D 12 rendering.
- Shader translation.
- Xbox unified memory compatibility.
- CPU and GPU synchronization.
- Texture streaming.
- Memory residency and allocation.
- NVIDIA and AMD renderer improvements.
- Frame pacing.
- Launcher development.
- Documentation and usability.

Performance-related contributions should include reproducible benchmarks whenever possible.

Contributions must comply with the project's licensing requirements and must not contain proprietary game source code, copyrighted game assets or restricted SDK files.

---

## Credits & Acknowledgements

VIctoryUnified builds upon the work of numerous talented developers and community projects.

This project combines existing community research, independent improvements, integration work and compatibility testing. It would not exist without the original VIctory project and its contributors.

### Project Development

**[Keel62155](https://github.com/Keel62155)**

VIctoryUnified development, integration, hardware testing, launcher development, release packaging and project maintenance.

### Upstream Projects & Contributors

- **[Marvisak — VIctory](https://github.com/Marvisak/VIctory)** — Original compatibility layer, runtime services, graphics backend and shader recompiler.
- **codec_d — cool_fox** — Renderer improvements and performance optimizations.
- **[trustno1-coder — VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** — NVIDIA renderer improvements, native DLSS, FidelityFX interposition, Frame Generation and configuration research.
- **[avatarmanz — VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)** — Renderer and memory-management optimizations.
- **[fxceless — victory-fork](https://github.com/fxceless/victory-fork)** — Runtime synchronization and rendering improvements.
- **[DexNom — VIctory](https://github.com/DexNom/VIctory)** — Rendering fixes, ray tracing and sparse texture research.
- **[Biskwit — VIctory-reloaded](https://github.com/Biskwit/VIctory-reloaded)** — CPU scheduling and command submission research.
- **[shuffl3r — victory-nvidia](https://github.com/shuffl3r/victory-nvidia)** — NVIDIA Streamline integration research.
- **Belobug and romainhedouin** — Ambient lighting and pipeline worker improvements.
- **FQY55kai — ZJOU-VICTORY** — Upstream optimization and compatibility work.
- **myokex, Spexivus, joroyt, tightfall and Joshua Odom** — Memory guards and title memory research.
- **Geckomacabre and cxy0072019-sketch** — Texture readback improvements.

### Modding & Trainer Development

- **[modpapi — ScriptHook VI](https://github.com/modpapi/scripthook-vi)** — Original ScriptHook VI framework, native function research and trainer implementation.
- **[NitricAcidDev — VIctory-Omega-Fork](https://github.com/NitricAcidDev/VIctory-Omega-Fork)** — ScriptHook VI host integration reference.
- **Anh** — Special thanks for helping discover ScriptHook VI.

### Development Tools & Community

Development has been assisted by Claude Code and OpenAI Codex.

Special thanks to everyone who has contributed research, tested builds, reported issues, shared benchmarks or supported the wider VIctory community.

See [THIRD_PARTY.md](THIRD_PARTY.md) for detailed attribution, incorporated components and licensing information.

---

## Documentation

| Document | Description |
|---|---|
| [BUILD.md](BUILD.md) | Compilation and release packaging |
| [PROGRESS.md](PROGRESS.md) | Development progress and validation |
| [THIRD_PARTY.md](THIRD_PARTY.md) | Third-party credits and licensing |
| [Renderer Settings](docs/renderer-settings.md) | Environment variables and configuration reference |
| [Documentation Directory](docs/) | Additional technical documentation |
| [Releases](https://github.com/Keel62155/VIctoryUnified/releases) | Version history and release notes |

---

## License

VIctoryUnified is distributed under the **GNU General Public License v3.0 or later**, consistent with the upstream VIctory project.

See [LICENSE](LICENSE) for details.

Third-party components remain subject to their respective licenses and distribution requirements.

NVIDIA Streamline licensing information is available in [LICENSE-Streamline.txt](LICENSE-Streamline.txt).

Separately licensed dependencies must be obtained independently where required.

---

## Disclaimer

VIctoryUnified is an independent, experimental compatibility project.

It is not affiliated with, endorsed by or sponsored by Rockstar Games, Take-Two Interactive, Microsoft, NVIDIA or AMD.

This repository does not distribute proprietary game executables, game assets, game files or restricted development SDKs.

Users are responsible for supplying their own legally obtained, compatible game files.

Use this software at your own risk. Always back up your saves.

---

## Support the Project

If you enjoy VIctoryUnified or find its research useful, consider leaving a star on GitHub.

Community testing, feedback, reproducible benchmarks and contributions are greatly appreciated.

[![GitHub Stars](https://img.shields.io/github/stars/Keel62155/VIctoryUnified?style=for-the-badge&color=yellow)](https://github.com/Keel62155/VIctoryUnified/stargazers)

**VIctoryUnified — Bringing the best of VIctory together.**
