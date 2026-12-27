// swift tools/verify_macos_occlusion.swift
// 編集画面と独立に、窓の重なり方と AppKit の遮蔽通知を照合する。
import AppKit

final class Observer: NSObject, NSWindowDelegate {
    var last: Bool?

    func windowDidChangeOcclusionState(_ notification: Notification) {
        let window = notification.object as! NSWindow
        last = window.occlusionState.contains(.visible)
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
guard let screen = NSScreen.main else {
    print("SKIP: 画面がないため遮蔽を検査できません")
    exit(2)
}
let area = screen.visibleFrame
let rect = NSRect(x: area.midX - 120, y: area.midY - 80, width: 240, height: 160)
let window = NSWindow(contentRect: rect, styleMask: .titled, backing: .buffered, defer: false)
let observer = Observer()
window.delegate = observer
window.title = "遮蔽の検査"
window.orderFrontRegardless()

// タイトルバーまで含む枠を基準にする。固定座標では窓の端が残ることがある。
let full = window.frame.insetBy(dx: -40, dy: -40)
let cover = NSWindow(contentRect: full.offsetBy(dx: 140, dy: 0), styleMask: .borderless,
                     backing: .buffered, defer: false)
cover.isOpaque = true
cover.backgroundColor = .darkGray
cover.hasShadow = false

@MainActor func check(_ step: String, covered: Bool? = nil) {
    let visible = window.occlusionState.contains(.visible)
    print("\(step) 可視=\(visible) 最後の通知=\(observer.last.map(String.init) ?? "なし")")
    if let covered {
        let ids = (CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]])?
            .compactMap { $0[kCGWindowNumber as String] as? Int } ?? []
        guard let front = ids.firstIndex(of: cover.windowNumber),
              let back = ids.firstIndex(of: window.windowNumber), front < back,
              cover.frame.intersects(window.frame), cover.frame.contains(window.frame) == covered else {
            print("窓の重なりを確認できません")
            exit(2)
        }
    }
    guard visible == (covered != true), observer.last == visible else { exit(1) }
}

DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
    check("表示")
    cover.orderFrontRegardless()
}
DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
    check("部分遮蔽", covered: false)
    cover.setFrame(full, display: true)
}
DispatchQueue.main.asyncAfter(deadline: .now() + 5) {
    check("完全遮蔽", covered: true)
    cover.orderOut(nil)
}
DispatchQueue.main.asyncAfter(deadline: .now() + 6) {
    check("復帰")
    exit(0)
}
app.run()
