# VIctoryUnified iPadOS foundation

This directory contains the initial native iPadOS front end for selecting and inspecting a user-owned game-data folder.

## Current beta-foundation scope

- Presents the native iPadOS Files folder picker.
- Requests access only to the folder selected by the user.
- Stores a security-scoped bookmark so the user can reopen the same folder later.
- Inventories visible files and subfolders without copying or modifying them.
- Reports file counts, folder counts, total size, file extensions, and items that could not be inspected.
- Lets the user revoke the saved folder selection from inside the app.

## Important compatibility limitation

The existing VIctoryUnified runtime is a Windows x64 project built around Windows APIs and Direct3D 12. These Swift files do not port that runtime to iPadOS, translate D3D12 to Metal, or execute Xbox console packages. Selecting a folder is not proof that its contents are supported or executable. Xbox console packages may also be encrypted or platform-specific.

The first iPad beta should be described as a folder-selection and compatibility-inspection prototype, not as a playable GTA VI build or a working Xbox emulator.

## Integration

Add Sources/FolderAccessStore.swift and Sources/FolderPickerView.swift to an iPadOS app target in Xcode, then use FolderPickerView() as the app's root view. The target must include the required SwiftUI and UniformTypeIdentifiers frameworks.

A complete Xcode project, signing configuration, device build, and IPA are not included yet. The Swift source has not been compiled or device-tested in this repository.

## Build and validation status

The repository's current .github/workflows/ci.yml runs Windows Rust Clippy and Rust tests only. It does not compile the iPadOS Swift sources. The latest run failed during Clippy in the existing victory-gpu Rust crate, before tests ran; that failure is separate from the iPadOS folder-picker code.

Before distributing a beta, add an Xcode project and a macOS/iOS build workflow, compile with the deployment target selected for the supported iPad models, and test folder selection, bookmark restoration, permission renewal, cancellation, large directories, and unreadable files on a physical iPad.

## User-provided game files

Users should select files they lawfully own. The app currently reads folder metadata only. It does not decrypt, modify, or launch game packages.
