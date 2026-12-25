import AppKit
import ApplicationServices

let viewerPath = CommandLine.arguments[1]
let out = CommandLine.arguments[2]
_ = NSApplication.shared

var failures = 0
func check(_ condition: Bool, _ what: String) {
    print(condition ? "PASS" : "FAIL", what)
    fflush(stdout)
    if !condition { failures += 1 }
}

func run(_ program: String, _ arguments: [String]) {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: program)
    process.arguments = arguments
    try! process.run()
    process.waitUntilExit()
}

func pause(_ seconds: Double) { Thread.sleep(forTimeInterval: seconds) }

typealias Open = @convention(c) (UnsafePointer<CChar>, Int32, mode_t) -> Int32
typealias Unlink = @convention(c) (UnsafePointer<CChar>) -> Int32
let shmOpen = unsafeBitCast(dlsym(UnsafeMutableRawPointer(bitPattern: -2), "shm_open"), to: Open.self)

func publishFrame(width: Int, height: Int) {
    shm_unlink("videmulator5580")
    let file = shmOpen("videmulator5580", O_CREAT | O_RDWR, 0o600)
    let length = 24 + width * height * 4
    precondition(file >= 0 && ftruncate(file, off_t(length)) == 0)
    let memory = mmap(nil, length, PROT_READ | PROT_WRITE, MAP_SHARED, file, 0)!
    let pixels = (memory + 24).bindMemory(to: UInt32.self, capacity: width * height)
    for y in 0..<height {
        for x in 0..<width {
            var colour: UInt32 = x < width / 2 ? 0xFF1E2A44 : 0xFFE8E4D8
            if (x / (width / 16) + y / (height / 9)) % 2 == 0 {
                colour = x < width / 2 ? 0xFF26345A : 0xFFFFFFFF
            }
            pixels[y * width + x] = colour
        }
    }
    memory.storeBytes(of: UInt32(width), as: UInt32.self)
    memory.storeBytes(of: UInt32(height), toByteOffset: 4, as: UInt32.self)
    memory.storeBytes(of: UInt32(30), toByteOffset: 8, as: UInt32.self)
    memory.storeBytes(of: UInt32(1), toByteOffset: 12, as: UInt32.self)
}

final class Viewer {
    let process = Process()
    let input = Pipe()
    let output = Pipe()
    private let lock = NSLock()
    private var text = ""

    init(_ resolution: String, _ rate: String, _ graphics: String) {
        process.executableURL = URL(fileURLWithPath: viewerPath)
        process.arguments = [
            "videmulator5580", resolution, rate, graphics,
            "640x360,960x540,1280x720,1600x900,1920x1080",
        ]
        process.standardInput = input
        process.standardOutput = output
        output.fileHandleForReading.readabilityHandler = { [unowned self] handle in
            let data = handle.availableData
            lock.lock()
            text += String(decoding: data, as: UTF8.self)
            lock.unlock()
        }
        try! process.run()
        pause(3)
    }

    var lines: [String] {
        lock.lock()
        defer { lock.unlock() }
        return text.split(separator: "\n").map(String.init)
    }

    func say(_ line: String) {
        input.fileHandleForWriting.write(Data((line + "\n").utf8))
        pause(0.5)
    }

    func stop() {
        output.fileHandleForReading.readabilityHandler = nil
        process.terminate()
        process.waitUntilExit()
        pause(1)
    }

    var app: AXUIElement { AXUIElementCreateApplication(process.processIdentifier) }
}

func value(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var result: CFTypeRef?
    AXUIElementCopyAttributeValue(element, name as CFString, &result)
    return result
}

func string(_ element: AXUIElement, _ name: String) -> String {
    value(element, name) as? String ?? ""
}

func children(_ element: AXUIElement) -> [AXUIElement] {
    value(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
}

func all(_ element: AXUIElement, _ depth: Int = 0) -> [AXUIElement] {
    depth > 8 ? [] : [element] + children(element).flatMap { all($0, depth + 1) }
}

func windows(_ viewer: Viewer) -> [AXUIElement] {
    value(viewer.app, kAXWindowsAttribute) as? [AXUIElement] ?? []
}

func window(_ viewer: Viewer, _ title: String) -> AXUIElement? {
    windows(viewer).first { string($0, kAXTitleAttribute) == title }
}

func frame(_ element: AXUIElement) -> CGRect {
    var origin = CGPoint.zero
    var size = CGSize.zero
    if let raw = value(element, kAXPositionAttribute) {
        AXValueGetValue(raw as! AXValue, .cgPoint, &origin)
    }
    if let raw = value(element, kAXSizeAttribute) {
        AXValueGetValue(raw as! AXValue, .cgSize, &size)
    }
    return CGRect(origin: origin, size: size)
}

func named(_ element: AXUIElement) -> String {
    for name in [kAXTitleAttribute, kAXDescriptionAttribute] {
        let text = string(element, name)
        if !text.isEmpty { return text }
    }
    return ""
}

func find(_ root: AXUIElement, role: String, _ name: String? = nil) -> AXUIElement? {
    all(root).first {
        string($0, kAXRoleAttribute) == role && (name == nil || named($0) == name)
    }
}

func press(_ element: AXUIElement?, _ what: String) {
    guard let element = element else { return check(false, "found \(what)") }
    AXUIElementPerformAction(element, kAXPressAction as CFString)
    pause(1)
}

func click(element: AXUIElement?, _ what: String) {
    guard let element = element else { return check(false, "found \(what)") }
    let area = frame(element)
    click(CGPoint(x: area.midX, y: area.midY))
}

func mouse(_ type: CGEventType, _ point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    pause(0.1)
}

func move(_ point: CGPoint) {
    mouse(.mouseMoved, CGPoint(x: point.x - 6, y: point.y - 4))
    mouse(.mouseMoved, point)
    pause(0.8)
}

func click(_ point: CGPoint) {
    move(point)
    mouse(.leftMouseDown, point)
    mouse(.leftMouseUp, point)
    pause(1)
}

func key(_ code: CGKeyCode, _ flags: CGEventFlags = []) {
    for down in [true, false] {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
        event?.flags = flags
        event?.post(tap: .cghidEventTap)
        pause(0.1)
    }
    pause(1)
}

func shot(_ name: String) {
    run("/usr/sbin/screencapture", ["-C", "-x", "\(out)/\(name).png"])
}

func save(_ image: NSImage, _ name: String, side: Int) {
    let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: side * 2, pixelsHigh: side, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
    let scale = CGFloat(side) / 40
    for (index, background) in [NSColor(white: 0.15, alpha: 1), NSColor.white].enumerated() {
        background.setFill()
        NSRect(x: index * side, y: 0, width: side, height: side).fill()
        let size = NSSize(width: image.size.width * scale, height: image.size.height * scale)
        image.draw(
            in: NSRect(
                x: CGFloat(index * side) + (CGFloat(side) - size.width) / 2,
                y: (CGFloat(side) - size.height) / 2, width: size.width, height: size.height))
    }
    NSGraphicsContext.restoreGraphicsState()
    try! bitmap.representation(using: .png, properties: [:])!.write(
        to: URL(fileURLWithPath: "\(out)/\(name).png"))
}

func cursor(_ name: String) -> String {
    guard let current = NSCursor.currentSystem else { return "none" }
    save(current.image, name, side: 320)
    let size = current.image.size
    let description = "\(Int(size.width))x\(Int(size.height))@\(Int(current.hotSpot.x)),\(Int(current.hotSpot.y))"
    print("cursor", name, description)
    return description
}

run("/usr/bin/defaults", ["delete", "viewer"])
shm_unlink("videmulator5580")
print("trusted", AXIsProcessTrusted(), "screen", NSScreen.main!.frame)

var viewer = Viewer("640x360", "30", "gpu")
shot("01-waiting")
publishFrame(width: 640, height: 360)
pause(2)
viewer.say("renderer Google (Test Vendor), Android Emulator OpenGL ES Translator (Test GPU), OpenGL ES 3.0 (4.1 Metal - 89.4)")
shot("02-game")
let game = windows(viewer).first
check(game != nil, "game window exists")
let area = frame(game!)
print("window", area)
let spot = CGPoint(x: area.minX + area.width * 0.12, y: area.minY + area.height * 0.8)
let light = CGPoint(x: area.minX + area.width * 0.9, y: area.minY + area.height * 0.8)

press(find(game!, role: "AXButton", "Settings"), "gear button")
var panel = window(viewer, "Settings")
check(panel != nil, "gear opens the settings window")
shot("03-settings")
if let panel = panel {
    for element in all(panel) {
        print("ax", string(element, kAXRoleAttribute), named(element), value(element, kAXValueAttribute) as? String ?? "", frame(element))
    }
    check(value(find(panel, role: "AXButton", "Apply and Restart")!, kAXEnabledAttribute) as? Bool == false, "apply disabled when nothing changed")
}

var seen: [String: String] = [:]
for title in ["White Hand", "Open Hand", "Arrow", "Crosshair", "Touch Dot"] {
    let slug = title.lowercased().replacingOccurrences(of: " ", with: "-")
    if window(viewer, "Settings") == nil { key(43, .maskCommand) }
    panel = window(viewer, "Settings")
    check(panel != nil, "command-comma opens the settings window for \(title)")
    let popup = all(panel!).first { string($0, kAXRoleAttribute) == "AXPopUpButton" && !(string($0, kAXValueAttribute).contains("×")) }
    click(element: popup, "cursor popup")
    if title == "White Hand" { shot("04-cursor-menu") }
    let item = find(viewer.app, role: "AXMenuItem", title)
    if item == nil { key(53) }
    press(item, "menu item \(title)")
    move(spot)
    seen[title + " panel open"] = cursor("cursor-\(slug)-panel-open")
    key(13, .maskCommand)
    check(window(viewer, "Settings") == nil, "command-w closes the settings window")
    move(light)
    move(spot)
    seen[title] = cursor("cursor-\(slug)")
    shot("cursor-\(slug)-screen")
    mouse(.leftMouseDown, spot)
    pause(1)
    seen[title + " pressed"] = cursor("cursor-\(slug)-pressed")
    mouse(.leftMouseDragged, CGPoint(x: spot.x + 4, y: spot.y))
    mouse(.leftMouseUp, CGPoint(x: spot.x + 4, y: spot.y))
    pause(1)
    seen[title + " released"] = cursor("cursor-\(slug)-released")
}
for (name, description) in seen.sorted(by: { $0.key < $1.key }) {
    print("seen", name, description)
}
for title in ["White Hand", "Open Hand", "Arrow", "Crosshair", "Touch Dot"] {
    check(seen[title] == seen[title + " panel open"], "\(title) applies while the panel is open")
    check(seen[title] == seen[title + " released"], "\(title) returns after release")
}
check(seen["White Hand"] != seen["White Hand pressed"], "white hand has a pressed state")
check(Set(["White Hand", "Open Hand", "Arrow", "Crosshair", "Touch Dot"].map { seen[$0] ?? "" }).count >= 4, "styles differ")
move(CGPoint(x: area.midX, y: area.minY + 10))
check(cursor("cursor-titlebar") == seen["Arrow"], "arrow outside the game area")
check(viewer.lines.contains { $0.hasPrefix("touch ") && $0.hasSuffix(" 1") }, "touches are still sent")
print(viewer.lines.prefix(6))
viewer.stop()

viewer = Viewer("640x360", "30", "gpu")
publishFrame(width: 640, height: 360)
pause(2)
key(43, .maskCommand)
panel = window(viewer, "Settings")
check(panel != nil, "settings window after reopening")
check(all(panel!).contains { string($0, kAXValueAttribute) == "Touch Dot" }, "cursor is remembered")
let popup = all(panel!).first { string($0, kAXRoleAttribute) == "AXPopUpButton" && string($0, kAXValueAttribute).contains("×") }
click(element: popup, "resolution popup")
shot("05-resolution-menu")
press(find(viewer.app, role: "AXMenuItem", "1920 × 1080"), "1080p")
press(find(panel!, role: "AXRadioButton", "60 fps"), "60 fps")
press(find(panel!, role: "AXRadioButton", "Software"), "software")
let apply = find(panel!, role: "AXButton", "Apply and Restart")!
check(value(apply, kAXEnabledAttribute) as? Bool == true, "apply enabled after a change")
shot("06-changed")
press(find(panel!, role: "AXButton", "Restore Defaults"), "restore")
check(value(apply, kAXEnabledAttribute) as? Bool == false, "restore defaults disables apply")
click(element: popup, "resolution popup")
press(find(viewer.app, role: "AXMenuItem", "1280 × 720"), "720p")
press(find(panel!, role: "AXRadioButton", "60 fps"), "60 fps")
press(apply, "apply")
pause(1)
check(viewer.lines.contains("settings 1280x720 60 gpu"), "apply sends the choice: \(viewer.lines)")
check(window(viewer, "Settings") == nil, "panel closes on apply")
shot("07-restarting")
check(viewer.process.isRunning, "viewer stays up while Android restarts")
viewer.stop()

viewer = Viewer("1920x1080", "60", "software")
publishFrame(width: 1920, height: 1080)
pause(3)
viewer.say("renderer Google (Google Inc.), Android Emulator OpenGL ES Translator (Google SwiftShader), OpenGL ES 3.0")
shot("08-game-1080p")
print("window at 1080p", frame(windows(viewer).first!))
check(frame(windows(viewer).first!).width == area.width, "window size does not depend on resolution")
key(43, .maskCommand)
shot("09-settings-software")
key(53)
check(window(viewer, "Settings") == nil, "escape closes the settings window")
key(43, .maskCommand)
let close = windows(viewer).first { string($0, kAXTitleAttribute) == "Featherdroid" }.flatMap { value($0, kAXCloseButtonAttribute) }
press(close.map { $0 as! AXUIElement }, "close button")
pause(2)
check(!viewer.process.isRunning, "closing the game window quits even with settings open")
viewer.stop()

shm_unlink("videmulator5580")
print("failures", failures)
