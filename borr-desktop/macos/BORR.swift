import AppKit
import UniformTypeIdentifiers

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var window: NSWindow!
    private let mode = NSSegmentedControl(labels: ["Pack", "Unpack"], trackingMode: .selectOne, target: nil, action: nil)
    private let pathField = NSTextField(string: "")
    private let keyField = NSSecureTextField(string: "")
    private let outField = NSTextField(string: "")
    private let status = NSTextField(wrappingLabelWithString: "Choose a file or folder, enter the key, then run.")
    private let runButton = NSButton(title: "Run", target: nil, action: nil)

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
            contentRect: NSRect(x: 0, y: 0, width: 560, height: 340),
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
        status.maximumNumberOfLines = 6

        let choose = NSButton(title: "Choose…", target: self, action: #selector(choosePath))
        runButton.target = self
        runButton.action = #selector(runJob)
        runButton.keyEquivalent = "\r"

        let pathRow = row(pathField, choose)
        let grid = NSStackView(views: [
            labeled("Mode", mode),
            labeled("Path", pathRow),
            labeled("Key", keyField),
            labeled("Out", outField),
            runButton,
            status,
        ])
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
            pathRow.widthAnchor.constraint(equalTo: grid.widthAnchor),
            pathField.widthAnchor.constraint(greaterThanOrEqualToConstant: 320),
            keyField.widthAnchor.constraint(equalTo: grid.widthAnchor),
            outField.widthAnchor.constraint(equalTo: grid.widthAnchor),
            status.widthAnchor.constraint(equalTo: grid.widthAnchor),
        ])
        window.makeKeyAndOrderFront(nil)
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
        pathField.placeholderString = mode.selectedSegment == 0 ? "File or folder to pack" : "Archive .borr"
        outField.placeholderString = mode.selectedSegment == 0 ? "Optional .borr path" : "Optional output folder"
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
