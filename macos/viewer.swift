import AppKit
import QuartzCore

let arguments = Array(CommandLine.arguments.dropFirst())

if arguments.count == 2 && arguments[0] == "--discard" {
    shm_unlink(arguments[1])
    exit(0)
}

let launched = arguments.count == 5
let guest = launched ? arguments[1].split(separator: "x").compactMap { Int($0) } : []

if guest.count != 2 {
    exit(2)
}

let guestWidth = guest[0]
let guestHeight = guest[1]
let gameShape = NSSize(width: 640, height: 360)

struct Choice: Equatable {
    var resolution: String
    var rate: String
    var graphics: String
}

let running = Choice(resolution: arguments[1], rate: arguments[2], graphics: arguments[3])
let resolutions = arguments[4].split(separator: ",").map(String.init)
let defaults = Choice(resolution: resolutions.first ?? "", rate: "30", graphics: "gpu")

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

func drawnCursor(side: CGFloat, draw: @escaping () -> Void) -> NSCursor {
    let image = NSImage(size: NSSize(width: side, height: side), flipped: false) { _ in
        draw()
        return true
    }
    return NSCursor(image: image, hotSpot: NSPoint(x: side / 2, y: side / 2))
}

func shrunk(_ cursor: NSCursor, to scale: CGFloat) -> NSCursor {
    let source = cursor.image
    let size = NSSize(width: source.size.width * scale, height: source.size.height * scale)
    let image = NSImage(size: size, flipped: false) { area in
        source.draw(in: area)
        return true
    }
    let spot = NSPoint(x: cursor.hotSpot.x * scale, y: cursor.hotSpot.y * scale)
    return NSCursor(image: image, hotSpot: spot)
}

func crosshairCursor(_ color: NSColor) -> NSCursor {
    drawnCursor(side: 28) {
        let lines = NSBezierPath()
        for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            lines.move(to: NSPoint(x: 14 + 4 * x, y: 14 + 4 * y))
            lines.line(to: NSPoint(x: 14 + 11 * x, y: 14 + 11 * y))
        }
        lines.appendOval(in: NSRect(x: 13.5, y: 13.5, width: 1, height: 1))
        lines.lineCapStyle = .round
        lines.lineWidth = 4
        NSColor.black.setStroke()
        lines.stroke()
        lines.lineWidth = 2
        color.setStroke()
        lines.stroke()
    }
}

func dotCursor(radius: CGFloat, fill: NSColor) -> NSCursor {
    drawnCursor(side: 32) {
        let circle = NSBezierPath(
            ovalIn: NSRect(x: 16 - radius, y: 16 - radius, width: 2 * radius, height: 2 * radius))
        fill.setFill()
        circle.fill()
        circle.lineWidth = 4
        NSColor(white: 0, alpha: 0.85).setStroke()
        circle.stroke()
        circle.lineWidth = 1.5
        NSColor.white.setStroke()
        circle.stroke()
    }
}

enum CursorStyle: String, CaseIterable {
    case hand, openHand, arrow, crosshair, dot

    static let key = "cursor"

    static var remembered: CursorStyle {
        CursorStyle(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .hand
    }

    var title: String {
        switch self {
        case .hand: return "White Hand"
        case .openHand: return "Open Hand"
        case .arrow: return "Arrow"
        case .crosshair: return "Crosshair"
        case .dot: return "Touch Dot"
        }
    }

    var cursors: (idle: NSCursor, pressed: NSCursor) {
        switch self {
        case .hand: return (.pointingHand, shrunk(.pointingHand, to: 0.8))
        case .openHand: return (.openHand, .closedHand)
        case .arrow: return (.arrow, .arrow)
        case .crosshair:
            return (crosshairCursor(.white), crosshairCursor(.systemYellow))
        case .dot:
            return (
                dotCursor(radius: 11, fill: NSColor(white: 1, alpha: 0.35)),
                dotCursor(radius: 8, fill: NSColor.systemYellow.withAlphaComponent(0.9)))
        }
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
    private var cursors = CursorStyle.remembered.cursors

    override init(frame: NSRect) {
        super.init(frame: frame)
        let screen = CALayer()
        screen.backgroundColor = NSColor.black.cgColor
        screen.contentsGravity = .resizeAspect
        layer = screen
        wantsLayer = true
        addTrackingArea(
            NSTrackingArea(
                rect: .zero,
                options: [
                    .cursorUpdate, .mouseMoved, .mouseEnteredAndExited, .activeInActiveApp,
                    .inVisibleRect,
                ], owner: self, userInfo: nil))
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

    func use(_ style: CursorStyle) {
        cursors = style.cursors
    }

    private func point(_ event: NSEvent) {
        let cursor = picture.contains(location(of: event)) ? cursors.idle : NSCursor.arrow
        cursor.set()
    }

    override func cursorUpdate(with event: NSEvent) {
        point(event)
    }

    override func mouseMoved(with event: NSEvent) {
        point(event)
    }

    override func mouseExited(with event: NSEvent) {
        NSCursor.arrow.set()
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
            cursors.pressed.set()
            touch(event, down: true)
        }
    }

    override func mouseDragged(with event: NSEvent) {
        if touching {
            cursors.pressed.set()
            touch(event, down: true)
        }
    }

    override func mouseUp(with event: NSEvent) {
        if touching {
            touching = false
            touch(event, down: false)
            point(event)
        }
    }

    override func scrollWheel(with event: NSEvent) {
        var delta = CGPoint(x: event.scrollingDeltaX, y: event.scrollingDeltaY)
        if event.hasPreciseScrollingDeltas {
            let scale = CGFloat(guestWidth) / picture.width
            delta = CGPoint(x: delta.x * scale, y: delta.y * scale)
        } else {
            let notch = { (lines: CGFloat) -> CGFloat in
                let step = 40 * CGFloat(guestWidth) / gameShape.width
                return lines == 0 ? 0 : (lines < 0 ? -step : step) * max(abs(lines), 1)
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

final class SettingsPanel: NSObject {
    private let panel = NSPanel(
        contentRect: .zero, styleMask: [.titled, .closable], backing: .buffered, defer: true)
    private let cursor = NSPopUpButton()
    private let resolution = NSPopUpButton()
    private let rate = NSSegmentedControl(
        labels: ["30 fps", "60 fps"], trackingMode: .selectOne, target: nil, action: nil)
    private let graphics = NSSegmentedControl(
        labels: ["GPU", "Software"], trackingMode: .selectOne, target: nil, action: nil)
    private let renderer = NSTextField(wrappingLabelWithString: "Waiting for Android…")
    private let apply = NSButton(title: "Apply and Restart", target: nil, action: nil)
    private let rates = ["30", "60"]
    private let backends = ["gpu", "software"]
    private let point: (CursorStyle) -> Void
    private let restart: (Choice) -> Void

    init(point: @escaping (CursorStyle) -> Void, restart: @escaping (Choice) -> Void) {
        self.point = point
        self.restart = restart
        super.init()

        for style in CursorStyle.allCases {
            cursor.addItem(withTitle: style.title)
            if let icon = style.cursors.idle.image.copy() as? NSImage {
                let fit = 18 / max(icon.size.width, icon.size.height)
                icon.size = NSSize(width: icon.size.width * fit, height: icon.size.height * fit)
                cursor.lastItem?.image = icon
            }
        }
        cursor.selectItem(at: CursorStyle.allCases.firstIndex(of: .remembered) ?? 0)
        cursor.target = self
        cursor.action = #selector(pointed)

        for name in resolutions {
            let size = name.replacingOccurrences(of: "x", with: " × ")
            resolution.addItem(withTitle: name == defaults.resolution ? "\(size) (default)" : size)
        }
        for control in [resolution, rate, graphics] as [NSControl] {
            control.target = self
            control.action = #selector(changed)
        }
        show(running)

        renderer.textColor = .secondaryLabelColor
        renderer.font = .systemFont(ofSize: NSFont.smallSystemFontSize)
        renderer.isSelectable = true
        let note = NSTextField(
            wrappingLabelWithString:
                "Applying restarts Android. Your games and sign-ins are kept.")
        note.textColor = .secondaryLabelColor
        note.font = .systemFont(ofSize: NSFont.smallSystemFontSize)

        apply.target = self
        apply.action = #selector(applied)
        apply.keyEquivalent = "\r"
        let restore = NSButton(title: "Restore Defaults", target: self, action: #selector(restored))
        let buttons = NSStackView(views: [restore, NSView(), apply])

        let grid = NSGridView(views: [[NSTextField(labelWithString: "Mouse cursor:"), cursor]])
        func span(_ view: NSView) {
            grid.addRow(with: [view]).mergeCells(in: NSRange(location: 0, length: 2))
            grid.cell(for: view)?.xPlacement = .fill
        }
        func separate() {
            let line = NSBox()
            line.boxType = .separator
            span(line)
        }
        separate()
        for (title, control) in [
            ("Resolution:", resolution), ("Frame rate:", rate), ("Graphics:", graphics),
            ("Android is using:", renderer),
        ] as [(String, NSView)] {
            grid.addRow(with: [NSTextField(labelWithString: title), control])
        }
        separate()
        span(note)
        span(buttons)
        grid.rowSpacing = 12
        grid.columnSpacing = 8
        grid.rowAlignment = .firstBaseline
        grid.column(at: 0).xPlacement = .trailing
        grid.translatesAutoresizingMaskIntoConstraints = false

        let content = NSView()
        content.addSubview(grid)
        NSLayoutConstraint.activate([
            grid.topAnchor.constraint(equalTo: content.topAnchor, constant: 20),
            grid.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -20),
            grid.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 20),
            grid.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -20),
            renderer.widthAnchor.constraint(equalToConstant: 250),
        ])
        renderer.preferredMaxLayoutWidth = 250

        panel.title = "Settings"
        panel.isReleasedWhenClosed = false
        panel.collectionBehavior = [.fullScreenAuxiliary]
        panel.contentView = content
    }

    private var chosen: Choice {
        Choice(
            resolution: resolutions[resolution.indexOfSelectedItem],
            rate: rates[rate.selectedSegment], graphics: backends[graphics.selectedSegment])
    }

    func open(over window: NSWindow) {
        if !panel.isVisible {
            show(running)
            panel.setContentSize(panel.contentView?.fittingSize ?? .zero)
            panel.setFrameOrigin(
                NSPoint(
                    x: window.frame.midX - panel.frame.width / 2,
                    y: window.frame.midY - panel.frame.height / 2))
        }
        panel.makeKeyAndOrderFront(nil)
    }

    func close() {
        panel.close()
    }

    func drawing(with name: String) {
        renderer.stringValue = name
        if panel.isVisible {
            panel.setContentSize(panel.contentView?.fittingSize ?? .zero)
        }
    }

    private func show(_ choice: Choice) {
        resolution.selectItem(at: resolutions.firstIndex(of: choice.resolution) ?? 0)
        rate.selectedSegment = rates.firstIndex(of: choice.rate) ?? 0
        graphics.selectedSegment = backends.firstIndex(of: choice.graphics) ?? 0
        changed()
    }

    @objc private func changed() {
        apply.isEnabled = chosen != running
    }

    @objc private func restored() {
        show(defaults)
    }

    @objc private func applied() {
        restart(chosen)
    }

    @objc private func pointed() {
        let style = CursorStyle.allCases[cursor.indexOfSelectedItem]
        UserDefaults.standard.set(style.rawValue, forKey: CursorStyle.key)
        point(style)
    }
}

final class Viewer: NSObject, NSApplicationDelegate, NSWindowDelegate, NSToolbarDelegate {
    private let frames = SharedFrames(name: arguments[0])
    private let screen = ScreenView(frame: .zero)
    private let waiting = NSStackView()
    private let progress = NSTextField(labelWithString: "Starting Android…")
    private var restarting = false
    private lazy var settings = SettingsPanel(
        point: { [unowned self] in self.screen.use($0) },
        restart: { [unowned self] in self.restart(with: $0) })
    private var window: NSWindow!
    private let buttons: [(id: String, symbol: String, label: String)] = [
        ("back", "chevron.backward", "Back"),
        ("home", "house", "Home"),
        ("recents", "square.on.square", "Recent Apps"),
        ("screenshot", "camera", "Screenshot to Desktop"),
        ("fullscreen", "arrow.up.left.and.arrow.down.right", "Full Screen"),
        ("settings", "gearshape", "Settings"),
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

    func windowWillClose(_ notification: Notification) {
        NSApp.terminate(nil)
    }

    func hear(_ line: String) {
        if line.hasPrefix("renderer ") {
            settings.drawing(with: String(line.dropFirst("renderer ".count)))
        }
    }

    @objc func openSettings() {
        if !restarting {
            settings.open(over: window)
        }
    }

    private func restart(with choice: Choice) {
        restarting = true
        emit("settings \(choice.resolution) \(choice.rate) \(choice.graphics)")
        settings.close()
        screen.removeFromSuperview()
        progress.stringValue = "Restarting Android…"
        window.contentView?.addSubview(waiting)
        center(waiting)
    }

    private func center(_ view: NSView) {
        guard let content = view.superview else { return }
        NSLayoutConstraint.activate([
            view.centerXAnchor.constraint(equalTo: content.centerXAnchor),
            view.centerYAnchor.constraint(equalTo: content.centerYAnchor),
        ])
    }

    @objc private func draw() {
        guard !restarting, !window.isMiniaturized, let image = frames.next() else { return }
        screen.show(image)
        waiting.removeFromSuperview()
    }

    private func buildWindow() {
        let visible = NSScreen.main?.visibleFrame.size ?? gameShape
        let scale = min(2, 0.8 * visible.width / gameShape.width, 0.8 * visible.height / gameShape.height)
        let size = NSSize(width: gameShape.width * scale, height: gameShape.height * scale)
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
        window.contentAspectRatio = gameShape
        window.contentMinSize = NSSize(width: gameShape.width * 0.75, height: gameShape.height * 0.75)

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
        progress.textColor = .secondaryLabelColor
        waiting.orientation = .vertical
        waiting.spacing = 12
        waiting.addArrangedSubview(spinner)
        waiting.addArrangedSubview(progress)
        waiting.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(waiting)
        center(waiting)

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
        let preferences = NSMenuItem(
            title: "Settings…", action: #selector(openSettings), keyEquivalent: ",")
        preferences.target = self
        submenu(
            "Featherdroid",
            [
                preferences,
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
        case "settings":
            openSettings()
            return
        case "screenshot":
            screen.flash()
            emit("screenshot")
        case let key:
            emit("key \(key)")
        }
        window.makeFirstResponder(screen)
    }
}

let application = NSApplication.shared
application.setActivationPolicy(.regular)
application.appearance = NSAppearance(named: .darkAqua)
if let icon = Bundle.main.url(forResource: "featherdroid", withExtension: "icns") {
    application.applicationIconImage = NSImage(contentsOf: icon)
}
let viewer = Viewer()
application.delegate = viewer
Thread.detachNewThread {
    while let line = readLine() {
        DispatchQueue.main.async { viewer.hear(line) }
    }
    exit(0)
}
application.run()
