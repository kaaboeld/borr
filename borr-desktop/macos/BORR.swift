import AppKit
import UniformTypeIdentifiers

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var window: NSWindow!
    private let mode = NSSegmentedControl(labels: ["Pack", "Unpack"], trackingMode: .selectOne, target: nil, action: nil)
    private let pathField = NSTextField(string: "")
    private let keyField = NSSecureTextField(string: "")
    private let outField = NSTextField(string: "")
    private let video = NSSlider(value: 0, minValue: 0, maxValue: 9, target: nil, action: nil)
    private let videoValue = NSTextField(labelWithString: "Original — keep the source video")
    private let textCheck = NSButton(checkboxWithTitle: "Progressive — compress the meaning", target: nil, action: nil)
    private let status = NSTextField(wrappingLabelWithString: "Choose a file or folder, enter the key, then pack.")
    private let runButton = NSButton(title: "Pack", target: nil, action: nil)
    private var pathLabel: NSTextField!
    private var outLabel: NSTextField!
    private var videoRow: NSStackView!
    private var textRow: NSStackView!
    private let grid = NSStackView()

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        buildMenu()
        buildWindow()
        NSApp.activate(ignoringOtherApps: true)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    private func buildMenu() {
        let menu = NSMenu()
        let appItem = NSMenuItem()
        menu.addItem(appItem)
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Quit BORR", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        appItem.submenu = appMenu
        NSApp.mainMenu = menu
    }

    private func buildWindow() {
        window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 560, height: 480),
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.title = "BORR"
        window.center()

        mode.selectedSegment = 0
        mode.target = self
        mode.action = #selector(modeChanged)

        pathField.placeholderString = "File or folder to pack"
        keyField.placeholderString = "Key"
        outField.placeholderString = "Optional output path"
        video.numberOfTickMarks = 10
        video.allowsTickMarkValuesOnly = true
        video.tickMarkPosition = .below
        video.isContinuous = true
        video.target = self
        video.action = #selector(videoChanged)
        videoValue.font = .systemFont(ofSize: 12)
        videoChanged()
        textCheck.state = .on
        status.maximumNumberOfLines = 3
        status.preferredMaxLayoutWidth = 512

        let choose = NSButton(title: "Choose…", target: self, action: #selector(choosePath))
        runButton.target = self
        runButton.action = #selector(runJob)
        runButton.keyEquivalent = "\r"

        let pathRow = row(pathField, choose)
        let videoBlock = NSStackView(views: [video, videoValue])
        videoBlock.orientation = .vertical
        videoBlock.alignment = .leading
        videoBlock.spacing = 4
        let pathBlock = labeled("Path", pathRow)
        pathLabel = pathBlock.views.first as? NSTextField
        let outBlock = labeled("Out", outField)
        outLabel = outBlock.views.first as? NSTextField
        videoRow = labeled("Video", videoBlock)
        textRow = labeled("Text", textCheck)
        grid.setViews([
            labeled("Mode", mode),
            pathBlock,
            labeled("Key", keyField),
            outBlock,
            videoRow,
            textRow,
            runButton,
            status,
        ], in: .leading)
        grid.orientation = .vertical
        grid.alignment = .leading
        grid.spacing = 12
        grid.translatesAutoresizingMaskIntoConstraints = false

        let content = NSView()
        content.addSubview(grid)
        window.contentView = content
        NSLayoutConstraint.activate([
            grid.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 24),
            grid.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -24),
            grid.topAnchor.constraint(equalTo: content.topAnchor, constant: 24),
            grid.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -24),
            pathRow.widthAnchor.constraint(equalTo: grid.widthAnchor),
            pathField.widthAnchor.constraint(greaterThanOrEqualToConstant: 320),
            keyField.widthAnchor.constraint(equalTo: grid.widthAnchor),
            outField.widthAnchor.constraint(equalTo: grid.widthAnchor),
            videoBlock.widthAnchor.constraint(equalTo: grid.widthAnchor),
            video.widthAnchor.constraint(equalTo: videoBlock.widthAnchor),
            status.widthAnchor.constraint(equalTo: grid.widthAnchor),
        ])
        fitWindow()
        window.makeKeyAndOrderFront(nil)
    }

    private func fitWindow() {
        grid.layoutSubtreeIfNeeded()
        let height = ceil(grid.fittingSize.height) + 48
        window.setContentSize(NSSize(width: 560, height: height))
    }

    private func labeled(_ title: String, _ view: NSView) -> NSStackView {
        let label = NSTextField(labelWithString: title)
        label.font = .boldSystemFont(ofSize: 12)
        let stack = NSStackView(views: [label, view])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 4
        return stack
    }

    private func row(_ left: NSView, _ right: NSView) -> NSStackView {
        let stack = NSStackView(views: [left, right])
        stack.orientation = .horizontal
        stack.spacing = 8
        return stack
    }

    @objc private func modeChanged() {
        let packing = mode.selectedSegment == 0
        pathLabel.stringValue = packing ? "Path" : "Archive"
        outLabel.stringValue = packing ? "Out" : "Folder"
        pathField.placeholderString = packing ? "File or folder to pack" : "Archive .borr"
        outField.placeholderString = packing ? "Optional .borr path" : "Optional output folder"
        videoRow.isHidden = !packing
        textRow.isHidden = !packing
        runButton.title = packing ? "Pack" : "Unpack"
        status.stringValue = packing
            ? "Choose a file or folder, enter the key, then pack."
            : "Choose a .borr archive, enter the key, then unpack."
        fitWindow()
    }

    @objc private func videoChanged() {
        let level = Int(video.doubleValue.rounded())
        video.doubleValue = Double(level)
        switch level {
        case 0:
            videoValue.stringValue = "Original — keep the source video"
        case 1:
            videoValue.stringValue = "1 — light compression"
        case 5:
            videoValue.stringValue = "5 — medium compression"
        case 9:
            videoValue.stringValue = "9 — strong compression"
        default:
            videoValue.stringValue = "\(level)"
        }
    }

    @objc private func choosePath() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = mode.selectedSegment == 0
        panel.allowsMultipleSelection = false
        if mode.selectedSegment == 1 {
            panel.allowedContentTypes = [UTType(filenameExtension: "borr") ?? .data]
        }
        if panel.runModal() == .OK, let url = panel.url {
            pathField.stringValue = url.path
        }
    }

    @objc private func runJob() {
        let path = pathField.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        let key = keyField.stringValue
        let out = outField.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        if path.isEmpty {
            status.stringValue = "Choose a path first."
            return
        }
        if key.isEmpty {
            status.stringValue = "The key is required."
            return
        }
        guard let cli = Bundle.main.url(forResource: "borr", withExtension: nil) else {
            status.stringValue = "The borr CLI is missing from the app."
            return
        }

        var args = [mode.selectedSegment == 0 ? "pack" : "unpack", path, "--key", key]
        if mode.selectedSegment == 0 {
            let choice = Int(video.doubleValue.rounded())
            args.append(contentsOf: ["--video", choice == 0 ? "original" : String(choice)])
            args.append(contentsOf: ["--text", textCheck.state == .on ? "progressive" : "asis"])
        }
        if !out.isEmpty {
            args.append(contentsOf: ["--out", out])
        }

        runButton.isEnabled = false
        status.stringValue = "Working…"
        DispatchQueue.global(qos: .userInitiated).async {
            let process = Process()
            process.executableURL = cli
            process.arguments = args
            let pipe = Pipe()
            process.standardOutput = pipe
            process.standardError = pipe
            do {
                try process.run()
                process.waitUntilExit()
                let data = pipe.fileHandleForReading.readDataToEndOfFile()
                let text = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                DispatchQueue.main.async {
                    self.runButton.isEnabled = true
                    if process.terminationStatus == 0 {
                        self.status.stringValue = text.isEmpty ? "Done." : text
                    } else {
                        self.status.stringValue = text.isEmpty ? "The run failed." : text
                    }
                }
            } catch {
                DispatchQueue.main.async {
                    self.runButton.isEnabled = true
                    self.status.stringValue = error.localizedDescription
                }
            }
        }
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.run()
