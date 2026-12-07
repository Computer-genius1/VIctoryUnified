import SwiftUI
import UniformTypeIdentifiers

private enum LauncherPage: String, CaseIterable, Identifiable {
    case play = "Play"
    case options = "Game Options"
    case tools = "Tools"

    var id: String { rawValue }

    var symbol: String {
        switch self {
        case .play: "play.rectangle.fill"
        case .options: "slider.horizontal.3"
        case .tools: "wrench.and.screwdriver.fill"
        }
    }

    var subtitle: String {
        switch self {
        case .play: "Your library and launch status"
        case .options: "Graphics, display and performance"
        case .tools: "Maintenance and save utilities"
        }
    }
}

private enum PerformancePreset: String, CaseIterable, Identifiable {
    case maxPerformance = "Max performance"
    case balanced = "Balanced"
    case quality = "Quality"

    var id: String { rawValue }

    var detail: String {
        switch self {
        case .maxPerformance: "Prioritizes speed and lower render scale."
        case .balanced: "The Windows launcher's everyday starting point."
        case .quality: "Prioritizes a sharper image."
        }
    }

    var symbol: String {
        switch self {
        case .maxPerformance: "speedometer"
        case .balanced: "scale.3d"
        case .quality: "sparkles"
        }
    }
}

/// Native iPad adaptation of the Windows launcher layout.
/// Runtime-dependent actions remain visibly unavailable until an iPad runtime exists.
struct FolderPickerView: View {
    @StateObject private var folderAccess = FolderAccessStore()
    @State private var page: LauncherPage? = .play
    @State private var isShowingFolderPicker = false
    @State private var preset: PerformancePreset = .balanced
    @State private var renderScale = 0.5
    @State private var frameRate = "30 FPS"
    @State private var consoleProfile = "Series S"
    @State private var vsync = false
    @State private var fpsCounter = true
    @State private var textureQuality = "Full"
    @State private var frameGeneration = "Off"
    @State private var showAdvanced = false

    private let accent = Color(red: 0.24, green: 0.84, blue: 0.55)

    var body: some View {
        NavigationSplitView {
            sidebar
                .navigationSplitViewColumnWidth(min: 230, ideal: 260, max: 300)
        } detail: {
            detail
        }
        .tint(accent)
        .preferredColorScheme(.dark)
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

    private var sidebar: some View {
        List(selection: $page) {
            Section {
                VStack(alignment: .leading, spacing: 5) {
                    HStack(spacing: 9) {
                        Image(systemName: "gamecontroller.fill")
                            .font(.title2)
                            .foregroundStyle(accent)
                        Text("VIctoryUnified")
                            .font(.title3.weight(.bold))
                            .lineLimit(1)
                    }
                    Text("iPad edition · Version 1.0 Beta 1")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                .padding(.vertical, 12)
                .listRowBackground(Color.clear)
            }

            Section("LAUNCHER") {
                ForEach(LauncherPage.allCases) { item in
                    Label {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.rawValue).font(.body.weight(.medium))
                            Text(item.subtitle).font(.caption2).foregroundStyle(.secondary)
                        }
                    } icon: {
                        Image(systemName: item.symbol)
                            .foregroundStyle(page == item ? accent : .secondary)
                    }
                    .tag(item as LauncherPage?)
                    .padding(.vertical, 4)
                }
            }

            Section {
                Label("iPad runtime not installed", systemImage: "info.circle")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .listStyle(.sidebar)
        .navigationTitle("VIctoryUnified")
    }

    private var detail: some View {
        Group {
            switch page ?? .play {
            case .play: playPage
            case .options: optionsPage
            case .tools: toolsPage
            }
        }
        .frame(maxWidth: 1100)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(Color(uiColor: .systemBackground))
        .toolbar {
            ToolbarItem(placement: .principal) {
                Text(page?.rawValue ?? "Play")
                    .font(.headline)
            }
        }
    }

    private var playPage: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                pageHeading("Ready when you are.", subtitle: "Choose your own game-data folder and review its contents.")
                runtimeNotice

                sectionTitle("GAME FOLDER", trailing: folderAccess.folderName == nil ? "Not selected" : "Selected")
                folderCard

                sectionTitle("PERFORMANCE PRESET", trailing: "Preview")
                VStack(spacing: 10) {
                    ForEach(PerformancePreset.allCases) { item in
                        Button {
                            preset = item
                            switch item {
                            case .maxPerformance: renderScale = 0.5
                            case .balanced: renderScale = 0.5
                            case .quality: renderScale = 0.67
                            }
                        } label: {
                            HStack(spacing: 14) {
                                Image(systemName: item.symbol)
                                    .font(.title2)
                                    .foregroundStyle(preset == item ? accent : .secondary)
                                    .frame(width: 34)
                                VStack(alignment: .leading, spacing: 4) {
                                    Text(item.rawValue).font(.headline)
                                    Text(item.detail).font(.caption).foregroundStyle(.secondary)
                                }
                                Spacer()
                                if preset == item {
                                    Image(systemName: "checkmark.circle.fill")
                                        .foregroundStyle(accent)
                                }
                            }
                            .padding(15)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(preset == item ? accent.opacity(0.12) : Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 15))
                            .overlay(RoundedRectangle(cornerRadius: 15).stroke(preset == item ? accent.opacity(0.65) : Color.clear, lineWidth: 1))
                        }
                        .buttonStyle(.plain)
                    }
                }

                HStack(spacing: 12) {
                    Label("Upscaling: FSR", systemImage: "arrow.up.left.and.arrow.down.right")
                    Spacer()
                    Label("Frame gen: \(frameGeneration)", systemImage: "sparkles")
                }
                .font(.caption.weight(.medium))
                .foregroundStyle(.secondary)
                .padding(14)
                .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))

                NavigationLink {
                    PlayableCityDemoView()
                } label: {
                    HStack(spacing: 14) {
                        Image(systemName: "building.2.crop.circle.fill")
                            .font(.system(size: 30))
                            .foregroundStyle(accent)
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Play the City Demo")
                                .font(.headline)
                            Text("A small 3D free-roam prototype with touch movement and a drivable car.")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        Image(systemName: "arrow.up.right")
                            .foregroundStyle(.secondary)
                    }
                    .padding(16)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16))
                }
                .buttonStyle(.plain)

                Button {} label: {
                    Label("Xbox game launch unavailable", systemImage: "play.fill")
                        .font(.headline)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 15)
                }
                .buttonStyle(.borderedProminent)
                .disabled(true)

                Text("The current engine launches through Windows APIs and Direct3D 12. This iPad build is the native launcher interface and folder inspector; it cannot start the Windows runtime.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
            .padding(24)
        }
    }

    private var folderCard: some View {
        VStack(alignment: .leading, spacing: 15) {
            HStack(spacing: 12) {
                Image(systemName: "folder.fill")
                    .font(.system(size: 28))
                    .foregroundStyle(accent)
                VStack(alignment: .leading, spacing: 3) {
                    Text(folderAccess.folderName ?? "No game folder selected")
                        .font(.headline)
                        .lineLimit(2)
                    Text(folderAccess.folderName == nil ? "Select a folder from the Files app." : "Read-only access · Your files are not changed")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer(minLength: 0)
            }

            if folderAccess.isScanning {
                ProgressView("Inspecting folder…")
            } else if let summary = folderAccess.scanSummary {
                HStack(spacing: 0) {
                    metric("\(summary.fileCount)", "Files")
                    Spacer()
                    metric("\(summary.directoryCount)", "Folders")
                    Spacer()
                    metric(Self.formattedSize(summary.totalBytes), "Total size")
                }
                if !summary.extensions.isEmpty {
                    Text("File types: " + summary.extensions.sorted { $0.value > $1.value }.prefix(8).map { ".\($0.key) (\($0.value))" }.joined(separator: " · "))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                if summary.skippedEntries > 0 {
                    Label("\(summary.skippedEntries) item(s) could not be inspected.", systemImage: "exclamationmark.triangle.fill")
                        .font(.caption)
                        .foregroundStyle(.orange)
                }
            }

            HStack {
                Button {
                    isShowingFolderPicker = true
                } label: {
                    Label(folderAccess.folderName == nil ? "Choose folder" : "Change folder", systemImage: "folder.badge.plus")
                }
                .buttonStyle(.borderedProminent)

                if folderAccess.folderName != nil {
                    Button("Forget", role: .destructive) {
                        folderAccess.forgetFolder()
                    }
                    .buttonStyle(.bordered)
                }
            }

            Text(folderAccess.statusMessage)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .padding(18)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 18))
    }

    private var optionsPage: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                pageHeading("Game Options", subtitle: "The same organized settings areas as the Windows launcher, redesigned for touch.")
                Label("UI preview only · These controls are not connected to an iPad game runtime yet.", systemImage: "info.circle.fill")
                    .font(.footnote)
                    .foregroundStyle(.orange)
                    .padding(14)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(Color.orange.opacity(0.10), in: RoundedRectangle(cornerRadius: 12))

                optionGroup("Graphics and rendering", symbol: "display") {
                    Picker("Console profile", selection: $consoleProfile) {
                        Text("Series S").tag("Series S")
                        Text("Series X").tag("Series X")
                    }
                    .pickerStyle(.segmented)
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text("Render scale")
                            Spacer()
                            Text("\(Int(renderScale * 100))%").monospacedDigit().foregroundStyle(.secondary)
                        }
                        Slider(value: $renderScale, in: 0.2...1.0, step: 0.05)
                    }
                    Picker("Texture quality", selection: $textureQuality) {
                        Text("Full").tag("Full")
                        Text("Half").tag("Half")
                        Text("Quarter").tag("Quarter")
                    }
                }

                optionGroup("DLSS and upscaling", symbol: "arrow.up.left.and.arrow.down.right") {
                    Label("AMD FSR", systemImage: "checkmark.circle.fill")
                        .foregroundStyle(accent)
                    Text("Native NVIDIA DLSS and OptiScaler are Windows graphics integrations and are not available in this iPad build.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                optionGroup("Frame Generation", symbol: "sparkles") {
                    Picker("Frame generation", selection: $frameGeneration) {
                        Text("Off").tag("Off")
                        Text("DLSS").tag("DLSS")
                        Text("Optical Flow").tag("Optical Flow")
                        Text("OptiScaler").tag("OptiScaler")
                    }
                    .pickerStyle(.menu)
                    Text("Windows frame-generation backends depend on the Direct3D 12 runtime and compatible PC drivers.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                optionGroup("Display and resolution", symbol: "rectangle.inset.filled") {
                    Picker("Frame-rate cap", selection: $frameRate) {
                        Text("30 FPS").tag("30 FPS")
                        Text("60 FPS").tag("60 FPS")
                        Text("120 FPS").tag("120 FPS")
                        Text("Uncapped").tag("Uncapped")
                    }
                    Toggle("VSync", isOn: $vsync)
                    Toggle("FPS counter", isOn: $fpsCounter)
                }

                optionGroup("Controls", symbol: "gamecontroller") {
                    Label("Touch controls", systemImage: "hand.tap")
                    Text("Controller and keyboard mappings will be added when the iPad input/runtime layer is implemented.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                optionGroup("Lighting and visual effects", symbol: "sun.max") {
                    Label("Visual effect controls", systemImage: "slider.horizontal.3")
                    Text("Windows renderer options are shown here as a design reference; no iPad graphics backend is connected.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                optionGroup("Performance optimizations", symbol: "gauge.with.dots.needle.67percent") {
                    Label("CPU/GPU synchronization", systemImage: "cpu")
                    Label("Memory management", systemImage: "memorychip")
                    Label("Texture streaming", systemImage: "square.stack.3d.up")
                    Text("These options require the engine's platform-specific implementation.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                DisclosureGroup("Advanced and experimental settings", isExpanded: $showAdvanced) {
                    Text("The Windows launcher exposes advanced VICTORY_* environment variables and validation. The iPad version will need an ARM64/Metal configuration layer before those values can be applied.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .padding(.top, 8)
                }
                .padding(16)
                .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 14))
            }
            .padding(24)
        }
    }

    private var toolsPage: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                pageHeading("Tools", subtitle: "A touch-friendly home for the utilities in the Windows launcher.")
                Label("Windows-only tools are listed for parity. They are not executable on iPadOS yet.", systemImage: "info.circle.fill")
                    .font(.footnote)
                    .foregroundStyle(.orange)
                    .padding(14)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(Color.orange.opacity(0.10), in: RoundedRectangle(cornerRadius: 12))

                toolCard("Shader cache preparation", detail: "Rebuild translated shader caches before launching.", symbol: "memorychip", status: "Requires Windows D3D12 runtime")
                toolCard("Import a save", detail: "Restore a user-owned save folder or ZIP, with a backup first.", symbol: "square.and.arrow.down", status: "Not connected")
                toolCard("Export saves", detail: "Create a portable archive of supported Story Mode saves.", symbol: "square.and.arrow.up", status: "Not connected")
                toolCard("Resizable BAR check", detail: "Inspect the PC GPU's Resizable BAR configuration.", symbol: "gpu", status: "PC hardware only")

                VStack(alignment: .leading, spacing: 8) {
                    Label("Folder inventory", systemImage: "folder.badge.gearshape")
                        .font(.headline)
                    Text("The iPad beta can already select a folder, retain permission with a security-scoped bookmark, and inspect file metadata without modifying the selected contents.")
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                    Button("Go to Play") { page = .play }
                        .buttonStyle(.bordered)
                }
                .padding(18)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16))
            }
            .padding(24)
        }
    }

    private var runtimeNotice: some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: "desktopcomputer")
                .font(.title2)
                .foregroundStyle(.orange)
            VStack(alignment: .leading, spacing: 4) {
                Text("Windows engine · iPad interface")
                    .font(.headline)
                Text("The existing engine is built for Windows x64 and Direct3D 12. This beta brings its launcher experience to iPad; the game runtime still needs a native port.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.orange.opacity(0.10), in: RoundedRectangle(cornerRadius: 14))
    }

    private func pageHeading(_ title: String, subtitle: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title)
                .font(.largeTitle.weight(.bold))
                .tracking(-0.5)
            Text(subtitle)
                .font(.subheadline)
                .foregroundStyle(.secondary)
        }
        .padding(.bottom, 2)
    }

    private func sectionTitle(_ title: String, trailing: String) -> some View {
        HStack {
            Text(title)
                .font(.caption.weight(.bold))
                .tracking(1.1)
                .foregroundStyle(.secondary)
            Spacer()
            Text(trailing)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private func optionGroup<Content: View>(_ title: String, symbol: String, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Label(title, systemImage: symbol)
                .font(.headline)
            content()
        }
        .padding(17)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16))
    }

    private func toolCard(_ title: String, detail: String, symbol: String, status: String) -> some View {
        HStack(alignment: .top, spacing: 14) {
            Image(systemName: symbol)
                .font(.title2)
                .foregroundStyle(.secondary)
                .frame(width: 34)
            VStack(alignment: .leading, spacing: 5) {
                Text(title).font(.headline)
                Text(detail).font(.subheadline).foregroundStyle(.secondary)
                Text(status.uppercased())
                    .font(.caption2.weight(.bold))
                    .tracking(0.5)
                    .foregroundStyle(.orange)
                    .padding(.top, 3)
            }
            Spacer()
        }
        .padding(17)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color(uiColor: .secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16))
    }

    private func metric(_ value: String, _ label: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(value).font(.title3.weight(.semibold).monospacedDigit())
            Text(label).font(.caption).foregroundStyle(.secondary)
        }
    }

    private static func formattedSize(_ bytes: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: bytes, countStyle: .file)
    }
}
