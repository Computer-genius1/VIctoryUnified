# iPadOS / ARM64 port: engineering status

## Current focus: playable iPad slice and ARM64 execution foundations

### iPad game prototype (separate from Xbox compatibility)

The iPad app now contains an original SceneKit-based free-roam prototype in
`ios/VIctoryUnified/Sources/PlayableCityDemoView.swift`. The current story
chapter, **First Light**, introduces Maya and Nico in the fictional coastal
city of Port Aurora. Its playable objectives are to meet Nico at the marina,
reach a parked car, and drive to a safehouse. The scene includes a small
coastal street grid, buildings, storefront windows, palms, street furniture,
parked vehicles, touch movement, a third-person follow camera, and a simple
vehicle interaction.

This is a native iPad game slice used to develop and validate the app's
rendering/input/story flow. It does not execute an Xbox executable, does not
use Xbox game assets, and does not establish commercial Xbox game compatibility.
It is an original project, not a recreation of another game's characters,
map, missions, or dialogue.


This document tracks the iPad-only compatibility runtime. The supported host
target is iPadOS 18.0+ on Apple silicon (initial development target: M4 iPad
Pro). Windows builds and x86 host execution are not project goals.

The iPad SwiftUI application remains a file-access/launcher shell; it is not
yet an Xbox emulator and does not execute Xbox games.

### Implemented foundations

- `victory-pe` parses PE32+ metadata and COFF import libraries.
- `victory-loader::prepare` parses and patches PE image metadata using
  ordinary byte operations.
- `victory-loader::guest_image` now maps PE headers and sections into the
  bounded guest-memory model, applies DIR64 base relocations, binds normal and
  delay imports through an explicit guest-address resolver, and exposes entry
  point/export/TLS-callback metadata. It does **not** execute guest code or
  invoke TLS callbacks. The current mapping uses a single read/write guest
  region; per-section protection and loader-conformance tests remain open.
- `victory-loader::resolve` provides portable import-resolution data types.
- `victory-cpu` contains a bounded, platform-independent x86-64 interpreter
  prototype for a small subset: NOP, MOV r64/immediate, ADD EAX/RAX immediate,
  XOR EAX/RAX, short and near JMP, short JZ/JNZ, RET, and INT3. Unsupported
  encodings fail closed.
- `victory-memory` provides sparse guest virtual memory backed by safe Rust
  buffers. It supports non-overlapping mappings, unmapping, permission
  changes, checked reads/writes, executable fetches, and little-endian scalar
  accessors. Guest addresses are never host pointers, and each operation must
  fit wholly within one mapped region.

### Current blockers to a real title boot

1. **CPU execution:** the interpreter is only a correctness prototype. A
   complete instruction implementation or validated ARM64 translation engine
   is not available yet.
2. **iPadOS executable-memory policy:** runtime-generated code and JIT
   feasibility must be validated against Apple's platform rules and the
   intended distribution method before choosing a translation strategy.
3. **Native image loading:** initial section mapping, DIR64 relocations, and
   resolver-driven import binding exist. Per-section permissions, forwarded
   exports, full TLS allocation/callback semantics, unwind registration,
   malformed-image fuzzing, and a purpose-built PE conformance fixture remain.
4. **Xbox ABI and system services:** Xbox imports need explicit iPad-native
   HLE implementations; Windows DLL forwarding cannot be used.
5. **Graphics:** the runtime needs a Metal backend and validation of Xbox GPU
   command, descriptor, resource, synchronization, and shader semantics.
6. **Audio, input, storage, and lifecycle:** these need iPad-native service
   implementations and physical-device testing.

### iPad port work still required

The repository already contains substantial Windows-side Xbox HLE and D3D12.X
code. That is useful source material, but it is not an iPad backend: the GPU
crate's active Direct3D 12 host implementation and much of the host API
pass-through are Windows-gated. The iPad app currently does not link the Rust
runtime. A complete iPad port therefore still needs, at minimum:

- A stable Swift/Rust C ABI and an app-owned runtime lifecycle.
- A complete x86-64 execution strategy suitable for iPadOS distribution,
  including guest thread, exception, and synchronization semantics.
- An iPad-native implementation of required Xbox system APIs; Windows host
  pass-through cannot be used on iPadOS.
- A Metal backend for the Xbox graphics command/resource/shader model, not
  merely rendering the native prototype scene.
- Audio, storage, input/controller, networking policy, save data, and title
  lifecycle integration.
- A compatibility test matrix and bring-up on real iPad hardware with
  legally obtained test software.

## Milestones and acceptance criteria

| Milestone | Deliverable | Acceptance test |
|---|---|---|
| A. Portable foundation | Platform-independent PE parsing/preparation | iOS Simulator ARM64 target compiles portable crates |
| B. CPU research/prototype | Documented execution strategy and bounded interpreter slice | Host unit tests and iOS Simulator ARM64 compilation pass |
| C. Guest memory | Safe sparse guest address space with region permissions | Bounds, overlap, permissions, mapping, and endian tests pass on host and iOS Simulator ARM64 |
| D. Native image loader (partial) | Map PE sections, apply DIR64 relocations, bind imports, expose metadata | ARM64 compile plus purpose-built mapping/relocation/import tests (not yet complete) |
| E. iPad system layer | Xbox ABI/HLE services implemented without Windows imports | HLE service tests pass on iPadOS target |
| F. Metal and device I/O | Metal rendering, audio, input, storage, lifecycle | Conformance tests pass on physical Apple silicon |
| G. First title boot | Integrated loader, CPU, HLE, GPU, audio, and input | A legally obtained compatible title reaches interactive gameplay on iPad |

## Honest status

The earlier portable loader and CPU portability checks passed. Step Five adds
an initial portable PE image mapper; its current iPadOS ARM64 CI run is still
being validated. The mapper is not yet accepted as complete until tests cover
relocations, import binding, section bounds, and malformed inputs. This does not establish a complete CPU, Xbox system
compatibility, graphics compatibility, or playable game support. Do not claim
a game boots until milestone G's acceptance test passes.

The first title used for bring-up must be legally obtained and technically
supported by the runtime. No game binaries, keys, firmware, or proprietary
assets are included in this repository.
