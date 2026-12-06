# VIctoryUnified iPadOS beta foundation

This directory contains the first native iPadOS app shell for selecting and inspecting a user-owned game-data folder.

## Version 1.0 Beta 1 scope

- Native iPadOS app target and shared Xcode scheme.
- Native Files folder picker, limited to one user-selected directory.
- iPad-native three-section launcher layout inspired by the Windows Play, Game Options, and Tools pages.
- Touch-friendly preset cards, graphics/display option groups, and clear availability labels for Windows-only utilities.
- Runtime-dependent controls are explicitly presented as previews until an iPad engine exists.
- Security-scoped folder access with a saved bookmark for restoration after relaunch.
- Read-only inventory of visible files and subfolders, total size, extensions, and entries that could not be inspected.
- A control to forget the selected folder and release its security-scoped access.
- No game files are copied, modified, decrypted, or bundled.

## Build

Open ios/VIctoryUnified/VIctoryUnifiediPad.xcodeproj in Xcode and select the VIctoryUnifiediPad scheme. The app target is iPad-only and currently has an iPadOS 18.0 deployment target and reports version 1.0 (build 1). The GitHub Actions workflow at .github/workflows/ios-beta.yml builds the iPad Simulator app on a macOS runner and uploads a short-lived simulator artifact and an unsigned device IPA artifact. The unsigned IPA must be signed with a valid Apple development team and provisioning profile before it can be installed on an iPad.

The simulator ZIP is for simulator testing only. The device IPA is packaged from an iPadOS arm64 build with code signing disabled; it is unsigned and cannot be installed until signed with a valid Apple development team and provisioning profile. No signing credentials are stored in this repository.

## Compatibility limitations

The existing VIctoryUnified runtime is a Windows x64 project built around Windows APIs and Direct3D 12. The iPad app shell does not port that runtime to iPadOS, translate D3D12 to Metal, or execute Xbox console packages. Selecting a folder is not proof that its contents are supported or executable. Xbox console packages may also be encrypted or platform-specific.

This first beta is a native launcher UI and folder-selection/compatibility-inspection prototype, not a playable GTA VI build or a working Xbox emulator. The Game Options screen is currently a UI preview: its controls do not write the Windows runtime configuration or affect a game on iPad. The Tools screen identifies Windows-only operations but does not execute them. The current scan only inventories metadata; format validation and launch support are not implemented.

## Validation

The new iPadOS workflow compiles the app for the iOS Simulator; it does not replace physical-device testing. Before distributing a beta, test folder selection, bookmark restoration, permission renewal, cancellation, large directories, and unreadable files on a supported physical iPad. The separate Windows Rust CI workflow may fail on Rust Clippy warnings in the existing victory-gpu crate; that workflow does not compile the Swift app.

## User-provided game files

Users should select only game files they are legally entitled to use. The app currently reads folder metadata only and does not decrypt, modify, or launch game packages.
