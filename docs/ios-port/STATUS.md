# iPadOS / ARM64 port: engineering status

## Current focus: guest memory and ARM64 execution foundations

This document tracks the iPad-only compatibility runtime. The supported host
target is iPadOS 18.0+ on Apple silicon (initial development target: M4 iPad
Pro). Windows builds and x86 host execution are not project goals.

The iPad SwiftUI application remains a file-access/launcher shell; it is not
yet an Xbox emulator and does not execute Xbox games.

### Implemented foundations

- `victory-pe` parses PE32+ metadata and COFF import libraries.
- `victory-loader::prepare` parses and patches PE image metadata using
  ordinary byte operations. It does **not** map or execute the image.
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
3. **Native image loading:** PE sections, relocations, imports, TLS, unwind
   metadata, and thread startup still need a native guest-image mapping path.
4. **Xbox ABI and system services:** Xbox imports need explicit iPad-native
   HLE implementations; Windows DLL forwarding cannot be used.
5. **Graphics:** the runtime needs a Metal backend and validation of Xbox GPU
   command, descriptor, resource, synchronization, and shader semantics.
6. **Audio, input, storage, and lifecycle:** these need iPad-native service
   implementations and physical-device testing.

## Milestones and acceptance criteria

| Milestone | Deliverable | Acceptance test |
|---|---|---|
| A. Portable foundation | Platform-independent PE parsing/preparation | iOS Simulator ARM64 target compiles portable crates |
| B. CPU research/prototype | Documented execution strategy and bounded interpreter slice | Host unit tests and iOS Simulator ARM64 compilation pass |
| C. Guest memory | Safe sparse guest address space with region permissions | Bounds, overlap, permissions, mapping, and endian tests pass on host and iOS Simulator ARM64 |
| D. Native image loader | Map PE sections and apply relocations/imports/TLS | Purpose-built test PE maps and calls a test export |
| E. iPad system layer | Xbox ABI/HLE services implemented without Windows imports | HLE service tests pass on iPadOS target |
| F. Metal and device I/O | Metal rendering, audio, input, storage, lifecycle | Conformance tests pass on physical Apple silicon |
| G. First title boot | Integrated loader, CPU, HLE, GPU, audio, and input | A legally obtained compatible title reaches interactive gameplay on iPad |

## Honest status

The portable loader checks and the current iPadOS ARM64 CPU portability
workflow have passed. The guest-memory implementation has been added and is
being validated by CI. This does not establish a complete CPU, Xbox system
compatibility, graphics compatibility, or playable game support. Do not claim
a game boots until milestone G's acceptance test passes.

The first title used for bring-up must be legally obtained and technically
supported by the runtime. No game binaries, keys, firmware, or proprietary
assets are included in this repository.
