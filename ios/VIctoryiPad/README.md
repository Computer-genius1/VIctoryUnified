# VIctoryUnified iPadOS foundation

This directory contains the first native iPadOS UI layer for selecting a user-owned game-data folder.

## Included
- A SwiftUI screen that presents Apple’s native Files folder picker for a directory.
- Security-scoped folder access with a saved bookmark so the selection can be restored after relaunch.
- Recursive, read-only inventory of files, folders, total size, and file extensions.
- No game files are copied into this repository or bundled with the app.

## Current scope and limitations

This is source foundation code, not a complete Xcode app or a playable iPad port. The existing VIctoryUnified runtime is a Windows x64 Rust workspace. Its documented build requires Windows/MSVC, and the runtime targets Direct3D 12, Shader Model 6.6, and mesh shaders. iPadOS has a different platform and graphics stack. Selecting a folder is achievable, but it does not make Windows executables or Xbox console packages executable on iPad.

The folder inventory deliberately does not claim that a file set is a valid or launchable game installation. A compatible iPad runtime, graphics backend, platform services, and supported game-file format must be established before launch can be implemented.

## Integration

Add the two Swift files under Sources to an iPadOS app target in Xcode. Use SwiftUI and set FolderPickerView as the root view. Choose the deployment target and signing settings when the Xcode project is created.

## Apple platform APIs

The implementation uses SwiftUI fileImporter with the directory content type and security-scoped URLs. It follows Apple’s requirement to start and stop security-scoped access around file operations.