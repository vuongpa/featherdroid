import AppKit
import QuartzCore

let arguments = Array(CommandLine.arguments.dropFirst())

if arguments.count == 2 && arguments[0] == "--discard" {
    shm_unlink(arguments[1])
    exit(0)
}

let guestWidth = arguments.count == 3 ? Int(arguments[1]) ?? 0 : 0
let guestHeight = arguments.count == 3 ? Int(arguments[2]) ?? 0 : 0

if guestWidth <= 0 || guestHeight <= 0 {
    exit(2)
}

func emit(_ line: String) {
    print(line)
    fflush(stdout)
}

func typed(_ text: String) {
    let printable = String(
        String.UnicodeScalarView(
            text.unicodeScalars.filter {
                $0.value >= 32 && $0.value != 127 && !(0xF700...0xF8FF).contains($0.value)
            }))
    if !printable.isEmpty {
        emit("text \(printable)")
    }
}

final class SharedFrames {
    private typealias Open = @convention(c) (UnsafePointer<CChar>, Int32) -> Int32
    private let openShared = unsafeBitCast(
        dlsym(UnsafeMutableRawPointer(bitPattern: -2), "shm_open"), to: Open.self)
    private let headerLength = 24
    private let name: String
    private var memory: UnsafeMutableRawPointer?
    private var length = 0
    private var shown: UInt32 = 0
    private var visible = false

    init(name: String) {
        self.name = name
    }

    func next() -> CGImage? {
        guard let memory = memory ?? attach() else { return nil }
        let width = Int(memory.load(as: UInt32.self))
        let height = Int(memory.load(fromByteOffset: 4, as: UInt32.self))
        let counter = memory.load(fromByteOffset: 12, as: UInt32.self)
        let size = width * height * 4
        guard counter != 0, counter != shown, size > 0, headerLength + size <= length else {
            return nil
        }
        let pixels = Data(bytes: memory + headerLength, count: size)
        visible = visible || stride(from: 0, to: size, by: 4 * 101).contains {
            pixels[$0] | pixels[$0 + 1] | pixels[$0 + 2] != 0
        }
        guard visible, let provider = CGDataProvider(data: pixels as CFData) else { return nil }
        shown = counter
        return CGImage(
            width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGBitmapInfo(
                rawValue: CGBitmapInfo.byteOrder32Little.rawValue
                    | CGImageAlphaInfo.noneSkipFirst.rawValue),
            provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }

    private func attach() -> UnsafeMutableRawPointer? {
        let file = openShared(name, O_RDONLY)
        guard file >= 0 else { return nil }
        defer { close(file) }
        var info = stat()
        guard fstat(file, &info) == 0, info.st_size > headerLength else { return nil }
        let size = Int(info.st_size)
        guard let mapped = mmap(nil, size, PROT_READ, MAP_SHARED, file, 0), mapped != MAP_FAILED
        else { return nil }
        memory = mapped
        length = size
        return mapped
    }
}

final class ScreenView: NSView {
    private let keys: [UInt16: String] = [
        53: "back", 36: "enter", 76: "enter", 51: "delete", 117: "forwarddelete", 48: "tab",
        126: "up", 125: "down", 123: "left", 124: "right",
    ]
    private var touching = false
    private var pending = CGPoint.zero

    override init(frame: NSRect) {
        super.init(frame: frame)
        let screen = CALayer()
        screen.backgroundColor = NSColor.black.cgColor
        screen.contentsGravity = .resizeAspect
        layer = screen
        wantsLayer = true
    }

    required init?(coder: NSCoder) {
        return nil
    }

    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    func show(_ image: CGImage) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        layer?.contents = image
        CATransaction.commit()
    }

    func flash() {
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = 0.2
        fade.toValue = 1
        fade.duration = 0.3
        layer?.add(fade, forKey: "flash")
    }

    private var picture: CGRect {
        let scale = min(bounds.width / CGFloat(guestWidth), bounds.height / CGFloat(guestHeight))
        let size = CGSize(width: CGFloat(guestWidth) * scale, height: CGFloat(guestHeight) * scale)
        return CGRect(
            x: (bounds.width - size.width) / 2, y: (bounds.height - size.height) / 2,
            width: size.width, height: size.height)
    }

    private func location(of event: NSEvent) -> CGPoint {
        convert(event.locationInWindow, from: nil)
    }

    private func guest(_ point: CGPoint) -> (Int, Int) {
        let picture = picture
        let x = Int((point.x - picture.minX) / picture.width * CGFloat(guestWidth))
        let y = Int((picture.maxY - point.y) / picture.height * CGFloat(guestHeight))
        return (min(max(x, 0), guestWidth - 1), min(max(y, 0), guestHeight - 1))
    }

    private func touch(_ event: NSEvent, down: Bool) {
        let (x, y) = guest(location(of: event))
        emit("touch \(x) \(y) \(down ? 1 : 0)")
    }

    override func mouseDown(with event: NSEvent) {
        touching = picture.contains(location(of: event))
        if touching {
            touch(event, down: true)
        }
    }

    override func mouseDragged(with event: NSEvent) {
        if touching {
            touch(event, down: true)
        }
    }

    override func mouseUp(with event: NSEvent) {
        if touching {
            touching = false
            touch(event, down: false)
        }
    }

    override func scrollWheel(with event: NSEvent) {
        var delta = CGPoint(x: event.scrollingDeltaX, y: event.scrollingDeltaY)
        if event.hasPreciseScrollingDeltas {
            let scale = CGFloat(guestWidth) / picture.width
            delta = CGPoint(x: delta.x * scale, y: delta.y * scale)
        } else {
            let notch = { (lines: CGFloat) -> CGFloat in
                lines == 0 ? 0 : (lines < 0 ? -40 : 40) * max(abs(lines), 1)
            }
            delta = CGPoint(x: notch(delta.x), y: notch(delta.y))
        }
        pending = CGPoint(x: pending.x + delta.x, y: pending.y + delta.y)
        let step = (Int(pending.x), Int(pending.y))
        if step != (0, 0) {
            pending = CGPoint(x: pending.x - CGFloat(step.0), y: pending.y - CGFloat(step.1))
            let (x, y) = guest(location(of: event))
            emit("scroll \(x) \(y) \(step.0) \(step.1)")
        }
    }

    override func keyDown(with event: NSEvent) {
        if let name = keys[event.keyCode] {
            emit("key \(name)")
        } else if event.modifierFlags.isDisjoint(with: [.command, .control]) {
            typed(event.characters ?? "")
        }
    }

    @objc func paste(_ sender: Any?) {
        let text = NSPasteboard.general.string(forType: .string) ?? ""
        for (index, line) in text.components(separatedBy: .newlines).enumerated() {
            if index > 0 {
                emit("key enter")
            }
            typed(line)
        }
    }
}

final class Viewer: NSObject, NSApplicationDelegate, NSWindowDelegate, NSToolbarDelegate {
    private let frames = SharedFrames(name: arguments[0])
    private let screen = ScreenView(frame: .zero)
    private let waiting = NSStackView()
    private var window: NSWindow!
    private let buttons: [(id: String, symbol: String, label: String)] = [
        ("back", "chevron.backward", "Back"),
        ("home", "house", "Home"),
        ("recents", "square.on.square", "Recent Apps"),
        ("screenshot", "camera", "Screenshot to Desktop"),
        ("fullscreen", "arrow.up.left.and.arrow.down.right", "Full Screen"),
    ]

    func applicationDidFinishLaunching(_ notification: Notification) {
        buildMenu()
        buildWindow()
        let timer = Timer(
            timeInterval: 1.0 / 120, target: self, selector: #selector(draw), userInfo: nil,
            repeats: true)
        RunLoop.main.add(timer, forMode: .common)
        NSApp.activate(ignoringOtherApps: true)
    }

    func applicationDidResignActive(_ notification: Notification) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) {
            if NSWorkspace.shared.frontmostApplication?.localizedName?.hasPrefix("qemu-system") == true
            {
                NSApp.activate(ignoringOtherApps: true)
            }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    @objc private func draw() {
        guard !window.isMiniaturized, let image = frames.next() else { return }
        screen.show(image)
        waiting.removeFromSuperview()
    }

    private func buildWindow() {
        let guest = NSSize(width: guestWidth, height: guestHeight)
        let visible = NSScreen.main?.visibleFrame.size ?? guest
        let scale = min(2, 0.8 * visible.width / guest.width, 0.8 * visible.height / guest.height)
        let size = NSSize(width: guest.width * scale, height: guest.height * scale)
        window = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        window.title = "Featherdroid"
        window.delegate = self
        window.isReleasedWhenClosed = false
        window.backgroundColor = .black
        window.tabbingMode = .disallowed
        window.collectionBehavior = [.fullScreenPrimary]
        window.contentAspectRatio = guest
        window.contentMinSize = NSSize(width: guest.width * 0.75, height: guest.height * 0.75)

        let toolbar = NSToolbar(identifier: "game")
        toolbar.delegate = self
        toolbar.displayMode = .iconOnly
        window.toolbar = toolbar
        window.toolbarStyle = .unifiedCompact

        let content = NSView(frame: NSRect(origin: .zero, size: size))
        screen.frame = content.bounds
        screen.autoresizingMask = [.width, .height]
        content.addSubview(screen)

        let spinner = NSProgressIndicator()
        spinner.style = .spinning
        spinner.startAnimation(nil)
        let label = NSTextField(labelWithString: "Starting Android…")
        label.textColor = .secondaryLabelColor
        waiting.orientation = .vertical
        waiting.spacing = 12
        waiting.addArrangedSubview(spinner)
        waiting.addArrangedSubview(label)
        waiting.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(waiting)
        NSLayoutConstraint.activate([
            waiting.centerXAnchor.constraint(equalTo: content.centerXAnchor),
            waiting.centerYAnchor.constraint(equalTo: content.centerYAnchor),
        ])

        window.contentView = content
        window.setContentSize(size)
        window.center()
        window.setFrameAutosaveName("game")
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(screen)
    }

    private func buildMenu() {
        let main = NSMenu()
        func submenu(_ title: String, _ items: [NSMenuItem]) {
            let menu = NSMenu(title: title)
            for item in items {
                menu.addItem(item)
            }
            let holder = NSMenuItem()
            holder.submenu = menu
            main.addItem(holder)
        }
        let fullScreen = NSMenuItem(
            title: "Enter Full Screen", action: #selector(NSWindow.toggleFullScreen(_:)),
            keyEquivalent: "f")
        fullScreen.keyEquivalentModifierMask = [.command, .control]
        submenu(
            "Featherdroid",
            [
                NSMenuItem(
                    title: "Hide Featherdroid", action: #selector(NSApplication.hide(_:)),
                    keyEquivalent: "h"),
                NSMenuItem(
                    title: "Quit Featherdroid", action: #selector(NSApplication.terminate(_:)),
                    keyEquivalent: "q"),
            ])
        submenu(
            "Edit",
            [NSMenuItem(title: "Paste", action: #selector(ScreenView.paste(_:)), keyEquivalent: "v")]
        )
        submenu("View", [fullScreen])
        submenu(
            "Window",
            [
                NSMenuItem(
                    title: "Minimize", action: #selector(NSWindow.miniaturize(_:)),
                    keyEquivalent: "m"),
                NSMenuItem(
                    title: "Close", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w"),
            ])
        NSApp.mainMenu = main
    }

    func window(
        _ window: NSWindow,
        willUseFullScreenPresentationOptions proposedOptions: NSApplication.PresentationOptions
    ) -> NSApplication.PresentationOptions {
        [.fullScreen, .autoHideToolbar, .autoHideMenuBar, .autoHideDock]
    }

    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        var identifiers = buttons.map { NSToolbarItem.Identifier($0.id) }
        identifiers.insert(.space, at: 3)
        identifiers.insert(.flexibleSpace, at: 0)
        return identifiers
    }

    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        toolbarDefaultItemIdentifiers(toolbar)
    }

    func toolbar(
        _ toolbar: NSToolbar, itemForItemIdentifier identifier: NSToolbarItem.Identifier,
        willBeInsertedIntoToolbar flag: Bool
    ) -> NSToolbarItem? {
        guard let button = buttons.first(where: { $0.id == identifier.rawValue }) else { return nil }
        let item = NSToolbarItem(itemIdentifier: identifier)
        item.image = NSImage(
            systemSymbolName: button.symbol, accessibilityDescription: button.label)
        item.label = button.label
        item.toolTip = button.label
        item.isBordered = true
        item.target = self
        item.action = #selector(press(_:))
        return item
    }

    @objc private func press(_ item: NSToolbarItem) {
        switch item.itemIdentifier.rawValue {
        case "fullscreen":
            window.toggleFullScreen(nil)
        case "screenshot":
            screen.flash()
            emit("screenshot")
        case let key:
            emit("key \(key)")
        }
        window.makeFirstResponder(screen)
    }
}

Thread.detachNewThread {
    while readLine() != nil {}
    exit(0)
}

let application = NSApplication.shared
application.setActivationPolicy(.regular)
application.appearance = NSAppearance(named: .darkAqua)
if let icon = Bundle.main.url(forResource: "featherdroid", withExtension: "icns") {
    application.applicationIconImage = NSImage(contentsOf: icon)
}
let viewer = Viewer()
application.delegate = viewer
application.run()
