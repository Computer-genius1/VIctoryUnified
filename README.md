# VIctoryUnified

**A performance-focused Xbox Series X|S compatibility layer for Windows, bringing together the best of VIctory and its community forks.**

[![Latest Release](https://img.shields.io/github/v/release/Keel62155/VIctoryUnified?style=flat-square)](https://github.com/Keel62155/VIctoryUnified/releases/latest)
[![GitHub Stars](https://img.shields.io/github/stars/Keel62155/VIctoryUnified?style=flat-square)](https://github.com/Keel62155/VIctoryUnified/stargazers)
[![Downloads](https://img.shields.io/github/downloads/Keel62155/VIctoryUnified/total?style=flat-square)](https://github.com/Keel62155/VIctoryUnified/releases)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-blue?style=flat-square)](#system-requirements)
[![Language](https://img.shields.io/badge/Language-Rust-orange?style=flat-square)](https://www.rust-lang.org/)

VIctoryUnified is an experimental compatibility layer designed to run Grand Theft Auto VI on Windows using compatible Xbox Series game files supplied by the user.

The project combines renderer improvements, memory optimizations, advanced shader translation, native NVIDIA DLSS, Frame Generation and configurable game modifications into a single accessible package.

Our primary goal is to improve actual gameplay performance, stability and accessibility on mainstream gaming hardware.

**[Download](https://github.com/Keel62155/VIctoryUnified/releases/latest) · [Documentation](docs/) · [Report an Issue](https://github.com/Keel62155/VIctoryUnified/issues) · [Build Instructions](BUILD.md) · [VctoryTrainer](https://github.com/Keel62155/VctoryTrainer)**

---

## What's New in 5.0.1

- Fixed XInput controllers being ignored when mouse and keyboard controls were enabled.
- Added simultaneous controller and mouse-and-keyboard support.
- Added automatic 2× Frame Generation fallback when higher multipliers are rejected by the GPU.
- Improved game directory validation.
- Added required game archive verification.
- Added archive size and directory completeness checks for game version 1.0.2.1.
- Added game-file validation warnings to the Play page and runtime messages.
- Improved troubleshooting for crashes caused by potentially incomplete game installations.
- Preserved all graphics modifications introduced in 5.0.0.

See the [Releases page](https://github.com/Keel62155/VIctoryUnified/releases) for the complete version history.

---

## Features

### Graphics & Rendering

- Native NVIDIA DLSS Super Resolution through Streamline.
- Native NVIDIA DLSS Frame Generation.
- Multiple DLSS quality modes and model presets.
- Optional OptiScaler integration.
- AMD FidelityFX Super Resolution.
- Built-in game upscaler fallback.
- Xbox Series S and Series X rendering profiles.
- Adjustable internal rendering resolution.
- Configurable texture quality.
- Configurable lighting and fog.
- Experimental ray tracing.
- Configurable VSync and frame-rate limits.
- Borderless fullscreen.
- Advanced shader translation.
- Individually configurable rendering effects.

### Performance

- Optimizations targeting mainstream gaming PCs.
- Particular focus on GPUs with 8GB of VRAM.
- Asynchronous command submission.
- Multithreaded graphics command translation.
- Optimized descriptor synchronization.
- CPU and GPU memory synchronization improvements.
- Texture streaming and residency optimizations.
- Configurable CPU worker pools.
- Resizable BAR support.
- Shader and graphics pipeline caching.
- Reduced unnecessary rendering work.
- Shader cache preparation using exactly six workers.

### Input & Controller Support

- Mouse and keyboard support.
- Native XInput controller support.
- Simultaneous controller and keyboard input.
- Configurable mouse capture.
- Configurable keyboard bindings.

PlayStation controllers may require Steam Input, DS4Windows or another compatible XInput translation solution.

---

## Advanced Graphics Modifications

### Texture Quality

VIctoryUnified can reduce the resolution of eligible textures directly within the graphics runtime.

| Mode | Texture resolution | Approximate eligible texture memory |
|---|---|---|
| Full | Original | 100% |
| Half | Half resolution | 25% |
| Quarter | Quarter resolution | 6.25% |

The implementation reduces the number of high-resolution mip levels stored on the GPU, helping reduce texture allocations, upload work and VRAM pressure.

These percentages describe theoretical memory savings for individual eligible textures, not total GPU memory consumption.

Render targets and other incompatible resources are excluded from the reduction.

At lower internal rendering resolutions, the difference in world texture quality may be minimal. Loading screens and other images may appear softer.

Texture quality reduction primarily targets memory consumption and streaming performance rather than guaranteeing higher average FPS.

### Skip Effects

The compatibility layer can identify selected rendering pipelines by shader name and skip their associated rendering work before command translation.

| Option | Description |
|---|---|
| No shadows | Skips selected shadow-map rendering passes |
| No foliage | Skips selected foliage and vegetation rendering |
| Short draw distance | Removes selected distant impostors and far-detail rendering |
| No planar reflections | Skips selected planar reflection passes |
| No volumetric light and fog | Skips selected volumetric lighting and fog effects |
| No particles | Skips selected GPU particle and weather effects |
| No decals | Skips selected surface markings, dirt and decal rendering |

Each option can be configured independently.

These modifications may reduce CPU translation work, GPU rendering costs and memory synchronization overhead.

All effect-skipping options are experimental and disabled by default. Some effects may be required for correct rendering in particular scenes.

Short draw distance is currently implemented through rendering-pass skipping, not a global engine-level draw-distance multiplier.

---

## Game World Modifications

Optional ScriptHook VI integration allows VIctoryUnified to modify selected game-world settings directly.

### Population Controls

- Pedestrian density.
- Moving vehicle density.
- Parked vehicle density.

Population multipliers range from 0.0 to 1.0.

- 0.0 — Minimum ambient population.
- 0.5 — Reduced population.
- 1.0 — Original population multiplier.

Reducing ambient population may reduce simulation and rendering workloads.

### Draw Distance & Vehicle Detail

- Pedestrian draw distance.
- Vehicle draw distance.
- Vehicle LOD multiplier.

These options allow users to reduce the rendering distance and graphical complexity of supported dynamic entities.

The implementation is designed to exclude the player, the player's current vehicle and mission-critical entities.

Building and terrain LOD are not currently supported.

Prop draw-distance modification was removed after causing instability during entity enumeration.

### Requirements

Game-world modifications require:

- A compatible ScriptHook VI installation.
- The separately installed population and draw-distance plugin.
- A supported game build.
- ScriptHook VI enabled in the launcher.

The required third-party plugin and ScriptHook components are not bundled with the standard public release.

---

## Unified Launcher

VIctoryUnified features a dedicated graphical Windows launcher with three main sections.

### Play

- Automatic game directory validation.
- Required archive checks.
- Game-file completeness warnings.
- Performance presets.
- Configuration summary.
- Automatic dependency preparation.
- One-click launching.
- Integrated live runtime logs.
- Copyable diagnostic messages.

### Game Options

Configure the game and compatibility layer through organized, expandable categories:

- Graphics and rendering.
- DLSS and upscaling.
- Frame Generation.
- Display and resolution.
- Controls.
- Lighting and visual effects.
- Game world.
- Skip effects.
- Performance optimizations.
- CPU and GPU synchronization.
- Memory management.
- Texture streaming.
- Advanced and experimental settings.

Settings are automatically saved and applied when launching the game.

### Tools

- Shader cache preparation.
- Save importing and backups.
- Resizable BAR detection.
- Runtime log access.
- Save directory access.
- Installation directory access.

The legacy F1 settings menu has been removed. All supported configuration options are managed through the launcher.

---

## Environment Variables Editor

The launcher includes a built-in environment variables editor with real-time bidirectional synchronization.

Changing a graphical setting immediately updates its corresponding environment variable. Editing a recognized variable immediately updates the graphical control.

Example configuration:

```ini
VICTORY_CONSOLE=series-s
VICTORY_RENDER_SCALE=0.5
VICTORY_DLSS=1
VICTORY_DLSS_MODE=performance
VICTORY_DLSS_PRESET=k
VICTORY_FRAMEGEN=1
VICTORY_FRAMEGEN_X=2
VICTORY_SYNC_FINE=1
VICTORY_SYNC_IN_PLACE=1
VICTORY_ASYNC_SUBMIT=1
```

### Configuration Management

- Real-time graphical and text synchronization.
- Bulk configuration pasting.
- Configuration importing and exporting.
- Custom configuration profiles.
- Copy All Variables.
- Reset to Defaults.
- Undo functionality.
- Automatic settings persistence.
- Invalid value detection.
- Duplicate variable detection.
- Unsupported and deprecated variable warnings.
- Experimental setting warnings.

No Apply button is required to synchronize the launcher controls.

Settings that affect the runtime take effect on the next launch.

For supported environment variables, refer to [Renderer Settings](docs/renderer-settings.md).

---

## Improved Shader Cache Management

VIctoryUnified distinguishes shader-translation settings from ordinary runtime settings to prevent unnecessary shader preparation.

Changing options such as VSync or supported effect-skipping settings should no longer trigger unnecessary full shader translation.

An initial shader preparation pass may still be required after upgrading.

Shader warming continues to use exactly six workers.

---

## NVIDIA DLSS & Frame Generation

VIctoryUnified includes functional native NVIDIA DLSS Super Resolution through Streamline.

The implementation uses FidelityFX interposition adapted from VIctory-NVIDIA, allowing native DLSS to perform upscaling without requiring an external PC FSR DLL.

### Supported Upscalers

- NVIDIA DLSS (native Streamline).
- NVIDIA DLSS through OptiScaler.
- AMD FSR.
- Built-in game upscaler.

### Frame Generation

| Technology | Compatibility |
|---|---|
| Native NVIDIA DLSS Frame Generation | Supported RTX 40/50 series GPUs |
| OptiScaler Frame Generation | Compatible hardware and dependencies |
| NVIDIA Smooth Motion | Supported NVIDIA drivers; experimental |
| Off | All supported configurations |

### Supported Multipliers

| GPU Series | Native Frame Generation |
|---|---|
| RTX 20 Series | Not supported |
| RTX 30 Series | Not supported |
| RTX 40 Series | 2× |
| RTX 50 Series | Higher multipliers on supported configurations |

As of version 5.0.1, the runtime automatically attempts to fall back to 2× Frame Generation when a higher multiplier is rejected.

Frame Generation requires compatible hardware, drivers and appropriate motion-vector and depth inputs.

Frame Generation increases displayed FPS by generating intermediate frames. It does not increase the underlying game simulation rate.

Disable Frame Generation when benchmarking real performance.

---

## System Requirements

| Component | Recommended |
|---|---|
| Operating system | Windows 11 x64 |
| Processor | Modern Intel Core or AMD Ryzen with AVX2 |
| Graphics API | Direct3D 12 |
| GPU features | Shader Model 6.6 and mesh shader support |
| VRAM | 8GB or more |
| System RAM | 32GB or more |
| Storage | SSD or NVMe SSD |
| Resizable BAR | Enabled where supported |
| Drivers | Recent compatible GPU drivers |
| Game files | User-supplied compatible Xbox Series game files |

Windows 10 compatibility is experimental and may require the Direct3D 12 Agility SDK.

### Primary Development Hardware

| Component | Specification |
|---|---|
| CPU | Intel Core i7-14700F |
| GPU | NVIDIA GeForce RTX 4060 8GB |
| RAM | 32GB |
| Operating system | Windows 11 |
| Resizable BAR | Enabled |

Meeting the recommended specifications does not guarantee stable or consistently high frame rates.

---

## Installation

1. Download the latest Windows release from the [Releases page](https://github.com/Keel62155/VIctoryUnified/releases/latest).
2. Extract all files into a folder of your choice.
3. Keep `VIctoryUnified.exe` and `victory.exe` together.
4. Open `VIctoryUnified.exe`.
5. Select your compatible game directory.
6. Resolve any game-file validation errors.
7. Configure your settings through Game Options.
8. Press PLAY.

### Release Structure

```text
VIctoryUnified-5.0.1.zip
├── VIctoryUnified.exe
├── victory.exe
└── License and third-party notice files
```

The first launch may require shader preparation.

Ensure sufficient storage space is available for shader caches, dependencies, logs and save backups.

### Game Directory Validation

Version 5.0.1 introduces improved validation of user-supplied game files.

The launcher checks for all 12 required game archives and prevents launching when required archives are missing.

For game version 1.0.2.1, additional validation compares archive sizes and checks the completeness of the `data` and `pack` directories against the development reference installation.

Warnings appear directly on the Play page and in the Messages panel.

These checks help identify incomplete or incorrectly copied game installations but do not guarantee that every file is undamaged.

---

## Recommended Performance Settings

### NVIDIA GPUs with 8GB VRAM

| Setting | Recommended |
|---|---|
| Preset | Max Performance |
| Console profile | Series S |
| Render scale | 0.5 |
| Upscaler | Native NVIDIA DLSS |
| DLSS quality | Performance |
| DLSS model | K, if available |
| Frame Generation | Native 2× |
| Texture quality | Quarter |
| VSync | Off |
| Ray tracing | Off |
| Resizable BAR | Enabled |

### Experimental Extreme Performance Configuration

For users willing to sacrifice visual quality:

| Setting | Suggested value |
|---|---|
| No shadows | On |
| No foliage | On |
| Short draw distance | On |
| No planar reflections | On |
| No particles | On |
| No decals | On |
| No volumetric light and fog | Test separately |

With the optional game-world plugin installed:

| Setting | Suggested value |
|---|---|
| Pedestrian density | 0.1 |
| Traffic density | 0.1 |
| Parked vehicle density | 0.0 |
| Pedestrian draw distance | 30 m |
| Vehicle draw distance | 60 m |
| Vehicle detail | 0.1 |

These are experimental starting configurations, not universally validated performance presets.

### AMD GPUs

Use the Series S profile, FSR or the built-in upscaler, and initially leave Frame Generation disabled.

AMD compatibility testing is greatly appreciated.

---

## Keyboard Shortcuts

| Key | Function |
|---|---|
| F3 | Performance statistics overlay |
| F4 | Optional VctoryTrainer menu |

All supported game settings are configured through the launcher.

---

## Performance Monitoring

The F3 statistics overlay provides information about runtime performance, including:

- Real rendered FPS.
- Displayed FPS.
- Frame times.
- CPU submission costs.
- GPU processing and synchronization.
- Draw-call statistics.
- Memory-transfer activity.
- Dedicated and shared GPU memory usage.

When benchmarking, use the same save, route, graphics settings and shader cache.

Disable Frame Generation to measure actual rendering improvements.

---

## Optional VctoryTrainer

VIctoryUnified supports optional single-player trainer integration.

VctoryTrainer provides access to experimental gameplay modifications through ScriptHook VI.

Features include:

- F4 trainer interface.
- Vehicle spawning.
- Weapon controls.
- Teleportation options.
- Native game function support.
- Optional world modifications.

**[VctoryTrainer Repository](https://github.com/Keel62155/VctoryTrainer)**

Third-party components must be obtained separately where required by their licensing terms.

Trainer functionality is intended exclusively for offline Story Mode.

---

## Building From Source

### Requirements

- Git.
- Rust using the pinned repository toolchain.
- Microsoft Visual Studio C++ Build Tools.
- Windows SDK.
- Sufficient storage space.

Clone the repository:

```bash
git clone https://github.com/Keel62155/VIctoryUnified.git
cd VIctoryUnified
```

Build the runtime:

```bash
cargo build --release --locked -p victory
```

The compiled runtime is available at:

```text
target/release/victory.exe
```

Check the runtime version:

```powershell
.\target\release\victory.exe --version
```

For complete launcher compilation, dependency setup and release packaging instructions, see [BUILD.md](BUILD.md).

---

## Development Roadmap

### Implemented

- [x] Dedicated graphical Windows launcher.
- [x] Native NVIDIA DLSS upscaling.
- [x] Native DLSS Frame Generation integration.
- [x] Automatic Frame Generation multiplier fallback.
- [x] Real-time environment variable editor.
- [x] Custom configuration profiles.
- [x] Integrated runtime logs.
- [x] Save importing and backups.
- [x] Optional ScriptHook VI integration.
- [x] Optional population density controls.
- [x] Texture quality reduction.
- [x] Rendering-effect skipping.
- [x] Optional dynamic entity draw-distance controls.
- [x] Optional vehicle detail reduction.
- [x] Improved shader cache invalidation.
- [x] Improved game directory validation.
- [x] Simultaneous XInput and mouse-and-keyboard support.

### Upcoming Goals

- [ ] Sustained 20–25 real FPS during demanding free-roam gameplay on primary development hardware.
- [ ] Further CPU processing optimizations.
- [ ] Demand-driven memory synchronization.
- [ ] Elimination of redundant RAM-to-VRAM transfers.
- [ ] Improved GPU utilization.
- [ ] More efficient asynchronous buffer uploads.
- [ ] Reduced descriptor synchronization overhead.
- [ ] Global building and terrain LOD reduction.
- [ ] Engine-level global draw-distance controls.
- [ ] Improved frame pacing.
- [ ] Expanded AMD and NVIDIA compatibility.
- [ ] Reduced open-world streaming stutters.

See [PROGRESS.md](PROGRESS.md) for development progress and technical findings.

---

## Known Issues

VIctoryUnified is experimental software.

Current limitations may include:

- Low FPS in demanding open-world locations.
- Frame-time spikes and texture streaming stutters.
- Occasional graphical artifacts.
- High system memory and GPU memory consumption.
- Experimental effect skipping causing missing visuals or black screens.
- Reduced loading-screen quality with lower texture settings.
- Object and vehicle pop-in when using reduced draw distances.
- Hardware-specific crashes.
- Frame Generation limitations when required input resources are unavailable.
- Intro initialization failures on some installations.

Global building and terrain LOD modification remains under investigation.

Prop draw-distance modification is currently disabled due to stability concerns.

The controller and Frame Generation fallback fixes introduced in 5.0.1 require further community gameplay validation.

---

## Troubleshooting

### Controller Not Working

Version 5.0.1 fixes an issue where XInput controllers were ignored while mouse-and-keyboard controls were enabled.

Ensure your controller is connected and recognized by Windows.

PlayStation controllers may require an XInput compatibility solution such as Steam Input or DS4Windows.

### Frame Generation Not Working

- Confirm that your GPU supports native DLSS Frame Generation.
- Use native DLSS as the upscaler.
- Select 2× Frame Generation on RTX 40 series GPUs.
- Check runtime messages for Streamline errors.
- Ensure the game window remains focused.

Version 5.0.1 includes automatic fallback when unsupported higher multipliers are rejected.

### Black Screen or Crash During the Intro

- Check the launcher for missing archive or file-size warnings.
- Verify that all required game files are present.
- Try the Series S profile.
- Disable experimental rendering options.
- Disable Frame Generation.
- Review the complete runtime log.

An incomplete or damaged game installation is one possible cause of intro initialization failures, but not every reported crash has been conclusively diagnosed.

### Graphical Corruption or Poor Performance

1. Disable experimental effect-skipping options.
2. Restore Full texture quality.
3. Disable optional world modifications.
4. Disable Frame Generation.
5. Select a standard performance preset.
6. Use the Series S profile.
7. Check available RAM, VRAM and disk space.
8. Allow shader preparation to complete.
9. Review the launcher messages and runtime logs.

### Reporting Issues

Please include:

- VIctoryUnified version.
- Game version.
- CPU and GPU.
- RAM and VRAM.
- Windows and GPU driver versions.
- Controller model and connection type, if relevant.
- Console rendering profile.
- Environment variable configuration.
- Upscaler and Frame Generation settings.
- Game-file validation warnings.
- Relevant runtime logs.
- Steps to reproduce the issue.

Remove personal information before uploading logs.

Do not attach proprietary game files or private save data.

**[Report an Issue](https://github.com/Keel62155/VIctoryUnified/issues/new)**

---

## Contributing

Contributions, technical research, compatibility testing and reproducible benchmarks are welcome.

Areas of particular interest include:

- Direct3D 12 rendering.
- Shader translation.
- CPU and GPU synchronization.
- Xbox unified memory translation.
- Memory residency and allocation.
- Texture streaming.
- Engine-level rendering optimizations.
- NVIDIA and AMD compatibility.
- Frame pacing.
- Controller compatibility.
- Launcher development.

Contributions must respect applicable licensing requirements and must not include proprietary game code, copyrighted game assets or restricted SDK files.

---

## Credits & Acknowledgements

VIctoryUnified builds upon the work of numerous developers and community projects.

### Project Development

**[Keel62155](https://github.com/Keel62155)** — VIctoryUnified development, integration, hardware testing, launcher development, packaging and maintenance.

### Upstream Projects & Contributors

- **[Marvisak — VIctory](https://github.com/Marvisak/VIctory)** — Original compatibility layer, runtime services, graphics backend and shader recompiler.
- **codec_d — cool_fox** — Renderer improvements and performance optimization work.
- **[trustno1-coder — VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** — Native DLSS, FidelityFX interposition, Frame Generation and NVIDIA renderer improvements.
- **[avatarmanz — VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)** — Renderer and memory-management optimizations.
- **[fxceless — victory-fork](https://github.com/fxceless/victory-fork)** — Runtime synchronization and renderer optimizations.
- **[DexNom — VIctory](https://github.com/DexNom/VIctory)** — Rendering and compatibility research.
- **[Biskwit — VIctory-reloaded](https://github.com/Biskwit/VIctory-reloaded)** — CPU scheduling and command submission research.
- **[shuffl3r — victory-nvidia](https://github.com/shuffl3r/victory-nvidia)** — NVIDIA Streamline integration research.
- **Belobug and romainhedouin** — Ambient lighting and pipeline worker improvements.
- **FQY55kai — ZJOU-VICTORY** — Upstream compatibility and optimization work.
- **myokex, Spexivus, joroyt, tightfall and Joshua Odom** — Memory guards and title memory research.
- **Geckomacabre and cxy0072019-sketch** — Texture readback improvements.

### Modding & Game Modifications

- **[modpapi — ScriptHook VI](https://github.com/modpapi/scripthook-vi)** — Original ScriptHook framework, native functions and trainer research.
- **[NitricAcidDev — VIctory-Omega-Fork](https://github.com/NitricAcidDev/VIctory-Omega-Fork)** — ScriptHook VI host integration reference.
- **Anh** — Helping discover ScriptHook VI.

### Development Tools & Community

Development assisted by Claude Code and OpenAI Codex.

Special thanks to everyone who has reported issues, tested builds, shared benchmarks and contributed to the wider VIctory community.

See [THIRD_PARTY.md](THIRD_PARTY.md) for detailed attribution and licensing information.

---

## License

VIctoryUnified is distributed under the GNU General Public License v3.0 or later, consistent with upstream VIctory.

See [LICENSE](LICENSE) for details.

Third-party components remain subject to their respective licensing and distribution requirements.

NVIDIA Streamline licensing information is available in [LICENSE-Streamline.txt](LICENSE-Streamline.txt).

---

## Disclaimer

VIctoryUnified is an independent, experimental compatibility project.

It is not affiliated with, endorsed by or sponsored by Rockstar Games, Take-Two Interactive, Microsoft, NVIDIA or AMD.

This repository does not distribute proprietary game executables, game assets, game files or restricted development SDKs.

Users must supply their own legally obtained, compatible game files.

Use this software at your own risk and always back up your saves.

---

## Support the Project

If you enjoy VIctoryUnified or find its research useful, consider leaving a star on GitHub.

[![GitHub Stars](https://img.shields.io/github/stars/Keel62155/VIctoryUnified?style=for-the-badge&color=yellow)](https://github.com/Keel62155/VIctoryUnified/stargazers)

**VIctoryUnified — Bringing the best of VIctory together.**
