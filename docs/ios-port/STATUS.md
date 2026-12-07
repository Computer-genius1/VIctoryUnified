# iPadOS / ARM64 port: engineering status

## Current milestone: portable loader foundation

This document tracks the real compatibility-runtime port. The iPad SwiftUI
application is a file-access/launcher shell; it is not an Xbox emulator and
does not execute Xbox games.

### What is portable today

- `victory-pe` parses PE32+ metadata and COFF import libraries.
- `victory-loader::prepare` parses and patches PE image metadata using
  ordinary byte operations. It does **not** map or execute the image.
- `victory-loader::resolve` provides portable import-resolution data types.
- `victory-core` and portions of the formats/metadata crates are ordinary
  Rust code, subject to their own target checks.

### What prevents a game boot on iPad

1. **CPU execution:** Xbox Series titles contain x86-64 machine code; iPad
   hardware is ARM64. The Windows runtime currently executes title code
   natively. An ARM64 dynamic binary translator (or equivalent execution
   engine) does not exist in this repository.
2. **Executable memory and code signing:** iPadOS restricts writable /
   executable memory and runtime-generated code. A viable design must be
   validated against Apple's platform rules and the intended distribution
   method before implementing a JIT.
3. **Image loading and ABI:** the current loader delegates mapping, TLS,
   relocations, unwind registration, and thread setup to the Windows loader.
   Those services need an ARM64/iPadOS implementation, not just PE parsing.
4. **System services:** `victory-hle` currently passes many shared imports
   through to Windows DLLs. That policy cannot be carried over to iPadOS.
5. **Graphics:** the current command implementation targets host D3D12.
   iPadOS requires a Metal backend and validation of the Xbox command,
   descriptor, resource, synchronization, and shader semantics.
6. **Audio, input, storage, and lifecycle:** these need iPad-native service
   implementations and real-device testing.

## Milestones and acceptance criteria

| Milestone | Deliverable | Acceptance test |
|---|---|---|
| A. Portable foundation | Platform-independent PE parsing/preparation and CI target checks | iOS simulator target compiles the portable loader crates |
| B. ARM64 execution research | Written execution design and a legal, supported execution strategy | Tiny x86-64 conformance corpus passes on supported iPadOS hardware |
| C. Native image loader | ARM64 host image mapping, relocations, TLS, unwind and thread model | Purpose-built test PE loads and calls a test export |
| D. HLE platform layer | Explicit host-service interfaces and iPad implementations | HLE service tests pass without Windows imports |
| E. Metal backend | Metal implementation of the required GPU abstraction | GPU conformance tests pass on physical Apple silicon |
| F. First title boot | Integrated loader, CPU, HLE, GPU, audio and input | A legally obtained compatible title reaches interactive gameplay on iPad |

## Scope and honest status

Milestone A is the only milestone this change starts. A successful Rust
cross-check is not evidence of x86-64 execution, a working Metal renderer,
or game compatibility. No claim of game boot or playable support should be
made until milestone F's acceptance test passes.

The first title used for bring-up must be legally obtained and technically
supported by the runtime. No game binaries, keys, firmware, or proprietary
assets are included in this repository.
