import Foundation
import Combine

/// A read-only inventory of a user-selected directory.
struct FolderScanSummary: Sendable {
    let fileCount: Int
    let directoryCount: Int
    let totalBytes: Int64
    let extensions: [String: Int]
    let skippedEntries: Int
}

/// Owns the user-selected game-data folder and its security-scoped access.
/// This iPadOS front end inventories files; it does not execute game binaries.
@MainActor
final class FolderAccessStore: ObservableObject {
    @Published private(set) var folderName: String?
    @Published private(set) var scanSummary: FolderScanSummary?
    @Published private(set) var statusMessage = "Choose a folder containing your game files."
    @Published private(set) var isScanning = false

    private let bookmarkKey = "VIctoryUnified.selectedGameFolderBookmark"
    private var activeFolderURL: URL?
    private var scanTask: Task<Void, Never>?
    private var scanGeneration = UUID()

    func selectFolder(_ url: URL) {
        releaseCurrentFolder()

        guard url.startAccessingSecurityScopedResource() else {
            statusMessage = "iPadOS did not grant access. Choose the folder again in Files."
            return
        }

        do {
            let bookmark = try url.bookmarkData(
                options: [],
                includingResourceValuesForKeys: nil,
                relativeTo: nil
            )
            UserDefaults.standard.set(bookmark, forKey: bookmarkKey)
            activeFolderURL = url
            folderName = url.lastPathComponent
            scanSummary = nil
            scanFolder(url)
        } catch {
            url.stopAccessingSecurityScopedResource()
            statusMessage = "Could not save folder access: \(error.localizedDescription)"
        }
    }

    func restorePreviousFolder() {
        guard let bookmark = UserDefaults.standard.data(forKey: bookmarkKey) else { return }

        var restoredURL: URL?
        do {
            var isStale = false
            let url = try URL(
                resolvingBookmarkData: bookmark,
                options: [],
                relativeTo: nil,
                bookmarkDataIsStale: &isStale
            )

            guard url.startAccessingSecurityScopedResource() else {
                statusMessage = "Folder permission needs renewal. Choose the folder again."
                return
            }
            restoredURL = url

            if isStale {
                let refreshedBookmark = try url.bookmarkData(
                    options: [],
                    includingResourceValuesForKeys: nil,
                    relativeTo: nil
                )
                UserDefaults.standard.set(refreshedBookmark, forKey: bookmarkKey)
            }

            activeFolderURL = url
            folderName = url.lastPathComponent
            scanSummary = nil
            scanFolder(url)
        } catch {
            restoredURL?.stopAccessingSecurityScopedResource()
            statusMessage = "The saved folder is unavailable. Choose it again in Files."
        }
    }

    func forgetFolder() {
        releaseCurrentFolder()
        UserDefaults.standard.removeObject(forKey: bookmarkKey)
        folderName = nil
        scanSummary = nil
        statusMessage = "Folder access removed. Choose a folder to begin."
    }

    func reportPickerError(_ error: Error) {
        statusMessage = "Could not open the selected folder: \(error.localizedDescription)"
    }

    private func scanFolder(_ url: URL) {
        scanTask?.cancel()
        let generation = UUID()
        scanGeneration = generation
        isScanning = true
        statusMessage = "Scanning the selected folder…"

        scanTask = Task.detached(priority: .userInitiated) { [weak self] in
            let summary = Self.enumerateFolder(url)
            await MainActor.run {
                guard let self, self.scanGeneration == generation else { return }
                self.scanSummary = summary
                self.isScanning = false
                self.scanTask = nil
                self.statusMessage = summary.skippedEntries == 0
                    ? "Folder scan complete. File-format validation is not implemented yet."
                    : "Scan complete, but \(summary.skippedEntries) item(s) could not be inspected."
            }
        }
    }

    nonisolated private static func enumerateFolder(_ url: URL) -> FolderScanSummary {
        var fileCount = 0
        var directoryCount = 0
        var totalBytes: Int64 = 0
        var extensions: [String: Int] = [:]
        var skippedEntries = 0

        let resourceKeys: Set<URLResourceKey> = [.isDirectoryKey, .fileSizeKey]
        guard let enumerator = FileManager.default.enumerator(
            at: url,
            includingPropertiesForKeys: Array(resourceKeys),
            options: [.skipsHiddenFiles],
            errorHandler: { _, _ in
                skippedEntries += 1
                return true
            }
        ) else {
            return FolderScanSummary(
                fileCount: 0,
                directoryCount: 0,
                totalBytes: 0,
                extensions: [:],
                skippedEntries: 1
            )
        }

        for case let fileURL as URL in enumerator {
            if Task.isCancelled { break }

            guard let values = try? fileURL.resourceValues(forKeys: resourceKeys) else {
                skippedEntries += 1
                continue
            }

            if values.isDirectory == true {
                directoryCount += 1
                continue
            }

            fileCount += 1
            let fileSize = Int64(values.fileSize ?? 0)
            let (newTotal, overflow) = totalBytes.addingReportingOverflow(fileSize)
            totalBytes = overflow ? Int64.max : newTotal

            let fileExtension = fileURL.pathExtension.lowercased()
            if !fileExtension.isEmpty {
                extensions[fileExtension, default: 0] += 1
            }
        }

        return FolderScanSummary(
            fileCount: fileCount,
            directoryCount: directoryCount,
            totalBytes: totalBytes,
            extensions: extensions,
            skippedEntries: skippedEntries
        )
    }

    private func releaseCurrentFolder() {
        scanGeneration = UUID()
        scanTask?.cancel()
        scanTask = nil
        isScanning = false
        activeFolderURL?.stopAccessingSecurityScopedResource()
        activeFolderURL = nil
    }
}
