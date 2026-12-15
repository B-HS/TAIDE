import CoreGraphics
import Foundation
let pid = Int32(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
for window in list {
    guard let owner = window[kCGWindowOwnerPID as String] as? Int32, owner == pid else { continue }
    let layer = window[kCGWindowLayer as String] as? Int ?? -1
    let bounds = window[kCGWindowBounds as String] as? [String: Any] ?? [:]
    let onscreen = window[kCGWindowIsOnscreen as String] as? Bool ?? false
    let name = window[kCGWindowName as String] as? String ?? ""
    print(window[kCGWindowNumber as String] as? Int ?? 0, layer, bounds["Width"] ?? 0, bounds["Height"] ?? 0, onscreen, name)
}
