import SwiftUI
import UniformTypeIdentifiers

/// Presents the native iPadOS Files folder picker.
struct FolderPickerView: View {
    @StateObject private var folderAccess = FolderAccessStore()
    @State private var isShowingFolderPicker = false

    var body: some View {
        NavigationStack {
            VStack(spacing: 24) {
                Image(systemName: "folder.badge.gearshape")
                    .font(.system(size: 56, weight: .light))
                    .foregroundStyle(.tint)

                VStack(spacing: 8) {
                    Text("Choose Your Game Folder")
                        .font(.title2.weight(.semibold))
                    Text("Select a folder containing your own game files. VIctoryUnified will inspect the folder without copying or modifying its contents.")
                        .font(.body)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                }

                Button {
                    isShowingFolderPicker = true
                } label: {
                    Label(
                        folderAccess.folderName == nil ? "Choose Game Folder" : "Change Game Folder",
                        systemImage: "folder"
                    )
                    .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)

                if let folderName = folderAccess.folderName {
                    folderDetails(folderName)
                }

                Text(folderAccess.statusMessage)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)

                Spacer(minLength: 0)
            }
            .padding(24)
            .navigationTitle("VIctoryUnified")
            .navigationBarTitleDisplayMode(.inline)
            .fileImporter(
                isPresented: $isShowingFolderPicker,
                allowedContentTypes: [.directory],
                allowsMultipleSelection: false
            ) { result in
                switch result {
                case .success(let urls):
                    if let selectedURL = urls.first {
                        folderAccess.selectFolder(selectedURL)
                    }
                case .failure(let error):
                    folderAccess.reportPickerError(error)
                }
            }
            .task {
                folderAccess.restorePreviousFolder()
            }
        }
    }

    @ViewBuilder
    private func folderDetails(_ folderName: String) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Label(folderName, systemImage: "folder.fill")
                .font(.headline)
                .lineLimit(2)

            if folderAccess.isScanning {
                ProgressView("Inspecting folder…")
            } else if let summary = folderAccess.scanSummary {
                HStack {
                    metric("\(summary.fileCount)", label: "Files")
                    Spacer()
                    metric("\(summary.directoryCount)", label: "Folders")
                    Spacer()
                    metric(Self.formattedSize(summary.totalBytes), label: "Total size")
                }

                if !summary.extensions.isEmpty {
                    Text(
                        "File types: " + summary.extensions
                            .sorted { $0.value > $1.value }
                            .prefix(8)
                            .map { ".\($0.key) (\($0.value))" }
                            .joined(separator: " · ")
                    )
                    .font(.caption)
                    .foregroundStyle(.secondary)
                }

                if summary.skippedEntries > 0 {
                    Label(
                        "\(summary.skippedEntries) item(s) could not be inspected.",
                        systemImage: "exclamationmark.triangle"
                    )
                    .font(.footnote)
                    .foregroundStyle(.orange)
                }

                Text("This is a folder inventory only. It does not verify that Xbox packages or other game files can run on iPadOS.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)

                Button("Forget Selected Folder", role: .destructive) {
                    folderAccess.forgetFolder()
                }
                .font(.footnote)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding()
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 18))
    }

    private func metric(_ value: String, label: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(value)
                .font(.title3.weight(.semibold).monospacedDigit())
            Text(label)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private static func formattedSize(_ bytes: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: bytes, countStyle: .file)
    }
}
