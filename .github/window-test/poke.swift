import AppKit
import ApplicationServices

let arguments = Array(CommandLine.arguments.dropFirst())

func post(_ event: CGEvent?) {
    event?.post(tap: .cghidEventTap)
    usleep(30_000)
}

func mouse(_ type: CGEventType, _ point: CGPoint) {
    post(CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left))
}

func number(_ index: Int) -> CGFloat {
    CGFloat(Double(arguments[index])!)
}

switch arguments[0] {
case "trusted":
    print(AXIsProcessTrusted(), NSScreen.main!.frame, NSScreen.main!.visibleFrame)
case "windows":
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
    for window in list {
        let bounds = window[kCGWindowBounds as String] as! [String: Any]
        print(
            window[kCGWindowOwnerName as String] ?? "?", "|", window[kCGWindowName as String] ?? "",
            "| layer", window[kCGWindowLayer as String] ?? 0, "|",
            bounds["X"]!, bounds["Y"]!, bounds["Width"]!, bounds["Height"]!)
    }
case "move":
    mouse(.mouseMoved, CGPoint(x: number(1), y: number(2)))
case "click":
    let point = CGPoint(x: number(1), y: number(2))
    mouse(.mouseMoved, point)
    mouse(.leftMouseDown, point)
    usleep(60_000)
    mouse(.leftMouseUp, point)
case "drag":
    let from = CGPoint(x: number(1), y: number(2))
    let to = CGPoint(x: number(3), y: number(4))
    mouse(.mouseMoved, from)
    mouse(.leftMouseDown, from)
    for step in 1...12 {
        let part = CGFloat(step) / 12
        mouse(.leftMouseDragged, CGPoint(x: from.x + (to.x - from.x) * part, y: from.y + (to.y - from.y) * part))
    }
    mouse(.leftMouseUp, to)
case "scroll":
    mouse(.mouseMoved, CGPoint(x: number(1), y: number(2)))
    for _ in 0..<12 {
        post(CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: Int32(number(3)), wheel2: 0, wheel3: 0))
    }
case "type":
    for unit in arguments[1].utf16 {
        for down in [true, false] {
            let event = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: down)
            var character = unit
            event?.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
            post(event)
        }
        usleep(80_000)
    }
case "key":
    var flags: CGEventFlags = []
    for name in arguments.dropFirst(2) {
        if name == "cmd" { flags.insert(.maskCommand) }
        if name == "ctrl" { flags.insert(.maskControl) }
    }
    for down in [true, false] {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(number(1)), keyDown: down)
        event?.flags = flags
        post(event)
    }
default:
    exit(2)
}
