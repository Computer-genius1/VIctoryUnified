# iPadOS / ARM64 port: engineering status

## Current milestone: ARM64 execution prototype (milestone B in progress)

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
- `victory-cpu` now contains a platform-independent, testable interpreter
  slice for NOP, MOV r64/immediate, ADD EAX/RAX immediate, XOR EAX/RAX, short and
  near JMP, short JZ/JNZ, RET, and INT3. It deliberately rejects unsupported
  instructions and encodings.

### What prevents a game boot on iPad

1. **CPU execution:** Xbox Series titles contain x86-64 machine code; iPad
   hardware is ARM64. The Windows runtime currently executes title code
   natively. An ARM64 dynamic binary translator does not exist yet. The new interpreter
   is only a tiny correctness prototype, not enough to boot any commercial title.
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
| B. ARM64 execution research/prototype | Documented execution strategy plus a portable interpreter slice | Host unit tests and iOS Simulator ARM64 compilation pass; expand toward a meaningful x86-64 conformance corpus |
| C. Native image loader | ARM64 host image mapping, relocations, TLS, unwind and thread model | Purpose-built test PE loads and calls a test export |
| D. HLE platform layer | Explicit host-service interfaces and iPad implementations | HLE service tests pass without Windows imports |
| E. Metal backend | Metal implementation of the required GPU abstraction | GPU conformance tests pass on physical Apple silicon |
| F. First title boot | Integrated loader, CPU, HLE, GPU, audio and input | A legally obtained compatible title reaches interactive gameplay on iPad |

## Scope and honest status

Milestone A's portable loader check passes. Milestone B has started with a
small interpreter prototype with a bounded run loop and explicit stop reasons. It currently covers a narrow subset of integer arithmetic and control flow (immediate MOV, accumulator ADD, accumulator XOR, NOP, short/near unconditional jumps, short JZ/JNZ, RET, and INT3), but it is not a complete x86-64 implementation.
A successful cross-check or a handful of instruction tests is not evidence of
a working Xbox CPU, Metal renderer, or game compatibility. No claim of game boot or playable support should be
made until milestone F's acceptance test passes.

The first title used for bring-up must be legally obtained and technically
supported by the runtime. No game binaries, keys, firmware, or proprietary
assets are included in this repository.
