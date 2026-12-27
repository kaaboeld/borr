import AppKit
import UniformTypeIdentifiers

/// Keys are made here, never typed: 160 random bits as eight groups of four.
/// The alphabet has no I, L, O, or U, so a key can be read aloud.
enum ArchiveKey {
    private static let alphabet = Array("0123456789ABCDEFGHJKMNPQRSTVWXYZ")

    static func generate() -> String {
        var random = SystemRandomNumberGenerator()
        return (0..<8).map { _ in
            String((0..<4).map { _ in alphabet.randomElement(using: &random)! })
        }.joined(separator: "-")
    }

    /// Forgives case and stray spaces in a generated key. Any other key,
    /// such as a password from an older archive, is passed on as typed.
    static func normalize(_ typed: String) -> String {
        let candidate = typed.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        let groups = candidate.split(separator: "-", omittingEmptySubsequences: false)
        let generated = groups.count == 8 && groups.allSatisfy { group in
            group.count == 4 && group.allSatisfy(alphabet.contains)
        }
        return generated ? candidate : typed
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private var window: NSWindow!
    private let mode = NSSegmentedControl(labels: ["Pack", "Unpack"], trackingMode: .selectOne, target: nil, action: nil)
    private let pathField = NSTextField(string: "")
    private let keyField = NSTextField(string: "")
    private let folderField = NSTextField(string: "")
    private let video = NSSlider(value: 0, minValue: 0, maxValue: 9, target: nil, action: nil)
    private let videoValue = NSTextField(labelWithString: "Original — keep the source video")
    private let textCheck = NSButton(checkboxWithTitle: "Meaning — rewrite text and re-encode pictures", target: nil, action: nil)
    private let status = NSTextField(wrappingLabelWithString: "")
    private let runButton = NSButton(title: "Pack", target: nil, action: nil)
    private let sealedKey = NSTextField(labelWithString: "")
    private let sealedPath = NSTextField(wrappingLabelWithString: "")
    private let copyButton = NSButton(title: "Copy key", target: nil, action: nil)
    private var pathLabel: NSTextField!
    private var folderLabel: NSTextField!
    private var keyRow: NSStackView!
    private var videoRow: NSStackView!
    private var textRow: NSStackView!
    private let grid = NSStackView()
    private let result = NSStackView()
    private var process: Process?
    private var archive: URL?
    private var keyCopied = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        buildMenu()
        buildWindow()
        NSApp.activate(ignoringOtherApps: true)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        confirmKeyIsSaved() ? .terminateNow : .terminateCancel
    }

    func applicationWillTerminate(_ notification: Notification) {
        // An archive finished after this point would have a key nobody saw.
        process?.terminate()
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        confirmKeyIsSaved()
    }

    private func buildMenu() {
        let menu = NSMenu()
        let appItem = NSMenuItem()
        menu.addItem(appItem)
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "About BORR", action: #selector(NSApplication.orderFrontStandardAboutPanel(_:)), keyEquivalent: "")
        appMenu.addItem(NSMenuItem.separator())
        appMenu.addItem(withTitle: "Quit BORR", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        appItem.submenu = appMenu

        // Without an Edit menu, copy and paste shortcuts do nothing.
        let editItem = NSMenuItem()
        menu.addItem(editItem)
        let editMenu = NSMenu(title: "Edit")
        editMenu.addItem(withTitle: "Cut", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        editMenu.addItem(withTitle: "Copy", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        editMenu.addItem(withTitle: "Paste", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        editMenu.addItem(withTitle: "Select All", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        editItem.submenu = editMenu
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
        window.delegate = self
        window.center()

        mode.selectedSegment = 0
        mode.target = self
        mode.action = #selector(modeChanged)

        keyField.placeholderString = "Paste the key you were given"
        keyField.font = .monospacedSystemFont(ofSize: 13, weight: .regular)
        video.numberOfTickMarks = 10
        video.allowsTickMarkValuesOnly = true
        video.tickMarkPosition = .below
        video.isContinuous = true
        video.target = self
        video.action = #selector(videoChanged)
        videoValue.font = .systemFont(ofSize: 12)
        videoChanged()
        textCheck.state = .off
        status.maximumNumberOfLines = 3
        status.preferredMaxLayoutWidth = 512

        let choose = NSButton(title: "Choose…", target: self, action: #selector(choosePath))
        runButton.target = self
        runButton.action = #selector(runJob)
        runButton.keyEquivalent = "\r"

        let chooseOut = NSButton(title: "Choose…", target: self, action: #selector(chooseFolder))

        let pathRow = row(pathField, choose)
        let folderRow = row(folderField, chooseOut)
        let videoBlock = NSStackView(views: [video, videoValue])
        videoBlock.orientation = .vertical
        videoBlock.alignment = .leading
        videoBlock.spacing = 4
        let pathBlock = labeled("Path", pathRow)
        pathLabel = pathBlock.views.first as? NSTextField
        let folderBlock = labeled("Save to", folderRow)
        folderLabel = folderBlock.views.first as? NSTextField
        keyRow = labeled("Key", keyField)
        videoRow = labeled("Video", videoBlock)
        textRow = labeled("Content", textCheck)
        grid.setViews([
            labeled("Mode", mode),
            pathBlock,
            keyRow,
            folderBlock,
            videoRow,
            textRow,
            runButton,
            status,
        ], in: .leading)
        grid.orientation = .vertical
        grid.alignment = .leading
        grid.spacing = 12
        grid.translatesAutoresizingMaskIntoConstraints = false

        buildResult()

        let content = NSView()
        content.addSubview(grid)
        content.addSubview(result)
        window.contentView = content
        NSLayoutConstraint.activate([
            grid.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 24),
            grid.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -24),
            grid.topAnchor.constraint(equalTo: content.topAnchor, constant: 24),
            result.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 24),
            result.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -24),
            result.topAnchor.constraint(equalTo: content.topAnchor, constant: 24),
            pathRow.widthAnchor.constraint(equalTo: grid.widthAnchor),
            pathField.widthAnchor.constraint(greaterThanOrEqualToConstant: 320),
            keyField.widthAnchor.constraint(equalTo: grid.widthAnchor),
            folderRow.widthAnchor.constraint(equalTo: grid.widthAnchor),
            videoBlock.widthAnchor.constraint(equalTo: grid.widthAnchor),
            video.widthAnchor.constraint(equalTo: videoBlock.widthAnchor),
            status.widthAnchor.constraint(equalTo: grid.widthAnchor),
        ])
        modeChanged()
        window.makeKeyAndOrderFront(nil)
    }

    /// What the window shows once an archive is ready. The key appears only here.
    private func buildResult() {
        let title = NSTextField(labelWithString: "Sealed. This is the key.")
        title.font = .boldSystemFont(ofSize: 17)
        sealedKey.font = .monospacedSystemFont(ofSize: 17, weight: .semibold)
        sealedKey.isSelectable = true
        sealedKey.setAccessibilityLabel("Key")
        let warning = NSTextField(wrappingLabelWithString: "It is shown once, and BORR does not keep it. Without this key nobody can open the archive, not even you. Save it before you close this window.")
        warning.preferredMaxLayoutWidth = 512
        sealedPath.preferredMaxLayoutWidth = 512
        sealedPath.textColor = .secondaryLabelColor
        copyButton.target = self
        copyButton.action = #selector(copyKey)
        copyButton.keyEquivalent = "\r"
        let buttons = NSStackView(views: [
            copyButton,
            NSButton(title: "Show in Finder", target: self, action: #selector(showArchive)),
            NSButton(title: "Done", target: self, action: #selector(finishResult)),
        ])
        buttons.spacing = 8
        result.setViews([title, sealedKey, warning, sealedPath, buttons], in: .leading)
        result.orientation = .vertical
        result.alignment = .leading
        result.spacing = 14
        result.translatesAutoresizingMaskIntoConstraints = false
        result.isHidden = true
    }

    private func fitWindow() {
        let visible = result.isHidden ? grid : result
        visible.layoutSubtreeIfNeeded()
        let height = ceil(visible.fittingSize.height) + 48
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
        pathLabel.stringValue = packing ? "File or folder" : "Archive"
        folderLabel.stringValue = packing ? "Save to" : "Unpack to"
        pathField.placeholderString = packing ? "What to pack" : "A .borr file"
        folderField.placeholderString = packing ? "Next to the source" : "Next to the archive"
        pathField.stringValue = ""
        folderField.stringValue = ""
        keyField.stringValue = ""
        keyRow.isHidden = packing
        videoRow.isHidden = !packing
        textRow.isHidden = !packing
        runButton.title = packing ? "Pack" : "Unpack"
        status.stringValue = packing
            ? "BORR makes a new key for every archive and shows it when the archive is ready."
            : "Choose an archive and paste its key."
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
            folderField.stringValue = url.deletingLastPathComponent().path
        }
    }

    @objc private func chooseFolder() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.canCreateDirectories = true
        panel.prompt = "Choose"
        if !folderField.stringValue.isEmpty {
            panel.directoryURL = URL(fileURLWithPath: folderField.stringValue)
        }
        if panel.runModal() == .OK, let url = panel.url {
            folderField.stringValue = url.path
        }
    }

    @objc private func runJob() {
        let packing = mode.selectedSegment == 0
        let path = pathField.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        let folder = folderField.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        if path.isEmpty {
            status.stringValue = packing ? "Choose a file or a folder first." : "Choose an archive first."
            return
        }
        let source = URL(fileURLWithPath: path)
        guard FileManager.default.fileExists(atPath: source.path) else {
            status.stringValue = "There is nothing at this path."
            return
        }
        let target = folder.isEmpty ? source.deletingLastPathComponent() : URL(fileURLWithPath: folder)
        var isFolder: ObjCBool = false
        guard FileManager.default.fileExists(atPath: target.path, isDirectory: &isFolder), isFolder.boolValue else {
            status.stringValue = "Choose an existing folder for the result."
            return
        }
        if packing && needsLossWarning() && !confirmMeaningLoss() {
            return
        }
        let key = packing ? ArchiveKey.generate() : ArchiveKey.normalize(keyField.stringValue)
        if key.isEmpty {
            status.stringValue = "Paste the key first."
            return
        }

        let output = packing
            ? freeURL(in: target, name: source.lastPathComponent, suffix: ".borr")
            : freeURL(in: target, name: source.deletingPathExtension().lastPathComponent + "-unpacked", suffix: "")
        var args = [packing ? "pack" : "unpack", source.path, "--key", key, "--out", output.path]
        if packing {
            let choice = Int(video.doubleValue.rounded())
            args.append(contentsOf: ["--video", choice == 0 ? "original" : String(choice)])
            args.append(contentsOf: ["--text", textCheck.state == .on ? "meaning" : "exact"])
        }

        setControls(enabled: false)
        status.stringValue = "Working… Large files can take several minutes."
        DispatchQueue.global(qos: .userInitiated).async {
            let (succeeded, text) = self.runEngine(args)
            DispatchQueue.main.async {
                self.setControls(enabled: true)
                if succeeded && packing {
                    self.showResult(key: key, archive: output)
                } else if succeeded {
                    self.keyField.stringValue = ""
                    self.status.stringValue = "Unpacked to \(output.path)"
                    self.fitWindow()
                    NSWorkspace.shared.activateFileViewerSelecting([output])
                } else {
                    if !packing { self.removeFailedOutput(output) }
                    self.status.stringValue = text.contains("wrong key")
                        ? "This key does not open the archive."
                        : (text.isEmpty ? "The run failed." : text)
                }
            }
        }
    }

    private func runEngine(_ args: [String]) -> (Bool, String) {
        guard let cli = Bundle.main.url(forResource: "borr", withExtension: nil) else {
            return (false, "The borr CLI is missing from the app.")
        }
        let process = Process()
        process.executableURL = cli
        process.arguments = args
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = pipe
        do {
            try process.run()
        } catch {
            return (false, error.localizedDescription)
        }
        self.process = process
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        self.process = nil
        let text = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return (process.terminationStatus == 0, text)
    }

    /// The engine overwrites. A replaced archive would take its key with it,
    /// so every run gets a name that is not taken.
    private func freeURL(in folder: URL, name: String, suffix: String) -> URL {
        var url = folder.appendingPathComponent(name + suffix)
        var number = 2
        while FileManager.default.fileExists(atPath: url.path) {
            url = folder.appendingPathComponent("\(name) \(number)\(suffix)")
            number += 1
        }
        return url
    }

    /// After a wrong key the engine leaves a new folder with only its log.
    private func removeFailedOutput(_ folder: URL) {
        let names = try? FileManager.default.contentsOfDirectory(atPath: folder.path)
        if names == ["unpack.log"] {
            try? FileManager.default.removeItem(at: folder)
        }
    }

    private func setControls(enabled: Bool) {
        for control in [mode, pathField, folderField, keyField, video, textCheck, runButton] as [NSControl] {
            control.isEnabled = enabled
        }
    }

    private func showResult(key: String, archive: URL) {
        self.archive = archive
        keyCopied = false
        sealedKey.stringValue = key
        sealedPath.stringValue = archive.path
        copyButton.title = "Copy key"
        runButton.keyEquivalent = ""
        grid.isHidden = true
        result.isHidden = false
        fitWindow()
    }

    @objc private func copyKey() {
        NSPasteboard.general.clearContents()
        keyCopied = NSPasteboard.general.setString(sealedKey.stringValue, forType: .string)
        copyButton.title = keyCopied ? "Copied" : "Copy key"
    }

    @objc private func showArchive() {
        if let archive { NSWorkspace.shared.activateFileViewerSelecting([archive]) }
    }

    @objc private func finishResult() {
        guard confirmKeyIsSaved() else { return }
        sealedKey.stringValue = ""
        archive = nil
        result.isHidden = true
        grid.isHidden = false
        runButton.keyEquivalent = "\r"
        modeChanged()
    }

    private func needsLossWarning() -> Bool {
        textCheck.state == .on || Int(video.doubleValue.rounded()) > 0
    }

    /// Meaning and a raised video slider do not return the original files.
    private func confirmMeaningLoss() -> Bool {
        let alert = NSAlert()
        alert.alertStyle = .warning
        var parts: [String] = []
        if textCheck.state == .on {
            alert.messageText = "Text and pictures will not come back as the original files."
            parts.append("Text comes back shorter and rewritten.")
            parts.append("Pictures come back re-encoded.")
        } else {
            alert.messageText = "Video will not come back as the original file."
        }
        let level = Int(video.doubleValue.rounded())
        if level == 0 {
            parts.append("Video stays without re-encoding.")
        } else {
            parts.append("Video is re-encoded at degree \(level).")
        }
        parts.append("Audio comes back unchanged.")
        parts.append("Keep the originals if you need the exact files.")
        alert.informativeText = parts.joined(separator: " ")
        alert.addButton(withTitle: "Pack")
        alert.addButton(withTitle: "Cancel")
        return alert.runModal() == .alertFirstButtonReturn
    }

    private func confirmKeyIsSaved() -> Bool {
        if sealedKey.stringValue.isEmpty || keyCopied { return true }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = "You have not copied the key."
        alert.informativeText = "It will not be shown again. Without it the archive cannot be opened."
        alert.addButton(withTitle: "Go back")
        alert.addButton(withTitle: "I saved it another way")
        if alert.runModal() == .alertFirstButtonReturn { return false }
        keyCopied = true
        return true
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.run()
